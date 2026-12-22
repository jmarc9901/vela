use std::time::Instant;

use egui::{
    Align2, Color32, FontId, Id, Label, Margin, Response, RichText, Rounding, ScrollArea, Sense,
    Stroke, TextEdit, Ui, Vec2,
};

use crate::settings::Settings;
use crate::syntax::{self, Lang, SyntaxColors};
use crate::theme::{self, Palette};

#[derive(Clone)]
pub struct Tab {
    pub id: u64,
    pub rel: String,
    pub name: String,
    pub lang: Lang,
    pub buffer: String,
    pub saved: String,
    pub dirty: bool,
    pub cursor: usize,
    pub scroll_y: f32,
    pub scroll_x: f32,
    pub huge: bool,
    pub last_edit: Option<Instant>,
}

impl Tab {
    pub fn new(id: u64, rel: &str, content: String, huge: bool) -> Self {
        let name = rel.rsplit('/').next().unwrap_or(rel).to_string();
        let lang = Lang::from_path(rel);
        Self {
            id,
            rel: rel.to_string(),
            name,
            lang,
            buffer: content.clone(),
            saved: content,
            dirty: false,
            cursor: 0,
            scroll_y: 0.0,
            scroll_x: 0.0,
            huge,
            last_edit: None,
        }
    }

    pub fn touch(&mut self) {
        self.dirty = self.buffer != self.saved;
        self.last_edit = Some(Instant::now());
    }

    pub fn mark_saved(&mut self) {
        self.saved = self.buffer.clone();
        self.dirty = false;
    }

    pub fn line_col(&self) -> (usize, usize) {
        line_col(&self.buffer, self.cursor)
    }
}

/// Índice de byte del carácter número `char_idx` (egui usa índices de carácter).
pub fn byte_of_char(text: &str, char_idx: usize) -> usize {
    text.char_indices()
        .nth(char_idx)
        .map(|(i, _)| i)
        .unwrap_or(text.len())
}

/// Número de caracteres que hay antes del byte `byte_idx`.
pub fn char_of_byte(text: &str, byte_idx: usize) -> usize {
    let mut b = byte_idx.min(text.len());
    while b > 0 && !text.is_char_boundary(b) {
        b -= 1;
    }
    text[..b].chars().count()
}

