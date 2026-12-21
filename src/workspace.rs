use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;

use walkdir::WalkDir;

#[derive(Clone)]
pub struct FileNode {
    pub path: PathBuf,
    pub rel: String,
    pub name: String,
    pub is_dir: bool,
    pub depth: usize,
}

pub struct Workspace {
    pub root: Option<PathBuf>,
    pub name: String,
    pub nodes: Vec<FileNode>,
    pub expanded: HashSet<String>,
    pub scanning: bool,
    scan_rx: Option<Receiver<Vec<FileNode>>>,
    pub version: u64,
    pub error: Option<String>,
}

impl Default for Workspace {
    fn default() -> Self {
        Self {
            root: None,
            name: String::new(),
            nodes: Vec::new(),
            expanded: HashSet::new(),
            scanning: false,
            scan_rx: None,
            version: 0,
            error: None,
        }
    }
}

impl Workspace {
    pub fn is_open(&self) -> bool {
        self.root.is_some()
    }

    pub fn open(&mut self, root: PathBuf, ignored: &[String]) {
        self.root = Some(root.clone());
        self.name = root
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| root.to_string_lossy().to_string());
        self.nodes.clear();
        self.expanded.clear();
        self.error = None;
        self.start_scan(ignored);
    }

    pub fn start_scan(&mut self, ignored: &[String]) {
        let Some(root) = self.root.clone() else {
            return;
        };
        let (tx, rx) = channel();
        self.scan_rx = Some(rx);
        self.scanning = true;
        let ignored: Vec<String> = ignored.to_vec();
        std::thread::spawn(move || {
            let nodes = scan_tree(&root, &ignored);
            let _ = tx.send(nodes);
        });
    }

    pub fn poll(&mut self) -> bool {
        let Some(rx) = &self.scan_rx else {
            return false;
        };
        match rx.try_recv() {
            Ok(nodes) => {
                self.nodes = nodes;
                self.scanning = false;
                self.scan_rx = None;
                self.version += 1;
                if let Some(root) = &self.root {
                    for n in &self.nodes {
                        if n.depth <= 1 && n.is_dir {
                            let _ = root;
                            self.expanded.insert(n.rel.clone());
                        }
                    }
                }
                true
            }
            Err(TryRecvError::Empty) => false,
            Err(TryRecvError::Disconnected) => {
                self.scanning = false;
                self.scan_rx = None;
                false
            }
        }
    }

    pub fn files(&self) -> impl Iterator<Item = &FileNode> {
        self.nodes.iter().filter(|n| !n.is_dir)
    }

    pub fn visible(&self) -> Vec<FileNode> {
        let mut out = Vec::new();
        let mut hidden_depth: Option<usize> = None;
        for n in &self.nodes {
            if let Some(d) = hidden_depth {
                if n.depth > d {
                    continue;
                }
                hidden_depth = None;
            }
            out.push(n.clone());
            if n.is_dir && !self.expanded.contains(&n.rel) {
                hidden_depth = Some(n.depth);
            }
        }
        out
    }

    pub fn toggle(&mut self, rel: &str) {
        if !self.expanded.remove(rel) {
            self.expanded.insert(rel.to_string());
        }
    }

    pub fn root_path(&self) -> Option<PathBuf> {
        self.root.clone()
    }

    pub fn exists(&self, rel: &str) -> bool {
        self.root
            .as_ref()
            .map(|r| r.join(rel).exists())
            .unwrap_or(false)
    }

    pub fn read(&self, rel: &str) -> Result<String, String> {
        let root = self.root.as_ref().ok_or("Sin carpeta abierta")?;
        read_text(&root.join(rel))
    }

    pub fn write(&self, rel: &str, content: &str) -> Result<(), String> {
        let root = self.root.as_ref().ok_or("Sin carpeta abierta")?;
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(&path, content).map_err(|e| e.to_string())
    }

    pub fn create_file(&self, rel: &str, content: &str) -> Result<(), String> {
        let root = self.root.as_ref().ok_or("Sin carpeta abierta")?;
        let path = root.join(rel);
        if path.exists() {
            return Err("Ya existe un archivo con ese nombre".into());
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, content).map_err(|e| e.to_string())
    }

    pub fn create_dir(&self, rel: &str) -> Result<(), String> {
        let root = self.root.as_ref().ok_or("Sin carpeta abierta")?;
        std::fs::create_dir_all(root.join(rel)).map_err(|e| e.to_string())
    }

    pub fn delete(&self, rel: &str) -> Result<(), String> {
        let root = self.root.as_ref().ok_or("Sin carpeta abierta")?;
        let path = root.join(rel);
        if path.is_dir() {
            std::fs::remove_dir_all(path).map_err(|e| e.to_string())
        } else {
            std::fs::remove_file(path).map_err(|e| e.to_string())
        }
    }

    pub fn rename(&self, from: &str, to: &str) -> Result<(), String> {
        let root = self.root.as_ref().ok_or("Sin carpeta abierta")?;
        let a = root.join(from);
        let b = root.join(to);
        if b.exists() {
            return Err("El destino ya existe".into());
        }
        if let Some(parent) = b.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::rename(&a, &b).map_err(|e| e.to_string())
    }
}

pub fn read_text(path: &Path) -> Result<String, String> {
    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if meta.len() > 8 * 1024 * 1024 {
        return Err("Archivo demasiado grande para Vela (límite 8 MB)".into());
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let probe = &bytes[..bytes.len().min(4096)];
    if probe.contains(&0u8) {
        return Err("El archivo parece binario".into());
    }
    Ok(String::from_utf8_lossy(&bytes).to_string())
}

pub fn rel_of(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_string())
        .collect::<Vec<_>>()
        .join("/")
}

