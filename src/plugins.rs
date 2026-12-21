use std::collections::HashSet;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, TryRecvError};

use serde::{Deserialize, Serialize};

use crate::settings::{self, Settings};

#[derive(Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub permissions: Vec<String>,
    #[serde(default)]
    pub homepage: String,
}

#[derive(Clone)]
pub struct PluginCommand {
    pub id: String,
    pub title: String,
}

pub struct Discovered {
    pub dir: PathBuf,
    pub manifest: PluginManifest,
    pub error: Option<String>,
}

pub enum PluginEvent {
    Notify(String),
    Insert(String),
    AiPrompt(String),
    Log(String),
}

pub struct Running {
    pub manifest: PluginManifest,
    pub commands: Vec<PluginCommand>,
    pub log: Vec<String>,
    pub alive: bool,
    child: Child,
    stdin: ChildStdin,
    rx: Receiver<String>,
}

pub struct PluginHost {
    pub discovered: Vec<Discovered>,
    pub running: Vec<Running>,
    pub trust_prompt: Option<usize>,
    pub events: Vec<PluginEvent>,
    pub error: Option<String>,
    pub root: Option<PathBuf>,
}

impl Default for PluginHost {
    fn default() -> Self {
        Self {
            discovered: Vec::new(),
            running: Vec::new(),
            trust_prompt: None,
            events: Vec::new(),
            error: None,
            root: None,
        }
    }
}

impl PluginHost {
    pub fn trust_key(m: &PluginManifest) -> String {
        format!("{}@{}@{}", m.id, m.version, m.permissions.join(","))
    }

    pub fn is_trusted(&self, m: &PluginManifest, settings: &Settings) -> bool {
        settings
            .plugin_trust
            .get(&m.id)
            .map(|v| v == &Self::trust_key(m))
            .unwrap_or(false)
    }

    pub fn discover(&mut self, root: Option<&Path>) {
        self.stop_all();
        self.discovered.clear();
        self.root = root.map(|p| p.to_path_buf());
        let mut dirs = vec![settings::plugins_dir()];
        if let Some(r) = root {
            dirs.push(r.join(".vela").join("plugins"));
        }
        let mut seen = HashSet::new();
        for base in dirs {
            let Ok(entries) = std::fs::read_dir(&base) else {
                continue;
            };
            for entry in entries.flatten() {
                let dir = entry.path();
                if !dir.is_dir() {
                    continue;
                }
                let manifest_path = dir.join("manifest.json");
                let Ok(text) = std::fs::read_to_string(&manifest_path) else {
                    continue;
                };
                match serde_json::from_str::<PluginManifest>(&text) {
                    Ok(m) if !m.id.is_empty() && seen.insert(m.id.clone()) => {
                        self.discovered.push(Discovered {
                            dir,
                            manifest: m,
                            error: None,
                        });
                    }
                    Ok(_) => {}
                    Err(e) => {
                        self.discovered.push(Discovered {
                            dir,
                            manifest: PluginManifest {
                                id: "inválido".into(),
                                name: "Plugin con manifiesto inválido".into(),
                                version: String::new(),
                                description: String::new(),
                                command: String::new(),
                                args: Vec::new(),
                                permissions: Vec::new(),
                                homepage: String::new(),
                            },
                            error: Some(e.to_string()),
                        });
                    }
                }
            }
        }
        self.discovered
            .sort_by(|a, b| a.manifest.name.cmp(&b.manifest.name));
    }

    pub fn start_trusted(&mut self, settings: &Settings) {
        let trusted: Vec<usize> = self
            .discovered
            .iter()
            .enumerate()
            .filter(|(_, d)| d.error.is_none() && self.is_trusted(&d.manifest, settings))
            .map(|(i, _)| i)
            .collect();
        for i in trusted {
            self.spawn(i);
        }
    }

    pub fn approve(&mut self, idx: usize, settings: &mut Settings) {
        if let Some(d) = self.discovered.get(idx) {
            let key = Self::trust_key(&d.manifest);
            settings.plugin_trust.insert(d.manifest.id.clone(), key);
            self.trust_prompt = None;
            self.spawn(idx);
        }
    }