pub fn line_col(text: &str, offset: usize) -> (usize, usize) {
    let off = offset.min(text.len());
    let mut line = 1usize;
    let mut col = 1usize;
    for (i, ch) in text.char_indices() {
        if i >= off {
            break;
        }
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (line, col)
}

pub fn offset_of_line(text: &str, line: usize) -> usize {
    if line <= 1 {
        return 0;
    }
    let mut current = 1usize;
    for (i, ch) in text.char_indices() {
        if ch == '\n' {
            current += 1;
            if current == line {
                return i + 1;
            }
        }
    }
    text.len()
}

#[derive(Default)]
pub struct EditorState {
    pub find_open: bool,
    pub find: String,
    pub replace: String,
    pub show_replace: bool,
    pub matches: Vec<usize>,
    pub match_idx: usize,
    pub last_query: String,
    pub pending_goto: Option<usize>,
    pub pending_scroll_y: Option<f32>,
    pub scroll_x: f32,
    pub force_focus: bool,
    pub goto_open: bool,
    pub goto_buf: String,
    pub selection: String,
}

impl EditorState {
    pub fn open_find(&mut self) {
        self.find_open = true;
        self.force_focus = true;
    }

    pub fn recompute(&mut self, buffer: &str) {
        self.matches.clear();
        if self.find.is_empty() {
            return;
        }
        let needle = &self.find;
        let mut from = 0usize;
        while let Some(p) = buffer[from..].find(needle) {
            let abs = from + p;
            self.matches.push(abs);
            from = abs + needle.len().max(1);
            if self.matches.len() > 5000 {
                break;
            }
        }
    }

    pub fn step(&mut self, dir: i32, buffer: &str) {
        if self.matches.is_empty() {
            return;
        }
        let cur = self.match_idx as i32 + dir;
        let n = self.matches.len() as i32;
        let idx = ((cur % n) + n) % n;
        self.match_idx = idx as usize;
        self.pending_goto = self.matches.get(self.match_idx).copied();
        let _ = buffer;
    }
}

pub struct EditorOut {
    pub response: Response,
    pub line: usize,
    pub col: usize,
    pub selected_chars: usize,
    pub changed: bool,
    /// Doble clic o Ctrl+clic sobre un identificador.
    pub goto_request: bool,
    /// Línea cuyo punto de interrupción se pidió alternar desde la canaleta.
    pub toggle_breakpoint: Option<usize>,
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut Ui,
    tab: &mut Tab,
    p: &Palette,
    settings: &Settings,
    st: &mut EditorState,
    budget: usize,
    breakpoints: &[usize],
    debug_line: Option<usize>,
) -> EditorOut {
    // Paleta de sintaxis y tamaño de fuente
    let colors = SyntaxColors::from(p);
    let font_size = settings.font_size;
    let mono = FontId::monospace(font_size);
    let row_h = ui.fonts(|f| f.row_height(&mono));
    let plain = tab.huge || tab.buffer.len() > budget || tab.lang == Lang::Plain;

    if st.find_open {
        find_bar(ui, p, st, tab);
    }

    let id = Id::new(("vela-editor", tab.id));
    let editor_height = ui.available_height();
    let gutter_w = 54.0;

    if let Some(off) = st.pending_goto.take() {
        let mut ts = egui::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
        // `off` es un desplazamiento en bytes; egui usa índices de carácter.
        let ci = char_of_byte(&tab.buffer, off);
        let cr = egui::text_selection::CCursorRange::one(egui::text::CCursor::new(ci));
        ts.cursor.set_char_range(Some(cr));
        ts.store(ui.ctx(), id);
        ui.memory_mut(|m| m.request_focus(id));
        let (line, _) = line_col(&tab.buffer, off);
        st.pending_scroll_y = Some(((line as f32 - 1.0) * row_h - editor_height * 0.35).max(0.0));
    }

    let mut gutter_rect = egui::Rect::NOTHING;
    let mut caret_off = tab.cursor;
    let mut out_cursor: Option<usize> = None;

    let lang = if plain { Lang::Plain } else { tab.lang };
    let mut layouter = |ui: &Ui, text: &str, wrap_width_arg: f32| {
        let width = if settings.wrap {
            wrap_width_arg
        } else {
            f32::INFINITY
        };
        let job = syntax::highlight(text, lang, &colors, font_size, width);
        ui.fonts(|f| f.layout_job(job))
    };

    let rows = tab.buffer.lines().count().max(1);
    let scroll_area = {
        let mut sa = ScrollArea::both()
            .id_salt(("vela-scroll", tab.id))
            .auto_shrink([false, false]);
        if let Some(y) = st.pending_scroll_y.take() {
            sa = sa
                .vertical_scroll_offset(y)
                .horizontal_scroll_offset(st.scroll_x);
        }
        sa
    };

    let inner = ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(gutter_w, editor_height), Sense::hover());
        gutter_rect = rect;

        let scroll = scroll_area.show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let te = TextEdit::multiline(&mut tab.buffer)
                .id(id)
                .font(mono.clone())
                .code_editor()
                .lock_focus(true)
                .frame(false)
                .margin(Margin::symmetric(10.0, 6.0))
                .desired_width(f32::INFINITY)
                .desired_rows(rows.max(24))
                .layouter(&mut layouter);
            let out = te.show(ui);
            if let Some(range) = out.cursor_range {
                out_cursor = Some(byte_of_char(&tab.buffer, range.primary.ccursor.index));
            }
            out
        });

        if let Some(c) = out_cursor {
            caret_off = c;
        }
        tab.cursor = caret_off;
        tab.scroll_y = scroll.state.offset.y;
        st.scroll_x = scroll.state.offset.x;

        let changed = scroll.inner.response.changed();
        let goto_request = scroll.inner.response.double_clicked()
            || (scroll.inner.response.clicked() && ui.input(|i| i.modifiers.command));
        let sel = scroll
            .inner
            .cursor_range
            .map(|r| {
                let ca = r.primary.ccursor.index.min(r.secondary.ccursor.index);
                let cb = r.primary.ccursor.index.max(r.secondary.ccursor.index);
                let a = byte_of_char(&tab.buffer, ca);
                let b = byte_of_char(&tab.buffer, cb);
                tab.buffer.get(a..b).map(|s| s.chars().count()).unwrap_or(0)
            })
            .unwrap_or(0);
        let sel_text = scroll
            .inner
            .cursor_range
            .and_then(|r| {
                let ca = r.primary.ccursor.index.min(r.secondary.ccursor.index);
                let cb = r.primary.ccursor.index.max(r.secondary.ccursor.index);
                let a = byte_of_char(&tab.buffer, ca);
                let b = byte_of_char(&tab.buffer, cb);
                tab.buffer.get(a..b).map(|s| s.to_string())
            })
            .unwrap_or_default();

        (scroll.state.offset, changed, sel, sel_text, goto_request)
    });

    let (offset, changed, selected_chars, sel_text, goto_request) = inner.inner;
    // Al abrir la paleta o mover el foco a otro panel, TextEdit pierde el foco
    // y cursor_range pasa a None. Conservamos la última selección real para que
    // los plugins y la IA sigan recibiendo el texto que el usuario seleccionó.
    if st.selection.is_empty() || ui.memory(|m| m.focused() == Some(id)) {
        st.selection = sel_text;
    }
    if changed {
        tab.touch();
    }

    // Canaleta: números de línea pintados con el mismo desplazamiento vertical.
    let line_count = tab.buffer.lines().count().max(1) + usize::from(tab.buffer.ends_with('\n'));
    let gutter_resp = ui
        .interact(
            gutter_rect,
            Id::new(("vela-gutter", tab.id)),
            Sense::click(),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let mut toggle_breakpoint: Option<usize> = None;
    if gutter_resp.clicked() {
        if let Some(pos) = gutter_resp.interact_pointer_pos() {
            let idx = ((pos.y - gutter_rect.top() - 6.0 + offset.y) / row_h).floor();
            if idx >= 0.0 && (idx as usize) < line_count {
                toggle_breakpoint = Some(idx as usize + 1);
            }
        }
    }
    let painter = ui.painter_at(gutter_rect);
    painter.rect_filled(gutter_rect, Rounding::ZERO, p.editor_bg);
    painter.line_segment(
        [
            egui::pos2(gutter_rect.right() - 1.0, gutter_rect.top()),
            egui::pos2(gutter_rect.right() - 1.0, gutter_rect.bottom()),
        ],
        Stroke::new(1.0_f32, p.line_soft),
    );

    let first = ((offset.y - 6.0) / row_h).floor().max(0.0) as usize;
    let visible = (gutter_rect.height() / row_h).ceil() as usize + 2;
    let (caret_line, _) = line_col(&tab.buffer, tab.cursor);
    let num_font = FontId::monospace((font_size - 1.5).max(9.0));

    for i in first..(first + visible).min(line_count) {
        let y = gutter_rect.top() + 6.0 - offset.y + i as f32 * row_h;
        if y < gutter_rect.top() - row_h || y > gutter_rect.bottom() {
            continue;
        }
        let line_no = i + 1;
        let is_current = line_no == caret_line;
        let is_debug = debug_line == Some(line_no);
        let is_breakpoint = breakpoints.binary_search(&line_no).is_ok();
        if is_debug {
            painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(gutter_rect.left(), y),
                    Vec2::new(gutter_w - 1.0, row_h),
                ),
                Rounding::ZERO,
                p.accent_soft,
            );
            painter.line_segment(
                [
                    egui::pos2(gutter_rect.left(), y + 2.0),
                    egui::pos2(gutter_rect.left(), y + row_h - 2.0),
                ],
                Stroke::new(2.5_f32, p.accent),
            );
        } else if is_current {
            painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(gutter_rect.left(), y),
                    Vec2::new(gutter_w - 1.0, row_h),
                ),
                Rounding::ZERO,
                p.bg_hover.gamma_multiply(0.5),
            );
            painter.line_segment(
                [
                    egui::pos2(gutter_rect.left(), y + 2.0),
                    egui::pos2(gutter_rect.left(), y + row_h - 2.0),
                ],
                Stroke::new(2.0_f32, p.accent),
            );
        }
        if is_breakpoint || is_debug {
            let center = egui::pos2(gutter_rect.left() + 9.0, y + row_h * 0.5);
            if is_breakpoint {
                painter.circle_filled(center, 3.6, p.red);
                if is_debug {
                    painter.circle_stroke(center, 5.4, Stroke::new(1.2_f32, p.accent));
                }
            } else {
                painter.circle_stroke(center, 3.6, Stroke::new(1.5_f32, p.accent));
            }
        }
        painter.text(
            egui::pos2(gutter_rect.right() - 10.0, y + row_h * 0.5),
            Align2::RIGHT_CENTER,
            format!("{}", line_no),
            num_font.clone(),
            if is_debug {
                p.accent
            } else if is_current {
                p.text
            } else {
                p.gutter
            },
        );
    }

    // Auto-scroll suave cuando el cursor sale del área visible.
    let caret_y = 6.0 + (caret_line.saturating_sub(1)) as f32 * row_h;
    let view_h = editor_height;
    if caret_y < offset.y || caret_y + row_h > offset.y + view_h - 4.0 {
        st.pending_scroll_y = Some((caret_y - view_h * 0.4).max(0.0));
        ui.ctx().request_repaint();
    }

    // Encontrar siguiente/previo con Enter dentro de la barra
    if st.find_open {
        let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
        if enter {
            let dir = if ui.input(|i| i.modifiers.shift) {
                -1
            } else {
                1
            };
            st.step(dir, &tab.buffer);
        }
    }

    let (line, col) = line_col(&tab.buffer, caret_off);
    EditorOut {
        response: inner.response,
        line,
        col,
        selected_chars,
        changed,
        goto_request,
        toggle_breakpoint,
    }
}

