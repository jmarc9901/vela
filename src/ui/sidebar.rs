use egui::{
    Align2, Color32, Context, FontId, Pos2, Rect, Rounding, ScrollArea, Sense, Stroke, TextEdit,
    Ui, Vec2,
};

use crate::app::{Action, MainView, Modal, ToastKind, VelaApp};
use crate::icons::{paint_icon, Icon};
use crate::theme::{self, Palette};
use crate::widgets as w;

pub fn sidebar(app: &mut VelaApp, ctx: &Context) {
    let p = app.palette;
    let resp = egui::SidePanel::left("vela-sidebar")
        .resizable(true)
        .default_width(app.settings.sidebar_width)
        .width_range(220.0..=560.0)
        .frame(
            egui::Frame::none()
                .fill(p.bg_panel)
                .inner_margin(egui::Margin::symmetric(11.0, 10.0)),
        )
        .show(ctx, |ui| {
            header(app, ui, &p);
            ui.add_space(4.0);
            match app.view.as_str() {
                "search" => search_panel(app, ui, &p),
                "session" => session_panel(app, ui, &p),
                "plugins" => plugins_panel(app, ui, &p),
                "references" => references_panel(app, ui, &p),
                "debug" => debug_panel(app, ui, &p),
                "console" => console_panel(app, ui, &p),
                _ => explorer(app, ui, &p),
            }
        });
    if resp.response.dragged() {
        app.settings.sidebar_width = resp.response.rect.width().clamp(220.0, 560.0);
        app.settings_dirty = true;
    }
}

fn header(app: &mut VelaApp, ui: &mut Ui, p: &Palette) {
    let (title, subtitle) = match app.view.as_str() {
        "search" => ("Buscar", "en todo el proyecto"),
        "session" => ("Sesión", "bitácora y trabajo abierto"),
        "plugins" => ("Plugins", "procesos externos, permiso explícito"),
        "references" => ("Referencias", "símbolo, usos y diagnóstico"),
        "debug" => ("Depurador", "traza visual de Python"),
        "console" => ("Consola", "tareas del proyecto"),
        _ => ("Explorador", "tu carpeta de trabajo"),
    };
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(egui::RichText::new(title).size(13.0).strong().color(p.text));
            ui.label(egui::RichText::new(subtitle).size(10.0).color(p.text_faint));
        });
    });
    ui.add_space(7.0);
    w::separator(ui, p);
    ui.add_space(5.0);
}

fn explorer(app: &mut VelaApp, ui: &mut Ui, p: &Palette) {
    ui.horizontal(|ui| {
        if w::icon_button(ui, p, Icon::Plus, 24.0, false)
            .on_hover_text("Nuevo archivo")
            .clicked()
        {
            app.actions.push(Action::NewFile(active_dir(app)));
        }
        if w::icon_button(ui, p, Icon::Folder, 24.0, false)
            .on_hover_text("Nueva carpeta")
            .clicked()
        {
            app.actions.push(Action::NewFolder(active_dir(app)));
        }
        if w::icon_button(ui, p, Icon::Refresh, 24.0, false)
            .on_hover_text("Refrescar (Ctrl+R)")
            .clicked()
        {
            app.actions.push(Action::RefreshWorkspace);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if w::icon_button(ui, p, Icon::Files, 24.0, false)
                .on_hover_text("Abrir carpeta (Ctrl+Shift+O)")
                .clicked()
            {
                app.actions.push(Action::OpenWorkspaceDialog);
            }
        });
    });
    ui.add_space(6.0);

    if !app.ws.is_open() {
        w::empty_state(
            ui,
            p,
            "Ninguna carpeta abierta",
            "Abre una carpeta para empezar a navegar.",
        );
        ui.add_space(8.0);
        ui.vertical_centered(|ui| {
            if w::primary_button(ui, p, "Abrir carpeta").clicked() {
                app.actions.push(Action::OpenWorkspaceDialog);
            }
        });
        return;
    }

    if app.ws.scanning {
        ui.label(
            egui::RichText::new("indexando archivos…")
                .size(10.5)
                .color(p.accent),
        );
    }

    let visible = app.ws.visible();
    let mut clicked: Option<(String, bool)> = None;
    let mut menu: Option<Action> = None;
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            for node in &visible {
                let indent = (node.depth as f32 - 1.0).max(0.0) * 13.0;
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 21.0), Sense::click());
                if resp.hovered() {
                    w::hover_rect(ui, rect, p, false);
                }
                let x = rect.left() + 4.0 + indent;
                if node.is_dir {
                    let chev = Rect::from_center_size(
                        Pos2::new(x + 6.0, rect.center().y),
                        Vec2::splat(12.0),
                    );
                    paint_icon(
                        ui.painter(),
                        if app.ws.expanded.contains(&node.rel) {
                            Icon::ChevronDown
                        } else {
                            Icon::ChevronRight
                        },
                        chev,
                        p.text_faint,
                    );
                    paint_icon(
                        ui.painter(),
                        if app.ws.expanded.contains(&node.rel) {
                            Icon::FolderOpen
                        } else {
                            Icon::Folder
                        },
                        Rect::from_center_size(
                            Pos2::new(x + 21.0, rect.center().y),
                            Vec2::splat(14.0),
                        ),
                        p.blue.gamma_multiply(0.9),
                    );
                } else {
                    paint_icon(
                        ui.painter(),
                        Icon::File,
                        Rect::from_center_size(
                            Pos2::new(x + 21.0, rect.center().y),
                            Vec2::splat(13.0),
                        ),
                        file_color(p, &node.name),
                    );
                }
                let is_active = app.active_tab().map(|t| t.rel == node.rel).unwrap_or(false);
                ui.painter().text(
                    Pos2::new(x + 31.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    &node.name,
                    FontId::proportional(11.5),
                    if is_active { p.accent } else { p.text },
                );
                if resp.clicked() {
                    clicked = Some((node.rel.clone(), node.is_dir));
                }
                resp.context_menu(|ui| {
                    if ui.button("Abrir").clicked() {
                        menu = Some(Action::OpenFile(node.rel.clone(), None));
                        ui.close_menu();
                    }
                    if node.is_dir {
                        if ui.button("Nuevo archivo aquí").clicked() {
                            menu = Some(Action::NewFile(node.rel.clone()));
                            ui.close_menu();
                        }
                        if ui.button("Nueva carpeta aquí").clicked() {
                            menu = Some(Action::NewFolder(node.rel.clone()));
                            ui.close_menu();
                        }
                    }
                    ui.separator();
                    if ui.button("Renombrar…").clicked() {
                        menu = Some(Action::Rename(node.rel.clone()));
                        ui.close_menu();
                    }
                    if ui.button("Eliminar…").clicked() {
                        menu = Some(Action::Delete(node.rel.clone(), node.is_dir));
                        ui.close_menu();
                    }
                    if ui.button("Copiar ruta relativa").clicked() {
                        ui.ctx().copy_text(node.rel.clone());
                        ui.close_menu();
                    }
                });
            }
        });

    if let Some((rel, is_dir)) = clicked {
        if is_dir {
            app.actions.push(Action::ToggleDir(rel));
        } else {
            app.actions.push(Action::OpenFile(rel, None));
        }
    }
    if let Some(a) = menu {
        app.actions.push(a);
    }
}

