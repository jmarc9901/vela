use egui::{Align2, Color32, FontId, Label, Response, RichText, Rounding, Sense, Stroke, Ui, Vec2};

use crate::icons::{paint_icon, Icon};
use crate::theme::{self, Palette};

pub fn icon_button(ui: &mut Ui, p: &Palette, icon: Icon, size: f32, active: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if active || resp.hovered() {
        let bg = if active { p.accent_soft } else { p.bg_hover };
        ui.painter()
            .rect_filled(rect, Rounding::same(theme::R_MD), bg);
    }
    let ir = egui::Rect::from_center_size(rect.center(), Vec2::splat(size * 0.52));
    let col = if active {
        p.accent
    } else if resp.hovered() {
        p.text
    } else {
        p.text_muted
    };
    paint_icon(ui.painter(), icon, ir, col);
    resp
}

pub fn text_button(ui: &mut Ui, _p: &Palette, label: &str, color: Color32) -> Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(color).size(12.0))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE)
            .rounding(Rounding::same(theme::R_SM)),
    )
}

pub fn primary_button(ui: &mut Ui, p: &Palette, label: &str) -> Response {
    let text_color = if p.dark { p.bg } else { Color32::WHITE };
    ui.add(
        egui::Button::new(RichText::new(label).color(text_color).strong().size(12.5))
            .fill(p.accent)
            .stroke(Stroke::NONE)
            .rounding(Rounding::same(theme::R_MD)),
    )
}

pub fn ghost_button(ui: &mut Ui, p: &Palette, label: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(p.text).size(12.0))
            .fill(p.bg_input)
            .stroke(Stroke::new(1.0_f32, p.line))
            .rounding(Rounding::same(theme::R_MD)),
    )
}

pub fn icon_text_button(
    ui: &mut Ui,
    p: &Palette,
    icon: Icon,
    label: &str,
    active: bool,
) -> Response {
    let font = FontId::proportional(12.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), p.text);
    let w = galley.size().x + 40.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::click());
    let bg = if active {
        p.accent_soft
    } else if resp.hovered() {
        p.bg_hover
    } else {
        Color32::TRANSPARENT
    };
    if bg != Color32::TRANSPARENT {
        ui.painter()
            .rect_filled(rect, Rounding::same(theme::R_MD), bg);
    }
    let ir = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 14.0, rect.center().y),
        Vec2::splat(15.0),
    );
    let col = if active { p.accent } else { p.text_muted };
    paint_icon(ui.painter(), icon, ir, col);
    ui.painter().text(
        egui::pos2(rect.left() + 27.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        if active { p.text } else { p.text_muted },
    );
    resp
}

pub fn chip(ui: &mut Ui, p: &Palette, label: &str, selected: bool) -> Response {
    let font = FontId::proportional(11.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), p.text);
    let w = galley.size().x + 18.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 22.0), Sense::click());
    let bg = if selected {
        p.accent_soft
    } else if resp.hovered() {
        p.bg_hover
    } else {
        p.bg_input
    };
    ui.painter().rect_filled(rect, Rounding::same(11.0), bg);
    if selected {
        ui.painter()
            .rect_stroke(rect, Rounding::same(11.0), Stroke::new(1.0_f32, p.accent));
    }
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font,
        if selected { p.accent } else { p.text_muted },
    );
    resp
}

pub fn badge(ui: &mut Ui, _p: &Palette, text: &str, fg: Color32, bg: Color32) {
    let font = FontId::proportional(10.0);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), font.clone(), fg);
    let w = galley.size().x + 12.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 17.0), Sense::hover());
    ui.painter().rect_filled(rect, Rounding::same(4.0), bg);
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, text, font, fg);
}

pub fn section_label(ui: &mut Ui, p: &Palette, text: &str) {
    ui.add_space(2.0);
    ui.label(
        RichText::new(text.to_uppercase())
            .size(9.5)
            .color(p.text_faint)
            .strong(),
    );
    ui.add_space(1.0);
}

