use std::path::Path;
use std::process::Command;

#[derive(Clone)]
pub struct GitChange {
    pub code: String,
    pub path: String,
}

pub struct GitState {
    pub repo: bool,
    pub branch: String,
    pub changes: Vec<GitChange>,
    pub error: Option<String>,
    pub log: Vec<String>,
    pub last: Option<std::time::Instant>,
}

impl Default for GitState {
    fn default() -> Self {
        Self {
            repo: false,
            branch: String::new(),
            changes: Vec::new(),
            error: None,
            log: Vec::new(),
            last: None,
        }
    }
}

impl GitState {
    pub fn refresh(&mut self, root: &Path) {
        self.last = Some(std::time::Instant::now());
        self.error = None;
        if run(root, &["rev-parse", "--is-inside-work-tree"]).is_err() {
            self.repo = false;
            self.changes.clear();
            self.branch.clear();
            return;
        }
        self.repo = true;
        match run(root, &["status", "--porcelain=v1", "-b", "-uall"]) {
            Ok(text) => {
                self.changes.clear();
                for (i, line) in text.lines().enumerate() {
                    if i == 0 && line.starts_with("## ") {
                        let rest = line[3..].trim();
                        // Repositorio recién inicializado: "No commits yet on master".
                        let rest = rest.strip_prefix("No commits yet on ").unwrap_or(rest);
                        let b = rest.split("...").next().unwrap_or(rest);
                        let b = b.split(' ').next().unwrap_or(b);
                        self.branch = if b.contains("HEAD") {
                            "detached".to_string()
                        } else {
                            b.to_string()
                        };
                        continue;
                    }
                    if line.len() < 3 {
                        continue;
                    }
                    let code = line[..2].trim().to_string();
                    let mut path = line[3..].to_string();
                    if let Some(p) = path.split(" -> ").nth(1) {
                        path = p.to_string();
                    }
                    let path = path.trim_matches('"').to_string();
                    self.changes.push(GitChange { code, path });
                }
            }
            Err(e) => self.error = Some(e),
        }
        self.log = run(root, &["log", "-n", "12", "--pretty=%h %s"])
            .map(|s| s.lines().map(|l| l.to_string()).collect())
            .unwrap_or_default();
    }

    pub fn diff_file(&self, root: &Path, rel: &str) -> String {
        let mut d = run(root, &["diff", "HEAD", "--", rel]).unwrap_or_default();
        if d.trim().is_empty() {
            d = run(root, &["diff", "--no-index", "--", "/dev/null", rel]).unwrap_or_default();
        }
        if d.trim().is_empty() {
            if let Ok(text) = std::fs::read_to_string(root.join(rel)) {
                let mut s = String::from("(archivo nuevo sin seguimiento)\n");
                for line in text.lines().take(400) {
                    s.push_str("+");
                    s.push_str(line);
                    s.push('\n');
                }
                return s;
            }
        }
        d
    }

    pub fn diff_all(&self, root: &Path) -> String {
        let mut out = run(root, &["diff", "HEAD"]).unwrap_or_default();
        // `git diff HEAD` no incluye archivos sin seguimiento; los añadimos
        // para que la vista previa del panel de git sea honesta.
        for change in &self.changes {
            if change.code.contains('?') {
                let path = root.join(&change.path);
                if let Ok(text) = std::fs::read_to_string(&path) {
                    out.push_str(&format!(
                        "\ndiff --git a/{0} b/{0}\nnew file\n",
                        change.path
                    ));
                    for line in text.lines().take(500) {
                        out.push('+');
                        out.push_str(line);
                        out.push('\n');
                    }
                }
            }
        }
        out
    }

    pub fn stage_all(&self, root: &Path) -> Result<(), String> {
        run(root, &["add", "-A"]).map(|_| ())
    }

    pub fn commit(&mut self, root: &Path, msg: &str) -> Result<String, String> {
        if msg.trim().is_empty() {
            return Err("El mensaje de commit está vacío".into());
        }
        self.stage_all(root)?;
        let out = run(root, &["commit", "-m", msg])?;
        self.refresh(root);
        Ok(out)
    }

    pub fn init(&mut self, root: &Path) -> Result<(), String> {
        run(root, &["init"])?;
        self.refresh(root);
        Ok(())
    }

    pub fn dirty_count(&self) -> usize {
        self.changes.len()
    }
}

pub fn run(root: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(root).args(args);
    cmd.env("GIT_TERMINAL_PROMPT", "0");
    hide_window(&mut cmd);
    let out = cmd.output().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            "git no está instalado o no está en PATH".to_string()
        } else {
            e.to_string()
        }
    })?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if err.is_empty() {
            format!("git terminó con código {:?}", out.status.code())
        } else {
            err
        })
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
