//! Depurador visual de Python basado en `sys.settrace`.
//!
//! Lanza un proceso Python con un trazador embebido que pausa en cada paso o
//! punto de interrupción y comunica instantáneas JSON por un canal separado de
//! la salida del programa. La UI muestra línea actual, pila de llamadas,
//! variables locales, cambios entre pasos y una línea de tiempo clicable.
//!
//! No pretende sustituir a un debugger nativo (DAP/gdb): es un núcleo propio,
//! multiplataforma y sin dependencias externas más allá de Python 3.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::Instant;

use serde::{Deserialize, Serialize};

const TRACER: &str = r##"
import json, os, runpy, sys, traceback

PROTO = os.fdopen(os.dup(1), "w", encoding="utf-8", buffering=1)
os.dup2(2, 1)
sys.stdout = sys.stderr
CTRL = sys.stdin
try:
    sys.stdin = open(os.devnull, "r", encoding="utf-8")
except Exception:
    pass

ROOT = os.path.realpath(os.environ.get("VELA_DEBUG_ROOT", os.getcwd()))
TARGET = os.path.realpath(sys.argv[1])
SKIP = {
    "__builtins__", "__name__", "__doc__", "__package__", "__loader__",
    "__spec__", "__file__", "__cached__", "__annotations__",
}

def parse_bps(raw):
    out = {}
    try:
        data = json.loads(raw)
        for rel, lines in data.items():
            path = os.path.realpath(os.path.join(ROOT, rel))
            out[path] = set(int(n) for n in lines)
    except Exception:
        pass
    return out

BPS = parse_bps(os.environ.get("VELA_DEBUG_BP", "{}"))
mode = "step"
base_depth = 0
seen_exc = set()

def emit(obj):
    PROTO.write(json.dumps(obj, ensure_ascii=False) + "\n")
    PROTO.flush()

def relpath(filename):
    try:
        real = os.path.realpath(filename)
    except Exception:
        return None
    if not real.lower().endswith((".py", ".pyw")):
        return None
    try:
        rel = os.path.relpath(real, ROOT)
    except Exception:
        return None
    if rel == ".." or rel.startswith(".." + os.sep) or os.path.isabs(rel):
        return None
    return rel.replace(os.sep, "/")

def depth_of(frame):
    n = 0
    f = frame
    while f is not None:
        n += 1
        f = f.f_back
    return n

def safe_repr(value):
    try:
        text = repr(value)
    except Exception as exc:
        text = "<repr falló: %s>" % exc
    if len(text) > 180:
        text = text[:177] + "..."
    return text

def locals_of(frame):
    items = []
    try:
        local_vars = frame.f_locals
    except Exception:
        return items
    for key, value in local_vars.items():
        if key in SKIP:
            continue
        items.append([str(key), safe_repr(value)])
    items.sort(key=lambda pair: pair[0])
    return items

def stack_of(frame):
    frames = []
    f = frame
    while f is not None:
        rel = relpath(f.f_code.co_filename)
        if rel is not None:
            frames.append({"file": rel, "line": int(f.f_lineno), "func": str(f.f_code.co_name)})
        f = f.f_back
    frames.reverse()
    return frames

def pause(frame, reason, exc=None):
    global mode, base_depth
    rel = relpath(frame.f_code.co_filename)
    if rel is None:
        return
    snap = {
        "kind": "paused",
        "reason": reason,
        "file": rel,
        "line": int(frame.f_lineno),
        "func": str(frame.f_code.co_name),
        "locals": locals_of(frame),
        "stack": stack_of(frame),
    }
    if exc is not None:
        snap["exception"] = exc
    emit(snap)
    while True:
        try:
            line = CTRL.readline()
        except Exception:
            line = ""
        if not line:
            PROTO.flush()
            os._exit(0)
        parts = line.strip().split(" ", 1)
        if not parts or not parts[0]:
            continue
        cmd = parts[0]
        if cmd == "bps":
            try:
                data = json.loads(parts[1] if len(parts) > 1 else "{}")
                new_bps = {}
                for rel_key, lines in data.items():
                    path = os.path.realpath(os.path.join(ROOT, rel_key))
                    new_bps[path] = set(int(n) for n in lines)
                BPS.clear()
                BPS.update(new_bps)
            except Exception:
                pass
            continue
        if cmd == "stop":
            PROTO.flush()
            os._exit(0)
        if cmd in ("next", "step", "continue"):
            mode = cmd
            base_depth = depth_of(frame)
            return

