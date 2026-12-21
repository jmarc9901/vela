use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::{Arc, Mutex};

use crate::settings::TaskPreset;

pub struct ConsoleLine {
    pub text: String,
    pub err: bool,
}

pub struct ConsoleState {
    pub lines: Vec<ConsoleLine>,
    pub input: String,
    pub running: bool,
    pub last_cmd: String,
    pub tasks: Vec<TaskPreset>,
    pub follow: bool,
    rx: Option<Receiver<ConsoleLine>>,
    child: Option<Arc<Mutex<Child>>>,
    pub cwd: Option<std::path::PathBuf>,
    pub started_at: Option<std::time::Instant>,
}

impl Default for ConsoleState {
    fn default() -> Self {
        Self {
            lines: Vec::new(),
            input: String::new(),
            running: false,
            last_cmd: String::new(),
            tasks: Vec::new(),
            follow: true,
            rx: None,
            child: None,
            cwd: None,
            started_at: None,
        }
    }
}

impl ConsoleState {
    pub fn clear(&mut self) {
        self.lines.clear();
    }

    pub fn stop(&mut self) {
        if let Some(child) = &self.child {
            if let Ok(mut c) = child.lock() {
                let _ = c.kill();
            }
        }
        self.running = false;
        self.push("■ proceso detenido", true);
    }

    pub fn push(&mut self, text: &str, err: bool) {
        self.lines.push(ConsoleLine {
            text: text.to_string(),
            err,
        });
        if self.lines.len() > 4000 {
            self.lines.drain(0..1000);
        }
    }

    pub fn run(&mut self, root: &Path, cmdline: &str) {
        if cmdline.trim().is_empty() {
            return;
        }
        if self.running {
            self.stop();
        }
        self.cwd = Some(root.to_path_buf());
        self.last_cmd = cmdline.to_string();
        self.push(&format!("▶ {cmdline}"), false);
        self.started_at = Some(std::time::Instant::now());

        let mut cmd = {
            #[cfg(target_os = "windows")]
            {
                let mut c = Command::new("cmd");
                c.arg("/C").arg(cmdline);
                c
            }
            #[cfg(not(target_os = "windows"))]
            {
                let mut c = Command::new("sh");
                c.arg("-c").arg(cmdline);
                c
            }
        };
        cmd.current_dir(root)
            .env("NO_COLOR", "1")
            .env("CLICOLOR", "0")
            .env("CARGO_TERM_COLOR", "never")
            .env("TERM", "dumb")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        hide_window(&mut cmd);

        match cmd.spawn() {
            Ok(mut child) => {
                let stdout = child.stdout.take();
                let stderr = child.stderr.take();
                let (tx, rx) = channel::<ConsoleLine>();
                if let Some(out) = stdout {
                    let tx = tx.clone();
                    std::thread::spawn(move || {
                        let reader = BufReader::new(out);
                        for line in reader.lines().map_while(Result::ok) {
                            let clean = strip_ansi(&line);
                            if !clean.trim().is_empty() {
                                let _ = tx.send(ConsoleLine {
                                    text: clean,
                                    err: false,
                                });
                            }
                        }
                    });
                }
                if let Some(err) = stderr {
                    let tx = tx.clone();
                    std::thread::spawn(move || {
                        let reader = BufReader::new(err);
                        for line in reader.lines().map_while(Result::ok) {
                            let clean = strip_ansi(&line);
                            if !clean.trim().is_empty() {
                                let _ = tx.send(ConsoleLine {
                                    text: clean,
                                    err: true,
                                });
                            }
                        }
                    });
                }
                let _ = tx.send(ConsoleLine {
                    text: format!("· iniciado en {}", root.display()),
                    err: false,
                });
                self.child = Some(Arc::new(Mutex::new(child)));
                self.rx = Some(rx);
                self.running = true;
                self.follow = true;
            }
            Err(e) => {
                self.push(&format!("No se pudo iniciar el proceso: {e}"), true);
                self.running = false;
            }
        }
    }

    pub fn poll(&mut self) {
        let mut incoming: Vec<ConsoleLine> = Vec::new();
        let mut disconnected = false;
        if let Some(rx) = &self.rx {
            loop {
                match rx.try_recv() {
                    Ok(line) => incoming.push(line),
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
        for line in incoming {
            self.push(&line.text, line.err);
        }
        let mut finished: Option<i32> = None;
        if let Some(child) = &self.child {
            if let Ok(mut c) = child.lock() {
                match c.try_wait() {
                    Ok(Some(status)) => finished = Some(status.code().unwrap_or(-1)),
                    Ok(None) => {}
                    Err(_) => finished = Some(-1),
                }
            }
        }
        if let Some(code) = finished {
            self.running = false;
            self.child = None;
            self.started_at = None;
            self.push(&format!("· proceso finalizado (código {code})"), code != 0);
        }
    }

    pub fn elapsed(&self) -> Option<std::time::Duration> {
        self.started_at
            .filter(|_| self.running)
            .map(|t| t.elapsed())
    }
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                while let Some(n) = chars.next() {
                    if n.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        if c == '\r' || (c.is_control() && c != '\t') {
            continue;
        }
        out.push(c);
    }
    out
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
