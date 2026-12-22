//! Diagnóstico bajo demanda para Rust, Python, JavaScript/TypeScript y JSON.
//!
//! El objetivo es *ver* lo que el compilador o intérprete ve: una lista de
//! errores y avisos con archivo, línea, columna y mensaje, clicable para saltar
//! al punto exacto. Se ejecuta en un hilo aparte para no congelar la UI.

use std::path::Path;
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub file: String,
    pub line: usize,
    pub col: usize,
    pub severity: Severity,
    pub message: String,
}

impl Diagnostic {
    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }
}

pub(crate) struct JobResult {
    items: Vec<Diagnostic>,
    message: String,
}

#[derive(Default)]
pub struct DiagnosticState {
    pub items: Vec<Diagnostic>,
    pub running: bool,
    pub rx: Option<Receiver<JobResult>>,
    pub last_run: Option<Instant>,
    pub last_message: String,
}

impl DiagnosticState {
    /// Lanza el diagnóstico del proyecto (cargo check) en `root`.
    pub fn run(&mut self, root: &Path) -> bool {
        if self.running {
            self.last_message = "Ya hay un diagnóstico en curso".into();
            return false;
        }
        if !root.join("Cargo.toml").exists() {
            self.last_message = "La carpeta no tiene Cargo.toml".into();
            return false;
        }
        self.start_job(root.to_path_buf(), None, "cargo check…".into())
    }

    /// Lanza el diagnóstico del archivo activo según su extensión. Para Rust
    /// usa `cargo check`; para el resto usa el verificador disponible en PATH.
    pub fn run_file(&mut self, root: &Path, rel: &str) -> bool {
        if self.running {
            self.last_message = "Ya hay un diagnóstico en curso".into();
            return false;
        }
        let ext = extension_of(rel);
        let label = match ext.as_str() {
            "rs" => "cargo check…",
            "py" | "pyw" => "comprobando sintaxis Python…",
            "js" | "mjs" | "cjs" => "node --check…",
            "ts" | "tsx" => "tsc --noEmit…",
            "json" => "validando JSON…",
            _ => "diagnóstico…",
        };
        self.start_job(root.to_path_buf(), Some(rel.to_string()), label.into())
    }

    fn start_job(&mut self, root: std::path::PathBuf, rel: Option<String>, label: String) -> bool {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let result = run_job(&root, rel.as_deref());
            let _ = tx.send(result);
        });
        self.rx = Some(rx);
        self.running = true;
        self.last_message = label;
        true
    }

    /// Recoge el resultado cuando el hilo termina. Devuelve `true` si llegó algo.
    pub fn poll(&mut self) -> bool {
        if let Some(rx) = &self.rx {
            match rx.try_recv() {
                Ok(result) => {
                    self.items = result.items;
                    self.running = false;
                    self.rx = None;
                    self.last_run = Some(Instant::now());
                    self.last_message = result.message;
                    return true;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.running = false;
                    self.rx = None;
                    self.last_message = "El proceso de diagnóstico terminó sin resultados".into();
                    return true;
                }
            }
        }
        false
    }

    pub fn error_count(&self) -> usize {
        self.items.iter().filter(|d| d.is_error()).count()
    }

    pub fn warning_count(&self) -> usize {
        self.items.len().saturating_sub(self.error_count())
    }
}

fn run_job(root: &Path, rel: Option<&str>) -> JobResult {
    let ext = rel.map(extension_of).unwrap_or_else(|| "rs".into());
    let result = match ext.as_str() {
        "py" | "pyw" => diagnose_python(root, rel.unwrap_or_default()),
        "js" | "mjs" | "cjs" => diagnose_node(root, rel.unwrap_or_default()),
        "ts" | "tsx" => diagnose_tsc(root, rel.unwrap_or_default()),
        "json" => diagnose_json(root, rel.unwrap_or_default()),
        "rs" => {
            if root.join("Cargo.toml").exists() {
                let mut items = Vec::new();
                match run_output(
                    "cargo",
                    &["check", "--message-format=short", "--quiet"],
                    root,
                ) {
                    Ok(text) => {
                        for line in text.lines() {
                            if let Some(d) = parse_line(line) {
                                items.push(d);
                            }
                        }
                        JobResult {
                            items,
                            message: String::new(),
                        }
                    }
                    Err(e) => JobResult {
                        items: Vec::new(),
                        message: e,
                    },
                }
            } else {
                JobResult {
                    items: Vec::new(),
                    message: "La carpeta no tiene Cargo.toml".into(),
                }
            }
        }
        other => JobResult {
            items: Vec::new(),
            message: format!("Sin verificador integrado para .{other}"),
        },
    };

    normalize_job(result)
}