fn file_color(p: &Palette, name: &str) -> Color32 {
    let ext = name.rsplit('.').next().unwrap_or("");
    match ext {
        "rs" => p.amber,
        "ts" | "tsx" | "js" | "jsx" => p.blue,
        "py" => p.blue,
        "json" | "toml" | "yml" | "yaml" => p.accent,
        "md" => p.text_muted,
        "css" | "scss" | "html" => p.blue,
        _ => p.text_faint,
    }
}

fn active_dir(app: &VelaApp) -> String {
    app.active_tab()
        .and_then(|t| t.rel.rsplit_once('/').map(|(d, _)| d.to_string()))
        .unwrap_or_default()
}

fn search_panel(app: &mut VelaApp, ui: &mut Ui, p: &Palette) {
    if !app.ws.is_open() {
        w::empty_state(
            ui,
            p,
            "Sin proyecto",
            "Abre una carpeta para buscar dentro.",
        );
        return;
    }
    let resp = ui.add(
        TextEdit::singleline(&mut app.search.query)
            .hint_text("texto o expresión regular")
            .desired_width(f32::INFINITY)
            .font(FontId::proportional(12.0)),
    );
    if app.focus_search {
        resp.request_focus();
        app.focus_search = false;
    }
    ui.add_space(5.0);
    ui.horizontal(|ui| {
        if w::chip(ui, p, "Regex", app.search.regex).clicked() {
            app.search.regex = !app.search.regex;
        }
        if w::chip(ui, p, "Aa", app.search.case).clicked() {
            app.search.case = !app.search.case;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if w::primary_button(ui, p, "Buscar").clicked() {
                start_search(app);
            }
        });
    });
    if resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
        start_search(app);
    }
    if let Some(err) = &app.search.error {
        ui.add_space(4.0);
        ui.label(egui::RichText::new(err).size(10.5).color(p.red));
    }
    ui.add_space(6.0);
    if app.search.running {
        ui.label(egui::RichText::new("buscando…").size(10.5).color(p.accent));
    } else if !app.search.results.is_empty() {
        ui.label(
            egui::RichText::new(format!("{} coincidencias", app.search.results.len()))
                .size(10.0)
                .color(p.text_faint),
        );
    }

    let hits = app.search.results.clone();
    let mut open: Option<(String, usize)> = None;
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for hit in hits.iter().take(300) {
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::click());
                if resp.hovered() {
                    w::hover_rect(ui, rect, p, false);
                }
                ui.painter().text(
                    Pos2::new(rect.left() + 4.0, rect.top() + 9.0),
                    Align2::LEFT_CENTER,
                    format!("{}:{}", hit.rel, hit.line),
                    FontId::proportional(10.0),
                    p.text_faint,
                );
                ui.painter().text(
                    Pos2::new(rect.left() + 4.0, rect.top() + 22.0),
                    Align2::LEFT_CENTER,
                    truncate(&hit.preview, 64),
                    FontId::monospace(10.5),
                    p.text_muted,
                );
                if resp.clicked() {
                    open = Some((hit.rel.clone(), hit.line));
                }
            }
        });
    if let Some((rel, line)) = open {
        app.actions.push(Action::OpenFile(rel, Some(line)));
    }
}

fn start_search(app: &mut VelaApp) {
    if let Some(root) = app.ws.root.clone() {
        app.search.max = app.perf.max_search();
        app.search.start(root, app.settings.ignored.clone());
    }
}

