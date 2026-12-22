use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};

use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Ui, Vec2};

use crate::theme::{self, Palette};
use crate::workspace::rel_of;

pub struct GraphNode {
    pub rel: String,
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub heat: f32,
    pub ext: String,
    pub size: u64,
}

pub struct GraphEdge {
    pub a: usize,
    pub b: usize,
}

type GraphResult = (Vec<GraphNode>, Vec<GraphEdge>, u128, usize);

pub struct ConstellationState {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    pub building: bool,
    pub rx: Option<Receiver<GraphResult>>,
    pub zoom: f32,
    pub pan: Vec2,
    pub hover: Option<usize>,
    pub built_for: Option<PathBuf>,
    pub last_ms: u128,
    pub scanned: usize,
    pub filter: Option<String>,
}

impl Default for ConstellationState {
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            edges: Vec::new(),
            building: false,
            rx: None,
            zoom: 1.0,
            pan: Vec2::ZERO,
            hover: None,
            built_for: None,
            last_ms: 0,
            scanned: 0,
            filter: None,
        }
    }
}

impl ConstellationState {
    pub fn invalidate(&mut self) {
        self.built_for = None;
    }

    pub fn start(&mut self, root: PathBuf, ignored: Vec<String>, max_nodes: usize) {
        if self.building {
            return;
        }
        let (tx, rx) = channel();
        self.rx = Some(rx);
        self.building = true;
        self.built_for = Some(root.clone());
        std::thread::spawn(move || {
            let started = std::time::Instant::now();
            let (nodes, edges, scanned) = build(&root, &ignored, max_nodes);
            let _ = tx.send((nodes, edges, started.elapsed().as_millis(), scanned));
        });
    }

    pub fn poll(&mut self) -> bool {
        let Some(rx) = &self.rx else { return false };
        match rx.try_recv() {
            Ok((nodes, edges, ms, scanned)) => {
                self.nodes = nodes;
                self.edges = edges;
                self.last_ms = ms;
                self.scanned = scanned;
                self.building = false;
                self.rx = None;
                true
            }
            Err(TryRecvError::Empty) => false,
            Err(TryRecvError::Disconnected) => {
                self.building = false;
                self.rx = None;
                false
            }
        }
    }

    pub fn ext_counts(&self) -> Vec<(String, usize)> {
        let mut map: HashMap<String, usize> = HashMap::new();
        for n in &self.nodes {
            *map.entry(n.ext.clone()).or_insert(0) += 1;
        }
        let mut v: Vec<(String, usize)> = map.into_iter().collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.1));
        v
    }
}

struct Candidate {
    rel: String,
    path: PathBuf,
    size: u64,
    mtime: u64,
}