pub fn scan_tree(root: &Path, ignored: &[String]) -> Vec<FileNode> {
    let mut out = Vec::new();
    let ign = ignored.to_vec();
    let walker = WalkDir::new(root)
        .max_depth(40)
        .follow_links(false)
        .into_iter()
        .filter_entry(move |e| {
            if e.depth() == 0 {
                return true;
            }
            let name = e.file_name().to_string_lossy();
            if e.file_type().is_dir() && ign.iter().any(|i| i == name.as_ref()) {
                return false;
            }
            !name.starts_with(".") || e.file_type().is_dir()
        });

    for entry in walker.flatten() {
        if out.len() >= 30_000 {
            break;
        }
        let depth = entry.depth();
        if depth == 0 {
            continue;
        }
        let path = entry.path().to_path_buf();
        let name = entry.file_name().to_string_lossy().to_string();
        let is_dir = entry.file_type().is_dir();
        out.push(FileNode {
            rel: rel_of(root, &path),
            path,
            name,
            is_dir,
            depth,
        });
    }
    out.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.rel.to_lowercase().cmp(&b.rel.to_lowercase()))
    });
    out
}

#[derive(Clone)]
pub struct SearchHit {
    pub rel: String,
    pub line: usize,
    pub col: usize,
    pub preview: String,
}

pub struct SearchState {
    pub query: String,
    pub regex: bool,
    pub case: bool,
    pub results: Vec<SearchHit>,
    pub running: bool,
    pub error: Option<String>,
    pub max: usize,
    rx: Option<Receiver<Vec<SearchHit>>>,
    cancel: Arc<AtomicBool>,
    pub elapsed_ms: u128,
}

impl Default for SearchState {
    fn default() -> Self {
        Self {
            query: String::new(),
            regex: false,
            case: false,
            results: Vec::new(),
            running: false,
            error: None,
            max: 300,
            rx: None,
            cancel: Arc::new(AtomicBool::new(false)),
            elapsed_ms: 0,
        }
    }
}

impl SearchState {
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    pub fn start(&mut self, root: PathBuf, ignored: Vec<String>) {
        if self.query.trim().is_empty() {
            self.results.clear();
            return;
        }
        self.cancel();
        self.cancel = Arc::new(AtomicBool::new(false));
        let cancel = self.cancel.clone();
        let query = self.query.clone();
        let regex_mode = self.regex;
        let case = self.case;
        let max = self.max;
        let (tx, rx) = channel();
        self.rx = Some(rx);
        self.running = true;
        self.error = None;
        self.results.clear();

        let pattern = if regex_mode {
            query
        } else {
            regex::escape(&query)
        };
        let re = match regex::RegexBuilder::new(&pattern)
            .case_insensitive(!case)
            .build()
        {
            Ok(re) => re,
            Err(e) => {
                self.error = Some(format!("Expresión inválida: {e}"));
                self.running = false;
                return;
            }
        };

        std::thread::spawn(move || {
            let started = std::time::Instant::now();
            let mut hits = Vec::new();
            let ign = ignored;
            let walker = WalkDir::new(&root)
                .max_depth(40)
                .follow_links(false)
                .into_iter()
                .filter_entry(move |e| {
                    if e.depth() == 0 {
                        return true;
                    }
                    let name = e.file_name().to_string_lossy();
                    if e.file_type().is_dir() && ign.iter().any(|i| i == name.as_ref()) {
                        return false;
                    }
                    !name.starts_with('.') || e.file_type().is_dir()
                });

            'outer: for entry in walker.flatten() {
                if cancel.load(Ordering::Relaxed) || hits.len() >= max {
                    break;
                }
                if !entry.file_type().is_file() {
                    continue;
                }
                let meta = match entry.metadata() {
                    Ok(m) => m,
                    Err(_) => continue,
                };
                if meta.len() > 2 * 1024 * 1024 {
                    continue;
                }
                let bytes = match std::fs::read(entry.path()) {
                    Ok(b) => b,
                    Err(_) => continue,
                };
                if bytes[..bytes.len().min(2048)].contains(&0u8) {
                    continue;
                }
                let text = String::from_utf8_lossy(&bytes);
                let rel = rel_of(&root, entry.path());
                for (i, line) in text.lines().enumerate() {
                    if cancel.load(Ordering::Relaxed) {
                        break 'outer;
                    }
                    if let Some(m) = re.find(line) {
                        let start_char = line[..m.start()].chars().count();
                        let preview = preview_of(line, start_char);
                        hits.push(SearchHit {
                            rel: rel.clone(),
                            line: i + 1,
                            col: start_char + 1,
                            preview,
                        });
                        if hits.len() >= max {
                            break 'outer;
                        }
                    }
                }
            }
            let _ = started;
            let _ = tx.send(hits);
        });
    }

    pub fn poll(&mut self) -> bool {
        let Some(rx) = &self.rx else { return false };
        match rx.try_recv() {
            Ok(hits) => {
                self.results = hits;
                self.running = false;
                self.rx = None;
                true
            }
            Err(TryRecvError::Empty) => false,
            Err(TryRecvError::Disconnected) => {
                self.running = false;
                self.rx = None;
                false
            }
        }
    }
}

fn preview_of(line: &str, match_char: usize) -> String {
    let chars: Vec<char> = line.chars().collect();
    let from = match_char.saturating_sub(40);
    let to = (match_char + 120).min(chars.len());
    let mut s = String::new();
    if from > 0 {
        s.push('…');
    }
    s.extend(&chars[from..to]);
    if to < chars.len() {
        s.push('…');
    }
    s.replace('\t', "  ").trim().to_string()
}