pub fn separator(ui: &mut Ui, p: &Palette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().line_segment(
        [rect.left_center(), rect.right_center()],
        Stroke::new(1.0_f32, p.line_soft),
    );
}

pub fn panel_header(ui: &mut Ui, p: &Palette, title: &str, subtitle: &str) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(RichText::new(title).size(13.5).strong().color(p.text));
            if !subtitle.is_empty() {
                ui.label(RichText::new(subtitle).size(10.5).color(p.text_faint));
            }
        });
    });
    ui.add_space(6.0);
}

pub fn logo(painter: &egui::Painter, rect: egui::Rect, p: &Palette) {
    let c = rect.center();
    let w = rect.width();
    let mast_x = c.x + w * 0.16;
    let top = c.y - w * 0.30;
    let bottom = c.y + w * 0.30;
    painter.line_segment(
        [egui::pos2(mast_x, top), egui::pos2(mast_x, bottom)],
        Stroke::new(1.6_f32, p.accent),
    );
    let sail = vec![
        egui::pos2(mast_x - w * 0.02, top + w * 0.06),
        egui::pos2(mast_x - w * 0.30, bottom - w * 0.04),
        egui::pos2(mast_x - w * 0.02, bottom - w * 0.04),
    ];
    painter.add(egui::Shape::convex_polygon(
        sail,
        p.accent.gamma_multiply(0.16),
        Stroke::new(1.0_f32, p.accent.gamma_multiply(0.55)),
    ));
    painter.line_segment(
        [
            egui::pos2(mast_x - w * 0.26, bottom + w * 0.06),
            egui::pos2(mast_x + w * 0.02, bottom + w * 0.06),
        ],
        Stroke::new(1.6_f32, p.blue.gamma_multiply(0.8)),
    );
    for (dx, dy, r) in [
        (-0.12, -0.10, 0.032),
        (0.02, 0.00, 0.038),
        (0.14, 0.12, 0.030),
    ] {
        painter.circle_filled(egui::pos2(mast_x + w * dx, c.y + w * dy), w * r, p.accent);
    }
}

pub fn hover_rect(ui: &Ui, rect: egui::Rect, p: &Palette, strong: bool) {
    let bg = if strong {
        p.bg_hover
    } else {
        p.bg_hover.gamma_multiply(0.6)
    };
    ui.painter()
        .rect_filled(rect, Rounding::same(theme::R_SM), bg);
}

pub fn wordmark(ui: &mut Ui, p: &Palette) {
    ui.label(RichText::new("vela").size(17.0).strong().color(p.text));
}

pub fn wrapped_label(ui: &mut Ui, text: &str, color: Color32, size: f32) {
    ui.add(Label::new(RichText::new(text).size(size).color(color)).wrap());
}

#[derive(Default)]
pub struct MarkdownActions {
    pub copy: Option<String>,
    pub apply_file: Option<(String, String)>,
    pub apply_patch: Option<(String, String)>,
}