fn session_panel(app: &mut VelaApp, ui: &mut Ui, p: &Palette) {
    if !app.ws.is_open() {
        w::empty_state(
            ui,
            p,
            "Sin sesión",
            "Abre una carpeta y tu taller quedará guardado en .vela/session.json",
        );
        return;
    }
    w::section_label(ui, p, "Bitácora");
    let resp = ui.add(
        TextEdit::multiline(&mut app.notes)
            .hint_text("Notas de esta sesión: ideas, pendientes, decisiones…")
            .desired_rows(5)
            .desired_width(f32::INFINITY)
            .font(FontId::proportional(11.5)),
    );
    if resp.changed() {
        app.session_dirty = true;
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if w::ghost_button(ui, p, "Exportar .vela").clicked() {
            app.export_session();
        }
        if w::ghost_button(ui, p, "Importar").clicked() {
            app.import_session();
        }
    });

    ui.add_space(10.0);
    w::section_label(ui, p, "Pestañas abiertas");
    let tabs: Vec<(String, String, bool)> = app
        .tabs
        .iter()
        .map(|t| (t.rel.clone(), t.name.clone(), t.dirty))
        .collect();
    let mut go: Option<usize> = None;
    let mut close: Option<usize> = None;
    for (i, (rel, name, dirty)) in tabs.iter().enumerate() {
        let (rect, resp) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::click());
        if resp.hovered() || i == app.active {
            w::hover_rect(ui, rect, p, i == app.active);
        }
        ui.painter().text(
            Pos2::new(rect.left() + 6.0, rect.center().y),
            Align2::LEFT_CENTER,
            name,
            FontId::proportional(11.0),
            if i == app.active { p.accent } else { p.text },
        );
        if *dirty {
            ui.painter().circle_filled(
                Pos2::new(rect.right() - 26.0, rect.center().y),
                3.0,
                p.amber,
            );
        }
        let x_rect = Rect::from_center_size(
            Pos2::new(rect.right() - 12.0, rect.center().y),
            Vec2::splat(14.0),
        );
        if ui
            .interact(x_rect, resp.id.with("x"), Sense::click())
            .clicked()
        {
            close = Some(i);
        } else {
            let _ = rel;
        }
        if resp.clicked() {
            go = Some(i);
        }
    }
    if let Some(i) = go {
        app.active = i;
        app.main_view = crate::app::MainView::Editor;
        app.editor.pending_scroll_y = Some(app.tabs[i].scroll_y);
    }
    if let Some(i) = close {
        app.actions.push(Action::CloseTab(i));
    }

    ui.add_space(10.0);
    w::section_label(ui, p, "Cambios sin confirmar");
    ui.horizontal(|ui| {
        if w::ghost_button(ui, p, "Actualizar").clicked() {
            app.actions.push(Action::GitRefresh);
        }
        if app.git.repo {
            let branch = if app.git.branch.is_empty() {
                "HEAD".to_string()
            } else {
                app.git.branch.clone()
            };
            ui.label(
                egui::RichText::new(format!("rama {branch}"))
                    .monospace()
                    .size(9.5)
                    .color(p.text_faint),
            );
            let diff_label = if app.git_show_diff {
                "Ocultar diff"
            } else {
                "Ver diff"
            };
            if w::ghost_button(ui, p, diff_label).clicked() {
                app.git_show_diff = !app.git_show_diff;
                app.refresh_git_diff();
            }
        }
    });
    if !app.git.repo {
        ui.label(
            egui::RichText::new("Esta carpeta no es un repositorio git.")
                .size(10.5)
                .color(p.text_faint),
        );
        if ui
            .add(egui::Button::new(
                egui::RichText::new("Inicializar git").size(10.5),
            ))
            .clicked()
        {
            app.actions.push(Action::GitInit);
        }
    } else {
        let changes: Vec<(String, String)> = app
            .git
            .changes
            .iter()
            .map(|c| (c.code.clone(), c.path.clone()))
            .collect();
        if changes.is_empty() {
            ui.label(
                egui::RichText::new("Árbol de trabajo limpio.")
                    .size(10.0)
                    .color(p.text_faint),
            );
        }
        let mut open: Option<String> = None;
        ScrollArea::vertical().max_height(120.0).show(ui, |ui| {
            for (code, path) in changes.iter().take(80) {
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::click());
                if resp.hovered() {
                    w::hover_rect(ui, rect, p, false);
                }
                ui.painter().text(
                    Pos2::new(rect.left() + 2.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    code,
                    FontId::monospace(10.0),
                    change_color(p, code),
                );
                ui.painter().text(
                    Pos2::new(rect.left() + 24.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    truncate(path, 40),
                    FontId::proportional(10.5),
                    p.text_muted,
                );
                if resp.clicked() {
                    open = Some(path.clone());
                }
            }
        });
        if let Some(path) = open {
            app.actions.push(Action::OpenFile(path, None));
        }
        ui.add_space(4.0);
        ui.add(
            TextEdit::singleline(&mut app.commit_msg)
                .hint_text("mensaje de commit")
                .desired_width(f32::INFINITY)
                .font(FontId::proportional(11.0)),
        );
        ui.horizontal(|ui| {
            if w::primary_button(ui, p, "Commit").clicked() {
                commit(app);
            }
            if ui
                .add(egui::Button::new(egui::RichText::new("IA").size(10.0)))
                .clicked()
            {
                app.actions.push(Action::AskAi("commit"));
            }
        });
        if let Some(err) = &app.git.error {
            ui.label(egui::RichText::new(err).size(10.0).color(p.red));
        }
        if app.git_show_diff {
            let diff = app.git_diff.clone();
            ui.add_space(4.0);
            if diff.trim().is_empty() {
                ui.label(
                    egui::RichText::new("Sin diferencias para mostrar.")
                        .size(10.0)
                        .color(p.text_faint),
                );
            } else {
                egui::ScrollArea::both()
                    .id_salt("git-diff")
                    .max_height(180.0)
                    .show(ui, |ui| {
                        for line in diff.lines().take(600) {
                            let color = if line.starts_with("+++") || line.starts_with("---") {
                                p.text_faint
                            } else if line.starts_with('+') {
                                p.green
                            } else if line.starts_with('-') {
                                p.red
                            } else if line.starts_with("@@") {
                                p.blue
                            } else if line.starts_with("diff ") {
                                p.accent
                            } else {
                                p.text_muted
                            };
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(truncate(line, 200))
                                        .monospace()
                                        .size(9.0)
                                        .color(color),
                                )
                                .extend(),
                            );
                        }
                    });
            }
        }
        if !app.git.log.is_empty() {
            ui.add_space(4.0);
            w::section_label(ui, p, "Últimos commits");
            for line in app.git.log.iter().take(6) {
                ui.label(
                    egui::RichText::new(truncate(line, 52))
                        .monospace()
                        .size(9.5)
                        .color(p.text_muted),
                );
            }
        }
    }
}