fn build(
    root: &Path,
    ignored: &[String],
    max_nodes: usize,
) -> (Vec<GraphNode>, Vec<GraphEdge>, usize) {
    let ign = ignored.to_vec();
    let mut files: Vec<Candidate> = Vec::new();
    let mut scanned = 0usize;
    let walker = walkdir::WalkDir::new(root)
        .max_depth(30)
        .into_iter()
        .filter_entry(move |e| {
            if e.depth() == 0 {
                return true;
            }
            let name = e.file_name().to_string_lossy();
            if e.file_type().is_dir() && ign.iter().any(|i| i == name.as_ref()) {
                return false;
            }
            // Carpetas ocultas (`.git`, `.vela`, `.venv`…) fuera del mapa: son
            // configuración, no arquitectura del proyecto.
            !name.starts_with('.')
        });
    for entry in walker.flatten() {
        if !entry.file_type().is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if name.ends_with(".min.js") || name.ends_with(".lock") || name.ends_with(".map") {
            continue;
        }
        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        if meta.len() > 1_500_000 {
            continue;
        }
        scanned += 1;
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        files.push(Candidate {
            rel: rel_of(root, entry.path()),
            path: entry.path().to_path_buf(),
            size: meta.len(),
            mtime,
        });
        if files.len() >= 6000 {
            break;
        }
    }

    files.sort_by_key(|x| std::cmp::Reverse(x.mtime));
    files.truncate(max_nodes.max(20));

    let index: HashMap<String, usize> = files
        .iter()
        .enumerate()
        .map(|(i, f)| (f.rel.clone(), i))
        .collect();

    let now = crate::settings::now_secs();
    let max_size = files.iter().map(|f| f.size).max().unwrap_or(1).max(1);

    let mut nodes: Vec<GraphNode> = files
        .iter()
        .map(|f| {
            let age_days = (now.saturating_sub(f.mtime)) as f32 / 86_400.0;
            let heat = (1.0 - (age_days / 60.0).min(1.0)).clamp(0.05, 1.0);
            let ext = f.rel.rsplit('.').next().unwrap_or("").to_lowercase();
            GraphNode {
                rel: f.rel.clone(),
                x: 0.0,
                y: 0.0,
                r: (f.size as f32 / max_size as f32).sqrt().clamp(0.08, 1.0),
                heat,
                ext,
                size: f.size,
            }
        })
        .collect();

    // Semillas por carpeta para que el mapa tenga estructura reconocible.
    let mut folder_angle: HashMap<String, f32> = HashMap::new();
    let mut folder_count = 0usize;
    for n in &mut nodes {
        let folder = n
            .rel
            .rsplit_once('/')
            .map(|(d, _)| d.to_string())
            .unwrap_or_default();
        let angle = *folder_angle.entry(folder).or_insert_with(|| {
            let a = folder_count as f32 * 2.399_963;
            folder_count += 1;
            a
        });
        let ring = 0.35 + (n.r * 0.6);
        n.x = angle.cos() * ring;
        n.y = angle.sin() * ring;
    }

    // Aristas por imports heurísticos.
    let mut edges = Vec::new();
    let mut seen: HashSet<(usize, usize)> = HashSet::new();
    for (i, f) in files.iter().enumerate() {
        let Ok(bytes) = std::fs::read(&f.path) else {
            continue;
        };
        if bytes.len() > 250_000 || bytes[..bytes.len().min(2048)].contains(&0u8) {
            continue;
        }
        let text = String::from_utf8_lossy(&bytes);
        for spec in imports(&text) {
            if let Some(j) = resolve_import(&f.rel, &spec, &index) {
                if i != j {
                    let key = if i < j { (i, j) } else { (j, i) };
                    if seen.insert(key) {
                        edges.push(GraphEdge { a: i, b: j });
                    }
                }
            }
        }
    }

    // Simulación de fuerzas: repulsión entre nodos + resortes en aristas.
    let n = nodes.len();
    let mut vx = vec![0.0f32; n];
    let mut vy = vec![0.0f32; n];
    let iterations = if n > 300 { 120 } else { 200 };
    for it in 0..iterations {
        let t = 1.0 - it as f32 / iterations as f32;
        for i in 0..n {
            for j in (i + 1)..n {
                let dx = nodes[i].x - nodes[j].x;
                let dy = nodes[i].y - nodes[j].y;
                let d2 = (dx * dx + dy * dy).max(0.0004);
                let f = 0.0022 / d2;
                let d = d2.sqrt();
                let ux = dx / d;
                let uy = dy / d;
                vx[i] += ux * f * t;
                vy[i] += uy * f * t;
                vx[j] -= ux * f * t;
                vy[j] -= uy * f * t;
            }
        }
        for e in &edges {
            let dx = nodes[e.b].x - nodes[e.a].x;
            let dy = nodes[e.b].y - nodes[e.a].y;
            let d = (dx * dx + dy * dy).sqrt().max(0.0001);
            let f = (d - 0.22) * 0.02;
            let ux = dx / d;
            let uy = dy / d;
            vx[e.a] += ux * f;
            vy[e.a] += uy * f;
            vx[e.b] -= ux * f;
            vy[e.b] -= uy * f;
        }
        for i in 0..n {
            vx[i] -= nodes[i].x * 0.004;
            vy[i] -= nodes[i].y * 0.004;
            vx[i] *= 0.86;
            vy[i] *= 0.86;
            nodes[i].x += vx[i].clamp(-0.05, 0.05);
            nodes[i].y += vy[i].clamp(-0.05, 0.05);
        }
    }

    let max_abs = nodes
        .iter()
        .map(|n| n.x.abs().max(n.y.abs()))
        .fold(0.001f32, f32::max);
    for n in &mut nodes {
        n.x /= max_abs;
        n.y /= max_abs;
    }

    (nodes, edges, scanned)
}

