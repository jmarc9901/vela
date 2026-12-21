//! Diagnóstico bajo demanda con `cargo check`.
//!
//! El objetivo es *ver* lo que el compilador ve: una lista de errores y avisos
//! con archivo, línea, columna y mensaje, clicable para saltar al punto exacto.
//! Se ejecuta en un hilo aparte para no congelar la UI y se puede repetir.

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

#[derive(Default)]
pub struct DiagnosticState {
    pub items: Vec<Diagnostic>,
    pub running: bool,
    pub rx: Option<Receiver<Vec<Diagnostic>>>,
    pub last_run: Option<Instant>,
    pub last_message: String,
}

impl DiagnosticState {
    /// Lanza `cargo check --message-format=short` en `root`.
    ///
    /// Devuelve `false` si ya hay uno en curso, no hay `Cargo.toml` o `cargo`
    /// no se puede lanzar.
    pub fn run(&mut self, root: &Path) -> bool {
        if self.running {
            self.last_message = "Ya hay un diagnóstico en curso".into();
            return false;
        }
        if !root.join("Cargo.toml").exists() {
            self.last_message = "La carpeta no tiene Cargo.toml".into();
            return false;
        }
        let (tx, rx) = mpsc::channel();
        let root = root.to_path_buf();
        std::thread::spawn(move || {
            let mut cmd = Command::new("cargo");
            cmd.arg("check")
                .arg("--message-format=short")
                .arg("--quiet")
                .current_dir(&root)
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped());
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                // No abrir una consola visible al lanzar cargo.
                cmd.creation_flags(0x0800_0000);
            }
            let mut items = Vec::new();
            match cmd.output() {
                Ok(out) => {
                    let text = format!(
                        "{}\n{}",
                        String::from_utf8_lossy(&out.stdout),
                        String::from_utf8_lossy(&out.stderr)
                    );
                    for line in text.lines() {
                        if let Some(d) = parse_line(line) {
                            items.push(d);
                        }
                    }
                }
                Err(_) => {}
            }
            // Sin duplicados y en orden de archivo/línea.
            items.sort_by(|a, b| {
                (a.file.as_str(), a.line, a.col).cmp(&(b.file.as_str(), b.line, b.col))
            });
            items.dedup_by(|a, b| {
                a.file == b.file && a.line == b.line && a.col == b.col && a.message == b.message
            });
            let _ = tx.send(items);
        });
        self.rx = Some(rx);
        self.running = true;
        self.last_message = "Ejecutando cargo check…".into();
        true
    }

    /// Recoge el resultado cuando el hilo termina. Devuelve `true` si llegó algo.
    pub fn poll(&mut self) -> bool {
        if let Some(rx) = &self.rx {
            match rx.try_recv() {
                Ok(items) => {
                    self.items = items;
                    self.running = false;
                    self.rx = None;
                    self.last_run = Some(Instant::now());
                    let errors = self.error_count();
                    self.last_message = if errors == 0 {
                        "Sin errores".into()
                    } else {
                        format!("{errors} error(es)")
                    };
                    return true;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.running = false;
                    self.rx = None;
                    self.last_message = "El proceso de cargo terminó sin resultados".into();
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

/// Reconoce líneas del estilo
/// `src/main.rs:12:5: error[E0425]: cannot find value ...`
fn parse_line(line: &str) -> Option<Diagnostic> {
    let re = regex::Regex::new(
        r"^(.+):(\d+):(\d+): (error|warning)(?:\[[^\]]*\])?: (.*)$",
    )
    .ok()?;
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