fn commit(app: &mut VelaApp) {
    let msg = app.commit_msg.trim().to_string();
    if msg.is_empty() {
        app.git.error = Some("Escribe un mensaje de commit.".into());
        return;
    }
    if let Some(root) = app.ws.root.clone() {
        match app.git.commit(&root, &msg) {
            Ok(_) => {
                app.commit_msg.clear();
                app.git.error = None;
                app.refresh_git_diff();
                app.toast("Commit creado", ToastKind::Ok);
            }
            Err(e) => {
                app.git.error = Some(e.clone());
                app.toast(format!("git: {e}"), ToastKind::Error);
            }
        }
    }
}

fn change_color(p: &Palette, code: &str) -> Color32 {
    if code.contains('M') {
        p.amber
    } else if code.contains('D') {
        p.red
    } else if code.contains('?') || code.contains('A') {
        p.green
    } else {
        p.text_muted
    }
}

fn plugins_panel(app: &mut VelaApp, ui: &mut Ui, p: &Palette) {
    ui.label(
        egui::RichText::new("Los plugins son procesos externos con permisos explícitos. Nunca se ejecuta código dentro de Vela ni se modifica el código fuente oficial.")
            .size(10.0)
            .color(p.text_faint),
    );
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if w::ghost_button(ui, p, "Abrir carpeta").clicked() {
            let dir = crate::settings::plugins_dir();
            let _ = std::fs::create_dir_all(&dir);
            crate::settings::open_external(&dir.to_string_lossy());
        }
        if w::ghost_button(ui, p, "Recargar").clicked() {
            let root = app.ws.root.clone();
            app.plugins.discover(root.as_deref());
            app.plugins.start_trusted(&app.settings);
        }
    });
    ui.add_space(8.0);

    if app.plugins.discovered.is_empty() {
        w::empty_state(
            ui,
            p,
            "Sin plugins",
            "Crea una carpeta con manifest.json dentro de plugins/.",
        );
        return;
    }

    let mut start: Option<usize> = None;
    for (i, d) in app.plugins.discovered.iter().enumerate() {
        let m = &d.manifest;
        let running = app.plugins.running.iter().any(|r| r.manifest.id == m.id);
        let trusted = app.plugins.is_trusted(m, &app.settings);
        egui::Frame::none()
            .fill(p.bg_elev)
            .stroke(Stroke::new(1.0, p.line_soft))
            .rounding(Rounding::same(theme::R_MD))
            .inner_margin(egui::Margin::symmetric(8.0, 7.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(&m.name)
                            .size(11.5)
                            .strong()
                            .color(p.text),
                    );
                    ui.label(
                        egui::RichText::new(format!("v{}", m.version))
                            .size(9.5)
                            .color(p.text_faint),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if running {
                            w::badge(ui, p, "activo", p.accent, p.accent_soft);
                        } else if trusted {
                            w::badge(ui, p, "confiable", p.text_muted, p.bg_input);
                        } else {
                            w::badge(ui, p, "sin permiso", p.amber, p.bg_input);
                        }
                    });
                });
                if !m.description.is_empty() {
                    ui.label(
                        egui::RichText::new(&m.description)
                            .size(10.0)
                            .color(p.text_muted),
                    );
                }
                if !m.permissions.is_empty() {
                    ui.label(
                        egui::RichText::new(format!("permisos: {}", m.permissions.join(", ")))
                            .size(9.5)
                            .color(p.text_faint),
                    );
                }
                if let Some(e) = &d.error {
                    ui.label(egui::RichText::new(e).size(9.5).color(p.red));
                }
                ui.add_space(3.0);
                ui.horizontal(|ui| {
                    if !trusted {
                        if w::primary_button(ui, p, "Revisar permisos").clicked() {
                            start = Some(i);
                        }
                    } else if !running {
                        if w::ghost_button(ui, p, "Iniciar").clicked() {
                            start = Some(i);
                        }
                    }
                    ui.label(
                        egui::RichText::new(truncate(&d.dir.to_string_lossy(), 38))
                            .size(9.0)
                            .color(p.text_faint),
                    );
                });
            });
        ui.add_space(6.0);
    }
    if let Some(i) = start {
        app.modal = Some(Modal::TrustPlugin(i));
    }
}

