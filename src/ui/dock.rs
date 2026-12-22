use egui::{Context, FontId, RichText, ScrollArea, Sense, Stroke, TextEdit, Ui, Vec2};

use crate::ai;
use crate::app::{Action, ToastKind, VelaApp};
use crate::icons::Icon;
use crate::theme::{self, Palette};
use crate::widgets as w;

pub fn dock(app: &mut VelaApp, ctx: &Context) {
    let p = app.palette;
    let width = app.settings.dock_width;
    let resp = egui::SidePanel::right("vela-dock")
        .resizable(true)
        .default_width(width)
        .width_range(320.0..=760.0)
        .frame(
            egui::Frame::none()
                .fill(p.bg_panel)
                .inner_margin(egui::Margin::symmetric(11.0, 10.0)),
        )
        .show(ctx, |ui| {
            header(app, ui, &p);
            ui.add_space(6.0);
            w::separator(ui, &p);
            ui.add_space(6.0);

            quick_actions(app, ui, &p);
            ui.add_space(7.0);

            let available = ui.available_height() - 132.0;
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .max_height(available.max(160.0))
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    if app.ai.messages.is_empty() {
                        intro(ui, &p);
                    }
                    let mut copy: Option<String> = None;
                    let mut apply: Option<Action> = None;
                    for msg in &app.ai.messages {
                        match msg.role {
                            ai::Role::System => continue,
                            ai::Role::User => {
                                egui::Frame::none()
                                    .fill(p.bg_input)
                                    .rounding(egui::Rounding::same(theme::R_MD))
                                    .inner_margin(egui::Margin::symmetric(9.0, 7.0))
                                    .show(ui, |ui| {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&msg.content)
                                                    .size(11.5)
                                                    .color(p.text),
                                            )
                                            .wrap(),
                                        );
                                    });
                            }
                            ai::Role::Assistant => {
                                let actions = w::markdown(ui, &p, &msg.content, true);
                                if let Some(c) = actions.copy {
                                    copy = Some(c);
                                }
                                if let Some((path, content)) = actions.apply_file {
                                    apply = Some(Action::ApplyPatch(path, content, true));
                                }
                                if let Some((path, patch)) = actions.apply_patch {
                                    apply = Some(Action::ApplyPatch(path, patch, false));
                                }
                            }
                        }
                        ui.add_space(6.0);
                    }
                    if let Some(c) = copy {
                        ui.ctx().copy_text(c);
                        app.toast("Código copiado", ToastKind::Ok);
                    }
                    if let Some(a) = apply {
                        app.actions.push(a);
                    }
                    if app.ai.streaming {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(RichText::new("pensando…").size(10.5).color(p.accent));
                        });
                    }
                });

            if let Some(err) = app.ai.error.clone() {
                egui::Frame::none()
                    .fill(p.red.gamma_multiply(0.08))
                    .stroke(Stroke::new(1.0_f32, p.red.gamma_multiply(0.4)))
                    .rounding(egui::Rounding::same(theme::R_MD))
                    .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                    .show(ui, |ui| {
                        ui.add(egui::Label::new(RichText::new(err).size(10.5).color(p.red)).wrap());
                    });
                ui.add_space(4.0);
            }

            composer(app, ui, &p);
            footer(app, ui, &p);
        });
    if resp.response.dragged() {
        app.settings.dock_width = resp.response.rect.width().clamp(320.0, 760.0);
        app.settings_dirty = true;
    }
}

fn header(app: &mut VelaApp, ui: &mut Ui, p: &Palette) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(
                RichText::new("Colaborador")
                    .size(13.0)
                    .strong()
                    .color(p.text),
            );
            let model = if app.settings.ai.model.is_empty() {
                "sin modelo".to_string()
            } else {
                app.settings.ai.model.clone()
            };
            ui.label(
                RichText::new(format!(
                    "{} · {}",
                    if app.settings.ai.strict_local {
                        "solo local"
                    } else {
                        "nube permitida"
                    },
                    model
                ))
                .size(9.5)
                .color(p.text_faint),
            );
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if w::icon_button(ui, p, Icon::Close, 24.0, false).clicked() {
                app.settings.dock_open = false;
                app.settings_dirty = true;
            }
            if w::icon_button(ui, p, Icon::Gear, 24.0, false)
                .on_hover_text("Ajustes de IA")
                .clicked()
            {
                app.main_view = crate::app::MainView::Settings;
            }
        });
    });
}

fn quick_actions(app: &mut VelaApp, ui: &mut Ui, p: &Palette) {
    ui.horizontal_wrapped(|ui| {
        for (icon, label, kind) in [
            (Icon::Wand, "Explicar", "explain"),
            (Icon::Check, "Tests", "tests"),
            (Icon::Shield, "Revisar", "review"),
            (Icon::GitBranch, "Commit", "commit"),
        ] {
            if w::icon_text_button(ui, p, icon, label, false).clicked() {
                app.actions.push(Action::AskAi(kind));
            }
        }
    });
    let has_sel = !app.editor.selection.trim().is_empty();
    let ctx_label = if has_sel {
        format!(
            "contexto: selección de {} caracteres",
            app.editor.selection.chars().count()
        )
    } else if let Some(t) = app.active_tab() {
        format!("contexto: {}", t.rel)
    } else {
        "contexto: ninguno".to_string()
    };
    ui.label(RichText::new(ctx_label).size(9.5).color(p.text_faint));
}

