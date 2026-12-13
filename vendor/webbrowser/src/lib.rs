//! Shim mínimo del crate `webbrowser` para Vela.
//!
//! Motivo: `webbrowser` enlaza `shlwapi` (AssocQueryStringW) para descubrir el
//! navegador predeterminado. El sysroot de Rust para `windows-gnu` no incluye
//! `libshlwapi.a` y generar esa biblioteca requiere `dlltool` (binutils), lo que
//! obliga a instalar MinGW completo en Windows. `egui-winit` solo usa
//! `webbrowser::open`, así que esta implementación delega en la herramienta del
//! sistema operativo, que ya sabe abrir URLs con el navegador predeterminado.
//!
//! Sin dependencias, sin `unsafe`, sin enlaces a DLL de terceros.

use std::fmt;

#[derive(Debug)]
pub struct Error {
    message: String,
}

impl Error {
    fn new(message: impl Into<String>) -> Self {
        Self { message: message.into() }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

/// Abre `url` con el navegador predeterminado del sistema.
pub fn open(url: &str) -> Result<(), Error> {
    open_with_options(url, &BrowserOptions::default())
}

/// Igual que [`open`]; `dry_run` valida argumentos sin lanzar el proceso.
pub fn open_with_options(url: &str, options: &BrowserOptions) -> Result<(), Error> {
    let url = url.trim();
    if url.is_empty() {
        return Err(Error::new("URL vacía"));
    }
    if options.dry_run {
        return Ok(());
    }
    if let Some(bad) = url.chars().find(|c| matches!(c, '\r' | '\n' | '\0')) {
        return Err(Error::new(format!("URL contiene un carácter no válido: {bad:?}")));
    }

    let mut cmd = command_for(url);
    hide_console(&mut cmd);
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| Error::new(format!("No se pudo abrir el navegador: {e}")))
}

#[cfg(target_os = "windows")]
fn command_for(url: &str) -> std::process::Command {
    // `start` es un comando interno de cmd.exe. El primer argumento entre
    // comillas se interpreta como título de ventana; de ahí el "".
    let mut cmd = std::process::Command::new("cmd");
    cmd.args(["/C", "start", "", url]);
    cmd
}

#[cfg(target_os = "macos")]
fn command_for(url: &str) -> std::process::Command {
    let mut cmd = std::process::Command::new("open");
    cmd.arg(url);
    cmd
}

#[cfg(all(unix, not(target_os = "macos")))]
fn command_for(url: &str) -> std::process::Command {
    let mut cmd = std::process::Command::new("xdg-open");
    cmd.arg(url);
    cmd
}

#[cfg(target_os = "windows")]
fn hide_console(cmd: &mut std::process::Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
}

#[cfg(not(target_os = "windows"))]
fn hide_console(_cmd: &mut std::process::Command) {}

/// Subconjunto de la API original que usa `egui-winit`.
#[derive(Clone, Debug, Default)]
pub struct BrowserOptions {
    pub dry_run: bool,
}

impl BrowserOptions {
    /// Simula la apertura sin lanzar nada.
    pub fn dry_run() -> Self {
        Self { dry_run: true }
    }
}
