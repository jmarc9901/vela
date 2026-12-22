use egui::{
    Align2, Color32, Context, FontId, Key, Layout, Margin, Order, Pos2, Rect, RichText, Rounding,
    ScrollArea, Sense, Stroke, TextEdit, Ui, Vec2,
};

use crate::app::{Action, MainView, Modal, PaletteMode, PendingPatch, ToastKind, VelaApp};
use crate::editor;
use crate::icons::{paint_icon, Icon};
use crate::settings::{self, PerfMode, LINK};
use crate::theme::{self, Palette};
use crate::widgets as w;

pub mod dock;
#[path = "settings.rs"]
pub mod settings_view;
pub mod sidebar;

pub use dock::dock;
pub use sidebar::sidebar;

use settings_view as settings_ui;

pub fn top_bar(app: &mut VelaApp, ctx: &Context) {
    let p = app.palette;
    egui::TopBottomPanel::top("vela-top")
        .exact_height(48.0)
        .frame(
            egui::Frame::none()
                .fill(p.bg_panel)
                .inner_margin(Margin::symmetric(12.0, 0.0)),
        )
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;

                let (logo_rect, logo_resp) =
                    ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
                w::logo(ui.painter(), logo_rect.shrink(3.0), &p);
                if logo_resp.clicked() {
                    app.show_about = true;
                }
                ui.label(RichText::new("vela").size(16.0).strong().color(p.text));
                ui.label(
                    RichText::new(format!("v{}", settings::APP_VERSION))
                        .size(8.5)
                        .color(p.text_faint),
                );
                ui.add_space(4.0);

                // Carpeta actual
                let ws_name = if app.ws.name.is_empty() {
                    "abrir carpeta".to_string()
                } else {
                    app.ws.name.clone()
                };
                let chip_w = (ws_name.chars().count() as f32 * 6.6 + 40.0).clamp(88.0, 210.0);
                let (chip_rect, chip_resp) =
                    ui.allocate_exact_size(Vec2::new(chip_w, 26.0), Sense::click());
                let chip_bg = if chip_resp.hovered() {
                    p.bg_hover
                } else {
                    p.bg_input
                };
                ui.painter().rect_filled(chip_rect, Rounding::same(7.0), chip_bg);
                ui.painter().rect_stroke(
                    chip_rect,
                    Rounding::same(7.0),
                    Stroke::new(1.0_f32, p.line_soft),
                );
                paint_icon(
                    ui.painter(),
                    if app.ws.is_open() { Icon::FolderOpen } else { Icon::Folder },
                    Rect::from_center_size(
                        Pos2::new(chip_rect.left() + 13.0, chip_rect.center().y),
                        Vec2::splat(13.0),
                    ),
                    p.blue,
                );
                ui.painter().text(
                    Pos2::new(chip_rect.left() + 24.0, chip_rect.center().y),
                    Align2::LEFT_CENTER,
                    truncate(&ws_name, 24),
                    FontId::proportional(11.0),
                    p.text,
                );
                paint_icon(
                    ui.painter(),
                    Icon::ChevronDown,
                    Rect::from_center_size(
                        Pos2::new(chip_rect.right() - 10.0, chip_rect.center().y),
                        Vec2::splat(11.0),
                    ),
                    p.text_faint,
                );
                if chip_resp.clicked() {
                    app.actions.push(Action::OpenWorkspaceDialog);
                }

                // Omni buscador
                let omni_w = (ui.available_width() - 300.0).clamp(150.0, 520.0);
                let (omni_rect, omni_resp) =
                    ui.allocate_exact_size(Vec2::new(omni_w, 28.0), Sense::click());
                let bg = if omni_resp.hovered() { p.bg_hover } else { p.bg_input };
                ui.painter().rect_filled(omni_rect, Rounding::same(8.0), bg);
                ui.painter().rect_stroke(
                    omni_rect,
                    Rounding::same(8.0),
                    Stroke::new(1.0_f32, p.line),
                );
                paint_icon(
                    ui.painter(),
                    Icon::Search,
                    Rect::from_center_size(
                        Pos2::new(omni_rect.left() + 15.0, omni_rect.center().y),
                        Vec2::splat(13.0),
                    ),
                    p.text_faint,
                );
                ui.painter().text(
                    Pos2::new(omni_rect.left() + 28.0, omni_rect.center().y),
                    Align2::LEFT_CENTER,
                    "Buscar o ejecutar…",
                    FontId::proportional(11.0),
                    p.text_faint,
                );
                let kbd = "Ctrl K";
                let kbd_galley =
                    ui.painter()
                        .layout_no_wrap(kbd.to_string(), FontId::proportional(9.0), p.text_faint);
                let kbd_rect = Rect::from_center_size(
                    Pos2::new(
                        omni_rect.right() - kbd_galley.size().x / 2.0 - 10.0,
                        omni_rect.center().y,
                    ),
                    kbd_galley.size() + Vec2::new(10.0, 4.0),
                );
                ui.painter().rect_filled(kbd_rect, Rounding::same(4.0), p.bg_elev);
                ui.painter().text(
                    kbd_rect.center(),
                    Align2::CENTER_CENTER,
                    kbd,
                    FontId::proportional(9.0),
                    p.text_faint,
                );
                if omni_resp.clicked() {
                    app.open_palette(PaletteMode::Commands);
                }

                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    let (avatar_rect, avatar_resp) =
                        ui.allocate_exact_size(Vec2::new(76.0, 26.0), Sense::click());
                    let bg = if avatar_resp.hovered() {
                        p.bg_hover
                    } else {
                        Color32::TRANSPARENT
                    };
                    ui.painter().rect_filled(avatar_rect, Rounding::same(13.0), bg);
                    let dot = Pos2::new(avatar_rect.left() + 13.0, avatar_rect.center().y);
                    ui.painter().circle_filled(dot, 9.0, p.accent_soft);
                    ui.painter().text(
                        dot,
                        Align2::CENTER_CENTER,
                        "JM",
                        FontId::proportional(8.0),
                        p.accent,
                    );
                    ui.painter().text(
                        Pos2::new(avatar_rect.left() + 26.0, avatar_rect.center().y),
                        Align2::LEFT_CENTER,
                        "JMarc",
                        FontId::proportional(10.5),
                        p.text_muted,
                    );
                    if avatar_resp.clicked() {
                        app.show_about = true;
                    }

                    if w::icon_button(ui, &p, Icon::Gear, 26.0, false)
                        .on_hover_text("Ajustes (Ctrl+,)")
                        .clicked()
                    {
                        app.main_view = MainView::Settings;
                    }
                    if w::icon_button(ui, &p, Icon::Shield, 26.0, app.ai.show_ledger)
                        .on_hover_text("Registro de privacidad")
                        .clicked()
                    {
                        app.ai.show_ledger = !app.ai.show_ledger;
                        app.settings.dock_open = true;
                        app.settings_dirty = true;
                    }
                    if w::icon_button(ui, &p, Icon::Layout, 26.0, app.settings.notch)
                        .on_hover_text("Notch (Ctrl+Shift+N)")
                        .clicked()
                    {
                        app.actions.push(Action::ToggleNotch);
                    }

                    let mode_label = app.perf.label();
                    let (perf_rect, perf_resp) =
                        ui.allocate_exact_size(Vec2::new(66.0, 22.0), Sense::click());
                    ui.painter()
                        .rect_filled(perf_rect, Rounding::same(11.0), p.bg_input);
                    paint_icon(
                        ui.painter(),
                        Icon::Bolt,
                        Rect::from_center_size(
                            Pos2::new(perf_rect.left() + 12.0, perf_rect.center().y),
                            Vec2::splat(11.0),
                        ),
                        if app.perf.effective == PerfMode::Brisa {
                            p.amber
                        } else {
                            p.accent
                        },
                    );
                    ui.painter().text(
                        Pos2::new(perf_rect.left() + 22.0, perf_rect.center().y),
                        Align2::LEFT_CENTER,
                        mode_label,
                        FontId::proportional(9.5),
                        p.text_muted,
                    );
                    if perf_resp.clicked() {
                        let next = match app.settings.perf_mode {
                            PerfMode::Auto => PerfMode::Brisa,
                            PerfMode::Brisa => PerfMode::Marea,
                            PerfMode::Marea => PerfMode::Tormenta,
                            PerfMode::Tormenta => PerfMode::Auto,
                        };
                        app.set_perf(next);
                    }
                    if perf_resp.hovered() {
                        perf_resp.on_hover_text(format!(
                            "Gobernador de recursos\n{} núcleos · {:.0} fps · {:.1} ms\nClic para cambiar de marea",
                            app.perf.cores, app.perf.fps, app.perf.frame_ms
                        ));
                    }
                });
            });
            let r = ui.max_rect();
            ui.painter().line_segment(
                [r.left_bottom(), r.right_bottom()],
                Stroke::new(1.0_f32, p.line_soft),
            );
        });
}