fn normalize_job(mut job: JobResult) -> JobResult {
    job.items = normalize(job.items);
    if job.message.is_empty() {
        let errors = job.items.iter().filter(|d| d.is_error()).count();
        let warnings = job.items.len().saturating_sub(errors);
        job.message = if errors == 0 && warnings == 0 {
            "Sin errores".into()
        } else {
            format!("{errors} error(es), {warnings} aviso(s)")
        };
    }
    job
}

fn normalize(items: Vec<Diagnostic>) -> Vec<Diagnostic> {
    let mut items = items;
    items.sort_by(|a, b| (a.file.as_str(), a.line, a.col).cmp(&(b.file.as_str(), b.line, b.col)));
    items.dedup_by(|a, b| {
        a.file == b.file && a.line == b.line && a.col == b.col && a.message == b.message
    });
    items
}

fn extension_of(rel: &str) -> String {
    Path::new(rel)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

fn run_output(program: &str, args: &[&str], root: &Path) -> Result<String, String> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .current_dir(root)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // No abrir una consola visible al lanzar herramientas externas.
        cmd.creation_flags(0x0800_0000);
    }
    match cmd.output() {
        Ok(out) => Ok(format!(
            "{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )),
        Err(e) => Err(format!("No se pudo ejecutar {program}: {e}")),
    }
}

fn diagnose_python(root: &Path, rel: &str) -> JobResult {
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
    const CHECK: &str = r#"
import ast, sys, json
path = sys.argv[1]
try:
    src = open(path, encoding='utf-8').read()
    ast.parse(src, filename=path)
except SyntaxError as e:
    print(json.dumps({'line': e.lineno or 1, 'col': e.offset or 1, 'msg': e.msg}))
    sys.exit(1)
"#;
    let mut last_err = String::new();
    for (program, prefix) in candidates {
        let mut cmd = Command::new(&program);
        cmd.args(&prefix)
            .arg("-c")
            .arg(CHECK)
            .arg(rel)
            .current_dir(root)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        match cmd.output() {
            Ok(out) => {
                if out.status.success() {
                    return JobResult {
                        items: Vec::new(),
                        message: String::new(),
                    };
                }
                let stdout = String::from_utf8_lossy(&out.stdout);
                if let Ok(value) = serde_json::from_str::<serde_json::Value>(stdout.trim()) {
                    let line = value["line"].as_u64().unwrap_or(1) as usize;
                    let col = value["col"].as_u64().unwrap_or(1) as usize;
                    let msg = value["msg"]
                        .as_str()
                        .unwrap_or("error de sintaxis")
                        .to_string();
                    return JobResult {
                        items: vec![Diagnostic {
                            file: rel.to_string(),
                            line,
                            col,
                            severity: Severity::Error,
                            message: format!("SyntaxError: {msg}"),
                        }],
                        message: String::new(),
                    };
                }
                let stderr = String::from_utf8_lossy(&out.stderr).to_string();
                return JobResult {
                    items: Vec::new(),
                    message: format!(
                        "Python terminó con error: {}",
                        stderr.lines().last().unwrap_or("sin detalle")
                    ),
                };
            }
            Err(e) => last_err = format!("{program}: {e}"),
        }
    }
    JobResult {
        items: Vec::new(),
        message: format!("No se pudo iniciar Python. ({last_err})"),
    }
}

fn diagnose_node(root: &Path, rel: &str) -> JobResult {
    match run_output("node", &["--check", rel], root) {
        Ok(text) => {
            let items = parse_node_or_python_error(&text, rel, "SyntaxError");
            JobResult {
                items,
                message: String::new(),
            }
        }
        Err(e) => JobResult {
            items: Vec::new(),
            message: e,
        },
    }
}

fn diagnose_tsc(root: &Path, rel: &str) -> JobResult {
    let program = if cfg!(windows) { "tsc.cmd" } else { "tsc" };
    match run_output(program, &["--noEmit", "--pretty", "false", rel], root) {
        Ok(text) => {
            let mut items = Vec::new();
            let re =
                regex::Regex::new(r"^(.+?)\((\d+),(\d+)\):\s+(error|warning)\s+TS\d+:\s+(.*)$")
                    .ok();
            for line in text.lines() {
                if let Some(re) = &re {
                    if let Some(caps) = re.captures(line.trim()) {
                        let sev = if &caps[4] == "error" {
                            Severity::Error
                        } else {
                            Severity::Warning
                        };
                        items.push(Diagnostic {
                            file: caps[1].to_string(),
                            line: caps[2].parse().unwrap_or(1),
                            col: caps[3].parse().unwrap_or(1),
                            severity: sev,
                            message: caps[5].trim().to_string(),
                        });
                    }
                }
            }
            if items.is_empty() && text.contains("not found") && text.contains("tsc") {
                return JobResult {
                    items,
                    message: "TypeScript (tsc) no está instalado".into(),
                };
            }
            JobResult {
                items,
                message: String::new(),
            }
        }
        Err(_) => JobResult {
            items: Vec::new(),
            message: "TypeScript (tsc) no está instalado; instálalo con npm i -g typescript".into(),
        },
    }
}

fn diagnose_json(root: &Path, rel: &str) -> JobResult {
    let path = root.join(rel);
    match std::fs::read_to_string(&path) {
        Ok(source) => match serde_json::from_str::<serde_json::Value>(&source) {
            Ok(_) => JobResult {
                items: Vec::new(),
                message: String::new(),
            },
            Err(e) => JobResult {
                items: vec![Diagnostic {
                    file: rel.to_string(),
                    line: e.line(),
                    col: e.column().max(1),
                    severity: Severity::Error,
                    message: e.to_string(),
                }],
                message: String::new(),
            },
        },
        Err(e) => JobResult {
            items: Vec::new(),
            message: format!("No se pudo leer {rel}: {e}"),
        },
    }
}

/// Reconoce líneas del estilo
/// `src/main.rs:12:5: error[E0425]: cannot find value ...`
fn parse_line(line: &str) -> Option<Diagnostic> {
    let re = regex::Regex::new(r"^(.+):(\d+):(\d+): (error|warning)(?:\[[^\]]*\])?: (.*)$").ok()?;
    let caps = re.captures(line.trim())?;
    let file = caps.get(1)?.as_str().to_string();
    let line_no = caps.get(2)?.as_str().parse().ok()?;
    let col = caps.get(3)?.as_str().parse().ok()?;
    let severity = if caps.get(4)?.as_str() == "error" {
        Severity::Error
    } else {
        Severity::Warning
    };
    let message = caps.get(5)?.as_str().trim().to_string();
    Some(Diagnostic {
        file,
        line: line_no,
        col,
        severity,
        message,
    })
}

/// Parser para `node --check` y tracebacks de sintaxis de Python.
fn parse_node_or_python_error(text: &str, rel: &str, default_message: &str) -> Vec<Diagnostic> {
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let mut found_script = false;
    let mut line = 1usize;
    let mut col = 1usize;
    let mut message = default_message.to_string();
    for raw in lines.by_ref() {
        let l = raw.trim();
        if l.starts_with("File ") {
            if let Some(pos) = l.find("line ") {
                let digits: String = l[pos + 5..]
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect();
                if let Ok(n) = digits.parse() {
                    line = n;
                }
            }
            continue;
        }
        if let Some((prefix, rest)) = l.rsplit_once(':') {
            let is_script = [".js", ".mjs", ".cjs", ".ts", ".tsx"]
                .iter()
                .any(|ext| prefix.ends_with(ext));
            if is_script {
                if let Ok(n) = rest.trim().parse::<usize>() {
                    line = n;
                    found_script = true;
                    continue;
                }
            }
        }
        if l.contains("SyntaxError") || l.contains("Error:") {
            message = l.to_string();
            break;
        }
    }
    // Columna: si hay una línea con un caret `^` bajo el código, calcula offset.
    let caret_line = text.lines().find(|l| l.trim_start().starts_with('^'));
    if let Some(c) = caret_line {
        col = c.chars().take_while(|ch| *ch == ' ' || *ch == '\t').count() + 1;
    }
    if text.contains("SyntaxError") || found_script {
        vec![Diagnostic {
            file: rel.to_string(),
            line,
            col,
            severity: Severity::Error,
            message,
        }]
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsea_linea_rust() {
        let d = parse_line("src/main.rs:12:5: error[E0425]: cannot find value `x`")
            .expect("debe parsear");
        assert_eq!(d.file, "src/main.rs");
        assert_eq!(d.line, 12);
        assert_eq!(d.col, 5);
        assert!(d.is_error());
        assert!(d.message.contains("cannot find value"));
    }

    #[test]
    fn parsea_error_de_node() {
        let raw = "C:\\work\\app.js:3\nconst x = ;\n          ^\nSyntaxError: Unexpected token ';'";
        let items = parse_node_or_python_error(raw, "app.js", "SyntaxError");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].line, 3);
        assert_eq!(items[0].col, 11);
        assert!(items[0].message.contains("Unexpected token"));
    }

    #[test]
    fn valida_json_con_linea() {
        let dir = std::env::temp_dir().join(format!("vela-json-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("x.json"), "{\n  \"a\": 1,\n}\n").unwrap();
        let job = diagnose_json(&dir, "x.json");
        assert_eq!(job.items.len(), 1);
        assert_eq!(job.items[0].line, 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn python_detecta_sintaxis_si_hay_python() {
        let dir = std::env::temp_dir().join(format!("vela-py-diag-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("bad.py"), "def f(:\n    pass\n").unwrap();
        let job = diagnose_python(&dir, "bad.py");
        // Si no hay Python, el mensaje lo explica; si lo hay, debe dar línea 1.
        if job.items.is_empty() {
            assert!(job.message.contains("Python") || job.message.contains("python"));
        } else {
            assert_eq!(job.items[0].line, 1);
            assert!(job.items[0].is_error());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
