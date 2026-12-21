use egui::{Context, FontId, RichText, ScrollArea, Sense, Stroke, TextEdit, Ui, Vec2};

use crate::ai;
use crate::app::{MainView, ToastKind, VelaApp};
use crate::icons::{paint_icon, Icon};
use crate::settings::{self, PerfMode, ProviderKind, LINK};
use crate::theme::{self, Palette};
use crate::widgets as w;

pub fn settings_view(app: &mut VelaApp, ui: &mut Ui) {
    let p = app.palette;
    if let Some(rx) = app.ai.probe_rx.take() {
        match rx.try_recv() {
            Ok(Ok(names)) => {
                app.ai.models = names;
                app.toast("Proveedor conectado", ToastKind::Ok);
            }
            Ok(Err(e)) => app.toast(e, ToastKind::Error),
            Err(std::sync::mpsc::TryRecvError::Empty) => app.ai.probe_rx = Some(rx),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {}
        }
    }

    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.add_space(22.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("Ajustes").size(21.0).strong().color(p.text));
                    ui.label(
                        RichText::new("Todo se guarda en tu equipo. Vela no tiene cuentas ni telemetría.")
                            .size(11.0)
                            .color(p.text_faint),
                    );
                });
            });
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.add_space(22.0);
                ui.vertical(|ui| {
                    ui.set_max_width(780.0);

                    // Apariencia
                    section(ui, &p, "Apariencia", "La identidad de Vela es un punto de partida, no una jaula.");
                    wrap(ui, &p, "Tema", |ui| {
                        let themes: Vec<(&'static str, &'static str)> =
                            app.themes.iter().map(|t| (t.name, t.label)).collect();
                        ui.horizontal_wrapped(|ui| {
                            for (name, label) in &themes {
                                let selected = *name == app.settings.theme;
                                if w::chip(ui, &p, label, selected).clicked() {
                                    app.set_palette(name, ui.ctx());
                                }
                            }
                        });
                        let mut size = app.settings.font_size;
                        ui.add(
                            egui::Slider::new(&mut size, 10.0..=22.0)
                                .text("tamaño del código")
                                .step_by(0.5),
                        );
                        if (size - app.settings.font_size).abs() > 0.01 {
                            app.settings.font_size = size;
                            app.settings_dirty = true;
                            theme::apply(ui.ctx(), &p, size);
                        }
                        if ui.checkbox(&mut app.settings.reduce_motion, "reducir movimiento").changed() {
                            app.settings_dirty = true;
                        }
                        let mut anim = app.settings.reduce_motion;
                        ui.label(
                            RichText::new(format!(
                                "Animaciones: {} · modo efectivo: {}",
                                if anim { "desactivadas" } else { "sutiles" },
                                app.perf.label()
                            ))
                            .size(9.5)
                            .color(p.text_faint),
                        );
                        anim = false;
                        let _ = anim;
                    });
                    ui.add_space(12.0);

                    // Editor
                    section(ui, &p, "Editor", "Sin ceremonias: archivo, cursor, guardado.");
                    wrap(ui, &p, "Comportamiento", |ui| {
                        let mut tabs = app.settings.tab_size as i32;
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("tabulación").size(10.5).color(p.text_muted));
                            if ui.add(egui::DragValue::new(&mut tabs).range(2..=8)).changed() {
                                app.settings.tab_size = tabs.max(1) as usize;
                                app.settings_dirty = true;
                            }
                            ui.add_space(12.0);
                            if ui.checkbox(&mut app.settings.autosave, "guardado automático").changed() {
                                app.settings_dirty = true;
                            }
                            if app.settings.autosave {
                                let mut ms = app.settings.autosave_ms as i32;
                                if ui.add(egui::DragValue::new(&mut ms).range(300..=5000).suffix(" ms")).changed() {
                                    app.settings.autosave_ms = ms.max(300) as u64;
                                    app.settings_dirty = true;
                                }
                            }
                        });
                        if ui.checkbox(&mut app.settings.wrap, "ajustar líneas largas").changed() {
                            app.settings_dirty = true;
                        }
                    });
                    ui.add_space(12.0);

                    // Rendimiento
                    section(ui, &p, "Rendimiento", "El gobernador ajusta el trabajo a tu máquina.");
                    wrap(ui, &p, "Perfil", |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for mode in [PerfMode::Auto, PerfMode::Brisa, PerfMode::Marea, PerfMode::Tormenta] {
                                let selected = app.settings.perf_mode == mode;
                                if w::chip(ui, &p, mode.label(), selected).clicked() {
                                    app.set_perf(mode);
                                }
                            }
                        });
                        ui.label(
                            RichText::new(format!(
                                "{} núcleos · {} fps · {:.1} ms por cuadro · resaltado hasta {} KB · {} nodos en el mapa",
                                app.perf.cores,
                                app.perf.fps as i32,
                                app.perf.frame_ms,
                                app.perf.budget_bytes() / 1024,
                                app.perf.max_nodes()
                            ))
                            .size(9.5)
                            .color(p.text_faint),
                        );
                        ui.label(
                            RichText::new("Brisa: mínimo consumo (PC modestos). Marea: equilibrio. Tormenta: todo activo.")
                                .size(10.0)
                                .color(p.text_muted),
                        );
                    });
                    ui.add_space(12.0);

                    // IA
                    section(ui, &p, "Inteligencia artificial", "Local por defecto. La nube es una decisión, no un requisito.");
                    wrap(ui, &p, "Proveedor", |ui| {
                        egui::ComboBox::from_id_salt("provider-kind")
                            .selected_text(app.settings.ai.kind.label())
                            .width(280.0)
                            .show_ui(ui, |ui| {
                                for kind in [ProviderKind::Ollama, ProviderKind::OpenAi, ProviderKind::Custom] {
                                    if ui.selectable_label(app.settings.ai.kind == kind, kind.label()).clicked() {
                                        app.settings.ai.kind = kind;
                                        if app.settings.ai.base_url == ProviderKind::Ollama.default_base()
                                            || app.settings.ai.base_url == ProviderKind::OpenAi.default_base()
                                            || app.settings.ai.base_url == ProviderKind::Custom.default_base()
                                        {
                                            app.settings.ai.base_url = kind.default_base().to_string();
                                        }
                                        app.settings_dirty = true;
                                    }
                                }
                            });
                        let mut base = app.settings.ai.base_url.clone();
                        if ui
                            .add(
                                TextEdit::singleline(&mut base)
                                    .hint_text("http://127.0.0.1:11434")
                                    .desired_width(360.0)
                                    .font(FontId::monospace(11.0)),
                            )
                            .changed()
                        {
                            app.settings.ai.base_url = base;
                            app.settings_dirty = true;
                        }
                        ui.label(
                            RichText::new(format!(
                                "destino: {} · {}",
                                ai::host_of(&app.settings.ai.base_url),
                                if ai::is_local(&app.settings.ai.base_url) { "local" } else { "nube" }
                            ))
                            .size(9.5)
                            .color(if ai::is_local(&app.settings.ai.base_url) { p.green } else { p.amber }),
                        );
                        let mut model = app.settings.ai.model.clone();
                        if ui
                            .add(
                                TextEdit::singleline(&mut model)
                                    .hint_text("qwen2.5-coder:7b")
                                    .desired_width(300.0)
                                    .font(FontId::monospace(11.0)),
                            )
                            .changed()
                        {
                            app.settings.ai.model = model;
                            app.settings_dirty = true;
                        }
                        ui.horizontal(|ui| {
                            if w::ghost_button(ui, &p, "Probar conexión").clicked() {
                                let rx = ai::probe(&app.settings.ai, ui.ctx().clone());
                                app.ai.probe_rx = Some(rx);
                            }
                            if !app.ai.models.is_empty() {
                                ui.label(
                                    RichText::new(format!("{} modelos detectados", app.ai.models.len()))
                                        .size(9.5)
                                        .color(p.text_faint),
                                );
                            }
                        });
                        if !app.ai.models.is_empty() {
                            egui::ScrollArea::horizontal()
                                .id_salt("models")
                                .max_height(26.0)
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        for m in app.ai.models.clone() {
                                            let selected = app.settings.ai.model == m;
                                            if w::chip(ui, &p, &m, selected).clicked() {
                                                app.settings.ai.model = m;
                                                app.settings_dirty = true;
                                            }
                                        }
                                    });
                                });
                        }
                        ui.add_space(4.0);
                        if ui
                            .checkbox(&mut app.settings.ai.strict_local, "Modo Marea estricto (solo proveedores locales)")
                            .changed()
                        {
                            app.settings_dirty = true;
                        }
                        ui.label(
                            RichText::new("Con el modo estricto activo, Vela rechaza cualquier URL que no sea de tu equipo o red local.")
                                .size(9.5)
                                .color(p.text_faint),
                        );
                        let mut temp = app.settings.ai.temperature;
                        if ui
                            .add(egui::Slider::new(&mut temp, 0.0..=1.2).text("temperatura").step_by(0.05))
                            .changed()
                        {
                            app.settings.ai.temperature = temp;
                            app.settings_dirty = true;
                        }
                        let mut max_tokens = app.settings.ai.max_tokens as i32;
                        if ui
                            .add(egui::DragValue::new(&mut max_tokens).range(128..=8000).suffix(" tokens"))
                            .changed()
                        {
                            app.settings.ai.max_tokens = max_tokens.max(128) as u32;
                            app.settings_dirty = true;
                        }
                        let mut ctx_chars = app.settings.ai.context_chars as i32;
                        if ui
                            .add(egui::DragValue::new(&mut ctx_chars).range(2000..=60000).suffix(" caracteres de contexto"))
                            .changed()
                        {
                            app.settings.ai.context_chars = ctx_chars.max(1000) as usize;
                            app.settings_dirty = true;
                        }
                        ui.label(
                            RichText::new("La clave API se mantiene solo en memoria (o en la variable VELA_API_KEY). Nunca se escribe en disco.")
                                .size(9.5)
                                .color(p.text_faint),
                        );
                        ui.add(
                            TextEdit::singleline(&mut app.settings.ai.api_key)
                                .password(true)
                                .hint_text("clave API (solo en memoria)")
                                .desired_width(300.0)
                                .font(FontId::monospace(11.0)),
                        );
                    });
                    ui.add_space(12.0);

                    // Privacidad
                    section(ui, &p, "Privacidad", "Lo que sale de tu máquina, escrito con nombres y apellidos.");
                    wrap(ui, &p, "Registro", |ui| {
                        let total: usize = app.ai.ledger.iter().map(|e| e.sent).sum();
                        let cloud = app.ai.ledger.iter().filter(|e| !e.local).count();
                        ui.label(
                            RichText::new(format!(
                                "{} llamadas · {:.1} KB enviados · {} a la nube · cero telemetría",
                                app.ai.ledger.len(),
                                total as f32 / 1024.0,
                                cloud
                            ))
                            .size(10.5)
                            .color(p.text_muted),
                        );
                        ui.horizontal(|ui| {
                            if w::ghost_button(ui, &p, "Ver en el panel IA").clicked() {
                                app.ai.show_ledger = true;
                                app.settings.dock_open = true;
                                app.settings_dirty = true;
                            }
                            if w::ghost_button(ui, &p, "Abrir archivo").clicked() {
                                settings::ensure_dirs();
                                settings::open_external(&settings::ledger_path().to_string_lossy());
                            }
                            if w::ghost_button(ui, &p, "Borrar registro").clicked() {
                                let _ = std::fs::write(settings::ledger_path(), "");
                                app.ai.ledger.clear();
                                app.toast("Registro local borrado", ToastKind::Ok);
                            }
                        });
                    });
                    ui.add_space(12.0);

                    // Plugins
                    section(ui, &p, "Plugins", "Extensiones sin tienda: procesos aislados con permisos declarados.");
                    wrap(ui, &p, "Confianza", |ui| {
                        if app.settings.plugin_trust.is_empty() {
                            ui.label(
                                RichText::new("Todavía no has autorizado ningún plugin.")
                                    .size(10.0)
                                    .color(p.text_faint),
                            );
                        } else {
                            for (id, key) in app.settings.plugin_trust.clone() {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(format!("{id}  ·  {key}")).size(9.5).color(p.text_muted));
                                    if ui.small_button("revocar").clicked() {
                                        app.settings.plugin_trust.remove(&id);
                                        app.settings_dirty = true;
                                    }
                                });
                            }
                        }
                        ui.horizontal(|ui| {
                            if w::ghost_button(ui, &p, "Abrir carpeta de plugins").clicked() {
                                settings::ensure_dirs();
                                settings::open_external(&settings::plugins_dir().to_string_lossy());
                            }
                            if ui.small_button("recargar").clicked() {
                                let root = app.ws.root.clone();
                                app.plugins.discover(root.as_deref());
                                app.plugins.start_trusted(&app.settings);
                            }
                        });
                    });
                    ui.add_space(12.0);

                    // Notch
                    section(ui, &p, "Notch", "El estado de tu build, siempre a la vista.");
                    wrap(ui, &p, "Ventana flotante", |ui| {
                        if ui.checkbox(&mut app.settings.notch, "mostrar Notch siempre encima").changed() {
                            app.settings_dirty = true;
                        }
                        ui.label(
                            RichText::new("Ventana sin bordes, transparente y arrastrable. Muestra proyecto, rama, cambios, IA, modo y FPS. Esc la cierra.")
                                .size(9.5)
                                .color(p.text_faint),
                        );
                    });
                    ui.add_space(12.0);

                    // Atajos
                    section(ui, &p, "Atajos", "Todo se puede usar sin ratón y cada atajo es tuyo: edítalo o déjalo vacío para desactivarlo.");
                    wrap(ui, &p, "Combinaciones", |ui| {
                        let mut restore = false;
                        for def in crate::shortcuts::DEFS {
                            let current = app
                                .settings
                                .shortcuts
                                .get(def.id)
                                .cloned()
                                .unwrap_or_default();
                            let invalid = !current.trim().is_empty()
                                && crate::shortcuts::parse(&current).is_none();
                            ui.horizontal(|ui| {
                                ui.add_sized(
                                    [230.0, 18.0],
                                    egui::Label::new(
                                        RichText::new(def.label).size(10.5).color(p.text_muted),
                                    ),
                                );
                                let mut buf = current.clone();
                                let resp = ui.add(
                                    TextEdit::singleline(&mut buf)
                                        .desired_width(140.0)
                                        .font(FontId::monospace(10.0)),
                                );
                                if resp.changed() {
                                    app.settings.shortcuts.insert(
                                        def.id.to_string(),
                                        buf.trim().to_string(),
                                    );
                                    app.settings_dirty = true;
                                }
                                if invalid {
                                    ui.label(RichText::new("inválido").size(9.0).color(p.red));
                                } else if current.trim().is_empty() {
                                    ui.label(
                                        RichText::new("desactivado")
                                            .size(9.0)
                                            .color(p.text_faint),
                                    );
                                }
                            });
                        }
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if w::ghost_button(ui, &p, "Restaurar atajos").clicked() {
                                restore = true;
                            }
                            ui.label(
                                RichText::new(
                                    "Formato: Ctrl+Shift+P, Alt+K, F12, Shift+F12. Sin modificador solo se admite F1–F35, Esc o Tab.",
                                )
                                .size(9.0)
                                .color(p.text_faint),
                            );
                        });
                        if restore {
                            app.settings.shortcuts = crate::shortcuts::defaults();
                            app.settings_dirty = true;
                            app.toast("Atajos restaurados", ToastKind::Ok);
                        }
                    });
                    ui.add_space(12.0);

                    // Datos
                    section(ui, &p, "Datos y autoría", "Portable, inspeccionable, tuyo.");
                    wrap(ui, &p, "Rutas", |ui| {
                        settings::ensure_dirs();
                        ui.label(
                            RichText::new(settings::data_dir().to_string_lossy())
                                .monospace()
                                .size(10.0)
                                .color(p.text_muted),
                        );
                        ui.horizontal(|ui| {
                            if w::ghost_button(ui, &p, "Abrir configuración").clicked() {
                                settings::open_external(&settings::data_dir().to_string_lossy());
                            }
                            if w::ghost_button(ui, &p, "Guardar ahora").clicked() {
                                app.save_settings();
                                app.toast("Ajustes guardados", ToastKind::Ok);
                            }
                        });
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new("Tus personalizaciones viven aquí y en .vela/ del proyecto. El código fuente de Vela no se toca.")
                                .size(9.5)
                                .color(p.text_faint),
                        );
                    });
                    ui.add_space(10.0);

                    author(ui, &p);
                    ui.add_space(24.0);
                });
            });
        });
    let _ = MainView::Settings;
}