pub fn rail(app: &mut VelaApp, ctx: &Context) {
    let p = app.palette;
    egui::SidePanel::left("vela-rail")
        .exact_width(50.0)
        .resizable(false)
        .frame(
            egui::Frame::none()
                .fill(p.bg)
                .inner_margin(Margin::symmetric(6.0, 9.0)),
        )
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            let items = [
                ("explorer", Icon::Files, "Explorador"),
                ("search", Icon::Search, "Buscar en el proyecto"),
                ("session", Icon::Clock, "Sesión y bitácora"),
                ("plugins", Icon::Plug, "Plugins"),
                ("references", Icon::Book, "Referencias y diagnóstico"),
                ("debug", Icon::Play, "Depurador visual (F5)"),
                ("console", Icon::Terminal, "Consola y tareas"),
            ];
            for (view, icon, label) in items {
                let active = app.view == view && app.main_view == MainView::Editor;
                if w::icon_button(ui, &p, icon, 38.0, active)
                    .on_hover_text(label)
                    .clicked()
                {
                    app.main_view = MainView::Editor;
                    app.set_view(view);
                }
            }
            if w::icon_button(
                ui,
                &p,
                Icon::Constellation,
                38.0,
                app.main_view == MainView::Map,
            )
            .on_hover_text("Constelación del proyecto  (Ctrl+Shift+M)")
            .clicked()
            {
                app.actions.push(Action::StartMap);
            }

            ui.with_layout(Layout::bottom_up(egui::Align::Center), |ui| {
                if w::icon_button(ui, &p, Icon::Info, 34.0, false)
                    .on_hover_text("Acerca de Vela · JMarc")
                    .clicked()
                {
                    app.show_about = true;
                }
                if w::icon_button(
                    ui,
                    &p,
                    Icon::Gear,
                    34.0,
                    app.main_view == MainView::Settings,
                )
                .on_hover_text("Ajustes  (Ctrl+,)")
                .clicked()
                {
                    app.main_view = MainView::Settings;
                }
                ui.add_space(2.0);
                let (dot, _) = ui.allocate_exact_size(Vec2::splat(6.0), Sense::hover());
                ui.painter()
                    .circle_filled(dot.center(), 1.8, p.accent.gamma_multiply(0.75));
            });
        });
}

pub fn status_bar(app: &mut VelaApp, ctx: &Context) {
    let p = app.palette;
    egui::TopBottomPanel::bottom("vela-status")
        .exact_height(26.0)
        .frame(
            egui::Frame::none()
                .fill(p.bg_panel)
                .inner_margin(Margin::symmetric(12.0, 0.0)),
        )
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                if app.git.repo {
                    let resp = ui
                        .horizontal(|ui| {
                            paint_icon(
                                ui.painter(),
                                Icon::GitBranch,
                                Rect::from_center_size(
                                    Pos2::new(ui.cursor().left() + 7.0, ui.cursor().center().y),
                                    Vec2::splat(12.0),
                                ),
                                p.text_muted,
                            );
                            ui.add_space(13.0);
                            ui.label(
                                RichText::new(truncate(&app.git.branch, 22))
                                    .size(10.0)
                                    .color(p.text_muted),
                            );
                        })
                        .response;
                    if resp.on_hover_text("Actualizar estado de git").clicked() {
                        app.actions.push(Action::GitRefresh);
                    }
                    if app.git.dirty_count() > 0 {
                        ui.label(
                            RichText::new(format!("±{}", app.git.dirty_count()))
                                .size(10.0)
                                .color(p.amber),
                        );
                    }
                } else if app.ws.is_open() {
                    let resp = ui.add(
                        egui::Label::new(
                            RichText::new("git: sin repositorio")
                                .size(9.5)
                                .color(p.text_faint),
                        )
                        .sense(Sense::click()),
                    );
                    if resp.clicked() {
                        app.actions.push(Action::GitInit);
                    }
                }
                ui.label(RichText::new("·").size(9.5).color(p.text_faint));
                if app.ws.scanning {
                    ui.label(RichText::new("indexando…").size(9.5).color(p.accent));
                } else if app.search.running {
                    ui.label(RichText::new("buscando…").size(9.5).color(p.accent));
                } else if app.console.running {
                    ui.label(RichText::new("proceso activo").size(9.5).color(p.amber));
                } else {
                    ui.label(
                        RichText::new(truncate(&app.status, 64))
                            .size(9.5)
                            .color(p.text_faint),
                    );
                }
                if let Some(sym) = app.cursor_symbol.clone() {
                    let n = app
                        .symbols
                        .as_ref()
                        .map(|i| i.usage_count(&sym))
                        .unwrap_or(0);
                    let has_def = app
                        .symbols
                        .as_ref()
                        .map(|i| !i.definitions(&sym).is_empty())
                        .unwrap_or(false);
                    if n > 1 || has_def {
                        let resp = ui.add(
                            egui::Label::new(
                                RichText::new(format!("{sym} · {n} usos"))
                                    .size(9.5)
                                    .color(p.accent),
                            )
                            .sense(Sense::click()),
                        );
                        if resp.on_hover_text("Ver referencias (Shift+F12)").clicked() {
                            app.actions.push(Action::FindReferences);
                        }
                    }
                }
                let errors = app.diagnostics.error_count();
                if errors > 0 {
                    let resp = ui.add(
                        egui::Label::new(
                            RichText::new(format!("{errors} error(es)"))
                                .size(9.5)
                                .color(p.red),
                        )
                        .sense(Sense::click()),
                    );
                    if resp.on_hover_text("Ver diagnóstico").clicked() {
                        app.actions.push(Action::FindReferences);
                    }
                }

                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{} · {}", settings::AUTHOR_SHORT, settings::CITY))
                            .size(9.0)
                            .color(p.text_faint),
                    );
                    ui.label(
                        RichText::new(format!("{:.0} fps", app.perf.fps))
                            .size(9.0)
                            .color(if app.perf.fps < 30.0 {
                                p.amber
                            } else {
                                p.text_faint
                            }),
                    );
                    ui.label(RichText::new("·").size(9.0).color(p.text_faint));
                    if let Some(t) = app.active_tab() {
                        let (line, col) = t.line_col();
                        ui.label(
                            RichText::new(format!("Ln {line}, Col {col}"))
                                .size(9.5)
                                .color(p.text_muted),
                        );
                        ui.label(RichText::new(t.lang.label()).size(9.5).color(p.text_faint));
                        ui.label(
                            RichText::new(format!("espacios: {}", app.settings.tab_size))
                                .size(9.0)
                                .color(p.text_faint),
                        );
                        if t.dirty {
                            ui.label(RichText::new("sin guardar").size(9.0).color(p.amber));
                        }
                    } else {
                        ui.label(RichText::new("sin archivo").size(9.5).color(p.text_faint));
                    }
                    if app.settings.ai.strict_local {
                        ui.label(RichText::new("IA local").size(9.0).color(p.green));
                    }
                });
            });
        });
}

pub fn main_area(app: &mut VelaApp, ctx: &Context) {
    let p = app.palette;
    match app.main_view {
        MainView::Settings => {
            egui::CentralPanel::default()
                .frame(egui::Frame::none().fill(p.bg))
                .show(ctx, |ui| {
                    settings_ui::settings_view(app, ui);
                });
        }
        MainView::Map => map_view(app, ctx),
        MainView::Editor => {
            egui::TopBottomPanel::top("vela-tabs")
                .exact_height(37.0)
                .frame(
                    egui::Frame::none()
                        .fill(p.bg_panel)
                        .inner_margin(Margin::symmetric(8.0, 0.0)),
                )
                .show(ctx, |ui| tab_strip(app, ui));
            egui::TopBottomPanel::top("vela-crumbs")
                .exact_height(29.0)
                .frame(
                    egui::Frame::none()
                        .fill(p.editor_bg)
                        .inner_margin(Margin::symmetric(12.0, 0.0)),
                )
                .show(ctx, |ui| crumbs(app, ui));
            egui::CentralPanel::default()
                .frame(egui::Frame::none().fill(p.editor_bg))
                .show(ctx, |ui| {
                    if app.tabs.is_empty() {
                        welcome(app, ui);
                    } else {
                        app.active = app.active.min(app.tabs.len() - 1);
                        let split = app
                            .split_tab
                            .filter(|i| *i < app.tabs.len() && *i != app.active);
                        app.split_tab = split;
                        if let Some(other) = split {
                            let active = app.active;
                            let (left, right) = if app.split_focus {
                                (other, active)
                            } else {
                                (active, other)
                            };
                            let left_focus = !app.split_focus;
                            let right_focus = app.split_focus;
                            let mut click_left = false;
                            let mut click_right = false;
                            let total_w = ui.available_width();
                            let total_h = ui.available_height();
                            let gap = 1.0;
                            let pane_w = ((total_w - gap) / 2.0).max(180.0);
                            ui.horizontal_top(|ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;
                                ui.allocate_ui_with_layout(
                                    Vec2::new(pane_w, total_h),
                                    Layout::top_down(egui::Align::Min),
                                    |ui| {
                                        click_left = editor_pane(app, ui, left, left_focus);
                                    },
                                );
                                let (sep, _) =
                                    ui.allocate_exact_size(Vec2::new(gap, total_h), Sense::hover());
                                ui.painter().rect_filled(sep, 0.0, app.palette.line_soft);
                                ui.allocate_ui_with_layout(
                                    Vec2::new(pane_w, total_h),
                                    Layout::top_down(egui::Align::Min),
                                    |ui| {
                                        click_right = editor_pane(app, ui, right, right_focus);
                                    },
                                );
                            });
                            if click_left && app.split_focus {
                                app.focus_pane(false);
                            } else if click_right && !app.split_focus {
                                app.focus_pane(true);
                            }
                        } else {
                            editor_pane(app, ui, app.active, true);
                        }
                    }
                });
        }
    }
}