/// Renderizador markdown mínimo y seguro: nada de HTML, nada de enlaces ejecutables.
pub fn markdown(ui: &mut Ui, p: &Palette, text: &str, allow_apply: bool) -> MarkdownActions {
    let mut out = MarkdownActions::default();
    let mut lines = text.lines().peekable();

    while let Some(line) = lines.next() {
        let tr = line.trim_start();
        if tr.starts_with("```") {
            let info = tr.trim_start_matches('`').trim().to_string();
            let mut code = String::new();
            for l in lines.by_ref() {
                if l.trim_start().starts_with("```") {
                    break;
                }
                code.push_str(l);
                code.push('\n');
            }
            let kind = info.split_whitespace().next().unwrap_or("");
            let path = info
                .split_whitespace()
                .nth(1)
                .unwrap_or("")
                .trim()
                .to_string();
            egui::Frame::none()
                .fill(p.bg_input)
                .stroke(Stroke::new(1.0_f32, p.line_soft))
                .rounding(Rounding::same(theme::R_MD))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let label = if path.is_empty() {
                            if kind.is_empty() {
                                "código".to_string()
                            } else {
                                kind.to_string()
                            }
                        } else {
                            format!("{}  ·  {}", kind, path)
                        };
                        ui.label(RichText::new(label).size(10.0).color(p.text_faint));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Copiar").size(9.5).color(p.text_muted),
                                    )
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(Stroke::NONE),
                                )
                                .clicked()
                            {
                                out.copy = Some(code.clone());
                            }
                        });
                    });
                    ui.add(
                        Label::new(
                            RichText::new(code.trim_end())
                                .monospace()
                                .size(11.5)
                                .color(p.text),
                        )
                        .wrap(),
                    );
                    if allow_apply {
                        let is_file = kind == "vela-file" && !path.is_empty();
                        let is_patch = kind == "vela-patch" && !path.is_empty();
                        if is_file || is_patch {
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                if is_file {
                                    if widgets_apply(ui, p, "Reemplazar archivo") {
                                        out.apply_file = Some((path.clone(), code.clone()));
                                    }
                                } else if widgets_apply(ui, p, "Aplicar parche") {
                                    out.apply_patch = Some((path.clone(), code.clone()));
                                }
                            });
                        }
                    }
                });
            ui.add_space(4.0);
            continue;
        }

        if let Some(rest) = tr.strip_prefix("### ") {
            ui.label(
                RichText::new(rest.to_string())
                    .size(12.5)
                    .strong()
                    .color(p.text),
            );
        } else if let Some(rest) = tr.strip_prefix("## ") {
            ui.label(
                RichText::new(rest.to_string())
                    .size(13.5)
                    .strong()
                    .color(p.text),
            );
        } else if let Some(rest) = tr.strip_prefix("# ") {
            ui.label(
                RichText::new(rest.to_string())
                    .size(14.5)
                    .strong()
                    .color(p.text),
            );
        } else if tr.starts_with("- ") || tr.starts_with("* ") {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("·").size(12.0).color(p.accent));
                ui.add(
                    Label::new(
                        RichText::new(clean_inline(&tr[2..]))
                            .size(12.0)
                            .color(p.text),
                    )
                    .wrap(),
                );
            });
        } else if tr.is_empty() {
            ui.add_space(4.0);
        } else {
            ui.add(Label::new(RichText::new(clean_inline(line)).size(12.0).color(p.text)).wrap());
        }
    }
    out
}

fn widgets_apply(ui: &mut Ui, p: &Palette, label: &str) -> bool {
    ui.add(
        egui::Button::new(RichText::new(label).size(10.5).color(p.accent).strong())
            .fill(p.accent_soft)
            .stroke(Stroke::new(1.0_f32, p.accent.gamma_multiply(0.5)))
            .rounding(Rounding::same(theme::R_SM)),
    )
    .clicked()
}

fn clean_inline(s: &str) -> String {
    s.replace("**", "").replace("__", "").replace('`', "")
}

/// Barra de progreso fina usada por el gobernador y el presupuesto de contexto.
pub fn meter(ui: &mut Ui, p: &Palette, fraction: f32, color: Color32, width: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 4.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, Rounding::same(2.0), p.bg_hover);
    let f = fraction.clamp(0.0, 1.0);
    if f > 0.0 {
        let filled =
            egui::Rect::from_min_size(rect.min, Vec2::new(rect.width() * f, rect.height()));
        ui.painter().rect_filled(filled, Rounding::same(2.0), color);
    }
}

pub fn empty_state(ui: &mut Ui, p: &Palette, title: &str, body: &str) {
    ui.add_space(24.0);
    ui.vertical_centered(|ui| {
        ui.label(RichText::new(title).size(13.0).strong().color(p.text));
        ui.add_space(3.0);
        ui.label(RichText::new(body).size(11.0).color(p.text_faint));
    });
}