def trace(frame, event, arg):
    if event == "call":
        return trace
    rel = relpath(frame.f_code.co_filename)
    if rel is None:
        return trace
    if event == "line":
        if mode == "step":
            pause(frame, "step")
        elif mode == "next":
            if depth_of(frame) <= base_depth:
                pause(frame, "next")
        elif mode == "continue":
            lines = BPS.get(os.path.realpath(frame.f_code.co_filename))
            if lines and frame.f_lineno in lines:
                pause(frame, "breakpoint")
    elif event == "exception":
        typ, val, _tb = arg
        name = getattr(typ, "__name__", str(typ))
        if name not in ("StopIteration", "StopAsyncIteration", "GeneratorExit", "KeyboardInterrupt"):
            key = id(val)
            if mode == "step" and key not in seen_exc:
                seen_exc.add(key)
                pause(frame, "exception", "%s: %s" % (name, val))
    return trace

def main():
    sys.argv = [TARGET] + sys.argv[2:]
    sys.path.insert(0, os.path.dirname(TARGET))
    sys.settrace(trace)
    code = 0
    try:
        runpy.run_path(TARGET, run_name="__main__")
    except SystemExit as exc:
        if exc.code is None:
            code = 0
        elif isinstance(exc.code, int):
            code = exc.code
        else:
            print(exc.code, file=sys.stderr)
            code = 1
    except BaseException:
        traceback.print_exc()
        code = 1
    finally:
        sys.settrace(None)
        try:
            PROTO.flush()
        except Exception:
            pass
    return code

if __name__ == "__main__":
    sys.exit(main())
"##;

/// Host de Node que usa el inspector integrado. El programa objetivo se carga
/// en el mismo proceso, pero su stdout se redirige a stderr para no mezclarlo
/// con el protocolo JSON. Mientras está pausado lee comandos de stdin de forma
/// síncrona: el hilo de JavaScript está detenido por el inspector, así que no
/// hay carrera con el bucle de eventos.
const NODE_HOST: &str = r##"
const inspector = require('inspector');
const fs = require('fs');
const path = require('path');
const { fileURLToPath } = require('url');

let target = path.resolve(process.argv[1]);
try { target = fs.realpathSync(target); } catch (_) {}
let root = path.resolve(process.env.VELA_ROOT || process.cwd());
try { root = fs.realpathSync(root); } catch (_) {}
const rel = path.relative(root, target).replace(/\\/g, '/');
const session = new inspector.Session();
session.connect();

const scripts = new Map();
let bpsData = {};
let userBps = [];
let initialBp = null;
const initialSet = new Set();
let lastCmd = 'step';

function sameRel(a, b) {
  return process.platform === 'win32' ? a.toLowerCase() === b.toLowerCase() : a === b;
}

function relFromUrl(url) {
  if (!url || !url.startsWith('file:')) return null;
  try {
    const abs = fileURLToPath(url);
    const r = path.relative(root, abs).replace(/\\/g, '/');
    if (!r || r === '..' || r.startsWith('../') || path.isAbsolute(r)) return null;
    return r;
  } catch (_) {
    return null;
  }
}

function linesFor(scriptRel) {
  for (const [file, lines] of Object.entries(bpsData)) {
    if (sameRel(file, scriptRel) && Array.isArray(lines)) return lines;
  }
  return [];
}

async function setUserBpsFor(scriptId, url) {
  const scriptRel = relFromUrl(url);
  if (!scriptRel) return;
  for (const line of linesFor(scriptRel)) {
    const r = await post('Debugger.setBreakpointByUrl', { lineNumber: Math.max(0, Number(line) - 1), url });
    if (r.res && r.res.breakpointId) userBps.push(r.res.breakpointId);
  }
}

function out(obj) {
  fs.writeSync(1, JSON.stringify(obj) + '\n');
}

function post(method, params) {
  return new Promise((resolve) => session.post(method, params || {}, (err, res) => resolve({ err, res })));
}

function scriptRel(scriptId) {
  return relFromUrl(scripts.get(scriptId));
}

function valueText(v) {
  if (!v) return '<undefined>';
  if (Object.prototype.hasOwnProperty.call(v, 'value')) {
    if (typeof v.value === 'string') return JSON.stringify(v.value);
    if (v.value === null) return 'null';
    return String(v.value);
  }
  return v.description || v.type || '<objeto>';
}

async function localsOf(frame) {
  const items = [];
  const seen = new Set();
  const skip = new Set(['exports', 'module', 'require', '__filename', '__dirname', 'arguments', 'global', 'globalThis']);
  for (const scope of frame.scopeChain || []) {
    if (!['local', 'block', 'closure'].includes(scope.type)) continue;
    const r = await post('Runtime.getProperties', { objectId: scope.object.objectId, ownProperties: true });
    if (!r.res || !r.res.result) continue;
    for (const p of r.res.result) {
      if (p.name === 'this' || skip.has(p.name) || p.name.startsWith('__') || seen.has(p.name)) continue;
      seen.add(p.name);
      items.push([p.name, p.get ? '<getter>' : valueText(p.value)]);
    }
  }
  items.sort((a, b) => a[0].localeCompare(b[0]));
  return items;
}