/// Dibuja una pestaña en un panel del editor (izquierdo o dividido).
/// Devuelve `true` si el usuario hizo clic dentro para darle el foco.
fn editor_pane(app: &mut VelaApp, ui: &mut Ui, idx: usize, focused: bool) -> bool {
    let p = app.palette;
    let Some(rel) = app.tabs.get(idx).map(|t| t.rel.clone()) else {
        return false;
    };
    let (head_rect, head_resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::click());
    ui.painter().rect_filled(head_rect, 0.0, p.bg_panel);
    if focused {
        ui.painter().line_segment(
            [
                Pos2::new(head_rect.left() + 8.0, head_rect.bottom() - 1.0),
                Pos2::new(head_rect.right() - 8.0, head_rect.bottom() - 1.0),
            ],
            Stroke::new(1.5_f32, p.accent),
        );
    }
    paint_icon(
        ui.painter(),
        Icon::File,
        Rect::from_center_size(
            Pos2::new(head_rect.left() + 14.0, head_rect.center().y),
            Vec2::splat(11.0),
        ),
        if focused { p.accent } else { p.text_faint },
    );
    ui.painter().text(
        Pos2::new(head_rect.left() + 24.0, head_rect.center().y),
        Align2::LEFT_CENTER,
        truncate(&rel, 48),
        FontId::proportional(10.5),
        if focused { p.text } else { p.text_muted },
    );
    if focused {
        ui.painter().text(
            Pos2::new(head_rect.right() - 10.0, head_rect.center().y),
            Align2::RIGHT_CENTER,
            "foco",
            FontId::proportional(9.0),
            p.accent,
        );
    }
    let mut focus_clicked = head_resp.clicked();

    let budget = app.perf.budget_bytes();
    let tab_id = app.tabs[idx].id;
    let breakpoints = app.debugger.breakpoints_for(&rel);
    let debug_line =
        if app.debugger.active && app.debugger.current_file == rel && app.debugger.current_line > 0
        {
            Some(app.debugger.current_line)
        } else {
            None
        };
    let out = {
        let tab = &mut app.tabs[idx];
        let st = if focused {
            &mut app.editor
        } else {
            &mut app.split_editor
        };
        editor::show(
            ui,
            tab,
            &app.palette,
            &app.settings,
            st,
            budget,
            &breakpoints,
            debug_line,
        )
    };
    if out.response.clicked() {
        focus_clicked = true;
    }
    if out.changed {
        app.session_dirty = true;
    }
    if focused {
        if out.changed || app.symbols_tab != tab_id {
            app.refresh_symbols();
        } else {
            app.cursor_symbol = app.current_symbol();
        }
        if out.goto_request {
            app.goto_definition();
        }
    }
    if let Some(line) = out.toggle_breakpoint {
        app.toggle_breakpoint_for(&rel, line);
    }
    focus_clicked
}

fn tab_strip(app: &mut VelaApp, ui: &mut Ui) {
    let p = app.palette;
    let mut clicked: Option<usize> = None;
    let mut close: Option<usize> = None;
    let mut menu: Option<Action> = None;
    let tabs: Vec<(usize, String, String, bool)> = app
        .tabs
        .iter()
        .enumerate()
        .map(|(i, t)| (i, t.rel.clone(), t.name.clone(), t.dirty))
        .collect();
    let active = app.active;

    ScrollArea::horizontal()
        .id_salt("vela-tab-scroll")
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.with_layout(Layout::left_to_right(egui::Align::Center), |ui| {
                for (i, rel, name, dirty) in &tabs {
                    let font = FontId::proportional(11.0);
                    let galley = ui.painter().layout_no_wrap(
                        name.clone(),
                        font.clone(),
                        if *i == active { p.text } else { p.text_muted },
                    );
                    let width = (galley.size().x + 42.0).clamp(74.0, 190.0);
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::new(width, 28.0), Sense::click());
                    if *i == active {
                        ui.painter()
                            .rect_filled(rect, Rounding::same(7.0), p.bg_elev);
                        ui.painter().rect_stroke(
                            rect,
                            Rounding::same(7.0),
                            Stroke::new(1.0_f32, p.line_soft),
                        );
                        ui.painter().line_segment(
                            [
                                Pos2::new(rect.left() + 8.0, rect.bottom() - 1.0),
                                Pos2::new(rect.right() - 8.0, rect.bottom() - 1.0),
                            ],
                            Stroke::new(1.5_f32, p.accent),
                        );
                    } else if resp.hovered() {
                        ui.painter()
                            .rect_filled(rect, Rounding::same(7.0), p.bg_hover);
                    }
                    paint_icon(
                        ui.painter(),
                        Icon::File,
                        Rect::from_center_size(
                            Pos2::new(rect.left() + 12.0, rect.center().y),
                            Vec2::splat(11.0),
                        ),
                        p.text_faint,
                    );
                    ui.painter().text(
                        Pos2::new(rect.left() + 22.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        truncate(name, 18),
                        font,
                        if *i == active { p.text } else { p.text_muted },
                    );
                    if *dirty {
                        ui.painter().circle_filled(
                            Pos2::new(rect.right() - 25.0, rect.center().y),
                            2.6,
                            p.amber,
                        );
                    }
                    let x_rect = Rect::from_center_size(
                        Pos2::new(rect.right() - 12.0, rect.center().y),
                        Vec2::splat(15.0),
                    );
                    let x_resp = ui.interact(x_rect, resp.id.with("close"), Sense::click());
                    if x_resp.hovered() {
                        ui.painter().circle_filled(x_rect.center(), 7.0, p.bg_hover);
                    }
                    paint_icon(
                        ui.painter(),
                        Icon::Close,
                        x_rect.shrink(3.0),
                        if x_resp.hovered() {
                            p.text
                        } else {
                            p.text_faint
                        },
                    );
                    if x_resp.clicked() {
                        close = Some(*i);
                    } else if resp.clicked() {
                        clicked = Some(*i);
                    }
                    resp.context_menu(|ui| {
                        if ui.button("Cerrar").clicked() {
                            menu = Some(Action::CloseTab(*i));
                            ui.close_menu();
                        }
                        if ui.button("Guardar").clicked() {
                            menu = Some(Action::SaveTab(*i));
                            ui.close_menu();
                        }
                        if ui.button("Recargar desde disco").clicked() {
                            menu = Some(Action::ReloadTab(*i));
                            ui.close_menu();
                        }
                        if ui.button("Copiar ruta").clicked() {
                            ui.ctx().copy_text(rel.clone());
                            ui.close_menu();
                        }
                    });
                }
                let (plus_rect, plus_resp) =
                    ui.allocate_exact_size(Vec2::new(26.0, 26.0), Sense::click());
                if plus_resp.hovered() {
                    ui.painter()
                        .rect_filled(plus_rect, Rounding::same(6.0), p.bg_hover);
                }
                paint_icon(
                    ui.painter(),
                    Icon::Plus,
                    plus_rect.shrink(7.0),
                    if plus_resp.hovered() {
                        p.text
                    } else {
                        p.text_faint
                    },
                );
                if plus_resp.clicked() {
                    let dir = app
                        .active_tab()
                        .and_then(|t| t.rel.rsplit_once('/').map(|(d, _)| d.to_string()))
                        .unwrap_or_default();
                    menu = Some(Action::NewFile(dir));
                }
                let (split_rect, split_resp) =
                    ui.allocate_exact_size(Vec2::new(26.0, 26.0), Sense::click());
                if split_resp.hovered() {
                    ui.painter()
                        .rect_filled(split_rect, Rounding::same(6.0), p.bg_hover);
                }
                paint_icon(
                    ui.painter(),
                    Icon::Layout,
                    split_rect.shrink(7.0),
                    if app.split_tab.is_some() || split_resp.hovered() {
                        p.accent
                    } else {
                        p.text_faint
                    },
                );
                if split_resp
                    .on_hover_text("Dividir / unir editor (Ctrl+Alt+S)")
                    .clicked()
                {
                    app.toggle_split();
                }
            });
        });

    if let Some(i) = clicked {
        app.activate_tab(i);
    }
    if let Some(i) = close {
        app.actions.push(Action::CloseTab(i));
    }
    if let Some(a) = menu {
        app.actions.push(a);
    }
}