fn section(ui: &mut Ui, p: &Palette, title: &str, desc: &str) {
    ui.add_space(2.0);
    ui.label(RichText::new(title).size(14.0).strong().color(p.text));
    ui.label(RichText::new(desc).size(10.5).color(p.text_faint));
    ui.add_space(7.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().line_segment(
        [rect.left_center(), rect.right_center()],
        Stroke::new(1.0, p.line_soft),
    );
    ui.add_space(6.0);
}

fn wrap(ui: &mut Ui, p: &Palette, label: &str, add: impl FnOnce(&mut Ui)) {
    egui::Frame::none()
        .inner_margin(egui::Margin::symmetric(2.0, 4.0))
        .show(ui, |ui| {
            if !label.is_empty() {
                ui.label(
                    RichText::new(label.to_uppercase())
                        .size(9.0)
                        .strong()
                        .color(p.text_faint),
                );
                ui.add_space(3.0);
            }
            add(ui);
        });
}

fn author(ui: &mut Ui, p: &Palette) {
    egui::Frame::none()
        .fill(p.bg_elev)
        .stroke(Stroke::new(1.0, p.line))
        .rounding(egui::Rounding::same(theme::R_LG))
        .inner_margin(egui::Margin::symmetric(16.0, 13.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::hover());
                let painter = ui.painter();
                painter.rect_filled(rect, egui::Rounding::same(10.0), p.bg_input);
                paint_icon(
                    painter,
                    Icon::Constellation,
                    rect.shrink(7.0),
                    p.accent,
                );
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("Vela").size(15.0).strong().color(p.text));
                    ui.label(
                        RichText::new(format!(
                            "v{} · Juan Marcos Bravo Medina (JMarc)",
                            settings::APP_VERSION
                        ))
                        .size(10.0)
                        .color(p.text_muted),
                    );
                    ui.label(
                        RichText::new("Santiago de Cuba · código abierto · MIT")
                            .size(9.5)
                            .color(p.text_faint),
                    );
                });
            });
            ui.add_space(6.0);
            let link = ui.add(
                egui::Label::new(
                    RichText::new(LINK)
                        .size(10.5)
                        .color(p.blue),
                )
                .sense(Sense::click()),
            );
            if link.clicked() {
                settings::open_external(LINK);
            }
        });
}
