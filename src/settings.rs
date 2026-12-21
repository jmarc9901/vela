use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

pub const APP_NAME: &str = "Vela";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const AUTHOR: &str = "Juan Marcos Bravo Medina (JMarc)";
pub const AUTHOR_SHORT: &str = "JMarc";
pub const CITY: &str = "Santiago de Cuba";
pub const LINK: &str = "https://linktr.ee/iam_jmarc";

pub fn data_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Vela")
}

pub fn config_path() -> PathBuf {
    data_dir().join("config.json")
}
pub fn ledger_path() -> PathBuf {
    data_dir().join("ledger.jsonl")
}
pub fn plugins_dir() -> PathBuf {
    data_dir().join("plugins")
}
pub fn themes_dir() -> PathBuf {
    data_dir().join("themes")
}

pub fn ensure_dirs() {
    let _ = std::fs::create_dir_all(data_dir());
    let _ = std::fs::create_dir_all(plugins_dir());
    let _ = std::fs::create_dir_all(themes_dir());
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PerfMode {
    Auto,
    Brisa,
    Marea,
    Tormenta,
}

impl PerfMode {
    pub fn label(&self) -> &'static str {
        match self {
            PerfMode::Auto => "Auto",
            PerfMode::Brisa => "Brisa",
            PerfMode::Marea => "Marea",
            PerfMode::Tormenta => "Tormenta",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderKind {
    Ollama,
    OpenAi,
    Custom,
}

impl ProviderKind {
    pub fn label(&self) -> &'static str {
        match self {
            ProviderKind::Ollama => "Ollama / llama.cpp local",
            ProviderKind::OpenAi => "OpenAI-compatible (nube)",
            ProviderKind::Custom => "Personalizado",
        }
    }
    pub fn default_base(&self) -> &'static str {
        match self {
            ProviderKind::Ollama => "http://127.0.0.1:11434",
            ProviderKind::OpenAi => "https://api.openai.com/v1",
            ProviderKind::Custom => "http://127.0.0.1:8080/v1",
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AiSettings {
    pub kind: ProviderKind,
    pub base_url: String,
    pub model: String,
    pub temperature: f32,
    pub max_tokens: u32,
    pub context_chars: usize,
    pub strict_local: bool,
    pub system_prompt: String,
    /// Nunca se guarda en disco: vive solo en memoria o en `VELA_API_KEY`.
    #[serde(skip)]
    pub api_key: String,
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            kind: ProviderKind::Ollama,
            base_url: ProviderKind::Ollama.default_base().into(),
            model: "qwen2.5-coder:7b".into(),
            temperature: 0.2,
            max_tokens: 1200,
            context_chars: 12_000,
            strict_local: true,
            system_prompt: "Eres un colaborador de código dentro del IDE Vela. Responde en el idioma del usuario, con precisión, sin adornos y sin inventar APIs. Cuando propongas cambios usa bloques ```vela-file ruta/archivo``` con el contenido COMPLETO del archivo, o ```vela-patch``` para fragmentos exactos.".into(),
            api_key: String::new(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct RecentEntry {
    pub path: String,
    pub name: String,
    pub opened_at: u64,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: String,
    pub font_size: f32,
    pub tab_size: usize,
    pub wrap: bool,
    pub autosave: bool,
    pub autosave_ms: u64,
    pub perf_mode: PerfMode,
    pub notch: bool,
    pub show_status_hud: bool,
    pub reduce_motion: bool,
    pub sidebar_view: String,
    pub sidebar_width: f32,
    pub dock_open: bool,
    pub dock_width: f32,
    pub ignored: Vec<String>,
    pub recent: Vec<RecentEntry>,
    pub last_workspace: Option<String>,
    pub plugin_trust: BTreeMap<String, String>,
    pub ai: AiSettings,
    pub ai_show_ledger: bool,
    /// Acción → combinación de teclas. Ver `shortcuts::DEFS`.
    pub shortcuts: BTreeMap<String, String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "marea".into(),
            font_size: 13.0,
            tab_size: 4,
            wrap: false,
            autosave: false,
            autosave_ms: 1200,
            perf_mode: PerfMode::Auto,
            notch: false,
            show_status_hud: false,
            reduce_motion: false,
            sidebar_view: "explorer".into(),
            sidebar_width: 286.0,
            dock_open: false,
            dock_width: 392.0,
            ignored: vec![
                ".git".into(),
                "target".into(),
                "node_modules".into(),
                "dist".into(),
                "build".into(),
                ".next".into(),
                ".venv".into(),
                "venv".into(),
                "__pycache__".into(),
                ".idea".into(),
                "obj".into(),
                "bin".into(),
                ".dart_tool".into(),
                ".gradle".into(),
            ],
            recent: Vec::new(),
            last_workspace: None,
            plugin_trust: BTreeMap::new(),
            ai: AiSettings::default(),
            ai_show_ledger: false,
            shortcuts: crate::shortcuts::defaults(),
        }
    }
}

impl Settings {
    pub fn load() -> Settings {
        ensure_dirs();
        let mut s: Settings = std::fs::read_to_string(config_path())
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        if s.font_size < 9.0 || s.font_size > 30.0 {
            s.font_size = 13.0;
        }
        if s.sidebar_width < 180.0 || s.sidebar_width > 640.0 {
            s.sidebar_width = 286.0;
        }
        if s.dock_width < 280.0 || s.dock_width > 900.0 {
            s.dock_width = 392.0;
        }
        // Añade atajos nuevos sin borrar los que el usuario haya cambiado o vaciado.
        for (id, combo) in crate::shortcuts::defaults() {
            s.shortcuts.entry(id).or_insert(combo);
        }
        s
    }

    pub fn save(&self) {
        ensure_dirs();
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let path = config_path();
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, text).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        }
    }

    pub fn push_recent(&mut self, path: &std::path::Path) {
        let p = path.to_string_lossy().to_string();
        self.recent.retain(|r| r.path != p);
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| p.clone());
        self.recent.insert(
            0,
            RecentEntry {
                path: p.clone(),
                name,
                opened_at: now_secs(),
            },
        );
        self.recent.truncate(8);
        self.last_workspace = Some(p);
    }

    pub fn is_ignored(&self, name: &str) -> bool {
        self.ignored.iter().any(|i| i == name)
    }
}

/// Formato portable de sesión: un taller de trabajo como documento legible.
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PortableSession {
    pub format: String,
    pub version: u32,
    pub name: String,
    pub workspace: String,
    pub tabs: Vec<String>,
    pub active: String,
    pub notes: String,
    pub created_by: String,
    pub saved_at: u64,
}

impl PortableSession {
    pub fn new(name: &str, workspace: &str) -> Self {
        Self {
            format: "vela-session".into(),
            version: 1,
            name: name.into(),
            workspace: workspace.into(),
            tabs: Vec::new(),
            active: String::new(),
            notes: String::new(),
            created_by: format!("{} · {}", "Vela", AUTHOR),
            saved_at: now_secs(),
        }
    }

    pub fn session_path(root: &std::path::Path) -> PathBuf {
        root.join(".vela").join("session.json")
    }

    pub fn load(root: &std::path::Path) -> Option<Self> {
        let text = std::fs::read_to_string(Self::session_path(root)).ok()?;
        serde_json::from_str(&text).ok()
    }

    pub fn save(&self, root: &std::path::Path) {
        let dir = root.join(".vela");
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(Self::session_path(root), text);
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct TaskPreset {
    pub name: String,
    pub cmd: String,
}

pub fn tasks_path(root: &std::path::Path) -> PathBuf {
    root.join(".vela").join("tasks.json")
}

pub fn load_tasks(root: &std::path::Path) -> Vec<TaskPreset> {
    let path = tasks_path(root);
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str::<Vec<TaskPreset>>(&t).ok())
        .unwrap_or_else(|| {
            vec![
                TaskPreset {
                    name: "Compilar".into(),
                    cmd: "cargo build".into(),
                },
                TaskPreset {
                    name: "Probar".into(),
                    cmd: "cargo test".into(),
                },
                TaskPreset {
                    name: "Formatear".into(),
                    cmd: "cargo fmt".into(),
                },
            ]
        })
}

/// Guarda las tareas del proyecto en `.vela/tasks.json` (formato legible).
pub fn save_tasks(root: &std::path::Path, tasks: &[TaskPreset]) -> Result<(), String> {
    let path = tasks_path(root);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("No se pudo crear {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(tasks)
        .map_err(|e| format!("No se pudieron serializar las tareas: {e}"))?;
    std::fs::write(&path, text).map_err(|e| format!("No se pudo escribir {}: {e}", path.display()))
}

pub fn open_external(url: &str) {
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persiste_y_carga_tareas_del_proyecto() {
        let dir = std::env::temp_dir().join(format!("vela-tasks-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let tasks = vec![
            TaskPreset {
                name: "Compilar".into(),
                cmd: "cargo build".into(),
            },
            TaskPreset {
                name: "Probar".into(),
                cmd: "cargo test".into(),
            },
        ];
        save_tasks(&dir, &tasks).unwrap();
        assert!(tasks_path(&dir).exists());

        let loaded = load_tasks(&dir);
        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[1].name, "Probar");
        assert_eq!(loaded[1].cmd, "cargo test");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