async function applyBps(raw) {
  for (const id of userBps) {
    try { await post('Debugger.removeBreakpoint', { breakpointId: id }); } catch (_) {}
  }
  userBps = [];
  try { bpsData = JSON.parse(raw || '{}'); } catch (_) { bpsData = {}; }
  for (const [scriptId, url] of scripts) {
    await setUserBpsFor(scriptId, url);
  }
}

async function waitForCommand() {
  while (true) {
    const buf = Buffer.alloc(65536);
    let n = 0;
    try { n = fs.readSync(0, buf, 0, buf.length, null); } catch (_) { n = 0; }
    if (!n) process.exit(0);
    const line = buf.toString('utf8', 0, n).trim();
    if (!line) continue;
    const sp = line.indexOf(' ');
    const cmd = sp < 0 ? line : line.slice(0, sp);
    const arg = sp < 0 ? '' : line.slice(sp + 1);
    if (cmd === 'bps') { await applyBps(arg); continue; }
    if (cmd === 'stop') process.exit(0);
    lastCmd = cmd;
    if (cmd === 'next') await post('Debugger.stepOver');
    else if (cmd === 'step') await post('Debugger.stepInto');
    else if (cmd === 'continue') await post('Debugger.resume');
    else continue;
    return;
  }
}

session.on('Debugger.scriptParsed', (m) => {
  if (!m.params || !m.params.url) return;
  const url = m.params.url;
  const scriptId = m.params.scriptId;
  scripts.set(scriptId, url);
  const scriptRel = relFromUrl(url);
  if (scriptRel && sameRel(scriptRel, rel) && !initialSet.has(scriptId)) {
    initialSet.add(scriptId);
    session.post('Debugger.setBreakpointByUrl', { lineNumber: 0, url }, (err, res) => {
      if (!err && res && res.breakpointId) initialBp = res.breakpointId;
    });
  }
  // Los puntos de interrupción definidos por el usuario se aplican en cuanto
  // Node anuncia la URL real del script (evita diferencias de mayúsculas,
  // enlaces simbólicos o rutas cortas de Windows).
  setUserBpsFor(scriptId, url);
});

session.on('Debugger.paused', async (m) => {
  if (initialBp) {
    try { await post('Debugger.removeBreakpoint', { breakpointId: initialBp }); } catch (_) {}
    initialBp = null;
  }
  const frames = (m.params && m.params.callFrames) || [];
  const top = frames[0];
  if (!top) { await post('Debugger.resume'); return; }
  const topFile = scriptRel(top.location.scriptId) || rel;
  const topLine = (top.location.lineNumber || 0) + 1;
  const stack = [];
  for (const f of frames) {
    const file = scriptRel(f.location.scriptId);
    if (!file) continue;
    stack.push({ file, line: (f.location.lineNumber || 0) + 1, func: f.functionName || '(anónimo)' });
  }
  if (!stack.length) stack.push({ file: topFile, line: topLine, func: top.functionName || '(anónimo)' });
  const locals = await localsOf(top);
  const hit = m.params && m.params.hitBreakpoints && m.params.hitBreakpoints.length;
  const reason = m.params && m.params.reason === 'exception' ? 'exception' : (hit ? 'breakpoint' : (lastCmd === 'next' || lastCmd === 'step' ? lastCmd : 'step'));
  const snap = {
    kind: 'paused', reason, file: topFile, line: topLine,
    func: top.functionName || '(anónimo)', locals, stack
  };
  if (reason === 'exception' && m.params && m.params.data) snap.exception = String(m.params.data.description || m.params.data.value || 'excepción');
  out(snap);
  await waitForCommand();
});

(async () => {
  await post('Debugger.enable');
  await post('Debugger.setPauseOnExceptions', { state: 'uncaught' });
  await applyBps(process.env.VELA_BPS || '{}');
  process.stdout.write = process.stderr.write.bind(process.stderr);
  process.on('uncaughtException', (e) => {
    process.stderr.write((e && e.stack ? e.stack : String(e)) + '\n');
    process.exit(1);
  });
  try {
    require(target);
  } catch (e) {
    process.stderr.write((e && e.stack ? e.stack : String(e)) + '\n');
    process.exit(1);
  }
  // Los programas asíncronos siguen vivos; el proceso termina cuando el bucle
  // de eventos queda vacío. El límite evita que el inspector mantenga vivo el
  // proceso indefinidamente.
  setTimeout(() => process.exit(0), 80);
})();
"##;

