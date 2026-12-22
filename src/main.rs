#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// Algunas APIs y helpers de UI son andamiaje de módulos en evolución; se
// conservan para no romper extensiones y se limpian cuando dejan de usarse.
#![allow(dead_code)]

mod ai;
mod app;
mod console;
mod constellation;
mod debugger;
mod diagnostics;
mod editor;
mod git;
mod icons;
mod logging;
mod notch;
mod perf;
mod plugins;
mod settings;
mod shortcuts;
mod symbols;
mod syntax;
mod theme;
mod ui;
mod widgets;
mod workspace;

use eframe::egui;

fn app_icon() -> egui::IconData {
    // Icono generado en código: vela/estrella sobre abismo. Sin dependencias de imagen.
    let w = 64usize;
    let h = 64usize;
    let mut rgba = vec![0u8; w * h * 4];
    let bg = (5u8, 10u8, 16u8);
    let mint = (79u8, 227u8, 184u8);
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            let mut c = bg;
            // triángulo-vela
            let fx = x as f32 / w as f32;
            let fy = y as f32 / h as f32;
            let inside = fx > 0.24
                && fx < 0.78
                && fy > 0.18
                && fy < 0.82
                && (fx - 0.24) < (0.82 - fy) * 0.95;
            if inside {
                c = (10, 26, 32);
            }
            // mástil
            if (fx - 0.72).abs() < 0.035 && fy > 0.16 && fy < 0.84 {
                c = mint;
            }
            // vela iluminada
            if inside && (fx - 0.30).abs() < 0.05 {
                c = (30, 90, 82);
            }
            // tres estrellas
            for (sx, sy) in [(0.36f32, 0.30f32), (0.50, 0.44), (0.62, 0.58)] {
                let d = ((fx - sx).powi(2) + (fy - sy).powi(2)).sqrt();
                if d < 0.035 {
                    c = mint;
                }
            }
            rgba[i] = c.0;
            rgba[i + 1] = c.1;
            rgba[i + 2] = c.2;
            rgba[i + 3] = 255;
        }
    }
    egui::IconData {
        rgba,
        width: w as u32,
        height: h as u32,
    }
}

fn main() -> eframe::Result<()> {
    logging::init();

    // Ruta inicial opcional: `vela-ide.exe "C:\proyecto"`.
    let initial: Option<std::path::PathBuf> = std::env::args_os()
        .skip(1)
        .map(std::path::PathBuf::from)
        .find(|p| p.is_dir());

    let icon = std::sync::Arc::new(app_icon());
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Vela")
            .with_inner_size([1360.0, 860.0])
            .with_min_inner_size([980.0, 620.0])
            .with_icon(icon)
            .with_transparent(false),
        // Sin esto, glutin puede elegir un formato de píxel sin soporte de
        // contexto OpenGL en drivers antiguos (Intel HD, máquinas virtuales).
        hardware_acceleration: eframe::HardwareAcceleration::Required,
        // `VELA_RENDERER=glow` fuerza OpenGL; por defecto wgpu, que puede usar
        // DX12/WARP (software) cuando el driver no ofrece un contexto GL válido.
        renderer: match std::env::var("VELA_RENDERER").as_deref() {
            Ok("glow") => eframe::Renderer::Glow,
            _ => eframe::Renderer::Wgpu,
        },
        ..Default::default()
    };

    eframe::run_native(
        "Vela",
        options,
        Box::new(move |cc| {
            let mut app = app::VelaApp::new(cc);
            if let Some(path) = initial {
                app.open_workspace(path);
            }
            Ok(Box::new(app))
        }),
    )
}
