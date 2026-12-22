use std::time::Instant;

use egui::{Color32, FontId, Pos2, Stroke, Vec2};

use crate::theme::Palette;

pub struct NotchData {
    pub workspace: String,
    pub branch: String,
    pub changes: usize,
    pub ai: String,
    pub mode: String,
    pub fps: f32,
    pub saved: bool,
}

pub fn viewport_id() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("vela-notch")
}

/// Dibuja el Notch en su propio viewport siempre encima.
///
/// Devuelve `true` si el usuario lo cerró (Escape o el cierre del sistema),
/// para que la app apague el ajuste y no lo vuelva a abrir en el siguiente
/// cuadro.
pub fn show(ctx: &egui::Context, data: NotchData, p: Palette) -> bool {
    let monitor = ctx.input(|i| i.viewport().monitor_size);
    let width = 500.0f32;
    let x = monitor
        .map(|m| ((m.x - width) * 0.5).max(12.0))
        .unwrap_or(400.0);
    let builder = egui::ViewportBuilder::default()
        .with_title("Vela Notch")
        .with_decorations(false)
        .with_always_on_top()
        .with_transparent(true)
        .with_resizable(false)
        .with_inner_size([width, 46.0])
        .with_position([x, 6.0]);

    let data = std::sync::Arc::new(data);
    let palette = p;
    let closed = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let closed_flag = closed.clone();
    ctx.show_viewport_deferred(viewport_id(), builder, move |ctx, _class| {
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(Color32::TRANSPARENT))
            .show(ctx, |ui| {
                let rect = ui.max_rect().shrink2(Vec2::new(3.0, 3.0));
                let painter = ui.painter();
                let bg = Color32::from_rgba_unmultiplied(
                    palette.bg_elev.r(),
                    palette.bg_elev.g(),
                    palette.bg_elev.b(),
                    242,
                );
                painter.rect_filled(rect, egui::Rounding::same(22.0), bg);
                painter.rect_stroke(
                    rect,
                    egui::Rounding::same(22.0),
                    Stroke::new(1.0_f32, palette.line),
                );

                let mut x = rect.left() + 18.0;
                let cy = rect.center().y;

                // vela
                painter.line_segment(
                    [Pos2::new(x, cy - 10.0), Pos2::new(x, cy + 10.0)],
                    Stroke::new(1.5_f32, palette.accent),
                );
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        Pos2::new(x - 1.0, cy - 9.0),
                        Pos2::new(x - 10.0, cy + 8.0),
                        Pos2::new(x - 1.0, cy + 8.0),
                    ],
                    palette.accent.gamma_multiply(0.4),
                    Stroke::NONE,
                ));
                x += 18.0;

                let label =
                    |painter: &egui::Painter, at: f32, text: String, color: Color32, size: f32| {
                        painter.text(
                            Pos2::new(at, cy),
                            egui::Align2::LEFT_CENTER,
                            text,
                            FontId::proportional(size),
                            color,
                        )
                    };

                label(painter, x, data.workspace.clone(), palette.text, 12.0);
                x += painter
                    .layout_no_wrap(
                        data.workspace.clone(),
                        FontId::proportional(12.0),
                        palette.text,
                    )
                    .size()
                    .x
                    + 18.0;

                {
                    let d = Pos2::new(x, cy);
                    painter.circle_stroke(d, 5.0, Stroke::new(1.2_f32, palette.blue));
                    painter.circle_filled(Pos2::new(d.x - 2.0, d.y - 1.0), 1.4, palette.blue);
                    painter.circle_filled(Pos2::new(d.x + 2.0, d.y + 1.0), 1.4, palette.blue);
                    x += 14.0;
                    let branch = if data.branch.is_empty() {
                        "sin repo".to_string()
                    } else {
                        data.branch.clone()
                    };
                    label(painter, x, branch.clone(), palette.text_muted, 11.0);
                    x += painter
                        .layout_no_wrap(branch, FontId::proportional(11.0), palette.text_muted)
                        .size()
                        .x
                        + 14.0;
                    if data.changes > 0 {
                        label(
                            painter,
                            x,
                            format!("{} cambios", data.changes),
                            palette.amber,
                            10.5,
                        );
                        x += 76.0;
                    }
                }

                // separador
                painter.line_segment(
                    [Pos2::new(x, cy - 9.0), Pos2::new(x, cy + 9.0)],
                    Stroke::new(1.0_f32, palette.line_soft),
                );
                x += 14.0;

                let ai_color = if data.ai.starts_with("ia") {
                    palette.accent
                } else if data.ai.contains("nube") {
                    palette.amber
                } else {
                    palette.text_faint
                };
                painter.circle_filled(Pos2::new(x + 3.0, cy), 3.5, ai_color);
                label(painter, x + 12.0, data.ai.clone(), ai_color, 10.5);

                // derecha
                let right = rect.right() - 18.0;
                let mut rx = right;
                let mode_text = format!("{} · {:.0} fps", data.mode, data.fps);
                let galley = painter.layout_no_wrap(
                    mode_text.clone(),
                    FontId::proportional(10.0),
                    palette.text_faint,
                );
                rx -= galley.size().x;
                painter.text(
                    Pos2::new(rx, cy),
                    egui::Align2::LEFT_CENTER,
                    mode_text,
                    FontId::proportional(10.0),
                    palette.text_faint,
                );
                rx -= 16.0;
                let saved_color = if data.saved {
                    palette.green
                } else {
                    palette.amber
                };
                painter.circle_filled(Pos2::new(rx, cy), 3.2, saved_color);

                let resp = ui.interact(
                    rect,
                    ui.id().with("notch-drag"),
                    egui::Sense::click_and_drag(),
                );
                if resp.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                if resp.clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                if ctx.input(|i| i.key_pressed(egui::Key::Escape))
                    || ctx.input(|i| i.viewport().close_requested())
                {
                    closed_flag.store(true, std::sync::atomic::Ordering::Relaxed);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(500));
            });
    });

    closed.load(std::sync::atomic::Ordering::Relaxed)
}

#[allow(dead_code)]
fn unused(_: Instant) {}