fn console_panel(app: &mut VelaApp, ui: &mut Ui, p: &Palette) {
    let mut toggle_editor = false;
    let mut save_now = false;
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("TAREAS DEL PROYECTO")
                .size(9.0)
                .strong()
                .color(p.text_faint),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let label = if app.tasks_editing {
                "Cerrar"
            } else {
                "Editar"
            };
            if w::ghost_button(ui, p, label).clicked() {
                toggle_editor = true;
            }
            if app.tasks_editing && app.tasks_dirty {
                ui.label(egui::RichText::new("●").size(9.0).color(p.amber));
            }
        });
    });
    if toggle_editor {
        // Al cerrar el editor, lo pendiente se guarda para no perder cambios.
        if app.tasks_editing && app.tasks_dirty {
            save_now = true;
        }
        app.tasks_editing = !app.tasks_editing;
    }

    if app.tasks_editing {
        let mut remove: Option<usize> = None;
        let mut changed = false;
        let count = app.console.tasks.len();
        for i in 0..count {
            ui.horizontal(|ui| {
                if let Some(task) = app.console.tasks.get_mut(i) {
                    let r1 = ui.add(
                        TextEdit::singleline(&mut task.name)
                            .hint_text("nombre")
                            .desired_width(92.0)
                            .font(FontId::proportional(10.5)),
                    );
                    // Ancho fijo: `available_width` dentro de un layout horizontal
                    // haría crecer el panel lateral en cada fotograma.
                    let r2 = ui.add(
                        TextEdit::singleline(&mut task.cmd)
                            .hint_text("comando")
                            .desired_width(150.0)
                            .font(FontId::monospace(9.5)),
                    );
                    if r1.changed() || r2.changed() {
                        changed = true;
                    }
                    if ui
                        .add(egui::Button::new(
                            egui::RichText::new("×").size(12.0).color(p.red),
                        ))
                        .on_hover_text("Eliminar tarea")
                        .clicked()
                    {
                        remove = Some(i);
                    }
                }
            });
        }
        if changed {
            app.tasks_dirty = true;
        }
        if let Some(i) = remove {
            if i < app.console.tasks.len() {
                app.console.tasks.remove(i);
                app.tasks_dirty = true;
            }
        }
        ui.horizontal(|ui| {
            if w::ghost_button(ui, p, "＋ Nueva").clicked() {
                app.console.tasks.push(crate::settings::TaskPreset {
                    name: format!("Tarea {}", app.console.tasks.len() + 1),
                    cmd: "echo hola".into(),
                });
                app.tasks_dirty = true;
            }
            if w::primary_button(ui, p, "Guardar").clicked() {
                save_now = true;
            }
            if app.tasks_dirty {
                ui.label(egui::RichText::new("sin guardar").size(9.0).color(p.amber));
            }
        });
        if let Some(root) = &app.ws.root {
            ui.label(
                egui::RichText::new(format!(
                    "{} · JSON portable del proyecto",
                    crate::settings::tasks_path(root).display()
                ))
                .size(8.5)
                .color(p.text_faint),
            );
        }
    } else {
        let tasks: Vec<(String, String)> = app
            .console
            .tasks
            .iter()
            .map(|t| (t.name.clone(), t.cmd.clone()))
            .collect();
        if tasks.is_empty() {
            ui.label(
                egui::RichText::new("Sin tareas. Usa Editar para crear una.")
                    .size(10.0)
                    .color(p.text_faint),
            );
        }
        egui::ScrollArea::horizontal()
            .id_salt("task-chips")
            .max_height(26.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (name, cmd) in &tasks {
                        if w::chip(ui, p, name, false).on_hover_text(cmd).clicked() {
                            app.actions.push(Action::RunTask(cmd.clone()));
                        }
                    }
                });
            });
    }
    if save_now {
        app.save_tasks();
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let resp = ui.add(
            TextEdit::singleline(&mut app.console.input)
                .hint_text("comando (cargo test, npm run dev, python …)")
                .desired_width(ui.available_width() - 96.0)
                .font(FontId::monospace(11.0)),
        );
        // En un `TextEdit` de una línea, Enter hace que el campo pierda el foco,
        // así que `has_focus()` ya es falso al llegar aquí. Hay que mirar
        // `lost_focus()` para que Intro ejecute el comando.
        let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
        if enter && (resp.has_focus() || resp.lost_focus()) {
            run_console(app);
            resp.request_focus();
        }
        if app.console.running {
            if ui
                .add(egui::Button::new(
                    egui::RichText::new("Detener").size(10.5).color(p.red),
                ))
                .clicked()
            {
                app.console.stop();
            }
        } else if ui
            .add(egui::Button::new(
                egui::RichText::new("Ejecutar").size(10.5),
            ))
            .clicked()
        {
            run_console(app);
        }
    });
    ui.add_space(6.0);
    let lines: Vec<(String, bool)> = app
        .console
        .lines
        .iter()
        .rev()
        .take(400)
        .rev()
        .map(|l| (l.text.clone(), l.err))
        .collect();
    let mut scroll = ScrollArea::vertical().auto_shrink([false, false]);
    if app.console.follow {
        scroll = scroll.stick_to_bottom(true);
    }
    scroll.show(ui, |ui| {
        for (text, err) in &lines {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(text)
                        .monospace()
                        .size(10.0)
                        .color(if *err { p.red } else { p.text_muted }),
                )
                .wrap(),
            );
        }
    });
}

fn run_console(app: &mut VelaApp) {
    if app.console.input.trim().is_empty() {
        return;
    }
    if let Some(root) = app.ws.root.clone() {
        let cmd = app.console.input.clone();
        app.console.run(&root, &cmd);
        app.console.input.clear();
    } else {
        app.toast(
            "Abre una carpeta antes de ejecutar comandos",
            ToastKind::Warn,
        );
    }
}

fn truncate(s: &str, max: usize) -> String {
    let mut out: String = s.chars().take(max).collect();
    if s.chars().count() > max {
        out.push('…');
    }
    out.replace('\n', " ")
}

