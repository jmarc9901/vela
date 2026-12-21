use std::io::{BufRead, BufReader};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::settings::{self, AiSettings, ProviderKind};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Msg {
    pub role: Role,
    pub content: String,
}

impl Msg {
    pub fn new(role: Role, content: impl Into<String>) -> Self {
        Self {
            role,
            content: content.into(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct LedgerEntry {
    #[serde(default)]
    pub at: u64,
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub host: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub sent: usize,
    #[serde(default)]
    pub received: usize,
    #[serde(default)]
    pub local: bool,
    #[serde(default)]
    pub kind: String,
}

pub fn load_ledger() -> Vec<LedgerEntry> {
    let text = std::fs::read_to_string(settings::ledger_path()).unwrap_or_default();
    let mut out: Vec<LedgerEntry> = text
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    if out.len() > 200 {
        out = out.split_off(out.len() - 200);
    }
    out
}

pub fn append_ledger(e: &LedgerEntry) {
    settings::ensure_dirs();
    if let Ok(mut line) = serde_json::to_string(e) {
        line.push('\n');
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(settings::ledger_path())
        {
            let _ = f.write_all(line.as_bytes());
        }
    }
}

pub fn host_of(url: &str) -> String {
    let s = url.trim();
    let s = s.split("://").nth(1).unwrap_or(s);
    let s = s.split('/').next().unwrap_or(s);
    let s = s.rsplit('@').next().unwrap_or(s);
    if let Some(end) = s.find(']') {
        return s[..=end].to_string();
    }
    s.split(':').next().unwrap_or(s).to_string()
}

pub fn is_local(url: &str) -> bool {
    let h = host_of(url).to_ascii_lowercase();
    h == "localhost"
        || h.starts_with("127.")
        || h == "0.0.0.0"
        || h == "::1"
        || h == "[::1]"
        || h.ends_with(".local")
        || h.starts_with("192.168.")
        || h.starts_with("10.")
        || h.starts_with("172.16.")
        || h.starts_with("172.17.")
        || h.starts_with("172.18.")
        || h.starts_with("172.19.")
        || h.starts_with("172.2")
}

pub enum AiEvent {
    Delta(String),
    Done { sent: usize, received: usize },
    Error(String),
}

fn endpoint(settings: &AiSettings) -> Result<String, String> {
    let base = settings.base_url.trim().trim_end_matches('/');
    if base.is_empty() {
        return Err("Configura la URL del proveedor de IA en Ajustes".into());
    }
    match settings.kind {
        ProviderKind::Ollama => Ok(format!("{base}/api/chat")),
        ProviderKind::OpenAi | ProviderKind::Custom => {
            if base.ends_with("/chat/completions") {
                Ok(base.to_string())
            } else {
                Ok(format!("{base}/chat/completions"))
            }
        }
    }
}

fn body_for(settings: &AiSettings, messages: &[Msg]) -> serde_json::Value {
    let msgs: Vec<serde_json::Value> = messages
        .iter()
        .map(|m| {
            serde_json::json!({
                "role": match m.role { Role::System => "system", Role::User => "user", Role::Assistant => "assistant" },
                "content": m.content,
            })
        })
        .collect();
    match settings.kind {
        ProviderKind::Ollama => serde_json::json!({
            "model": settings.model,
            "messages": msgs,
            "stream": true,
            "options": { "temperature": settings.temperature, "num_predict": settings.max_tokens }
        }),
        ProviderKind::OpenAi | ProviderKind::Custom => serde_json::json!({
            "model": settings.model,
            "messages": msgs,
            "stream": true,
            "temperature": settings.temperature,
            "max_tokens": settings.max_tokens
        }),
    }
}

pub fn stream(
    settings: &AiSettings,
    messages: &[Msg],
    kind: &str,
    ctx: egui::Context,
) -> Result<(Receiver<AiEvent>, Arc<AtomicBool>, usize), String> {
    if settings.strict_local && !is_local(&settings.base_url) {
        return Err("Modo Marea estricto: el proveedor configurado no es local. Cambia la URL o desactiva el modo estricto.".into());
    }
    if settings.model.trim().is_empty() {
        return Err("Falta el nombre del modelo en Ajustes → IA".into());
    }
    let url = endpoint(settings)?;
    let body = body_for(settings, messages);
    let body_len = body.to_string().len();
    let key = settings.api_key.clone();
    let provider = match settings.kind {
        ProviderKind::Ollama => "ollama",
        ProviderKind::OpenAi => "openai",
        ProviderKind::Custom => "custom",
    }
    .to_string();
    let kind = kind.to_string();
    let model = settings.model.clone();
    let host = host_of(&settings.base_url);
    let local = is_local(&settings.base_url);
    let ollama = settings.kind == ProviderKind::Ollama;

    let (tx, rx) = channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let cancel2 = cancel.clone();

    std::thread::spawn(move || {
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(std::time::Duration::from_secs(8))
            .timeout_read(std::time::Duration::from_secs(180))
            .build();
        let mut req = agent
            .post(&url)
            .set("Content-Type", "application/json")
            .set("Accept", "text/event-stream");
        if !key.is_empty() {
            req = req.set("Authorization", &format!("Bearer {key}"));
        }
        let resp = match req.send_json(body) {
            Ok(r) => r,
            Err(ureq::Error::Status(code, r)) => {
                let detail = r.into_string().unwrap_or_default();
                let _ = tx.send(AiEvent::Error(format!(
                    "El proveedor respondió {code}: {}",
                    summary(&detail)
                )));
                ctx.request_repaint();
                return;
            }
            Err(e) => {
                let _ = tx.send(AiEvent::Error(format!(
                    "No se pudo conectar con el proveedor ({host}). ¿Está encendido? Detalle: {e}"
                )));
                ctx.request_repaint();
                return;
            }
        };

        let reader = BufReader::new(resp.into_reader());
        let mut received = 0usize;
        let mut sent_any = false;

        for line in reader.lines() {
            if cancel2.load(Ordering::Relaxed) {
                break;
            }
            let Ok(line) = line else { break };
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            received += line.len();
            if ollama {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(line) {
                    if let Some(err) = v.get("error").and_then(|e| e.as_str()) {
                        let _ = tx.send(AiEvent::Error(err.to_string()));
                        ctx.request_repaint();
                        return;
                    }
                    if let Some(txt) = v
                        .get("message")
                        .and_then(|m| m.get("content"))
                        .and_then(|c| c.as_str())
                    {
                        if !txt.is_empty() {
                            sent_any = true;
                            let _ = tx.send(AiEvent::Delta(txt.to_string()));
                            ctx.request_repaint();
                        }
                    }
                    if v.get("done").and_then(|d| d.as_bool()).unwrap_or(false) {
                        break;
                    }
                }
            } else {
                let data = line.strip_prefix("data:").map(str::trim).unwrap_or(line);
                if data == "[DONE]" {
                    break;
                }
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(data) {
                    if let Some(err) = v
                        .get("error")
                        .and_then(|e| e.get("message").or(Some(e)))
                        .and_then(|e| e.as_str())
                    {
                        let _ = tx.send(AiEvent::Error(err.to_string()));
                        ctx.request_repaint();
                        return;
                    }
                    if let Some(txt) = v
                        .get("choices")
                        .and_then(|c| c.get(0))
                        .and_then(|c| c.get("delta"))
                        .and_then(|d| d.get("content"))
                        .and_then(|c| c.as_str())
                    {
                        if !txt.is_empty() {
                            sent_any = true;
                            let _ = tx.send(AiEvent::Delta(txt.to_string()));
                            ctx.request_repaint();
                        }
                    }
                }
            }
        }

        if !sent_any {
            let _ = tx.send(AiEvent::Error(
                "El proveedor no devolvió texto. Revisa el modelo y la configuración.".into(),
            ));
        } else {
            let _ = tx.send(AiEvent::Done {
                sent: body_len,
                received,
            });
        }
        let _ = (&provider, &kind, &model, local);
        ctx.request_repaint();
    });

    Ok((rx, cancel, body_len))
}

fn summary(s: &str) -> String {
    let t: String = s.chars().take(240).collect();
    t.replace('\n', " ")
}

pub fn probe(settings: &AiSettings, ctx: egui::Context) -> Receiver<Result<Vec<String>, String>> {
    let (tx, rx) = channel();
    let settings = settings.clone();
    std::thread::spawn(move || {
        let base = settings.base_url.trim().trim_end_matches('/').to_string();
        let url = match settings.kind {
            ProviderKind::Ollama => format!("{base}/api/tags"),
            _ => format!("{base}/models"),
        };
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(std::time::Duration::from_secs(4))
            .timeout_read(std::time::Duration::from_secs(6))
            .build();
        let mut req = agent.get(&url);
        if !settings.api_key.is_empty() {
            req = req.set("Authorization", &format!("Bearer {}", settings.api_key));
        }
        let result = match req.call() {
            Ok(r) => {
                let text = r.into_string().unwrap_or_default();
                let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
                let mut names = Vec::new();
                if let Some(arr) = v.get("models").and_then(|m| m.as_array()) {
                    for m in arr {
                        if let Some(n) = m.get("name").and_then(|n| n.as_str()) {
                            names.push(n.to_string());
                        } else if let Some(n) = m.get("id").and_then(|n| n.as_str()) {
                            names.push(n.to_string());
                        }
                    }
                } else if let Some(arr) = v.get("data").and_then(|m| m.as_array()) {
                    for m in arr {
                        if let Some(n) = m.get("id").and_then(|n| n.as_str()) {
                            names.push(n.to_string());
                        }
                    }
                }
                names.sort();
                names.dedup();
                Ok(names)
            }
            Err(e) => Err(format!("No se pudo consultar {url}: {e}")),
        };
        let _ = tx.send(result);
        ctx.request_repaint();
    });
    rx
}

pub fn context_block(rel: &str, text: &str, max_chars: usize) -> String {
    let mut body: String = text.chars().take(max_chars).collect();
    if text.chars().count() > max_chars {
        body.push_str("\n… (recortado por presupuesto de contexto)");
    }
    let ext = rel.rsplit('.').next().unwrap_or("");
    format!("Archivo `{rel}`:\n```{ext}\n{body}\n```\n")
}

pub fn truncate_chars(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DiffKind {
    Same,
    Add,
    Del,
}

pub struct DiffLine {
    pub kind: DiffKind,
    pub text: String,
}

pub fn preview_diff(old: &str, new: &str) -> Vec<DiffLine> {
    let a: Vec<&str> = old.lines().collect();
    let b: Vec<&str> = new.lines().collect();
    let mut start = 0;
    while start < a.len() && start < b.len() && a[start] == b[start] {
        start += 1;
    }
    let mut end_a = a.len();
    let mut end_b = b.len();
    while end_a > start && end_b > start && a[end_a - 1] == b[end_b - 1] {
        end_a -= 1;
        end_b -= 1;
    }
    let mut out = Vec::new();
    for l in a.iter().take(start) {
        out.push(DiffLine {
            kind: DiffKind::Same,
            text: l.to_string(),
        });
    }
    for l in a.iter().take(end_a).skip(start) {
        out.push(DiffLine {
            kind: DiffKind::Del,
            text: l.to_string(),
        });
    }
    for l in b.iter().take(end_b).skip(start) {
        out.push(DiffLine {
            kind: DiffKind::Add,
            text: l.to_string(),
        });
    }
    for l in a.iter().skip(end_a) {
        out.push(DiffLine {
            kind: DiffKind::Same,
            text: l.to_string(),
        });
    }
    out
}

/// Aplica un parche textual con marcadores `<<<<<<<`, `=======`, `>>>>>>>`.
/// Si el fragmento original no existe, devuelve error en lugar de adivinar.
pub fn apply_patch_text(original: &str, patch: &str) -> Result<String, String> {
    let mut out = original.to_string();
    let mut applied = 0usize;
    let mut rest = patch;
    while let Some(start) = rest.find("<<<<<<<") {
        let after = &rest[start..];
        let Some(mid) = after.find("=======") else {
            break;
        };
        let Some(end) = after.find(">>>>>>>") else {
            break;
        };
        if mid >= end {
            break;
        }
        let old = after["<<<<<<<".len()..mid].trim_matches('\n');
        let new = after[mid + "=======".len()..end].trim_matches('\n');
        if !old.is_empty() && out.contains(old) {
            out = out.replacen(old, new, 1);
            applied += 1;
        }
        rest = &after[end + ">>>>>>>".len()..];
        if let Some(nl) = rest.find('\n') {
            rest = &rest[nl + 1..];
        }
    }
    if applied == 0 {
        return Err("El parche no coincide con el archivo. Nada se ha modificado.".into());
    }
    Ok(out)
}

pub fn short_time(at: u64) -> String {
    let now = settings::now_secs();
    let d = now.saturating_sub(at);
    if d < 60 {
        "ahora".into()
    } else if d < 3600 {
        format!("{} min", d / 60)
    } else if d < 86400 {
        format!("{} h", d / 3600)
    } else {
        format!("{} d", d / 86400)
    }
}

pub fn write_ledger(e: &LedgerEntry) {
    append_ledger(e);
}

pub fn path_exists(p: &Path) -> bool {
    p.exists()
}