fn crumbs(app: &mut VelaApp, ui: &mut Ui) {
    let p = app.palette;
    if app.active_tab().is_none() {
        // Sin archivo abierto: una barra informativa, no botones que no hacen nada.
        // (Antes se dibujaban los iconos de guardar/cerrar y parecía una pestaña
        // con controles de ventana.)
        ui.horizontal_centered(|ui| {
            ui.label(RichText::new("Inicio").size(11.0).color(p.text_muted));
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new("Ctrl+P archivos · Ctrl+Shift+P comandos · Ctrl+, ajustes")
                        .size(9.5)
                        .color(p.text_faint),
                );
            });
        });
        return;
    }

    ui.horizontal_centered(|ui| {
        if let Some(tab) = app.active_tab() {
            editor::breadcrumb(ui, &p, &tab.rel, tab.lang);
            if tab.huge {
                ui.add_space(6.0);
                w::badge(
                    ui,
                    &p,
                    "archivo grande · resaltado mínimo",
                    p.amber,
                    p.bg_input,
                );
            }
            if app.settings.wrap {
                ui.add_space(6.0);
                w::badge(ui, &p, "ajuste de línea", p.text_faint, p.bg_input);
            }
        }
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if w::icon_button(ui, &p, Icon::Close, 22.0, false)
                .on_hover_text("Cerrar pestaña (Ctrl+W)")
                .clicked()
                && !app.tabs.is_empty()
            {
                app.actions.push(Action::CloseTab(app.active));
            }
            if w::icon_button(ui, &p, Icon::Refresh, 22.0, false)
                .on_hover_text("Recargar desde disco")
                .clicked()
                && !app.tabs.is_empty()
            {
                app.actions.push(Action::ReloadTab(app.active));
            }
            if w::icon_button(ui, &p, Icon::Search, 22.0, false)
                .on_hover_text("Buscar en el archivo (Ctrl+F)")
                .clicked()
            {
                app.editor.open_find();
            }
            if w::icon_button(ui, &p, Icon::Save, 22.0, false)
                .on_hover_text("Guardar (Ctrl+S)")
                .clicked()
                && !app.tabs.is_empty()
            {
                app.actions.push(Action::SaveTab(app.active));
            }
        });
    });
}

fn welcome(app: &mut VelaApp, ui: &mut Ui) {
    let p = app.palette;
    let full = ui.max_rect();
    let painter = ui.painter();
    let glow_center = Pos2::new(full.center().x, full.top() + 160.0);
    for i in (1..=6).rev() {
        let r = 40.0 * i as f32;
        painter.circle_filled(glow_center, r, p.accent.gamma_multiply(0.008 * i as f32));
    }

    let mut open = false;
    let mut map = false;
    let mut adjust = false;
    let mut recent: Option<String> = None;

    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(54.0);
            ui.vertical_centered(|ui| {
                let (logo_rect, _) = ui.allocate_exact_size(Vec2::splat(76.0), Sense::hover());
                w::logo(ui.painter(), logo_rect.shrink(8.0), &p);
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Navega tu código.")
                        .size(26.0)
                        .strong()
                        .color(p.text),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "IDE nativo, local-first y sin telemetría. Un ejecutable, tu máquina, tus reglas.",
                    )
                    .size(12.0)
                    .color(p.text_muted),
                );
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.add_space((ui.available_width() - 390.0).max(0.0) / 2.0);
                    if w::primary_button(ui, &p, "Abrir carpeta").clicked() {
                        open = true;
                    }
                    if w::ghost_button(ui, &p, "Ver constelación").clicked() {
                        map = true;
                    }
                    if w::ghost_button(ui, &p, "Ajustes").clicked() {
                        adjust = true;
                    }
                });
                ui.add_space(18.0);

                ui.horizontal(|ui| {
                    ui.add_space((ui.available_width() - 660.0).max(0.0) / 2.0);
                    for (icon, title, body) in [
                        (
                            Icon::Constellation,
                            "Constelación",
                            "Mapa vivo de archivos e imports.",
                        ),
                        (
                            Icon::Shield,
                            "Marea",
                            "Registro de cada byte que sale.",
                        ),
                        (
                            Icon::Bolt,
                            "Gobernador",
                            "Brisa, Marea o Tormenta según tu PC.",
                        ),
                        (
                            Icon::Plug,
                            "Plugins",
                            "Procesos aislados, sin tienda.",
                        ),
                    ] {
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::new(158.0, 70.0), Sense::hover());
                        ui.painter()
                            .rect_filled(rect, Rounding::same(theme::R_MD), p.bg_panel);
                        ui.painter().rect_stroke(
                            rect,
                            Rounding::same(theme::R_MD),
                            Stroke::new(1.0_f32, p.line_soft),
                        );
                        paint_icon(
                            ui.painter(),
                            icon,
                            Rect::from_min_size(
                                Pos2::new(rect.left() + 12.0, rect.top() + 12.0),
                                Vec2::splat(15.0),
                            ),
                            p.accent,
                        );
                        ui.painter().text(
                            Pos2::new(rect.left() + 12.0, rect.top() + 37.0),
                            Align2::LEFT_CENTER,
                            title,
                            FontId::proportional(11.5),
                            p.text,
                        );
                        ui.painter().text(
                            Pos2::new(rect.left() + 12.0, rect.top() + 53.0),
                            Align2::LEFT_CENTER,
                            body,
                            FontId::proportional(9.0),
                            p.text_faint,
                        );
                    }
                });

                ui.add_space(22.0);
                if !app.settings.recent.is_empty() {
                    ui.label(
                        RichText::new("RECIENTES")
                            .size(9.0)
                            .strong()
                            .color(p.text_faint),
                    );
                    ui.add_space(4.0);
                    let mut recs = Vec::new();
                    for r in app.settings.recent.iter().take(4) {
                        let (rect, resp) = ui.allocate_exact_size(
                            Vec2::new(420.0, 26.0),
                            Sense::click(),
                        );
                        if resp.hovered() {
                            ui.painter()
                                .rect_filled(rect, Rounding::same(6.0), p.bg_hover);
                        }
                        ui.painter().text(
                            Pos2::new(rect.left() + 10.0, rect.center().y),
                            Align2::LEFT_CENTER,
                            &r.name,
                            FontId::proportional(11.0),
                            p.text,
                        );
                        ui.painter().text(
                            Pos2::new(rect.right() - 10.0, rect.center().y),
                            Align2::RIGHT_CENTER,
                            truncate(&r.path, 46),
                            FontId::monospace(9.0),
                            p.text_faint,
                        );
                        if resp.clicked() {
                            recs.push(r.path.clone());
                        }
                    }
                    if let Some(path) = recs.into_iter().next() {
                        recent = Some(path);
                    }
                }
            });
            ui.add_space(26.0);
            ui.vertical_centered(|ui| {
                let link = ui.add(
                    egui::Label::new(
                        RichText::new(format!(
                            "Hecho por {} · {} · MIT",
                            settings::AUTHOR,
                            settings::CITY
                        ))
                        .size(9.5)
                        .color(p.text_faint),
                    )
                    .sense(Sense::click()),
                );
                if link.clicked() {
                    settings::open_external(LINK);
                }
            });
            ui.add_space(20.0);
        });

    if open {
        app.actions.push(Action::OpenWorkspaceDialog);
    }
    if map {
        app.actions.push(Action::StartMap);
    }
    if adjust {
        app.main_view = MainView::Settings;
    }
    if let Some(path) = recent {
        app.actions
            .push(Action::OpenWorkspace(std::path::PathBuf::from(path)));
    }
}