fn references_panel(app: &mut VelaApp, ui: &mut Ui, p: &Palette) {
    let symbol = app.current_symbol();
    let defs = symbol
        .as_ref()
        .and_then(|s| app.symbols.as_ref().map(|idx| idx.definitions(s).to_vec()))
        .unwrap_or_default();
    let occurrences = symbol
        .as_ref()
        .and_then(|s| app.symbols.as_ref().map(|idx| idx.occurrences(s)))
        .unwrap_or_default();
    let line_texts: Vec<String> = app
        .active_tab()
        .map(|t| t.buffer.lines().map(|l| l.to_string()).collect())
        .unwrap_or_default();
    let diagnostics = app.diagnostics.items.clone();
    let running = app.diagnostics.running;
    let last_message = app.diagnostics.last_message.clone();
    let root = app.ws.root.clone();
    let errors = app.diagnostics.error_count();
    let warnings = app.diagnostics.warning_count();
    let mut jump: Option<usize> = None;
    let mut open_file: Option<(String, usize)> = None;

    ui.horizontal_wrapped(|ui| {
        if w::ghost_button(ui, p, "F12 · definición").clicked() {
            app.actions.push(Action::GoToDefinition);
        }
        if w::ghost_button(ui, p, "F2 · renombrar").clicked() {
            app.actions.push(Action::RenameSymbol);
        }
        if w::ghost_button(ui, p, "cargo check").clicked() {
            app.actions.push(Action::RunDiagnostics);
        }
    });

    if let Some(sym) = &symbol {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(sym).size(13.5).strong().color(p.accent));
            let kind = defs.first().map(|d| d.kind.badge()).unwrap_or("uso");
            w::badge(ui, p, kind, p.text, p.bg_input);
        });
        ui.label(
            egui::RichText::new(format!(
                "{} usos · {} definición(es)",
                occurrences.len(),
                defs.len()
            ))
            .size(10.5)
            .color(p.text_faint),
        );
    } else {
        ui.label(
            egui::RichText::new("Coloca el cursor sobre un identificador")
                .size(11.0)
                .color(p.text_muted),
        );
        ui.label(
            egui::RichText::new("F12 salta a la definición; Shift+F12 lista los usos.")
                .size(10.0)
                .color(p.text_faint),
        );
    }

    ui.add_space(5.0);
    w::separator(ui, p);
    ui.add_space(4.0);

    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if symbol.is_some() {
                if !defs.is_empty() {
                    w::section_label(ui, p, "Definición");
                    for d in &defs {
                        let (rect, resp) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 34.0),
                            Sense::click(),
                        );
                        if resp.hovered() {
                            w::hover_rect(ui, rect, p, false);
                        }
                        let painter = ui.painter();
                        painter.text(
                            rect.left_top() + Vec2::new(7.0, 5.0),
                            Align2::LEFT_TOP,
                            format!("{} · línea {}", d.kind.badge(), d.line),
                            FontId::monospace(10.0),
                            p.accent,
                        );
                        painter.text(
                            rect.left_top() + Vec2::new(7.0, 19.0),
                            Align2::LEFT_TOP,
                            truncate(&d.preview, 46),
                            FontId::proportional(10.5),
                            p.text_muted,
                        );
                        if resp.clicked() {
                            jump = Some(d.start);
                        }
                    }
                    ui.add_space(4.0);
                }

                w::section_label(ui, p, &format!("Usos · {}", occurrences.len()));
                if occurrences.is_empty() {
                    ui.label(
                        egui::RichText::new("Sin usos en este archivo.")
                            .size(10.5)
                            .color(p.text_faint),
                    );
                }
                for o in occurrences.iter().take(400) {
                    let snippet = line_texts
                        .get(o.line.saturating_sub(1))
                        .map(|l| truncate(l.trim(), 48))
                        .unwrap_or_default();
                    let is_def = defs.iter().any(|d| d.start == o.start);
                    let (rect, resp) = ui
                        .allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::click());
                    if resp.hovered() {
                        w::hover_rect(ui, rect, p, false);
                    }
                    let painter = ui.painter();
                    painter.text(
                        rect.left_top() + Vec2::new(7.0, 4.0),
                        Align2::LEFT_TOP,
                        format!("{}:{}", o.line, o.col),
                        FontId::monospace(10.0),
                        if is_def { p.accent } else { p.text_faint },
                    );
                    painter.text(
                        rect.left_top() + Vec2::new(62.0, 4.0),
                        Align2::LEFT_TOP,
                        snippet,
                        FontId::proportional(10.5),
                        if is_def { p.text } else { p.text_muted },
                    );
                    if is_def {
                        painter.circle_filled(
                            egui::pos2(rect.right() - 9.0, rect.center().y),
                            2.0,
                            p.accent,
                        );
                    }
                    if resp.clicked() {
                        jump = Some(o.start);
                    }
                }
            }

            ui.add_space(6.0);
            w::separator(ui, p);
            ui.add_space(4.0);
            w::section_label(
                ui,
                p,
                &format!("Diagnóstico · {errors} error(es), {warnings} aviso(s)"),
            );
            if running {
                ui.label(
                    egui::RichText::new("cargo check en curso…")
                        .size(10.5)
                        .color(p.amber),
                );
            } else if diagnostics.is_empty() {
                ui.label(
                    egui::RichText::new("Sin resultados. Ejecuta cargo check (Ctrl+Shift+D).")
                        .size(10.5)
                        .color(p.text_faint),
                );
            }
            for d in diagnostics.iter().take(300) {
                let color = if d.is_error() { p.red } else { p.amber };
                let short = d.file.rsplit(['\\', '/']).next().unwrap_or(d.file.as_str());
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
                if resp.hovered() {
                    w::hover_rect(ui, rect, p, false);
                }
                let painter = ui.painter();
                painter.text(
                    rect.left_top() + Vec2::new(7.0, 5.0),
                    Align2::LEFT_TOP,
                    format!("{}:{}:{}", short, d.line, d.col),
                    FontId::monospace(10.0),
                    color,
                );
                painter.text(
                    rect.left_top() + Vec2::new(7.0, 19.0),
                    Align2::LEFT_TOP,
                    truncate(&d.message, 52),
                    FontId::proportional(10.5),
                    p.text_muted,
                );
                if resp.clicked() {
                    let rel = match &root {
                        Some(root) => std::path::Path::new(&d.file)
                            .strip_prefix(root)
                            .map(|x| x.to_string_lossy().replace('\\', "/"))
                            .unwrap_or_else(|_| d.file.replace('\\', "/")),
                        None => d.file.replace('\\', "/"),
                    };
                    open_file = Some((rel, d.line));
                }
            }
            if !last_message.is_empty() && !running {
                ui.label(
                    egui::RichText::new(&last_message)
                        .size(9.5)
                        .color(p.text_faint),
                );
            }
        });

    if let Some(offset) = jump {
        app.editor.pending_goto = Some(offset);
        app.main_view = MainView::Editor;
    }
    if let Some((rel, line)) = open_file {
        app.actions.push(Action::OpenFile(rel, Some(line)));
    }
}

