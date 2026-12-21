//! Registro mínimo a stderr para diagnóstico.
//!
//! egui/eframe emiten avisos útiles por el crate `log` (por ejemplo, por qué
//! falla la creación del contexto gráfico). Sin un logger instalado se pierden.
//!
//! Nivel por defecto: `info` en compilaciones de desarrollo y `warn` en release.
//! Se puede ajustar con `VELA_LOG=off|error|warn|info|debug|trace`.
//! Nunca escribe a disco: no hay telemetría.

use std::io::Write;
use std::sync::atomic::{AtomicU8, Ordering};

const OFF: u8 = 0;
const ERROR: u8 = 1;
const WARN: u8 = 2;
const INFO: u8 = 3;
const DEBUG: u8 = 4;
const TRACE: u8 = 5;

static LEVEL: AtomicU8 = AtomicU8::new(INFO);

struct StderrLogger;

fn level_filter() -> log::LevelFilter {
    match LEVEL.load(Ordering::Relaxed) {
        OFF => log::LevelFilter::Off,
        ERROR => log::LevelFilter::Error,
        WARN => log::LevelFilter::Warn,
        INFO => log::LevelFilter::Info,
        DEBUG => log::LevelFilter::Debug,
        _ => log::LevelFilter::Trace,
    }
}

impl log::Log for StderrLogger {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        if metadata.level() > level_filter() {
            return false;
        }
        // wgpu/naga emiten mucho detalle de inicialización (adaptadores,
        // pipelines) en INFO. Conservamos avisos y errores para diagnosticar
        // fallos gráficos sin inundar la terminal en desarrollo.
        if metadata.level() > log::Level::Warn && is_noisy_target(metadata.target()) {
            return false;
        }
        true
    }

    fn log(&self, record: &log::Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let stderr = std::io::stderr();
        let mut err = stderr.lock();
        let _ = writeln!(
            err,
            "[vela {}] {}: {}",
            record.level(),
            record.target(),
            record.args()
        );
    }

    fn flush(&self) {
        let _ = std::io::stderr().flush();
    }
}

fn is_noisy_target(target: &str) -> bool {
    const PREFIXES: &[&str] = &["wgpu_core", "wgpu_hal", "naga", "egui_wgpu"];
    PREFIXES.iter().any(|p| target.starts_with(p))
}

static LOGGER: StderrLogger = StderrLogger;

/// Instala el logger una sola vez.
pub fn init() {
    let requested = std::env::var("VELA_LOG")
        .ok()
        .map(|v| v.trim().to_ascii_lowercase())
        .unwrap_or_default();

    let default = if cfg!(debug_assertions) { INFO } else { WARN };
    let level = match requested.as_str() {
        "off" => OFF,
        "error" => ERROR,
        "warn" | "warning" => WARN,
        "info" => INFO,
        "debug" => DEBUG,
        "trace" => TRACE,
        _ => default,
    };
    LEVEL.store(level, Ordering::Relaxed);

    let _ = log::set_logger(&LOGGER);
    log::set_max_level(level_filter());
}