fn map_view(app: &mut VelaApp, ctx: &Context) {
    let p = app.palette;
    egui::TopBottomPanel::top("vela-map-head")
        .exact_height(44.0)
        .frame(
            egui::Frame::none()
                .fill(p.bg_panel)
                .inner_margin(Margin::symmetric(12.0, 0.0)),
        )
        .show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                let (back_rect, back_resp) =
                    ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                if back_resp.hovered() {
                    ui.painter()
                        .rect_filled(back_rect, Rounding::same(theme::R_MD), p.bg_hover);
                }
                let bc = back_rect.center();
                let bstroke = Stroke::new(
                    1.6_f32,
                    if back_resp.hovered() {
                        p.text
                    } else {
                        p.text_muted
                    },
                );
                ui.painter().line_segment(
                    [
                        Pos2::new(bc.x + 2.0, bc.y - 5.0),
                        Pos2::new(bc.x - 3.0, bc.y),
                    ],
                    bstroke,
                );
                ui.painter().line_segment(
                    [
                        Pos2::new(bc.x - 3.0, bc.y),
                        Pos2::new(bc.x + 2.0, bc.y + 5.0),
                    ],
                    bstroke,
                );
                if back_resp.on_hover_text("Volver al editor").clicked() {
                    app.main_view = MainView::Editor;
                }
                ui.label(
                    RichText::new("Constelación")
                        .size(13.0)
                        .strong()
                        .color(p.text),
                );
                ui.label(
                    RichText::new(format!(
                        "{} nodos · {} conexiones · {} ms",
                        app.map.nodes.len(),
                        app.map.edges.len(),
                        app.map.last_ms
                    ))
                    .size(9.5)
                    .color(p.text_faint),
                );
                ui.add_space(8.0);
                let exts = app.map.ext_counts();
                let current = app.map.filter.clone();
                for (ext, count) in exts.iter().take(6) {
                    let label = format!("{ext} {count}");
                    if w::chip(ui, &p, &label, current.as_deref() == Some(ext.as_str())).clicked() {
                        app.map.filter = if current.as_deref() == Some(ext.as_str()) {
                            None
                        } else {
                            Some(ext.clone())
                        };
                    }
                }
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if w::ghost_button(ui, &p, "Recentrar").clicked() {
                        app.map.zoom = 1.0;
                        app.map.pan = Vec2::ZERO;
                    }
                    if w::ghost_button(ui, &p, "Reconstruir").clicked() {
                        app.map.invalidate();
                        app.actions.push(Action::StartMap);
                    }
                    ui.label(
                        RichText::new("arrastra para mover · rueda para acercar · clic abre")
                            .size(9.0)
                            .color(p.text_faint),
                    );
                });
            });
        });
    egui::CentralPanel::default()
        .frame(egui::Frame::none().fill(p.editor_bg))
        .show(ctx, |ui| {
            if !app.perf.allow_map() {
                ui.label(
                    RichText::new(
                        "Modo Brisa: el mapa se limita para no consumir recursos. Cambia a Marea o Tormenta para verlo completo.",
                    )
                    .size(10.5)
                    .color(p.text_faint),
                );
            }
            let clicked = crate::constellation::paint(
                ui,
                &mut app.map,
                &p,
                app.settings.font_size,
                true,
            );
            if let Some(rel) = clicked {
                app.actions.push(Action::OpenFile(rel, None));
                app.main_view = MainView::Editor;
            }
        });
}

fn icon_turn_left(ui: &mut Ui, p: &Palette) {
    let _ = p;
    let _ = ui;
}

pub fn overlays(app: &mut VelaApp, ctx: &Context) {
    palette_overlay(app, ctx);
    modal_overlay(app, ctx);
    about_overlay(app, ctx);
    toasts_overlay(app, ctx);
}

fn dim(ctx: &Context, id: &str) -> bool {
    let mut clicked = false;
    egui::Area::new(egui::Id::new(("vela-dim", id)))
        .fixed_pos(Pos2::ZERO)
        .order(Order::Foreground)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(ctx.screen_rect().size(), Sense::click());
            ui.painter()
                .rect_filled(rect, Rounding::ZERO, Color32::from_black_alpha(130));
            if resp.clicked() {
                clicked = true;
            }
        });
    clicked
}

fn palette_overlay(app: &mut VelaApp, ctx: &Context) {
    if !app.palette_ui.open {
        return;
    }
    let p = app.palette;
    if dim(ctx, "palette") {
        app.palette_ui.open = false;
        return;
    }

    let mode = app.palette_ui.mode;
    let hint = match mode {
        PaletteMode::Files => "Buscar archivo por nombre…",
        PaletteMode::Commands => "Escribe un comando…",
        PaletteMode::Goto => "Número de línea…",
        PaletteMode::Complete => "Completar identificador del archivo…",
    };
    let mut chosen: Option<String> = None;
    let mut close = false;

    egui::Area::new(egui::Id::new("vela-palette"))
        .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 92.0))
        .order(Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(p.bg_elev)
                .stroke(Stroke::new(1.0_f32, p.line))
                .rounding(Rounding::same(theme::R_LG))
                .shadow(egui::epaint::Shadow {
                    offset: Vec2::new(0.0, 18.0),
                    blur: 48.0,
                    spread: 0.0,
                    color: Color32::from_black_alpha(160),
                })
                .inner_margin(Margin::symmetric(10.0, 9.0))
                .show(ui, |ui| {
                    ui.set_width(630.0);
                    ui.horizontal(|ui| {
                        paint_icon(
                            ui.painter(),
                            if mode == PaletteMode::Goto {
                                Icon::ArrowUpRight
                            } else if mode == PaletteMode::Files {
                                Icon::File
                            } else {
                                Icon::Spark
                            },
                            Rect::from_center_size(
                                Pos2::new(ui.cursor().left() + 9.0, ui.cursor().center().y),
                                Vec2::splat(15.0),
                            ),
                            p.accent,
                        );
                        ui.add_space(18.0);
                        let resp = ui.add(
                            TextEdit::singleline(&mut app.palette_ui.query)
                                .hint_text(hint)
                                .desired_width(f32::INFINITY)
                                .font(FontId::proportional(13.5)),
                        );
                        if app.palette_ui.just_opened {
                            resp.request_focus();
                            app.palette_ui.just_opened = false;
                        }
                    });
                    ui.add_space(7.0);
                    w::separator(ui, &p);
                    ui.add_space(3.0);

                    let mut filtered: Vec<(usize, i32)> = Vec::new();
                    if mode != PaletteMode::Goto {
                        for (i, item) in app.palette_ui.items.iter().enumerate() {
                            // El propio prefijo recién escrito no es un candidato útil.
                            if mode == PaletteMode::Complete
                                && item.title.eq_ignore_ascii_case(app.palette_ui.query.trim())
                            {
                                continue;
                            }
                            let hay = if mode == PaletteMode::Complete {
                                // Completado: solo el identificador; las pistas son metadatos.
                                item.title.clone()
                            } else {
                                format!("{} {}", item.title, item.hint)
                            };
                            if let Some(score) = fuzzy(&app.palette_ui.query, &hay) {
                                filtered.push((i, score));
                            }
                        }
                        if !app.palette_ui.query.trim().is_empty() {
                            filtered.sort_by_key(|x| std::cmp::Reverse(x.1));
                        }
                    }
                    if app.palette_ui.selected >= filtered.len() {
                        app.palette_ui.selected = filtered.len().saturating_sub(1);
                    }

                    if mode == PaletteMode::Goto {
                        ui.add_space(6.0);
                        let line = app.palette_ui.query.trim();
                        let valid = line.parse::<usize>().is_ok();
                        ui.label(
                            RichText::new(if valid {
                                format!("Ir a la línea {line}")
                            } else {
                                "Escribe un número de línea".to_string()
                            })
                            .size(12.0)
                            .color(if valid {
                                p.text
                            } else {
                                p.text_faint
                            }),
                        );
                        ui.add_space(4.0);
                        if valid && ui.input(|i| i.key_pressed(Key::Enter)) {
                            if let Some(tab) = app.active_tab() {
                                let n = line.parse::<usize>().unwrap_or(1);
                                app.editor.pending_goto =
                                    Some(editor::offset_of_line(&tab.buffer, n));
                                close = true;
                            }
                        }
                    } else {
                        ScrollArea::vertical()
                            .id_salt("palette-list")
                            .max_height(360.0)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                for (n, (idx, _score)) in filtered.iter().take(80).enumerate() {
                                    let item = &app.palette_ui.items[*idx];
                                    let (rect, resp) = ui.allocate_exact_size(
                                        Vec2::new(ui.available_width(), 31.0),
                                        Sense::click(),
                                    );
                                    if n == app.palette_ui.selected {
                                        ui.painter().rect_filled(
                                            rect,
                                            Rounding::same(theme::R_SM),
                                            p.sel,
                                        );
                                    } else if resp.hovered() {
                                        ui.painter().rect_filled(
                                            rect,
                                            Rounding::same(theme::R_SM),
                                            p.bg_hover,
                                        );
                                    }
                                    paint_icon(
                                        ui.painter(),
                                        item.icon,
                                        Rect::from_center_size(
                                            Pos2::new(rect.left() + 14.0, rect.center().y),
                                            Vec2::splat(14.0),
                                        ),
                                        if n == app.palette_ui.selected {
                                            p.accent
                                        } else {
                                            p.text_faint
                                        },
                                    );
                                    ui.painter().text(
                                        Pos2::new(rect.left() + 28.0, rect.center().y),
                                        Align2::LEFT_CENTER,
                                        &item.title,
                                        FontId::proportional(12.0),
                                        p.text,
                                    );
                                    if !item.hint.is_empty() {
                                        ui.painter().text(
                                            Pos2::new(rect.right() - 10.0, rect.center().y),
                                            Align2::RIGHT_CENTER,
                                            truncate(&item.hint, 52),
                                            FontId::monospace(9.0),
                                            p.text_faint,
                                        );
                                    }
                                    if resp.clicked() {
                                        chosen = Some(item.id.clone());
                                    }
                                    if resp.hovered() {
                                        app.palette_ui.selected = n;
                                    }
                                }
                            });
                        let down = ui.input(|i| i.key_pressed(Key::ArrowDown));
                        let up = ui.input(|i| i.key_pressed(Key::ArrowUp));
                        let enter = ui.input(|i| i.key_pressed(Key::Enter));
                        if down && !filtered.is_empty() {
                            app.palette_ui.selected =
                                (app.palette_ui.selected + 1) % filtered.len();
                        }
                        if up && !filtered.is_empty() {
                            app.palette_ui.selected = if app.palette_ui.selected == 0 {
                                filtered.len() - 1
                            } else {
                                app.palette_ui.selected - 1
                            };
                        }
                        if enter {
                            if let Some((idx, _)) = filtered.get(app.palette_ui.selected) {
                                chosen = Some(app.palette_ui.items[*idx].id.clone());
                            }
                        }
                        ui.add_space(3.0);
                        w::separator(ui, &p);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "↑↓ navegar  ·  {}  ·  Esc cerrar",
                                    if mode == PaletteMode::Complete {
                                        "Enter insertar"
                                    } else {
                                        "Enter abrir"
                                    }
                                ))
                                .size(9.0)
                                .color(p.text_faint),
                            );
                            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(
                                    RichText::new(match mode {
                                        PaletteMode::Files => "archivos",
                                        PaletteMode::Commands => "comandos",
                                        PaletteMode::Goto => "ir a línea",
                                        PaletteMode::Complete => "completar",
                                    })
                                    .size(9.0)
                                    .color(p.text_faint),
                                );
                            });
                        });
                    }
                });
        });

    if let Some(id) = chosen {
        app.palette_ui.open = false;
        app.run_command(&id, ctx);
    } else if close {
        app.palette_ui.open = false;
    }
}