fn debug_panel(app: &mut VelaApp, ui: &mut Ui, p: &Palette) {
    let active = app.debugger.active;
    let paused = app.debugger.paused;
    let running = active && !paused;
    let target = app.debugger.target.clone();
    let status = app.debugger.status.clone();
    let cur_file = app.debugger.current_file.clone();
    let cur_line = app.debugger.current_line;
    let cur_func = app.debugger.current_func.clone();
    let exception = app.debugger.exception.clone();
    let locals = app.debugger.locals.clone();
    let changed = app.debugger.changed.clone();
    let stack = app.debugger.stack.clone();
    let trace = app.debugger.trace.clone();
    let output = app.debugger.output.clone();
    let active_rel = app.active_tab().map(|t| t.rel.clone()).unwrap_or_default();
    let active_name = app.active_tab().map(|t| t.name.clone()).unwrap_or_default();
    let is_python = app
        .active_tab()
        .map(|t| t.lang == crate::syntax::Lang::Python)
        .unwrap_or(false);
    let bps = app.debugger.breakpoints_for(&active_rel);
    let mut jump: Option<(String, usize)> = None;
    let mut remove_bp: Option<usize> = None;
    let mut copy: Option<String> = None;

    ScrollArea::vertical()
        .id_salt("vela-debug-scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if !active {
                    let label = if is_python {
                        "Depurar (F5)"
                    } else {
                        "Depurar Python (F5)"
                    };
                    if w::primary_button(ui, p, label).clicked() {
                        app.actions.push(Action::DebugStart);
                    }
                } else if paused {
                    if w::primary_button(ui, p, "Continuar (F5)").clicked() {
                        app.actions.push(Action::DebugStart);
                    }
                    if w::ghost_button(ui, p, "Paso (F10)").clicked() {
                        app.actions.push(Action::DebugStepOver);
                    }
                    if w::ghost_button(ui, p, "Entrar (F11)").clicked() {
                        app.actions.push(Action::DebugStepInto);
                    }
                    if w::ghost_button(ui, p, "Detener").clicked() {
                        app.actions.push(Action::DebugStop);
                    }
                } else {
                    ui.spinner();
                    ui.label(egui::RichText::new("ejecutando…").size(10.5).color(p.accent));
                    if w::ghost_button(ui, p, "Detener").clicked() {
                        app.actions.push(Action::DebugStop);
                    }
                }
            });

            if active || !trace.is_empty() {
                ui.add_space(5.0);
                ui.horizontal_wrapped(|ui| {
                    let (badge, color) = if running {
                        ("EN EJECUCIÓN", p.accent)
                    } else if paused {
                        ("EN PAUSA", p.amber)
                    } else {
                        ("FINALIZADA", p.text_faint)
                    };
                    w::badge(ui, p, badge, color, p.bg_input);
                    ui.label(egui::RichText::new(&status).size(9.5).color(p.text_faint));
                });
                if !target.is_empty() {
                    ui.label(
                        egui::RichText::new(format!("Objetivo · {target}"))
                            .size(9.5)
                            .color(p.text_faint),
                    );
                }
                if cur_line > 0 {
                    let loc = format!("{}:{} · {}()", cur_file, cur_line, cur_func);
                    let resp = ui
                        .add(
                            egui::Label::new(
                                egui::RichText::new(loc)
                                    .monospace()
                                    .size(10.0)
                                    .color(p.accent),
                            )
                            .sense(Sense::click()),
                        )
                        .on_hover_text("Ir a la línea pausada");
                    if resp.clicked() {
                        jump = Some((cur_file.clone(), cur_line));
                    }
                }
                if let Some(exc) = &exception {
                    ui.add_space(3.0);
                    egui::Frame::none()
                        .fill(Color32::from_rgba_unmultiplied(220, 80, 80, 26))
                        .rounding(Rounding::same(4.0))
                        .inner_margin(egui::Margin::symmetric(7.0, 5.0))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new("EXCEPCIÓN")
                                    .size(8.5)
                                    .strong()
                                    .color(p.red),
                            );
                            ui.label(
                                egui::RichText::new(exc)
                                    .monospace()
                                    .size(9.5)
                                    .color(p.red),
                            );
                        });
                }
            } else if !is_python || active_rel.is_empty() {
                ui.add_space(5.0);
                ui.label(
                    egui::RichText::new(
                        "Abre un archivo Python (.py) y pulsa F5. El depurador usa sys.settrace y muestra cada paso, la pila, las variables y la salida.",
                    )
                    .size(10.0)
                    .color(p.text_faint),
                );
                ui.add_space(2.0);
                ui.label(
                    egui::RichText::new(
                        "Rust y otros lenguajes siguen usando cargo check (Ctrl+Shift+D) y la consola de tareas.",
                    )
                    .size(9.5)
                    .color(p.text_faint),
                );
            } else {
                ui.add_space(5.0);
                ui.label(
                    egui::RichText::new(format!(
                        "Listo para depurar {active_name}. Pulsa F5; F9 marca un punto de interrupción y F10 avanza línea a línea."
                    ))
                    .size(10.0)
                    .color(p.text_faint),
                );
                ui.add_space(2.0);
                ui.label(
                    egui::RichText::new(
                        "El programa no lee de stdin durante la sesión; su salida aparece en la pestaña de salida.",
                    )
                    .size(9.0)
                    .color(p.text_faint),
                );
            }

            ui.add_space(6.0);
            w::separator(ui, p);
            ui.add_space(4.0);
            w::section_label(ui, p, "Puntos de interrupción");
            if active_rel.is_empty() {
                ui.label(
                    egui::RichText::new("Sin archivo activo.")
                        .size(10.0)
                        .color(p.text_faint),
                );
            } else {
                ui.label(
                    egui::RichText::new(format!("{} · F9 o clic en el margen", active_name))
                        .size(9.5)
                        .color(p.text_faint),
                );
                if bps.is_empty() {
                    ui.label(
                        egui::RichText::new("Ninguno en este archivo.")
                            .size(10.0)
                            .color(p.text_muted),
                    );
                }
                for line in &bps {
                    ui.horizontal(|ui| {
                        let resp = ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(format!("● Ln {line}"))
                                        .monospace()
                                        .size(10.0)
                                        .color(p.red),
                                )
                                .frame(false),
                            )
                            .on_hover_text("Ir a la línea");
                        if resp.clicked() {
                            jump = Some((active_rel.clone(), *line));
                        }
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new("×").size(11.0).color(p.text_faint),
                                )
                                .frame(false),
                            )
                            .on_hover_text("Quitar punto de interrupción")
                            .clicked()
                        {
                            remove_bp = Some(*line);
                        }
                    });
                }
            }

            if !stack.is_empty() {
                ui.add_space(6.0);
                w::section_label(ui, p, "Pila de llamadas");
                for f in stack.iter().rev() {
                    let (rect, resp) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 24.0),
                        Sense::click(),
                    );
                    if resp.hovered() {
                        w::hover_rect(ui, rect, p, false);
                    }
                    let painter = ui.painter();
                    painter.text(
                        rect.left_top() + Vec2::new(7.0, 5.0),
                        Align2::LEFT_TOP,
                        truncate(&format!("{}() · {}:{}", f.func, f.file, f.line), 44),
                        FontId::monospace(9.8),
                        if f.line == cur_line && f.file == cur_file {
                            p.accent
                        } else {
                            p.text_muted
                        },
                    );
                    if resp.clicked() {
                        jump = Some((f.file.clone(), f.line));
                    }
                }
            }

            if paused || !locals.is_empty() {
                ui.add_space(6.0);
                w::section_label(
                    ui,
                    p,
                    &format!("Variables locales · {}", locals.len()),
                );
                if locals.is_empty() {
                    ui.label(
                        egui::RichText::new("Sin variables locales en este ámbito.")
                            .size(10.0)
                            .color(p.text_faint),
                    );
                }
                for (name, value) in &locals {
                    let is_changed = changed.iter().any(|c| c == name);
                    let (rect, resp) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 25.0),
                        Sense::click(),
                    );
                    if resp.hovered() {
                        w::hover_rect(ui, rect, p, false);
                    }
                    let painter = ui.painter();
                    let shown_name = if is_changed {
                        format!("★ {name}")
                    } else {
                        name.clone()
                    };
                    painter.text(
                        rect.left_top() + Vec2::new(7.0, 5.0),
                        Align2::LEFT_TOP,
                        truncate(&shown_name, 14),
                        FontId::monospace(10.0),
                        if is_changed { p.accent } else { p.text_muted },
                    );
                    painter.text(
                        rect.left_top() + Vec2::new(118.0, 5.0),
                        Align2::LEFT_TOP,
                        truncate(value, 26),
                        FontId::monospace(10.0),
                        p.text,
                    );
                    if resp
                        .on_hover_text(format!("{name} = {value}\nClic para copiar"))
                        .clicked()
                    {
                        copy = Some(format!("{name} = {value}"));
                    }
                }
            }

            if !trace.is_empty() {
                ui.add_space(6.0);
                w::section_label(ui, p, "Traza de ejecución · más reciente arriba");
                for e in trace.iter().rev().take(120) {
                    let color = match e.reason.as_str() {
                        "breakpoint" => p.amber,
                        "exception" => p.red,
                        "step" | "next" => p.accent,
                        _ => p.text_muted,
                    };
                    let (rect, resp) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 34.0),
                        Sense::click(),
                    );
                    if resp.hovered() {
                        w::hover_rect(ui, rect, p, false);
                    }
                    let painter = ui.painter();
                    painter.text(
                        rect.left_top() + Vec2::new(7.0, 4.0),
                        Align2::LEFT_TOP,
                        truncate(
                            &format!(
                                "#{} {}:{} · {}()",
                                e.seq, e.file, e.line, e.func
                            ),
                            50,
                        ),
                        FontId::monospace(9.6),
                        color,
                    );
                    let detail = if let Some(exc) = &e.exception {
                        format!("⚠ {exc}")
                    } else if e.summary.is_empty() {
                        debug_reason_label(&e.reason).to_string()
                    } else {
                        format!("{} · {}", debug_reason_label(&e.reason), e.summary)
                    };
                    painter.text(
                        rect.left_top() + Vec2::new(7.0, 18.0),
                        Align2::LEFT_TOP,
                        truncate(&detail, 54),
                        FontId::proportional(9.8),
                        if e.reason == "exception" {
                            p.red
                        } else {
                            p.text_muted
                        },
                    );
                    if resp
                        .on_hover_text("Clic para ir a esta línea")
                        .clicked()
                    {
                        jump = Some((e.file.clone(), e.line));
                    }
                }
            }

            if !output.is_empty() {
                ui.add_space(6.0);
                w::section_label(ui, p, "Salida del programa");
                for line in output.iter().rev().take(80).rev() {
                    let is_error = line.text.contains("Traceback")
                        || line.text.contains("Error")
                        || line.text.contains("Exception");
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&line.text)
                                .monospace()
                                .size(9.4)
                                .color(if is_error { p.red } else { p.text_muted }),
                        )
                        .wrap(),
                    );
                }
            }
        });

    if let Some((file, line)) = jump {
        app.actions.push(Action::OpenFile(file, Some(line)));
        app.main_view = MainView::Editor;
    }
    if let Some(line) = remove_bp {
        app.toggle_breakpoint_for(&active_rel, line);
    }
    if let Some(text) = copy {
        ui.ctx().copy_text(text);
        app.toast("Variable copiada al portapapeles", ToastKind::Ok);
    }
}

fn debug_reason_label(reason: &str) -> &'static str {
    match reason {
        "breakpoint" => "punto de interrupción",
        "exception" => "excepción",
        "next" => "siguiente",
        "step" => "paso",
        _ => "pausa",
    }
}