#[derive(Clone, Debug, Deserialize, Serialize, Default, PartialEq, Eq)]
pub struct TraceFrame {
    #[serde(default)]
    pub file: String,
    #[serde(default)]
    pub line: usize,
    #[serde(default)]
    pub func: String,
}

#[derive(Clone, Debug, Deserialize, Default)]
struct Snapshot {
    #[serde(default)]
    kind: String,
    #[serde(default)]
    reason: String,
    #[serde(default)]
    file: String,
    #[serde(default)]
    line: usize,
    #[serde(default)]
    func: String,
    #[serde(default)]
    locals: Vec<(String, String)>,
    #[serde(default)]
    stack: Vec<TraceFrame>,
    #[serde(default)]
    exception: Option<String>,
}

#[derive(Clone, Debug)]
pub struct DebugOutput {
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct TraceEntry {
    pub seq: usize,
    pub reason: String,
    pub file: String,
    pub line: usize,
    pub func: String,
    pub summary: String,
    pub changed: Vec<String>,
    pub exception: Option<String>,
}

enum DebugEvent {
    Snapshot(Snapshot),
    Output(String),
}

#[derive(Default, Debug)]
pub struct DebugPoll {
    pub snapshot: bool,
    pub output: bool,
    pub finished: Option<i32>,
}

/// Estado completo de la sesión de depuración visual.
pub struct DebuggerState {
    pub active: bool,
    pub paused: bool,
    pub target: String,
    pub current_file: String,
    pub current_line: usize,
    pub current_func: String,
    pub exception: Option<String>,
    pub locals: Vec<(String, String)>,
    pub changed: Vec<String>,
    pub stack: Vec<TraceFrame>,
    pub trace: Vec<TraceEntry>,
    pub output: Vec<DebugOutput>,
    pub status: String,
    pub breakpoints: BTreeMap<String, BTreeSet<usize>>,
    pub started_at: Option<Instant>,
    rx: Option<Receiver<DebugEvent>>,
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    seq: usize,
}

impl Default for DebuggerState {
    fn default() -> Self {
        Self {
            active: false,
            paused: false,
            target: String::new(),
            current_file: String::new(),
            current_line: 0,
            current_func: String::new(),
            exception: None,
            locals: Vec::new(),
            changed: Vec::new(),
            stack: Vec::new(),
            trace: Vec::new(),
            output: Vec::new(),
            status: "Depurador listo".into(),
            breakpoints: BTreeMap::new(),
            started_at: None,
            rx: None,
            child: None,
            stdin: None,
            seq: 0,
        }
    }
}

impl DebuggerState {
    pub fn is_running(&self) -> bool {
        self.active && !self.paused
    }

    pub fn breakpoints_for(&self, rel: &str) -> Vec<usize> {
        self.breakpoints
            .get(rel)
            .map(|set| set.iter().copied().collect())
            .unwrap_or_default()
    }

    pub fn load_breakpoints(&mut self, root: &Path) {
        let path = breakpoints_path(root);
        self.breakpoints = std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
    }

    fn save_breakpoints(&self, root: &Path) {
        let path = breakpoints_path(root);
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(text) = serde_json::to_string_pretty(&self.breakpoints) {
            let _ = std::fs::write(path, text);
        }
    }

    /// Alterna un punto de interrupción. Devuelve `true` si lo añadió.
    pub fn toggle_breakpoint(&mut self, root: Option<&Path>, rel: &str, line: usize) -> bool {
        let added;
        {
            let set = self.breakpoints.entry(rel.to_string()).or_default();
            if set.remove(&line) {
                added = false;
            } else {
                set.insert(line);
                added = true;
            }
            if set.is_empty() {
                self.breakpoints.remove(rel);
            }
        }
        if let Some(root) = root {
            self.save_breakpoints(root);
        }
        if self.active && self.paused {
            self.send_breakpoints();
        }
        added
    }

    fn send_breakpoints(&mut self) {
        let json = serde_json::to_string(&self.breakpoints).unwrap_or_else(|_| "{}".into());
        if let Some(stdin) = self.stdin.as_mut() {
            let _ = writeln!(stdin, "bps {json}");
            let _ = stdin.flush();
        }
    }