enum ModalOutcome {
    None,
    Close,
    CreateFile(String),
    CreateFolder(String),
    Rename(String, String),
    RenameSymbol(String, String),
    Delete(String),
    CloseTab(usize, bool),
    Trust(usize),
    Apply(PendingPatch),
    Quit(bool),
}

fn modal_overlay(app: &mut VelaApp, ctx: &Context) {
    if app.modal.is_none() {
        return;
    }
    let p = app.palette;
    if dim(ctx, "modal") {
        app.modal = None;
        return;
    }

    let mut outcome = ModalOutcome::None;
    let mut can_close = true;

    egui::Area::new(egui::Id::new("vela-modal"))
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .order(Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(p.bg_elev)
                .stroke(Stroke::new(1.0_f32, p.line))
                .rounding(Rounding::same(theme::R_LG))
                .shadow(egui::epaint::Shadow {
                    offset: Vec2::new(0.0, 20.0),
                    blur: 50.0,
                    spread: 0.0,
                    color: Color32::from_black_alpha(170),
                })
                .inner_margin(Margin::symmetric(18.0, 16.0))
                .show(ui, |ui| {
                    ui.set_width(460.0);
                    match app.modal.as_mut().unwrap() {
                        Modal::NewFile { dir, name } => {
                            modal_title(ui, &p, "Nuevo archivo");
                            sub(ui, &p, if dir.is_empty() { "en la raíz del proyecto" } else { dir });
                            let resp = ui.add(
                                TextEdit::singleline(name)
                                    .hint_text("ruta/nombre.rs")
                                    .desired_width(f32::INFINITY)
                                    .font(FontId::monospace(12.0)),
                            );
                            resp.request_focus();
                            ui.add_space(10.0);
                            match modal_buttons(ui, &p, "Crear") {
                                Some(true) => {
                                    let rel = if dir.is_empty() {
                                        name.trim().to_string()
                                    } else {
                                        format!("{}/{}", dir.trim_end_matches('/'), name.trim())
                                    };
                                    if !rel.is_empty() {
                                        outcome = ModalOutcome::CreateFile(rel);
                                    }
                                }
                                Some(false) => outcome = ModalOutcome::Close,
                                None => {}
                            }
                        }
                        Modal::NewFolder { dir, name } => {
                            modal_title(ui, &p, "Nueva carpeta");
                            sub(ui, &p, if dir.is_empty() { "en la raíz del proyecto" } else { dir });
                            let resp = ui.add(
                                TextEdit::singleline(name)
                                    .hint_text("nombre")
                                    .desired_width(f32::INFINITY)
                                    .font(FontId::proportional(12.0)),
                            );
                            resp.request_focus();
                            ui.add_space(10.0);
                            match modal_buttons(ui, &p, "Crear") {
                                Some(true) => {
                                    let rel = if dir.is_empty() {
                                        name.trim().to_string()
                                    } else {
                                        format!("{}/{}", dir.trim_end_matches('/'), name.trim())
                                    };
                                    if !rel.is_empty() {
                                        outcome = ModalOutcome::CreateFolder(rel);
                                    }
                                }
                                Some(false) => outcome = ModalOutcome::Close,
                                None => {}
                            }
                        }
                        Modal::Rename { rel, name } => {
                            modal_title(ui, &p, "Renombrar");
                            sub(ui, &p, rel);
                            let resp = ui.add(
                                TextEdit::singleline(name)
                                    .hint_text("nuevo nombre")
                                    .desired_width(f32::INFINITY)
                                    .font(FontId::proportional(12.0)),
                            );
                            resp.request_focus();
                            ui.add_space(10.0);
                            match modal_buttons(ui, &p, "Renombrar") {
                                Some(true) => {
                                    let parent = rel
                                        .rsplit_once('/')
                                        .map(|(d, _)| format!("{d}/"))
                                        .unwrap_or_default();
                                    let to = format!("{parent}{}", name.trim());
                                    if !name.trim().is_empty() && to != *rel {
                                        outcome = ModalOutcome::Rename(rel.clone(), to);
                                    }
                                }
                                Some(false) => outcome = ModalOutcome::Close,
                                None => {}
                            }
                        }
                        Modal::RenameSymbol { from, to, count } => {
                            modal_title(ui, &p, "Renombrar símbolo");
                            sub(ui, &p, &format!("{from} · {count} uso(s) en este archivo"));
                            let resp = ui.add(
                                TextEdit::singleline(to)
                                    .hint_text("nuevo nombre")
                                    .desired_width(f32::INFINITY)
                                    .font(FontId::monospace(12.0)),
                            );
                            resp.request_focus();
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(
                                    "Se reemplazarán todas las apariciones del identificador en el archivo abierto.",
                                )
                                .size(9.5)
                                .color(p.text_faint),
                            );
                            ui.add_space(10.0);
                            match modal_buttons(ui, &p, "Renombrar") {
                                Some(true) => {
                                    let new_name = to.trim().to_string();
                                    if !new_name.is_empty() && new_name != *from {
                                        outcome =
                                            ModalOutcome::RenameSymbol(from.clone(), new_name);
                                    }
                                }
                                Some(false) => outcome = ModalOutcome::Close,
                                None => {}
                            }
                        }
                        Modal::Delete { path, is_dir } => {
                            modal_title(ui, &p, "Eliminar");
                            sub(ui, &p, path);
                            ui.label(
                                RichText::new(if *is_dir {
                                    "Se eliminará la carpeta y todo su contenido. Esta acción no se puede deshacer."
                                } else {
                                    "Se eliminará el archivo. Esta acción no se puede deshacer."
                                })
                                .size(11.0)
                                .color(p.text_muted),
                            );
                            ui.add_space(12.0);
                            match modal_buttons_danger(ui, &p, "Eliminar") {
                                Some(true) => outcome = ModalOutcome::Delete(path.clone()),
                                Some(false) => outcome = ModalOutcome::Close,
                                None => {}
                            }
                        }
                        Modal::CloseTab(i) => {
                            let name = app
                                .tabs
                                .get(*i)
                                .map(|t| t.name.clone())
                                .unwrap_or_else(|| "archivo".into());
                            modal_title(ui, &p, "Cambios sin guardar");
                            sub(ui, &p, &name);
                            ui.label(
                                RichText::new("Este archivo tiene cambios que aún no están en disco.")
                                    .size(11.0)
                                    .color(p.text_muted),
                            );
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                if w::primary_button(ui, &p, "Guardar y cerrar").clicked() {
                                    outcome = ModalOutcome::CloseTab(*i, true);
                                }
                                if w::ghost_button(ui, &p, "Descartar").clicked() {
                                    outcome = ModalOutcome::CloseTab(*i, false);
                                }
                                if ui.button("Cancelar").clicked() {
                                    outcome = ModalOutcome::None;
                                    can_close = true;
                                }
                            });
                        }
                        Modal::TrustPlugin(i) => {
                            if let Some(d) = app.plugins.discovered.get(*i) {
                                modal_title(ui, &p, "Autorizar plugin");
                                sub(ui, &p, &format!("{}  ·  v{}", d.manifest.name, d.manifest.version));
                                ui.label(
                                    RichText::new(&d.manifest.description)
                                        .size(10.5)
                                        .color(p.text_muted),
                                );
                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new("Permisos solicitados")
                                        .size(9.0)
                                        .strong()
                                        .color(p.text_faint),
                                );
                                if d.manifest.permissions.is_empty() {
                                    ui.label(
                                        RichText::new("ninguno")
                                            .size(10.5)
                                            .color(p.text_muted),
                                    );
                                }
                                for perm in &d.manifest.permissions {
                                    ui.label(
                                        RichText::new(format!(
                                            "· {} — {}",
                                            perm,
                                            permission_text(perm)
                                        ))
                                        .size(10.0)
                                        .color(p.text_muted),
                                    );
                                }
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Se ejecutará como proceso: {} {}",
                                        d.manifest.command,
                                        d.manifest.args.join(" ")
                                    ))
                                    .monospace()
                                    .size(9.5)
                                    .color(p.text_faint),
                                );
                                ui.label(
                                    RichText::new(
                                        "El plugin no recibe acceso al código fuente de Vela. Puedes revocar la confianza en Ajustes.",
                                    )
                                    .size(9.5)
                                    .color(p.text_faint),
                                );
                                ui.add_space(12.0);
                                ui.horizontal(|ui| {
                                    if w::primary_button(ui, &p, "Autorizar").clicked() {
                                        outcome = ModalOutcome::Trust(*i);
                                    }
                                    if w::ghost_button(ui, &p, "Cancelar").clicked() {
                                        outcome = ModalOutcome::Close;
                                    }
                                });
                            } else {
                                outcome = ModalOutcome::Close;
                            }
                        }
                        Modal::Patch(patch) => {
                            modal_title(ui, &p, "Propuesta de cambio");
                            sub(ui, &p, &patch.path);
                            let diff = crate::ai::preview_diff(&patch.old, &patch.new);
                            ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                                for line in &diff {
                                    let (color, prefix) = match line.kind {
                                        crate::ai::DiffKind::Add => (p.green, "+"),
                                        crate::ai::DiffKind::Del => (p.red, "-"),
                                        crate::ai::DiffKind::Same => (p.text_faint, " "),
                                    };
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(format!("{prefix} {}", line.text))
                                                .monospace()
                                                .size(10.0)
                                                .color(color),
                                        )
                                        .wrap(),
                                    );
                                }
                            });
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(if patch.full {
                                    "Se reemplazará el archivo completo. Revisa antes de aplicar."
                                } else {
                                    "Se aplicarán solo los fragmentos que coincidan exactamente."
                                })
                                .size(9.5)
                                .color(p.amber),
                            );
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                if w::primary_button(ui, &p, "Aplicar y guardar").clicked() {
                                    outcome = ModalOutcome::Apply(PendingPatch {
                                        path: patch.path.clone(),
                                        old: patch.old.clone(),
                                        new: patch.new.clone(),
                                        full: patch.full,
                                    });
                                }
                                if w::ghost_button(ui, &p, "Cancelar").clicked() {
                                    outcome = ModalOutcome::Close;
                                }
                            });
                        }
                        Modal::Quit => {
                            modal_title(ui, &p, "Salir de Vela");
                            ui.label(
                                RichText::new(format!(
                                    "Hay {} archivo(s) con cambios sin guardar. ¿Qué quieres hacer?",
                                    app.tabs.iter().filter(|t| t.dirty).count()
                                ))
                                .size(11.0)
                                .color(p.text_muted),
                            );
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                if w::primary_button(ui, &p, "Guardar todo y salir").clicked() {
                                    outcome = ModalOutcome::Quit(true);
                                }
                                if w::ghost_button(ui, &p, "Salir sin guardar").clicked() {
                                    outcome = ModalOutcome::Quit(false);
                                }
                                if ui.button("Cancelar").clicked() {
                                    outcome = ModalOutcome::Close;
                                }
                            });
                        }
                        Modal::Error(title, body) => {
                            modal_title(ui, &p, title);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(body.as_str()).size(11.0).color(p.text_muted),
                                )
                                .wrap(),
                            );
                            ui.add_space(12.0);
                            if w::primary_button(ui, &p, "Entendido").clicked() {
                                outcome = ModalOutcome::Close;
                            }
                        }
                    }
                });
        });

    match outcome {
        ModalOutcome::None => {
            if can_close {
                // el modal se mantiene abierto hasta que el usuario actúe
            }
        }
        ModalOutcome::Close => app.modal = None,
        ModalOutcome::CreateFile(rel) => match app.ws.create_file(&rel, "") {
            Ok(_) => {
                app.modal = None;
                app.actions.push(Action::RefreshWorkspace);
                app.actions.push(Action::OpenFile(rel, None));
                app.toast("Archivo creado", ToastKind::Ok);
            }
            Err(e) => app.modal = Some(Modal::Error("No se pudo crear".into(), e)),
        },
        ModalOutcome::CreateFolder(rel) => match app.ws.create_dir(&rel) {
            Ok(_) => {
                app.modal = None;
                app.actions.push(Action::RefreshWorkspace);
                app.toast("Carpeta creada", ToastKind::Ok);
            }
            Err(e) => app.modal = Some(Modal::Error("No se pudo crear".into(), e)),
        },
        ModalOutcome::Rename(from, to) => match app.ws.rename(&from, &to) {
            Ok(_) => {
                for t in &mut app.tabs {
                    if t.rel == from {
                        t.rel = to.clone();
                        t.name = to.rsplit('/').next().unwrap_or(&to).to_string();
                    }
                }
                app.modal = None;
                app.actions.push(Action::RefreshWorkspace);
                app.toast("Renombrado", ToastKind::Ok);
            }
            Err(e) => app.modal = Some(Modal::Error("No se pudo renombrar".into(), e)),
        },
        ModalOutcome::RenameSymbol(from, to) => {
            app.apply_symbol_rename(&from, &to);
            app.modal = None;
        }
        ModalOutcome::Delete(path) => match app.ws.delete(&path) {
            Ok(_) => {
                if let Some(idx) = app.tabs.iter().position(|t| t.rel == path) {
                    app.tabs.remove(idx);
                    if app.active >= app.tabs.len() {
                        app.active = app.tabs.len().saturating_sub(1);
                    }
                }
                app.modal = None;
                app.actions.push(Action::RefreshWorkspace);
                app.toast("Eliminado", ToastKind::Ok);
            }
            Err(e) => app.modal = Some(Modal::Error("No se pudo eliminar".into(), e)),
        },
        ModalOutcome::CloseTab(i, save) => {
            if save {
                app.save_tab(i);
            }
            app.tabs.remove(i);
            if app.active >= app.tabs.len() {
                app.active = app.tabs.len().saturating_sub(1);
            }
            app.modal = None;
            app.session_dirty = true;
        }
        ModalOutcome::Trust(i) => {
            app.plugins.approve(i, &mut app.settings);
            app.settings_dirty = true;
            app.modal = None;
            app.toast("Plugin autorizado", ToastKind::Ok);
        }
        ModalOutcome::Apply(patch) => {
            let content = if patch.full {
                patch.new.clone()
            } else {
                match crate::ai::apply_patch_text(&patch.old, &patch.new) {
                    Ok(s) => s,
                    Err(e) => {
                        app.modal = Some(Modal::Error("Parche no aplicable".into(), e));
                        return;
                    }
                }
            };
            let path = patch.path.clone();
            if let Some(tab) = app.tabs.iter_mut().find(|t| t.rel == path) {
                tab.buffer = content.clone();
                tab.touch();
                tab.huge = content.len() > app.perf.budget_bytes() * 3;
            } else if let Ok(text) = app.ws.read(&path) {
                let id = app.next_id;
                app.next_id += 1;
                let mut tab = crate::editor::Tab::new(id, &path, text, false);
                tab.buffer = content.clone();
                tab.touch();
                app.tabs.push(tab);
                app.active = app.tabs.len() - 1;
            }
            match app.ws.write(&path, &content) {
                Ok(_) => {
                    if let Some(tab) = app.tabs.iter_mut().find(|t| t.rel == path) {
                        tab.mark_saved();
                    }
                    app.modal = None;
                    app.toast("Cambio aplicado y guardado", ToastKind::Ok);
                    if let Some(root) = app.ws.root.clone() {
                        app.git.refresh(&root);
                    }
                }
                Err(e) => app.modal = Some(Modal::Error("No se pudo guardar".into(), e)),
            }
        }
        ModalOutcome::Quit(save) => {
            app.modal = None;
            app.actions.push(Action::Quit(save));
        }
    }
}