fn imports(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let re_js = regex::Regex::new(r#"(?:from\s+|require\(\s*|import\s+)["']([^"']+)["']"#).ok();
    let re_mod = regex::Regex::new(r"(?m)^\s*(?:pub\s+)?mod\s+([a-zA-Z0-9_]+)\s*;").ok();
    let re_use =
        regex::Regex::new(r"(?:use|extern\s+crate)\s+(?:crate|super|self)::([a-zA-Z0-9_:]+)").ok();
    if let Some(re) = re_js {
        for c in re.captures_iter(text) {
            if let Some(m) = c.get(1) {
                out.push(m.as_str().to_string());
            }
        }
    }
    if let Some(re) = re_mod {
        for c in re.captures_iter(text) {
            if let Some(m) = c.get(1) {
                out.push(format!("self:{}", m.as_str()));
            }
        }
    }
    if let Some(re) = re_use {
        for c in re.captures_iter(text) {
            if let Some(m) = c.get(1) {
                out.push(format!("rust:{}", m.as_str()));
            }
        }
    }
    out
}

fn resolve_import(from: &str, spec: &str, index: &HashMap<String, usize>) -> Option<usize> {
    let mut dir = from
        .rsplit_once('/')
        .map(|(d, _)| d.to_string())
        .unwrap_or_default();
    let mut target = spec.to_string();

    if let Some(rest) = target.strip_prefix("self:") {
        let candidate = if dir.is_empty() {
            format!("{rest}.rs")
        } else {
            format!("{dir}/{rest}.rs")
        };
        if let Some(i) = index.get(&candidate) {
            return Some(*i);
        }
        let alt = if dir.is_empty() {
            format!("{rest}/mod.rs")
        } else {
            format!("{dir}/{rest}/mod.rs")
        };
        return index.get(&alt).copied();
    }
    if let Some(rest) = target.strip_prefix("rust:") {
        let path = rest.replace("::", "/");
        for (k, i) in index {
            if k.ends_with(&format!("{path}.rs")) || k.ends_with(&format!("{path}/mod.rs")) {
                return Some(*i);
            }
        }
        return None;
    }

    if target.starts_with('.') {
        target = target.split('?').next().unwrap_or(&target).to_string();
        while target.starts_with("../") {
            target = target[3..].to_string();
            dir = dir
                .rsplit_once('/')
                .map(|(d, _)| d.to_string())
                .unwrap_or_default();
        }
        let joined = if dir.is_empty() {
            target.trim_start_matches("./").to_string()
        } else {
            format!("{}/{}", dir, target.trim_start_matches("./"))
        };
        let exts = [
            "",
            ".rs",
            ".ts",
            ".tsx",
            ".js",
            ".jsx",
            ".py",
            ".vue",
            ".svelte",
            "/mod.rs",
            "/index.ts",
            "/index.js",
            "/index.tsx",
        ];
        for e in exts {
            if let Some(i) = index.get(&format!("{joined}{e}")) {
                return Some(*i);
            }
        }
        return None;
    }

    // paquete externo: intentar por sufijo del nombre
    let base = target.rsplit('/').next().unwrap_or(&target).to_string();
    for (k, i) in index {
        let stem = k.rsplit('/').next().unwrap_or(k);
        let stem = stem.split('.').next().unwrap_or(stem);
        if stem == base {
            return Some(*i);
        }
    }
    None
}

fn ext_color(p: &Palette, ext: &str) -> Color32 {
    match ext {
        "rs" => p.amber,
        "ts" | "tsx" => p.blue,
        "js" | "jsx" | "mjs" => p.amber,
        "py" => p.blue,
        "json" | "toml" | "yaml" | "yml" => p.accent,
        "md" | "mdx" => p.text_muted,
        "css" | "scss" | "html" => p.blue,
        "c" | "cpp" | "h" | "hpp" | "cs" => p.accent,
        "go" => p.blue,
        _ => p.text_muted,
    }
}

/// Pinta la constelación y devuelve la ruta clickeada, si hubo.
pub fn paint(
    ui: &mut Ui,
    st: &mut ConstellationState,
    p: &Palette,
    font_size: f32,
    allow_zoom: bool,
) -> Option<String> {
    let size = ui.available_size();
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, egui::Rounding::ZERO, p.editor_bg);

    // Retícula tenue de fondo.
    let step = 42.0;
    let col = p.line_soft.gamma_multiply(0.5);
    let mut x = rect.left() - st.pan.x.rem_euclid(step);
    while x < rect.right() {
        painter.line_segment(
            [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
            Stroke::new(1.0_f32, col.gamma_multiply(0.35)),
        );
        x += step;
    }
    let mut y = rect.top() - st.pan.y.rem_euclid(step);
    while y < rect.bottom() {
        painter.line_segment(
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
            Stroke::new(1.0_f32, col.gamma_multiply(0.35)),
        );
        y += step;
    }

    if st.building && st.nodes.is_empty() {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "Trazando constelación…",
            FontId::proportional(13.0),
            p.text_muted,
        );
        return None;
    }
    if st.nodes.is_empty() {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "Sin archivos que mapear",
            FontId::proportional(13.0),
            p.text_faint,
        );
        return None;
    }

    if resp.dragged() {
        st.pan += resp.drag_delta();
    }
    if allow_zoom && resp.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll.abs() > 0.1 {
            st.zoom = (st.zoom * (1.0 + scroll * 0.0016)).clamp(0.45, 5.0);
        }
    }

    let unit = rect.width().min(rect.height()) * 0.42 * st.zoom;
    let center = rect.center() + st.pan;
    let screen_of = |n: &GraphNode| Pos2::new(center.x + n.x * unit, center.y + n.y * unit);

    let filter = st.filter.clone();
    let visible: Vec<usize> = (0..st.nodes.len())
        .filter(|i| {
            filter
                .as_ref()
                .map(|f| &st.nodes[*i].ext == f)
                .unwrap_or(true)
        })
        .collect();
    let visible_set: HashSet<usize> = visible.iter().copied().collect();

    for e in &st.edges {
        if !visible_set.contains(&e.a) || !visible_set.contains(&e.b) {
            continue;
        }
        let a = screen_of(&st.nodes[e.a]);
        let b = screen_of(&st.nodes[e.b]);
        let d = a.distance(b);
        if d < 2.0 || d > rect.width() * 1.6 {
            continue;
        }
        let alpha = (1.0 - (d / (rect.width() * 1.6))).clamp(0.06, 0.4);
        painter.line_segment([a, b], Stroke::new(0.9_f32, p.blue.gamma_multiply(alpha)));
    }

    let pointer = resp.hover_pos();
    let mut hover: Option<usize> = None;
    for &i in &visible {
        let n = &st.nodes[i];
        let pos = screen_of(n);
        let base = (6.0 + n.r * 9.0) * st.zoom.sqrt().min(1.8);
        let rad = base.max(2.5);
        if let Some(pp) = pointer {
            if pp.distance(pos) <= (rad + 5.0).max(9.0) {
                hover = Some(i);
            }
        }
        let color = ext_color(p, &n.ext);
        let glow = color.gamma_multiply(0.10 + 0.18 * n.heat);
        painter.circle_filled(pos, rad * 2.4, glow);
        painter.circle_filled(pos, rad, color.gamma_multiply(0.45 + 0.55 * n.heat));
        if st.hover == Some(i) {
            painter.circle_stroke(pos, rad + 3.0, Stroke::new(1.2_f32, p.accent));
        }
    }
    st.hover = hover;

    // Etiquetas: solo nodos importantes o el que está bajo el cursor.
    let mut labeled = 0usize;
    for &i in &visible {
        let n = &st.nodes[i];
        let important = n.r > 0.55 || (st.hover == Some(i));
        if !important || labeled > 60 {
            continue;
        }
        labeled += 1;
        let pos = screen_of(n);
        let name = n.rel.rsplit('/').next().unwrap_or(&n.rel);
        let color = if st.hover == Some(i) {
            p.text
        } else {
            p.text_muted
        };
        let size = if st.hover == Some(i) { 11.5 } else { 10.0 };
        // Sombra sutil para que el nombre se lea sobre cualquier zona del mapa.
        painter.text(
            pos2_add(pos, Vec2::new(1.0, 14.0)),
            Align2::CENTER_TOP,
            name,
            FontId::proportional(size),
            p.bg,
        );
        painter.text(
            pos2_add(pos, Vec2::new(0.0, 13.0)),
            Align2::CENTER_TOP,
            name,
            FontId::proportional(size),
            color,
        );
    }

    if let Some(i) = st.hover {
        let n = &st.nodes[i];
        let name = n.rel.rsplit('/').next().unwrap_or(&n.rel);
        let label = format!("{name}   ·   {}   ·   {}", n.ext, human_size(n.size));
        let font = FontId::proportional(10.5);
        let galley = painter.layout_no_wrap(label.clone(), font.clone(), p.text);
        let w = galley.size().x + 16.0;
        let h = 22.0;
        let pos = pointer.unwrap_or(rect.center());
        let box_rect = Rect::from_min_size(
            Pos2::new(
                (pos.x + 14.0).min(rect.right() - w - 4.0),
                (pos.y + 14.0).min(rect.bottom() - h - 4.0),
            ),
            Vec2::new(w, h),
        );
        painter.rect_filled(box_rect, egui::Rounding::same(theme::R_MD), p.bg_elev);
        painter.rect_stroke(
            box_rect,
            egui::Rounding::same(theme::R_MD),
            Stroke::new(1.0_f32, p.line),
        );
        painter.text(
            box_rect.center(),
            Align2::CENTER_CENTER,
            label,
            font,
            p.text,
        );
        painter.text(
            pos2_add(box_rect.left_top(), Vec2::new(8.0, 0.0)),
            Align2::LEFT_CENTER,
            "",
            FontId::proportional(10.0),
            p.text,
        );
    }

    if resp.clicked() {
        if let Some(i) = st.hover {
            return Some(st.nodes[i].rel.clone());
        }
    }

    // Leyenda flotante
    painter.text(
        pos2_add(rect.left_bottom(), Vec2::new(16.0, -16.0)),
        Align2::LEFT_BOTTOM,
        format!(
            "{} nodos · {} conexiones · {} archivos vistos · {} ms",
            st.nodes.len(),
            st.edges.len(),
            st.scanned,
            st.last_ms
        ),
        FontId::proportional(10.0),
        p.text_faint,
    );
    if st.building {
        painter.text(
            pos2_add(rect.right_top(), Vec2::new(-16.0, 16.0)),
            Align2::RIGHT_TOP,
            "actualizando…",
            FontId::proportional(10.0),
            p.accent,
        );
    }
    let _ = font_size;
    None
}

fn pos2_add(p: Pos2, v: Vec2) -> Pos2 {
    Pos2::new(p.x + v.x, p.y + v.y)
}

pub fn human_size(bytes: u64) -> String {
    let b = bytes as f32;
    if b < 1024.0 {
        format!("{bytes} B")
    } else if b < 1024.0 * 1024.0 {
        format!("{:.1} KB", b / 1024.0)
    } else {
        format!("{:.1} MB", b / (1024.0 * 1024.0))
    }
}