    pub fn spawn(&mut self, idx: usize) {
        let Some(d) = self.discovered.get(idx) else {
            return;
        };
        if d.error.is_some() {
            return;
        }
        if d.manifest.command.trim().is_empty() {
            self.error = Some(format!(
                "El plugin «{}» no define un comando ejecutable en manifest.json",
                d.manifest.name
            ));
            return;
        }
        let mut cmd = Command::new(&d.manifest.command);
        cmd.args(&d.manifest.args)
            .current_dir(&d.dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        hide_window(&mut cmd);
        match cmd.spawn() {
            Ok(mut child) => {
                let Some(stdout) = child.stdout.take() else {
                    return;
                };
                let Some(mut stdin) = child.stdin.take() else {
                    return;
                };
                let activate = serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "method": "activate",
                    "params": {
                        "host": "vela",
                        "version": settings::APP_VERSION,
                        "workspace": self.root.as_ref().map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
                        "permissions": d.manifest.permissions,
                    }
                });
                let _ = writeln!(stdin, "{activate}");
                let _ = stdin.flush();
                let (tx, rx) = channel();
                std::thread::spawn(move || {
                    let reader = BufReader::new(stdout);
                    for line in reader.lines().map_while(Result::ok) {
                        if tx.send(line).is_err() {
                            break;
                        }
                    }
                });
                self.running.push(Running {
                    manifest: d.manifest.clone(),
                    commands: Vec::new(),
                    log: vec!["activado".into()],
                    alive: true,
                    child,
                    stdin,
                    rx,
                });
            }
            Err(e) => {
                self.error = Some(format!(
                    "No se pudo iniciar «{}»: {e}. Revisa el comando del manifiesto.",
                    d.manifest.name
                ));
            }
        }
    }

    pub fn poll(&mut self) {
        for run in &mut self.running {
            loop {
                match run.rx.try_recv() {
                    Ok(line) => Self::handle_line(run, &line, &mut self.events),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        run.alive = false;
                        break;
                    }
                }
            }
            if let Ok(Some(_)) = run.child.try_wait() {
                run.alive = false;
            }
        }
        self.running.retain(|r| r.alive || !r.commands.is_empty());
    }

    fn allowed(run: &Running, perm: &str) -> bool {
        run.manifest.permissions.iter().any(|p| p == perm)
    }

    fn denied(run: &mut Running, method: &str, perm: &str) {
        run.log.push(format!(
            "bloqueado: «{method}» requiere el permiso «{perm}»"
        ));
        if run.log.len() > 40 {
            run.log.remove(0);
        }
    }

    fn handle_line(run: &mut Running, line: &str, events: &mut Vec<PluginEvent>) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return;
        }
        let value: serde_json::Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(_) => {
                run.log.push(format!(
                    "salida: {}",
                    trimmed.chars().take(160).collect::<String>()
                ));
                if run.log.len() > 40 {
                    run.log.remove(0);
                }
                return;
            }
        };
        let method = value.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let params = value.get("params").cloned().unwrap_or_default();
        match method {
            "register" => {
                if let Some(arr) = params.get("commands").and_then(|c| c.as_array()) {
                    for c in arr {
                        let id = c.get("id").and_then(|v| v.as_str()).unwrap_or("");
                        let title = c.get("title").and_then(|v| v.as_str()).unwrap_or(id);
                        if !id.is_empty() {
                            run.commands.push(PluginCommand {
                                id: id.to_string(),
                                title: title.to_string(),
                            });
                        }
                    }
                }
            }
            "notify" => {
                if let Some(t) = params.get("text").and_then(|v| v.as_str()) {
                    events.push(PluginEvent::Notify(t.to_string()));
                }
            }
            "insert" => {
                if let Some(t) = params.get("text").and_then(|v| v.as_str()) {
                    if Self::allowed(run, "editor:write") {
                        events.push(PluginEvent::Insert(t.to_string()));
                    } else {
                        Self::denied(run, "insert", "editor:write");
                    }
                }
            }
            "prompt" => {
                if let Some(t) = params.get("text").and_then(|v| v.as_str()) {
                    if Self::allowed(run, "ai") {
                        events.push(PluginEvent::AiPrompt(t.to_string()));
                    } else {
                        Self::denied(run, "prompt", "ai");
                    }
                }
            }
            "log" => {
                if let Some(t) = params.get("text").and_then(|v| v.as_str()) {
                    run.log.push(t.to_string());
                    if run.log.len() > 40 {
                        run.log.remove(0);
                    }
                }
            }
            other => {
                run.log.push(format!("método desconocido: {other}"));
            }
        }
    }

    pub fn commands(&self) -> Vec<(usize, usize, String, String)> {
        let mut out = Vec::new();
        for (pi, r) in self.running.iter().enumerate() {
            for (ci, c) in r.commands.iter().enumerate() {
                out.push((pi, ci, r.manifest.name.clone(), c.title.clone()));
            }
        }
        out
    }

    pub fn invoke(
        &mut self,
        plugin: usize,
        cmd: usize,
        path: &str,
        selection: &str,
        file: Option<&str>,
    ) -> bool {
        let Some(run) = self.running.get_mut(plugin) else {
            return false;
        };
        let Some(c) = run.commands.get(cmd) else {
            return false;
        };
        let perms = &run.manifest.permissions;
        let can_read = perms
            .iter()
            .any(|p| p == "editor:read" || p == "workspace:read");
        let mut params = serde_json::json!({
            "command": c.id,
            "path": if can_read { path } else { "" },
            "selection": if can_read { selection } else { "" },
        });
        if perms.iter().any(|p| p == "workspace:read") {
            if let Some(f) = file {
                params["file"] = serde_json::Value::String(f.chars().take(200_000).collect());
            }
        }
        let msg = serde_json::json!({ "jsonrpc": "2.0", "method": "invoke", "params": params });
        let ok = writeln!(run.stdin, "{msg}").is_ok() && run.stdin.flush().is_ok();
        run.log.push(format!("invocado: {}", c.title));
        ok
    }

    pub fn stop_all(&mut self) {
        for run in &mut self.running {
            let msg = serde_json::json!({ "jsonrpc": "2.0", "method": "deactivate" });
            let _ = writeln!(run.stdin, "{msg}");
            let _ = run.stdin.flush();
            let _ = run.child.kill();
            run.alive = false;
        }
        self.running.clear();
    }

    pub fn take_events(&mut self) -> Vec<PluginEvent> {
        std::mem::take(&mut self.events)
    }
}

impl Drop for PluginHost {
    fn drop(&mut self) {
        self.stop_all();
    }
}

fn hide_window(cmd: &mut Command) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = cmd;
    }
}