fn modal_title(ui: &mut Ui, p: &Palette, title: &str) {
    ui.label(RichText::new(title).size(15.0).strong().color(p.text));
    ui.add_space(3.0);
}

fn sub(ui: &mut Ui, p: &Palette, text: &str) {
    ui.label(
        RichText::new(text)
            .monospace()
            .size(10.0)
            .color(p.text_faint),
    );
    ui.add_space(8.0);
}

fn modal_buttons(ui: &mut Ui, p: &Palette, primary: &str) -> Option<bool> {
    let mut result = None;
    ui.horizontal(|ui| {
        if w::primary_button(ui, p, primary).clicked() {
            result = Some(true);
        }
        if w::ghost_button(ui, p, "Cancelar").clicked() {
            result = Some(false);
        }
    });
    result
}

fn modal_buttons_danger(ui: &mut Ui, p: &Palette, label: &str) -> Option<bool> {
    let mut result = None;
    ui.horizontal(|ui| {
        if ui
            .add(
                egui::Button::new(
                    RichText::new(label)
                        .size(12.0)
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(p.red)
                .stroke(Stroke::NONE)
                .rounding(Rounding::same(theme::R_MD)),
            )
            .clicked()
        {
            result = Some(true);
        }
        if w::ghost_button(ui, p, "Cancelar").clicked() {
            result = Some(false);
        }
    });
    result
}

fn permission_text(perm: &str) -> &'static str {
    match perm {
        "editor:read" => "ver el archivo y la selección abiertos",
        "editor:write" => "insertar texto en el editor",
        "workspace:read" => "leer el archivo abierto completo",
        "ai" => "pedir respuestas al proveedor de IA configurado",
        _ => "permiso desconocido (se ignora)",
    }
}