fn find_bar(ui: &mut Ui, p: &Palette, st: &mut EditorState, tab: &mut Tab) {
    egui::Frame::none()
        .fill(p.bg_elev)
        .stroke(Stroke::new(1.0_f32, p.line_soft))
        .rounding(Rounding::same(theme::R_MD))
        .inner_margin(Margin::symmetric(8.0, 6.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let resp = ui.add(
                    TextEdit::singleline(&mut st.find)
                        .hint_text("Buscar en el archivo")
                        .desired_width(180.0)
                        .font(FontId::proportional(12.0)),
                );
                if st.force_focus {
                    resp.request_focus();
                    st.force_focus = false;
                }
                if st.find != st.last_query {
                    st.last_query = st.find.clone();
                    st.match_idx = 0;
                    st.recompute(&tab.buffer);
                    if let Some(m) = st.matches.first() {
                        st.pending_goto = Some(*m);
                    }
                }
                let count = if st.matches.is_empty() {
                    "0".to_string()
                } else {
                    format!("{}/{}", st.match_idx + 1, st.matches.len())
                };
                ui.label(RichText::new(count).size(10.0).color(p.text_faint));
                if ui
                    .add(
                        egui::Button::new(RichText::new("↑").size(11.0))
                            .min_size(Vec2::new(22.0, 20.0)),
                    )
                    .clicked()
                {
                    st.step(-1, &tab.buffer);
                }
                if ui
                    .add(
                        egui::Button::new(RichText::new("↓").size(11.0))
                            .min_size(Vec2::new(22.0, 20.0)),
                    )
                    .clicked()
                {
                    st.step(1, &tab.buffer);
                }
                if ui
                    .add(
                        egui::Button::new(RichText::new("Aa").size(10.0).color(p.text_muted))
                            .min_size(Vec2::new(24.0, 20.0)),
                    )
                    .clicked()
                {
                    st.show_replace = !st.show_replace;
                }
                if st.show_replace {
                    let r = ui.add(
                        TextEdit::singleline(&mut st.replace)
                            .hint_text("Reemplazar")
                            .desired_width(160.0)
                            .font(FontId::proportional(12.0)),
                    );
                    let _ = r;
                    if ui
                        .add(egui::Button::new(RichText::new("Reemplazar").size(10.5)))
                        .clicked()
                    {
                        if let Some(m) = st.matches.get(st.match_idx).copied() {
                            let end = m + st.find.len();
                            if end <= tab.buffer.len() {
                                tab.buffer.replace_range(m..end, &st.replace);
                                tab.touch();
                                st.recompute(&tab.buffer);
                                st.pending_goto = Some(m);
                            }
                        }
                    }
                    if ui
                        .add(egui::Button::new(RichText::new("Todo").size(10.5)))
                        .clicked()
                    {
                        tab.buffer = tab.buffer.replace(&st.find, &st.replace);
                        tab.touch();
                        st.recompute(&tab.buffer);
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("×").size(13.0).color(p.text_muted))
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::NONE),
                        )
                        .clicked()
                    {
                        st.find_open = false;
                    }
                });
            });
        });
    ui.add_space(2.0);
}