fn intro(ui: &mut Ui, p: &Palette) {
    ui.add_space(6.0);
    egui::Frame::none()
        .fill(p.bg_elev)
        .stroke(Stroke::new(1.0_f32, p.line_soft))
        .rounding(egui::Rounding::same(theme::R_MD))
        .inner_margin(egui::Margin::symmetric(10.0, 9.0))
        .show(ui, |ui| {
            ui.label(RichText::new("La IA es una colaboradora, no el centro.").size(11.5).strong().color(p.text));
            ui.add_space(3.0);
            ui.add(
                egui::Label::new(
                    RichText::new(
                        "Usa tu modelo local (Ollama, llama.cpp, LM Studio) o un proveedor compatible. Nada se envía sin que tú lo pidas, y cada llamada queda en el registro de privacidad.",
                    )
                    .size(10.5)
                    .color(p.text_muted),
                )
                .wrap(),
            );
        });
}

fn composer(app: &mut VelaApp, ui: &mut Ui, p: &Palette) {
    egui::Frame::none()
        .fill(p.bg_input)
        .stroke(Stroke::new(1.0_f32, p.line))
        .rounding(egui::Rounding::same(theme::R_LG))
        .inner_margin(egui::Margin::symmetric(9.0, 7.0))
        .show(ui, |ui| {
            let resp = ui.add(
                TextEdit::multiline(&mut app.ai.input)
                    .hint_text(
                        "Pregunta sobre el código abierto… (Enter envía, Shift+Enter salta línea)",
                    )
                    .desired_rows(2)
                    .desired_width(f32::INFINITY)
                    .font(FontId::proportional(11.5)),
            );
            if app.focus_ai {
                resp.request_focus();
                app.focus_ai = false;
            }
            let enter = ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift);
            ui.horizontal(|ui| {
                if app.ai.streaming {
                    if w::ghost_button(ui, p, "Detener").clicked() {
                        app.ai
                            .cancel
                            .store(true, std::sync::atomic::Ordering::Relaxed);
                        app.ai.streaming = false;
                        app.toast("Generación detenida", ToastKind::Info);
                    }
                } else {
                    let send =
                        w::primary_button(ui, p, "Enviar").clicked() || (enter && resp.has_focus());
                    if send {
                        send_chat(app);
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} / {} caracteres",
                            app.ai.input.chars().count(),
                            app.settings.ai.context_chars
                        ))
                        .size(9.0)
                        .color(p.text_faint),
                    );
                });
            });
        });
    ui.add_space(6.0);
}

fn send_chat(app: &mut VelaApp) {
    let text = app.ai.input.trim().to_string();
    if text.is_empty() {
        return;
    }
    if let Some(ctx) = app.last_ctx.clone() {
        app.ai.input.clear();
        app.send_ai("chat", text, &ctx);
    }
}

fn footer(app: &mut VelaApp, ui: &mut Ui, p: &Palette) {
    ui.horizontal(|ui| {
        if w::icon_text_button(ui, p, Icon::Shield, "Marea", app.ai.show_ledger).clicked() {
            app.ai.show_ledger = !app.ai.show_ledger;
            app.settings_dirty = true;
        }
        let count = app.ai.ledger.len();
        ui.label(
            RichText::new(if count == 0 {
                "sin llamadas".to_string()
            } else {
                format!("{count} llamadas registradas")
            })
            .size(9.0)
            .color(p.text_faint),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if w::icon_button(ui, p, Icon::Trash, 20.0, false)
                .on_hover_text("Limpiar conversación")
                .clicked()
            {
                app.ai.messages.clear();
            }
        });
    });
    if app.ai.show_ledger {
        ui.add_space(4.0);
        egui::Frame::none()
            .fill(p.bg_elev)
            .stroke(Stroke::new(1.0_f32, p.line_soft))
            .rounding(egui::Rounding::same(theme::R_MD))
            .inner_margin(egui::Margin::symmetric(8.0, 6.0))
            .show(ui, |ui| {
                ui.label(RichText::new("Registro de privacidad").size(10.0).strong().color(p.text));
                ui.label(
                    RichText::new("Cero telemetría. Solo las llamadas que tú inicias, con destino, modelo y tamaño.")
                        .size(9.0)
                        .color(p.text_faint),
                );
                ui.add_space(3.0);
                ScrollArea::vertical().max_height(120.0).show(ui, |ui| {
                    for e in app.ai.ledger.iter().rev().take(20) {
                        ui.horizontal(|ui| {
                            let color = if e.local { p.green } else { p.amber };
                            let (dot, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                            ui.painter().circle_filled(dot.center(), 3.0, color);
                            ui.label(
                                RichText::new(format!(
                                    "{} · {} · {} · {:.1} KB → {:.1} KB",
                                    ai::short_time(e.at),
                                    if e.local { "local" } else { "nube" },
                                    e.host,
                                    e.sent as f32 / 1024.0,
                                    e.received as f32 / 1024.0
                                ))
                                .size(9.0)
                                .color(p.text_muted),
                            );
                        });
                    }
                });
                ui.add_space(2.0);
                let total_out: usize = app.ai.ledger.iter().map(|e| e.sent).sum();
                w::meter(
                    ui,
                    p,
                    (total_out as f32 / 5_000_000.0).min(1.0),
                    p.accent,
                    ui.available_width(),
                );
            });
    }
}