fn about_overlay(app: &mut VelaApp, ctx: &Context) {
    if !app.show_about {
        return;
    }
    let p = app.palette;
    if dim(ctx, "about") {
        app.show_about = false;
        return;
    }
    let mut link_clicked = false;
    let mut close = false;

    egui::Area::new(egui::Id::new("vela-about"))
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .order(Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(p.bg_elev)
                .stroke(Stroke::new(1.0_f32, p.line))
                .rounding(Rounding::same(theme::R_LG))
                .shadow(egui::epaint::Shadow {
                    offset: Vec2::new(0.0, 20.0),
                    blur: 50.0,
                    spread: 0.0,
                    color: Color32::from_black_alpha(170),
                })
                .inner_margin(Margin::symmetric(22.0, 18.0))
                .show(ui, |ui| {
                    ui.set_width(430.0);
                    ui.vertical_centered(|ui| {
                        let (logo_rect, _) =
                            ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
                        w::logo(ui.painter(), logo_rect.shrink(7.0), &p);
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new("Vela")
                                .size(22.0)
                                .strong()
                                .color(p.text),
                        );
                        ui.label(
                            RichText::new("Navega tu código.")
                                .size(11.0)
                                .color(p.text_muted),
                        );
                        ui.label(
                            RichText::new(format!(
                                "v{}  ·  Rust + egui  ·  sin webview",
                                settings::APP_VERSION
                            ))
                            .size(9.0)
                            .color(p.text_faint),
                        );
                    });
                    ui.add_space(12.0);
                    w::separator(ui, &p);
                    ui.add_space(9.0);
                    ui.label(
                        RichText::new(settings::AUTHOR)
                            .size(12.0)
                            .strong()
                            .color(p.text),
                    );
                    ui.label(
                        RichText::new(format!("{} · Cuba", settings::CITY))
                            .size(10.0)
                            .color(p.text_muted),
                    );
                    ui.add_space(3.0);
                    let link = ui.add(
                        egui::Label::new(
                            RichText::new(LINK).size(10.5).color(p.blue),
                        )
                        .sense(Sense::click()),
                    );
                    if link.clicked() {
                        link_clicked = true;
                    }
                    ui.add_space(10.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(
                                "Vela es software libre bajo licencia MIT. No hay cuentas, telemetría ni tienda de extensiones. Tus archivos, plugins, temas y sesiones viven en tu equipo.",
                            )
                            .size(10.0)
                            .color(p.text_muted),
                        )
                        .wrap(),
                    );
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("Diferencias que importan")
                            .size(9.5)
                            .strong()
                            .color(p.text_faint),
                    );
                    for line in [
                        "Constelación: el proyecto como mapa navegable.",
                        "Marea: registro de privacidad y modo local estricto.",
                        "Gobernador de recursos: Brisa, Marea, Tormenta.",
                        "Plugins como procesos aislados, sin tienda.",
                        "Sesiones portables .vela y cero instalación web.",
                    ] {
                        ui.label(
                            RichText::new(format!("· {line}"))
                                .size(9.5)
                                .color(p.text_muted),
                        );
                    }
                    ui.add_space(14.0);
                    ui.vertical_centered(|ui| {
                        if w::primary_button(ui, &p, "Cerrar").clicked() {
                            close = true;
                        }
                    });
                });
        });

    if link_clicked {
        settings::open_external(LINK);
    }
    if close {
        app.show_about = false;
    }
}

fn toasts_overlay(app: &mut VelaApp, ctx: &Context) {
    if app.toasts.is_empty() {
        return;
    }
    let p = app.palette;
    egui::Area::new(egui::Id::new("vela-toasts"))
        .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-16.0, -38.0))
        .order(Order::Foreground)
        .show(ctx, |ui| {
            ui.with_layout(Layout::top_down(egui::Align::Max), |ui| {
                for toast in app.toasts.iter().rev() {
                    let (color, icon) = match toast.kind {
                        ToastKind::Info => (p.blue, Icon::Info),
                        ToastKind::Ok => (p.green, Icon::Check),
                        ToastKind::Warn => (p.amber, Icon::Info),
                        ToastKind::Error => (p.red, Icon::Info),
                    };
                    egui::Frame::none()
                        .fill(p.bg_elev)
                        .stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.55)))
                        .rounding(Rounding::same(theme::R_MD))
                        .shadow(egui::epaint::Shadow {
                            offset: Vec2::new(0.0, 8.0),
                            blur: 20.0,
                            spread: 0.0,
                            color: Color32::from_black_alpha(120),
                        })
                        .inner_margin(Margin::symmetric(10.0, 8.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                paint_icon(
                                    ui.painter(),
                                    icon,
                                    Rect::from_center_size(
                                        Pos2::new(ui.cursor().left() + 7.0, ui.cursor().center().y),
                                        Vec2::splat(13.0),
                                    ),
                                    color,
                                );
                                ui.add_space(14.0);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&toast.text).size(10.5).color(p.text),
                                    )
                                    .wrap(),
                                );
                            });
                        });
                    ui.add_space(5.0);
                }
            });
        });
}

fn fuzzy(needle: &str, hay: &str) -> Option<i32> {
    let needle = needle.trim();
    if needle.is_empty() {
        return Some(0);
    }
    let n: Vec<char> = needle.to_lowercase().chars().collect();
    let h: Vec<char> = hay.to_lowercase().chars().collect();
    let mut hi = 0usize;
    let mut score = 0i32;
    let mut last: Option<usize> = None;
    for &c in &n {
        let mut found = None;
        for (i, &hc) in h.iter().enumerate().skip(hi) {
            if hc == c {
                found = Some(i);
                break;
            }
        }
        let i = found?;
        score += 10;
        if let Some(l) = last {
            if i == l + 1 {
                score += 14;
            }
        }
        if i == 0 || matches!(h[i - 1], '/' | '\\' | '_' | '-' | '.' | ' ' | ':') {
            score += 12;
        }
        last = Some(i);
        hi = i + 1;
    }
    score -= (h.len() as i32) / 8;
    Some(score)
}

fn truncate(s: &str, max: usize) -> String {
    let mut out: String = s.chars().take(max).collect();
    if s.chars().count() > max {
        out.push('…');
    }
    out.replace('\n', " ")
}