    /// Arranca una sesión para `target_rel` (relativo a `root`).
    pub fn start(&mut self, root: &Path, target_rel: &str) -> Result<(), String> {
        let target = root.join(target_rel);
        if !target.is_file() {
            return Err(format!("El archivo {target_rel} no existe en disco"));
        }
        let lower = target_rel.to_ascii_lowercase();
        let is_python = lower.ends_with(".py") || lower.ends_with(".pyw");
        let is_node = lower.ends_with(".js")
            || lower.ends_with(".mjs")
            || lower.ends_with(".cjs")
            || lower.ends_with(".ts")
            || lower.ends_with(".tsx");
        if !is_python && !is_node {
            return Err(
                "El depurador visual ejecuta Python (.py), JavaScript (.js/.mjs/.cjs) y TypeScript (.ts/.tsx)"
                    .into(),
            );
        }
        self.stop();
        let bp_json = serde_json::to_string(&self.breakpoints).unwrap_or_else(|_| "{}".into());
        let mut child = if is_python {
            spawn_python(root, &target, &bp_json)?
        } else {
            spawn_node(root, &target, &bp_json)?
        };
        let stdin = child.stdin.take();
        let stdout = child.stdout.take().ok_or("El depurador no abrió stdout")?;
        let stderr = child.stderr.take().ok_or("El depurador no abrió stderr")?;
        let (tx, rx) = channel::<DebugEvent>();

        let tx_out = tx.clone();
        std::thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines().map_while(Result::ok) {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if let Ok(snap) = serde_json::from_str::<Snapshot>(trimmed) {
                    if tx.send(DebugEvent::Snapshot(snap)).is_err() {
                        break;
                    }
                }
            }
        });
        std::thread::spawn(move || {
            let reader = BufReader::new(stderr);
            for line in reader.lines().map_while(Result::ok) {
                let clean = clean_line(&line);
                if clean.trim().is_empty() {
                    continue;
                }
                if tx_out.send(DebugEvent::Output(clean)).is_err() {
                    break;
                }
            }
        });