pub fn context_label(tab: &Tab) -> String {
    let (l, c) = tab.line_col();
    format!("Ln {l}, Col {c}")
}

pub fn breadcrumb(ui: &mut Ui, p: &Palette, rel: &str, lang: Lang) {
    ui.horizontal(|ui| {
        let parts: Vec<&str> = rel.split('/').collect();
        for (i, part) in parts.iter().enumerate() {
            if i > 0 {
                ui.label(RichText::new("/").size(10.5).color(p.text_faint));
            }
            let last = i + 1 == parts.len();
            ui.label(RichText::new(*part).size(11.5).color(if last {
                p.text_muted
            } else {
                p.text_faint
            }));
        }
        ui.add_space(6.0);
        ui.label(RichText::new(lang.label()).size(9.5).color(p.text_faint));
    });
}

pub fn empty_editor(ui: &mut Ui, p: &Palette) {
    ui.vertical_centered(|ui| {
        ui.add_space(80.0);
        ui.add(Label::new(
            RichText::new("Sin archivo abierto")
                .size(13.0)
                .color(p.text_faint),
        ));
        ui.add_space(4.0);
        ui.add(Label::new(
            RichText::new("Abre un archivo del explorador o usa Ctrl+P")
                .size(11.0)
                .color(p.text_faint),
        ));
    });
}