        self.rx = Some(rx);
        self.child = Some(child);
        self.stdin = stdin;
        self.active = true;
        self.paused = false;
        self.target = target_rel.to_string();
        self.current_file = target_rel.to_string();
        self.current_line = 0;
        self.current_func = String::new();
        self.exception = None;
        self.locals.clear();
        self.changed.clear();
        self.stack.clear();
        self.trace.clear();
        self.output.clear();
        self.seq = 0;
        self.status = "Iniciando depurador...".into();
        self.started_at = Some(Instant::now());
        Ok(())
    }

    /// Detiene el proceso y limpia los canales de la sesión.
    pub fn stop(&mut self) {
        let had = self.active || self.paused || self.child.is_some();
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.stdin = None;
        self.rx = None;
        self.active = false;
        self.paused = false;
        self.started_at = None;
        if had {
            self.status = "Sesión detenida".into();
        }
    }

    pub fn step_over(&mut self) -> bool {
        self.send("next")
    }

    pub fn step_into(&mut self) -> bool {
        self.send("step")
    }

    pub fn continue_run(&mut self) -> bool {
        self.send("continue")
    }

    fn send(&mut self, cmd: &str) -> bool {
        if !self.active || !self.paused {
            return false;
        }
        let ok = if let Some(stdin) = self.stdin.as_mut() {
            writeln!(stdin, "{cmd}").and_then(|_| stdin.flush()).is_ok()
        } else {
            false
        };
        if ok {
            self.paused = false;
            self.status = match cmd {
                "next" => "Siguiente línea...".into(),
                "step" => "Entrando en la llamada...".into(),
                "continue" => "Continuando...".into(),
                _ => self.status.clone(),
            };
        }
        ok
    }

    /// Recoge eventos del hilo lector y del proceso hijo.
    pub fn poll(&mut self) -> DebugPoll {
        let mut poll = DebugPoll::default();
        let mut events = Vec::new();
        let mut disconnected = false;
        if let Some(rx) = &self.rx {
            loop {
                match rx.try_recv() {
                    Ok(event) => events.push(event),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }
        if disconnected {
            self.rx = None;
        }

        let mut prev: BTreeMap<String, String> = self.locals.iter().cloned().collect();
        for event in events {
            match event {
                DebugEvent::Output(text) => {
                    poll.output = true;
                    self.output.push(DebugOutput { text });
                    if self.output.len() > 600 {
                        self.output.drain(0..200);
                    }
                }
                DebugEvent::Snapshot(snap) => {
                    if snap.kind != "paused" {
                        continue;
                    }
                    poll.snapshot = true;
                    let next_map: BTreeMap<String, String> = snap.locals.iter().cloned().collect();
                    let changed: Vec<String> = snap
                        .locals
                        .iter()
                        .filter(|(key, value)| prev.get(key) != Some(value))
                        .map(|(key, _)| key.clone())
                        .collect();
                    prev = next_map;
                    self.seq += 1;
                    let seq = self.seq;
                    let summary = summarize(&snap.locals, &changed);
                    let entry = TraceEntry {
                        seq,
                        reason: snap.reason.clone(),
                        file: snap.file.clone(),
                        line: snap.line,
                        func: snap.func.clone(),
                        summary,
                        changed: changed.clone(),
                        exception: snap.exception.clone(),
                    };
                    self.trace.push(entry);
                    if self.trace.len() > 400 {
                        self.trace.drain(0..100);
                    }
                    self.paused = true;
                    self.active = true;
                    self.current_file = snap.file;
                    self.current_line = snap.line;
                    self.current_func = snap.func;
                    self.locals = snap.locals;
                    self.changed = changed;
                    self.stack = snap.stack;
                    self.exception = snap.exception;
                    self.status = match self.trace.last().map(|e| e.reason.as_str()) {
                        Some("breakpoint") => format!(
                            "Pausa · punto de interrupción · línea {}",
                            self.current_line
                        ),
                        Some("exception") => "Pausa · excepción".into(),
                        Some("next") | Some("step") => {
                            format!("Pausa · línea {}", self.current_line)
                        }
                        _ => format!("Pausa · línea {}", self.current_line),
                    };
                }
            }
        }

        let finished = self
            .child
            .as_mut()
            .and_then(|child| match child.try_wait() {
                Ok(Some(status)) => Some(status.code().unwrap_or(-1)),
                Ok(None) => None,
                Err(_) => Some(-1),
            });
        if let Some(code) = finished {
            self.child = None;
            self.stdin = None;
            self.active = false;
            self.paused = false;
            self.started_at = None;
            self.status = if code == 0 {
                "Programa finalizado correctamente".into()
            } else {
                format!("Programa finalizado con código {code}")
            };
            poll.finished = Some(code);
        }
        poll
    }

    pub fn elapsed(&self) -> Option<std::time::Duration> {
        self.started_at.filter(|_| self.active).map(|t| t.elapsed())
    }
}

pub fn breakpoints_path(root: &Path) -> PathBuf {
    root.join(".vela").join("breakpoints.json")
}

fn spawn_python(root: &Path, target: &Path, bp_json: &str) -> Result<Child, String> {
    let mut candidates: Vec<(String, Vec<String>)> = Vec::new();
    if let Ok(custom) = std::env::var("VELA_PYTHON") {
        if !custom.trim().is_empty() {
            candidates.push((custom, Vec::new()));
        }
    }
    if cfg!(windows) {
        candidates.push(("python".into(), Vec::new()));
        candidates.push(("py".into(), vec!["-3".into()]));
        candidates.push(("python3".into(), Vec::new()));
    } else {
        candidates.push(("python3".into(), Vec::new()));
        candidates.push(("python".into(), Vec::new()));
    }

    let mut last_err = String::new();
    for (program, prefix) in candidates {
        let mut cmd = Command::new(&program);
        cmd.args(&prefix);
        cmd.arg("-u")
            .arg("-X")
            .arg("utf8")
            .arg("-c")
            .arg(TRACER)
            .arg(target)
            .current_dir(root)
            .env("VELA_DEBUG_ROOT", root)
            .env("VELA_DEBUG_BP", bp_json)
            .env("PYTHONIOENCODING", "utf-8")
            .env("PYTHONUNBUFFERED", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        match cmd.spawn() {
            Ok(child) => return Ok(child),
            Err(e) => last_err = format!("{program}: {e}"),
        }
    }
    Err(format!(
        "No se pudo iniciar Python 3. Instálalo o define VELA_PYTHON. ({last_err})"
    ))
}

fn spawn_node(root: &Path, target: &Path, bp_json: &str) -> Result<Child, String> {
    let mut candidates: Vec<String> = Vec::new();
    if let Ok(custom) = std::env::var("VELA_NODE") {
        if !custom.trim().is_empty() {
            candidates.push(custom);
        }
    }
    candidates.push("node".into());
    candidates.push("nodejs".into());

    let mut last_err = String::new();
    for program in candidates {
        let mut cmd = Command::new(&program);
        cmd.arg("-e")
            .arg(NODE_HOST)
            .arg(target)
            .current_dir(root)
            .env("VELA_ROOT", root)
            .env("VELA_BPS", bp_json)
            .env("NODE_OPTIONS", "--no-warnings")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        match cmd.spawn() {
            Ok(child) => return Ok(child),
            Err(e) => last_err = format!("{program}: {e}"),
        }
    }
    Err(format!(
        "No se pudo iniciar Node.js. Instálalo o define VELA_NODE. ({last_err})"
    ))
}

fn clean_line(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for n in chars.by_ref() {
                    if n.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        if c.is_control() && c != '\t' {
            continue;
        }
        out.push(c);
    }
    out
}

fn summarize(locals: &[(String, String)], changed: &[String]) -> String {
    if locals.is_empty() {
        return String::new();
    }
    let mut parts: Vec<String> = Vec::new();
    // Primero las variables que cambiaron, luego el resto, hasta 3.
    for prefer_changed in [true, false] {
        for (key, value) in locals {
            if prefer_changed != changed.contains(key) {
                continue;
            }
            let mark = if changed.contains(key) { "★" } else { "" };
            parts.push(format!("{mark}{key}={value}"));
            if parts.len() >= 3 {
                break;
            }
        }
        if parts.len() >= 3 {
            break;
        }
    }
    let joined = parts.join("  ");
    let mut out: String = joined.chars().take(78).collect();
    if joined.chars().count() > 78 {
        out.push('…');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsea_instantanea_del_trazador() {
        let raw = r#"{"kind":"paused","reason":"breakpoint","file":"src/app.py","line":12,"func":"sumar","locals":[["a","1"],["b","2"]],"stack":[{"file":"src/app.py","line":12,"func":"sumar"}],"exception":null}"#;
        let snap: Snapshot = serde_json::from_str(raw).unwrap();
        assert_eq!(snap.kind, "paused");
        assert_eq!(snap.file, "src/app.py");
        assert_eq!(snap.line, 12);
        assert_eq!(snap.func, "sumar");
        assert_eq!(snap.locals.len(), 2);
        assert_eq!(snap.stack[0].func, "sumar");
        assert!(snap.exception.is_none());
    }

    #[test]
    fn resumen_prioriza_cambios_y_trunca() {
        let locals = vec![
            ("a".into(), "1".into()),
            (
                "mensaje".into(),
                "'hola mundo largoooooooooooooooooooooooooooooooooooooooooooooooooooo'".into(),
            ),
        ];
        let changed = vec!["a".to_string()];
        let s = summarize(&locals, &changed);
        assert!(s.starts_with('★'));
        assert!(s.chars().count() <= 79);
        assert!(summarize(&[], &[]).is_empty());
    }

    #[test]
    fn puntos_de_interrupcion_persisten() {
        let dir = std::env::temp_dir().join(format!(
            "vela-bp-test-{}-{}",
            std::process::id(),
            crate::settings::now_secs()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let mut dbg = DebuggerState::default();
        assert!(dbg.toggle_breakpoint(Some(&dir), "main.py", 4));
        assert!(dbg.toggle_breakpoint(Some(&dir), "main.py", 9));
        assert!(!dbg.toggle_breakpoint(Some(&dir), "main.py", 4));
        assert_eq!(dbg.breakpoints_for("main.py"), vec![9]);
        let mut dbg2 = DebuggerState::default();
        dbg2.load_breakpoints(&dir);
        assert_eq!(dbg2.breakpoints_for("main.py"), vec![9]);
        assert!(breakpoints_path(&dir).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn flujo_pausa_breakpoint_y_variables_si_hay_node() {
        if !node_available() {
            return;
        }
        let dir = std::env::temp_dir().join(format!(
            "vela-dbg-node-{}-{}",
            std::process::id(),
            crate::settings::now_secs()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let script =
            "let a = 2;\nlet b = 3;\nconst total = a + b;\nconsole.log('resultado', total);\n";
        std::fs::write(dir.join("calc.js"), script).unwrap();

        let mut dbg = DebuggerState::default();
        assert!(dbg.toggle_breakpoint(Some(&dir), "calc.js", 4));
        dbg.start(&dir, "calc.js")
            .expect("iniciar inspector de Node");

        let deadline = Instant::now() + std::time::Duration::from_secs(10);
        while !dbg.paused && Instant::now() < deadline {
            let _ = dbg.poll();
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        assert!(dbg.paused, "Node no pausó al arrancar");
        assert_eq!(dbg.current_file, "calc.js");
        assert_eq!(dbg.current_line, 1);

        assert!(dbg.continue_run(), "enviar continue a Node");
        let deadline = Instant::now() + std::time::Duration::from_secs(10);
        while Instant::now() < deadline {
            let _ = dbg.poll();
            if dbg.paused && dbg.current_line == 4 {
                break;
            }
            if !dbg.active {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        assert!(dbg.paused, "no se alcanzó el breakpoint de Node");
        assert_eq!(dbg.current_line, 4);
        let vars: BTreeMap<_, _> = dbg.locals.iter().cloned().collect();
        assert_eq!(vars.get("a").map(String::as_str), Some("2"));
        assert_eq!(vars.get("b").map(String::as_str), Some("3"));
        assert_eq!(vars.get("total").map(String::as_str), Some("5"));
        assert!(dbg.trace.iter().any(|e| e.reason == "breakpoint"));

        dbg.continue_run();
        let deadline = Instant::now() + std::time::Duration::from_secs(10);
        while dbg.active && Instant::now() < deadline {
            let _ = dbg.poll();
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        assert!(!dbg.active);
        assert!(dbg
            .output
            .iter()
            .any(|line| line.text.contains("resultado 5")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn flujo_pausa_breakpoint_y_variables_si_hay_python() {
        if !python_available() {
            return;
        }
        let dir = std::env::temp_dir().join(format!(
            "vela-dbg-flow-{}-{}",
            std::process::id(),
            crate::settings::now_secs()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let script = "def suma(a, b):\n    total = a + b\n    return total\n\nx = suma(2, 3)\nprint('resultado', x)\n";
        std::fs::write(dir.join("calc.py"), script).unwrap();

        let mut dbg = DebuggerState::default();
        assert!(dbg.toggle_breakpoint(Some(&dir), "calc.py", 3));
        dbg.start(&dir, "calc.py").expect("iniciar trazador");

        let deadline = Instant::now() + std::time::Duration::from_secs(8);
        while !dbg.paused && Instant::now() < deadline {
            let _ = dbg.poll();
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        assert!(dbg.paused, "el trazador no pausó al arrancar");
        assert_eq!(dbg.current_file, "calc.py");
        assert_eq!(dbg.current_line, 1);

        assert!(dbg.continue_run(), "enviar continue");
        let deadline = Instant::now() + std::time::Duration::from_secs(8);
        while Instant::now() < deadline {
            let _ = dbg.poll();
            if dbg.paused && dbg.current_line == 3 {
                break;
            }
            if !dbg.active {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        assert!(dbg.paused, "no se alcanzó el punto de interrupción");
        assert_eq!(dbg.current_line, 3);
        assert_eq!(dbg.current_func, "suma");
        let vars: BTreeMap<_, _> = dbg.locals.iter().cloned().collect();
        assert_eq!(vars.get("a").map(String::as_str), Some("2"));
        assert_eq!(vars.get("b").map(String::as_str), Some("3"));
        assert_eq!(vars.get("total").map(String::as_str), Some("5"));
        assert!(dbg.trace.iter().any(|e| e.reason == "breakpoint"));
        assert!(dbg.trace.iter().any(|e| e.exception.is_none()));

        dbg.continue_run();
        let deadline = Instant::now() + std::time::Duration::from_secs(8);
        while dbg.active && Instant::now() < deadline {
            let _ = dbg.poll();
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        for _ in 0..40 {
            let _ = dbg.poll();
            if dbg.output.iter().any(|l| l.text.contains("resultado 5")) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        assert!(!dbg.active, "el proceso debe terminar");
        assert!(
            dbg.output.iter().any(|l| l.text.contains("resultado 5")),
            "salida capturada: {:?}",
            dbg.output
        );
        dbg.stop();
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn node_available() -> bool {
        let mut cmd = Command::new("node");
        cmd.arg("--version")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        cmd.status().map(|s| s.success()).unwrap_or(false)
    }

    fn python_available() -> bool {
        let mut candidates: Vec<(String, Vec<String>)> = Vec::new();
        if cfg!(windows) {
            candidates.push(("python".into(), Vec::new()));
            candidates.push(("py".into(), vec!["-3".into()]));
            candidates.push(("python3".into(), Vec::new()));
        } else {
            candidates.push(("python3".into(), Vec::new()));
            candidates.push(("python".into(), Vec::new()));
        }
        for (program, prefix) in candidates {
            let mut cmd = Command::new(&program);
            cmd.args(&prefix)
                .arg("--version")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x0800_0000);
            }
            if let Ok(mut child) = cmd.spawn() {
                if let Ok(status) = child.wait() {
                    if status.success() {
                        return true;
                    }
                }
            }
        }
        false
    }

    #[test]
    fn el_trazador_python_compila_si_hay_python() {
        if !python_available() {
            return;
        }
        let mut candidates: Vec<(String, Vec<String>)> = Vec::new();
        if cfg!(windows) {
            candidates.push(("python".into(), Vec::new()));
            candidates.push(("py".into(), vec!["-3".into()]));
            candidates.push(("python3".into(), Vec::new()));
        } else {
            candidates.push(("python3".into(), Vec::new()));
            candidates.push(("python".into(), Vec::new()));
        }
        for (program, prefix) in candidates {
            let mut cmd = Command::new(&program);
            cmd.args(&prefix)
                .arg("-c")
                .arg("import sys; compile(sys.stdin.read(), '<vela-tracer>', 'exec')")
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x0800_0000);
            }
            if let Ok(mut child) = cmd.spawn() {
                if let Some(mut stdin) = child.stdin.take() {
                    let _ = stdin.write_all(TRACER.as_bytes());
                }
                if let Ok(status) = child.wait() {
                    assert!(status.success(), "el trazador no compila con {program}");
                    return;
                }
            }
        }
    }
}
