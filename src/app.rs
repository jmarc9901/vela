use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{self, Context, Key, Modifiers};
use egui::ViewportCommand;

use crate::ai::{self, AiEvent, LedgerEntry, Msg, Role};
use crate::console::ConsoleState;
use crate::constellation::ConstellationState;
use crate::debugger::DebuggerState;
use crate::diagnostics::DiagnosticState;
use crate::editor::{offset_of_line, EditorState, Tab};
use crate::git::GitState;
use crate::perf::PerfState;
use crate::plugins::{PluginEvent, PluginHost};
use crate::settings::{self, PerfMode, PortableSession, Settings};
use crate::symbols::SymbolIndex;
use crate::theme::{self, Palette};
use crate::workspace::{SearchState, Workspace};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MainView {
    Editor,
    Map,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PaletteMode {
    Files,
    Commands,
    Goto,
    Complete,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Ok,
    Warn,
    Error,
}

pub struct Toast {
    pub text: String,
    pub kind: ToastKind,
    pub until: Instant,
}

pub struct PaletteItem {
    pub id: String,
    pub title: String,
    pub hint: String,
    pub icon: crate::icons::Icon,
}

pub struct PaletteUi {
    pub open: bool,
    pub mode: PaletteMode,
    pub query: String,
    pub selected: usize,
    pub just_opened: bool,
    pub items: Vec<PaletteItem>,
}

impl Default for PaletteUi {
    fn default() -> Self {
        Self {
            open: false,
            mode: PaletteMode::Commands,
            query: String::new(),
            selected: 0,
            just_opened: false,
            items: Vec::new(),
        }
    }
}

pub struct PendingPatch {
    pub path: String,
    pub old: String,
    pub new: String,
    pub full: bool,
}

pub enum Modal {
    NewFile {
        dir: String,
        name: String,
    },
    NewFolder {
        dir: String,
        name: String,
    },
    Rename {
        rel: String,
        name: String,
    },
    RenameSymbol {
        from: String,
        to: String,
        count: usize,
    },
    Delete {
        path: String,
        is_dir: bool,
    },
    CloseTab(usize),
    TrustPlugin(usize),
    Patch(PendingPatch),
    Quit,
    Error(String, String),
}

pub enum Action {
    OpenFile(String, Option<usize>),
    CloseTab(usize),
    SaveTab(usize),
    SaveAll,
    ReloadTab(usize),
    ToggleDir(String),
    RefreshWorkspace,
    OpenWorkspaceDialog,
    OpenWorkspace(PathBuf),
    SetView(String),
    NewFile(String),
    NewFolder(String),
    Rename(String),
    Delete(String, bool),
    StartMap,
    RunTask(String),
    GitRefresh,
    GitInit,
    OpenSettings,
    ToggleNotch,
    PluginStart(usize),
    RunCommand(String),
    ApplyPatch(String, String, bool),
    Quit(bool),
    AskAi(&'static str),
    GoToDefinition,
    FindReferences,
    RenameSymbol,
    RunDiagnostics,
    DebugStart,
    DebugStepOver,
    DebugStepInto,
    DebugStop,
    ToggleBreakpoint(Option<usize>),
}

pub struct AiState {
    pub messages: Vec<Msg>,
    pub input: String,
    pub streaming: bool,
    pub rx: Option<std::sync::mpsc::Receiver<AiEvent>>,
    pub cancel: Arc<AtomicBool>,
    pub error: Option<String>,
    pub ledger: Vec<LedgerEntry>,
    pub kind: String,
    pub show_ledger: bool,
    pub probe_rx: Option<std::sync::mpsc::Receiver<Result<Vec<String>, String>>>,
    pub models: Vec<String>,
    pub context_files: Vec<String>,
}

impl Default for AiState {
    fn default() -> Self {
        Self {
            messages: Vec::new(),
            input: String::new(),
            streaming: false,
            rx: None,
            cancel: Arc::new(AtomicBool::new(false)),
            error: None,
            ledger: ai::load_ledger(),
            kind: String::new(),
            show_ledger: false,
            probe_rx: None,
            models: Vec::new(),
            context_files: Vec::new(),
        }
    }
}

pub struct VelaApp {
    pub(crate) settings: Settings,
    pub(crate) palette: Palette,
    pub(crate) themes: Vec<Palette>,
    pub(crate) ws: Workspace,
    pub(crate) tabs: Vec<Tab>,
    pub(crate) active: usize,
    /// Pestaña que se muestra en la segunda mitad del editor. `active` es
    /// siempre la pestaña del panel que tiene el foco.
    pub(crate) split_tab: Option<usize>,
    pub(crate) split_focus: bool,
    pub(crate) split_editor: EditorState,
    pub(crate) next_id: u64,
    pub(crate) editor: EditorState,
    pub(crate) search: SearchState,
    pub(crate) map: ConstellationState,
    pub(crate) ai: AiState,
    pub(crate) git: GitState,
    pub(crate) console: ConsoleState,
    pub(crate) plugins: PluginHost,
    pub(crate) perf: PerfState,
    pub(crate) view: String,
    pub(crate) main_view: MainView,
    pub(crate) palette_ui: PaletteUi,
    pub(crate) modal: Option<Modal>,
    pub(crate) toasts: Vec<Toast>,
    pub(crate) notes: String,
    pub(crate) actions: Vec<Action>,
    pub(crate) settings_dirty: bool,
    pub(crate) settings_edited: Instant,
    pub(crate) sidebar_visible: bool,
    pub(crate) show_about: bool,
    pub(crate) quitting: bool,
    pub(crate) focus_ai: bool,
    pub(crate) focus_search: bool,
    pub(crate) focus_notes: bool,
    pub(crate) session_dirty: bool,
    pub(crate) last_session_save: Instant,
    pub(crate) status: String,
    pub(crate) ledger_open: bool,
    pub(crate) show_hud: bool,
    pub(crate) started: Instant,
    pub(crate) last_ctx: Option<Context>,
    pub(crate) commit_msg: String,
    /// Editor de tareas de la Consola (`.vela/tasks.json`).
    pub(crate) tasks_editing: bool,
    pub(crate) tasks_dirty: bool,
    /// Vista previa del diff completo en el panel de git.
    pub(crate) git_show_diff: bool,
    pub(crate) git_diff: String,
    /// Índice del archivo activo: definiciones y usos.
    pub(crate) symbols: Option<SymbolIndex>,
    pub(crate) symbols_tab: u64,
    pub(crate) cursor_symbol: Option<String>,
    pub(crate) diagnostics: DiagnosticState,
    /// Depurador visual de Python (paso a paso, pila, variables y traza).
    pub(crate) debugger: DebuggerState,
}

impl VelaApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        settings::ensure_dirs();
        theme::install_fonts(&cc.egui_ctx);
        let settings = Settings::load();
        let mut themes = theme::Palette::BUILTIN.to_vec();
        themes.extend(theme::load_user_palettes());
        let palette = themes
            .iter()
            .copied()
            .find(|p| p.name == settings.theme)
            .unwrap_or(theme::Palette::MAREA);
        theme::apply(&cc.egui_ctx, &palette, settings.font_size);

        let mut app = Self {
            settings,
            palette,
            themes,
            ws: Workspace::default(),
            tabs: Vec::new(),
            active: 0,
            split_tab: None,
            split_focus: false,
            split_editor: EditorState::default(),
            next_id: 1,
            editor: EditorState::default(),
            search: SearchState::default(),
            map: ConstellationState::default(),
            ai: AiState::default(),
            git: GitState::default(),
            console: ConsoleState::default(),
            plugins: PluginHost::default(),
            perf: PerfState::default(),
            view: "explorer".into(),
            main_view: MainView::Editor,
            palette_ui: PaletteUi::default(),
            modal: None,
            toasts: Vec::new(),
            notes: String::new(),
            actions: Vec::new(),
            settings_dirty: false,
            settings_edited: Instant::now(),
            sidebar_visible: true,
            show_about: false,
            quitting: false,
            focus_ai: false,
            focus_search: false,
            focus_notes: false,
            session_dirty: false,
            last_session_save: Instant::now(),
            status: "Listo".into(),
            ledger_open: false,
            show_hud: false,
            started: Instant::now(),
            last_ctx: None,
            commit_msg: String::new(),
            tasks_editing: false,
            tasks_dirty: false,
            git_show_diff: false,
            git_diff: String::new(),
            symbols: None,
            symbols_tab: 0,
            cursor_symbol: None,
            diagnostics: DiagnosticState::default(),
            debugger: DebuggerState::default(),
        };
        app.view = app.settings.sidebar_view.clone();
        app.ai.show_ledger = app.settings.ai_show_ledger;

        if let Some(path) = app.settings.last_workspace.clone() {
            let p = PathBuf::from(&path);
            if p.is_dir() {
                app.open_workspace(p);
            }
        }
        app
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        self.tabs.get(self.active)
    }

    pub fn active_tab_mut(&mut self) -> Option<&mut Tab> {
        self.tabs.get_mut(self.active)
    }

    /// Activa una pestaña respetando los dos paneles del editor.
    pub fn activate_tab(&mut self, idx: usize) {
        if idx >= self.tabs.len() {
            return;
        }
        if self.split_tab == Some(idx) {
            self.focus_pane(!self.split_focus);
        } else {
            self.active = idx;
            self.editor.pending_scroll_y = Some(self.tabs[idx].scroll_y);
        }
        self.main_view = MainView::Editor;
    }

    /// Cambia el foco entre el panel izquierdo (`false`) y el derecho (`true`).
    pub fn focus_pane(&mut self, right: bool) {
        let Some(other) = self.split_tab else {
            return;
        };
        if right == self.split_focus || other == self.active || other >= self.tabs.len() {
            self.split_focus = right;
            return;
        }
        self.split_tab = Some(self.active);
        self.active = other;
        std::mem::swap(&mut self.editor, &mut self.split_editor);
        self.split_focus = right;
        if let Some(tab) = self.tabs.get(self.active) {
            self.editor.pending_scroll_y = Some(tab.scroll_y);
        }
    }

    /// Divide el editor o vuelve a una sola columna.
    pub fn toggle_split(&mut self) {
        if self.split_tab.take().is_some() {
            self.split_focus = false;
            self.status = "Vista dividida cerrada".into();
            return;
        }
        if self.tabs.len() < 2 {
            self.toast(
                "Abre al menos dos archivos para dividir el editor",
                ToastKind::Warn,
            );
            return;
        }
        let other = (self.active + 1) % self.tabs.len();
        self.split_tab = Some(other);
        self.split_focus = false;
        self.split_editor = EditorState::default();
        if let Some(tab) = self.tabs.get(other) {
            self.split_editor.pending_scroll_y = Some(tab.scroll_y);
        }
        self.status = "Vista dividida: clic en un panel para darle el foco".into();
    }

    /// Reconstruye el índice del archivo activo (definiciones y usos).
    pub fn refresh_symbols(&mut self) {
        if let Some(tab) = self.tabs.get(self.active) {
            // En archivos enormes el índice se desactiva para no frenar la escritura.
            if tab.huge || tab.buffer.len() > 1_000_000 {
                self.symbols = None;
                self.symbols_tab = tab.id;
                self.cursor_symbol = None;
                return;
            }
            self.symbols = Some(SymbolIndex::build(&tab.buffer, tab.lang));
            self.symbols_tab = tab.id;
            self.cursor_symbol = self
                .symbols
                .as_ref()
                .and_then(|idx| idx.word_at(tab.cursor).map(str::to_string));
        } else {
            self.symbols = None;
            self.symbols_tab = 0;
            self.cursor_symbol = None;
        }
    }

    pub fn current_symbol(&self) -> Option<String> {
        let tab = self.tabs.get(self.active)?;
        let idx = self.symbols.as_ref()?;
        if self.symbols_tab != tab.id {
            return None;
        }
        idx.word_at(tab.cursor).map(str::to_string)
    }

    pub fn goto_definition(&mut self) {
        let Some(sym) = self.current_symbol() else {
            self.toast("Coloca el cursor sobre un identificador", ToastKind::Warn);
            return;
        };
        let def = self
            .symbols
            .as_ref()
            .and_then(|idx| idx.definitions(&sym).first().cloned());
        match def {
            Some(d) => {
                self.main_view = MainView::Editor;
                self.editor.pending_goto = Some(d.start);
                self.status = format!("Definición de {sym} · línea {}", d.line);
                self.toast(format!("{sym} · {}", d.kind.label()), ToastKind::Info);
            }
            None => self.toast(
                format!("No hay definición para {sym} en este archivo"),
                ToastKind::Warn,
            ),
        }
    }

    pub fn find_references(&mut self) {
        self.main_view = MainView::Editor;
        self.sidebar_visible = true;
        self.set_view("references");
        if let Some(sym) = self.current_symbol() {
            let n = self
                .symbols
                .as_ref()
                .map(|i| i.usage_count(&sym))
                .unwrap_or(0);
            self.status = format!("{sym} · {n} usos");
        }
    }

    pub fn start_rename_symbol(&mut self) {
        let Some(sym) = self.current_symbol() else {
            self.toast("Coloca el cursor sobre un identificador", ToastKind::Warn);
            return;
        };
        let count = self
            .symbols
            .as_ref()
            .map(|i| i.usage_count(&sym))
            .unwrap_or(0);
        self.modal = Some(Modal::RenameSymbol {
            to: sym.clone(),
            from: sym,
            count,
        });
    }

    pub fn apply_symbol_rename(&mut self, from: &str, to: &str) {
        if from == to || to.is_empty() {
            return;
        }
        let occurrences = self
            .symbols
            .as_ref()
            .map(|idx| idx.occurrences(from))
            .unwrap_or_default();
        if occurrences.is_empty() {
            self.toast(
                format!("Sin usos de {from} para renombrar"),
                ToastKind::Warn,
            );
            return;
        }
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        let mut buffer = tab.buffer.clone();
        for occ in occurrences.iter().rev() {
            if occ.start <= occ.end && occ.end <= buffer.len() {
                buffer.replace_range(occ.start..occ.end, to);
            }
        }
        tab.buffer = buffer;
        tab.touch();
        self.session_dirty = true;
        self.refresh_symbols();
        self.toast(
            format!("{from} → {to} · {} uso(s)", occurrences.len()),
            ToastKind::Ok,
        );
    }

    pub fn run_diagnostics(&mut self) {
        let Some(root) = self.ws.root.clone() else {
            self.toast("Abre una carpeta antes de diagnosticar", ToastKind::Warn);
            return;
        };
        let rel = self.active_tab().map(|t| t.rel.clone());
        let started = match rel.as_deref() {
            Some(rel) if !rel.is_empty() => self.diagnostics.run_file(&root, rel),
            _ => self.diagnostics.run(&root),
        };
        if started {
            self.main_view = MainView::Editor;
            self.set_view("references");
            let msg = self.diagnostics.last_message.clone();
            self.toast(msg, ToastKind::Info);
        } else {
            let msg = self.diagnostics.last_message.clone();
            self.toast(msg, ToastKind::Warn);
        }
    }

    pub fn debug_start(&mut self) {
        if self.debugger.active {
            if self.debugger.paused {
                self.debug_continue();
            } else {
                self.toast("El depurador ya está en ejecución", ToastKind::Info);
            }
            return;
        }
        let Some(root) = self.ws.root.clone() else {
            self.toast("Abre una carpeta antes de depurar", ToastKind::Warn);
            return;
        };
        let Some(tab) = self.active_tab() else {
            self.toast(
                "Abre un archivo Python (.py), JavaScript (.js) o TypeScript (.ts) para depurar",
                ToastKind::Warn,
            );
            return;
        };
        let lower = tab.rel.to_ascii_lowercase();
        let supported = lower.ends_with(".py")
            || lower.ends_with(".pyw")
            || lower.ends_with(".js")
            || lower.ends_with(".mjs")
            || lower.ends_with(".cjs")
            || lower.ends_with(".ts")
            || lower.ends_with(".tsx");
        if !supported {
            self.toast(
                "El depurador visual ejecuta Python, JavaScript y TypeScript",
                ToastKind::Warn,
            );
            self.status = "Depurador visual: abre .py, .js o .ts".into();
            return;
        }
        let rel = tab.rel.clone();
        if tab.dirty {
            let idx = self.active;
            self.save_tab(idx);
        }
        if self.active_tab().map(|t| t.dirty).unwrap_or(true) {
            self.toast(
                "No se pudo guardar el archivo antes de depurar",
                ToastKind::Error,
            );
            return;
        }
        match self.debugger.start(&root, &rel) {
            Ok(()) => {
                self.main_view = MainView::Editor;
                self.set_view("debug");
                self.status = format!("Depurando {rel}…");
                self.toast(
                    "Depurador iniciado · F10 paso, F11 entrar, F5 continuar",
                    ToastKind::Info,
                );
            }
            Err(e) => {
                self.status = e.clone();
                self.toast(e, ToastKind::Error);
            }
        }
    }

    fn run_debugger_step(&mut self, action: &str) {
        if !self.debugger.active {
            self.toast(
                "Inicia el depurador con F5 sobre un archivo .py",
                ToastKind::Info,
            );
            return;
        }
        if !self.debugger.paused {
            self.toast(
                "El programa está en ejecución; espera la pausa o detenlo",
                ToastKind::Info,
            );
            return;
        }
        let ok = match action {
            "next" => self.debugger.step_over(),
            "step" => self.debugger.step_into(),
            "continue" => self.debugger.continue_run(),
            _ => false,
        };
        if ok {
            self.status = format!("Depurador · {}", self.debugger.status);
        } else {
            self.toast("No se pudo enviar la orden al depurador", ToastKind::Error);
        }
    }

    pub fn debug_continue(&mut self) {
        self.run_debugger_step("continue");
    }

    pub fn debug_step_over(&mut self) {
        self.run_debugger_step("next");
    }

    pub fn debug_step_into(&mut self) {
        self.run_debugger_step("step");
    }

    pub fn debug_stop(&mut self) {
        let had = self.debugger.active;
        self.debugger.stop();
        if had {
            self.status = "Depurador detenido".into();
            self.toast("Depurador detenido", ToastKind::Info);
        }
    }

    /// Alterna un punto de interrupción en `rel:line` y actualiza la sesión activa.
    pub fn toggle_breakpoint_for(&mut self, rel: &str, line: usize) {
        if rel.is_empty() || line == 0 {
            return;
        }
        let root = self.ws.root.clone();
        let added = self.debugger.toggle_breakpoint(root.as_deref(), rel, line);
        let msg = if added {
            format!("Punto de interrupción añadido en {rel}:{line}")
        } else {
            format!("Punto de interrupción eliminado en {rel}:{line}")
        };
        self.status = msg.clone();
        self.toast(msg, ToastKind::Info);
    }

    pub fn toggle_breakpoint_at_cursor(&mut self) {
        let Some(tab) = self.active_tab() else {
            self.toast(
                "Abre un archivo para marcar puntos de interrupción",
                ToastKind::Warn,
            );
            return;
        };
        let rel = tab.rel.clone();
        let line = tab.line_col().0;
        self.toggle_breakpoint_for(&rel, line);
    }

    pub fn toast(&mut self, text: impl Into<String>, kind: ToastKind) {
        self.toasts.push(Toast {
            text: text.into(),
            kind,
            until: Instant::now() + Duration::from_secs(4),
        });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
    }

    pub fn set_palette(&mut self, name: &str, ctx: &Context) {
        if let Some(p) = self.themes.iter().copied().find(|p| p.name == name) {
            self.palette = p;
            theme::apply(ctx, &p, self.settings.font_size);
            self.settings.theme = name.to_string();
            self.settings_dirty = true;
        }
    }

    pub fn set_view(&mut self, view: &str) {
        self.view = view.to_string();
        self.sidebar_visible = true;
        self.settings.sidebar_view = view.to_string();
        self.settings_dirty = true;
        if view == "search" {
            self.focus_search = true;
        }
        if view == "session" {
            self.focus_notes = false;
        }
    }

    pub fn open_palette(&mut self, mode: PaletteMode) {
        self.palette_ui.open = true;
        self.palette_ui.mode = mode;
        self.palette_ui.query.clear();
        self.palette_ui.selected = 0;
        self.palette_ui.just_opened = true;
        self.palette_ui.items = self.build_palette_items(mode);
    }

    /// Abre la paleta de completado con el prefijo del identificador bajo el cursor.
    pub fn open_completion(&mut self) {
        let prefix = self
            .active_tab()
            .map(|t| prefix_at(&t.buffer, t.cursor))
            .unwrap_or_default();
        self.open_palette(PaletteMode::Complete);
        self.palette_ui.query = prefix;
    }

    /// Sustituye el identificador bajo el cursor por `word`.
    pub fn insert_completion(&mut self, word: &str) {
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        let bytes = tab.buffer.as_bytes();
        let cursor = tab.cursor.min(bytes.len());
        let mut start = cursor;
        while start > 0 && is_ident_byte(bytes[start - 1]) {
            start -= 1;
        }
        while start > 0 && !tab.buffer.is_char_boundary(start) {
            start -= 1;
        }
        let mut end = cursor;
        while end < bytes.len() && is_ident_byte(bytes[end]) {
            end += 1;
        }
        if start > end || start > tab.buffer.len() || end > tab.buffer.len() {
            return;
        }
        tab.buffer.replace_range(start..end, word);
        tab.cursor = start + word.len();
        tab.touch();
        self.session_dirty = true;
        self.editor.pending_goto = Some(tab.cursor);
        self.refresh_symbols();
        self.status = format!("Insertado: {word}");
    }

    pub fn build_palette_items(&self, mode: PaletteMode) -> Vec<PaletteItem> {
        let mut out = Vec::new();
        match mode {
            PaletteMode::Commands => {
                for (id, title, hint) in self.commands() {
                    out.push(PaletteItem {
                        id: format!("cmd:{id}"),
                        title,
                        hint,
                        icon: crate::icons::Icon::Spark,
                    });
                }
                for theme in &self.themes {
                    out.push(PaletteItem {
                        id: format!("theme:{}", theme.name),
                        title: format!("Tema: {}", theme.label),
                        hint: String::new(),
                        icon: crate::icons::Icon::Palette,
                    });
                }
                for (pi, ci, plugin, title) in self.plugins.commands() {
                    out.push(PaletteItem {
                        id: format!("plugin:{pi}:{ci}"),
                        title,
                        hint: format!("plugin · {plugin}"),
                        icon: crate::icons::Icon::Plug,
                    });
                }
                for (i, t) in self.console.tasks.iter().enumerate() {
                    out.push(PaletteItem {
                        id: format!("task:{i}"),
                        title: format!("Ejecutar: {}", t.name),
                        hint: t.cmd.clone(),
                        icon: crate::icons::Icon::Terminal,
                    });
                }
            }
            PaletteMode::Files => {
                for f in self.ws.files().take(5000) {
                    out.push(PaletteItem {
                        id: format!("file:{}", f.rel),
                        title: f.name.clone(),
                        hint: f.rel.clone(),
                        icon: crate::icons::Icon::File,
                    });
                }
            }
            PaletteMode::Complete => {
                let lang = self
                    .active_tab()
                    .map(|t| t.lang)
                    .unwrap_or(crate::syntax::Lang::Plain);
                let mut names: Vec<String> = self
                    .symbols
                    .as_ref()
                    .map(|i| i.words.iter().map(|w| w.name.clone()).collect())
                    .unwrap_or_default();
                names.extend(crate::symbols::keywords(lang).iter().map(|s| s.to_string()));
                names.sort();
                names.dedup();
                for name in names {
                    let hint = self
                        .symbols
                        .as_ref()
                        .and_then(|i| {
                            i.definitions(&name)
                                .first()
                                .map(|d| d.kind.label().to_string())
                        })
                        .unwrap_or_else(|| "palabra del archivo".into());
                    out.push(PaletteItem {
                        id: format!("insert:{name}"),
                        title: name,
                        hint,
                        icon: crate::icons::Icon::Spark,
                    });
                }
            }
            PaletteMode::Goto => {}
        }
        out
    }

    pub fn commands(&self) -> Vec<(String, String, String)> {
        let mut v: Vec<(String, String, String)> = vec![
            (
                "file.save".into(),
                "Guardar archivo".into(),
                "Ctrl+S".into(),
            ),
            (
                "file.saveAll".into(),
                "Guardar todo".into(),
                "Ctrl+Shift+S".into(),
            ),
            (
                "file.new".into(),
                "Nuevo archivo".into(),
                "en la carpeta activa".into(),
            ),
            (
                "file.newFolder".into(),
                "Nueva carpeta".into(),
                String::new(),
            ),
            (
                "file.reload".into(),
                "Recargar desde disco".into(),
                String::new(),
            ),
            (
                "ws.open".into(),
                "Abrir carpeta…".into(),
                "Ctrl+Shift+O".into(),
            ),
            ("ws.refresh".into(), "Refrescar árbol".into(), String::new()),
            (
                "ws.map".into(),
                "Ver constelación del proyecto".into(),
                "Ctrl+Shift+M".into(),
            ),
            (
                "ws.exportSession".into(),
                "Exportar sesión portable…".into(),
                ".vela.json".into(),
            ),
            (
                "ws.importSession".into(),
                "Importar sesión portable…".into(),
                String::new(),
            ),
            (
                "view.split".into(),
                "Dividir / unir editor en dos paneles".into(),
                "Ctrl+Alt+S".into(),
            ),
            (
                "view.explorer".into(),
                "Ver explorador".into(),
                String::new(),
            ),
            (
                "view.search".into(),
                "Buscar en el proyecto".into(),
                "Ctrl+Shift+F".into(),
            ),
            (
                "view.session".into(),
                "Ver sesión y bitácora".into(),
                String::new(),
            ),
            ("view.plugins".into(), "Ver plugins".into(), String::new()),
            (
                "view.console".into(),
                "Ver consola".into(),
                "Ctrl+Shift+J".into(),
            ),
            (
                "view.references".into(),
                "Ver referencias y diagnóstico".into(),
                "Shift+F12".into(),
            ),
            (
                "view.debug".into(),
                "Ver depurador visual".into(),
                "F5".into(),
            ),
            (
                "debug.start".into(),
                "Depurar archivo (Python/JS/TS) / continuar".into(),
                "F5".into(),
            ),
            (
                "debug.step_over".into(),
                "Depurador: siguiente línea".into(),
                "F10".into(),
            ),
            (
                "debug.step_into".into(),
                "Depurador: entrar en llamada".into(),
                "F11".into(),
            ),
            (
                "debug.stop".into(),
                "Depurador: detener sesión".into(),
                "Shift+F5".into(),
            ),
            (
                "debug.breakpoint".into(),
                "Depurador: punto de interrupción en la línea actual".into(),
                "F9".into(),
            ),
            ("symbol.goto".into(), "Ir a definición".into(), "F12".into()),
            (
                "symbol.refs".into(),
                "Buscar referencias del símbolo".into(),
                "Shift+F12".into(),
            ),
            (
                "symbol.rename".into(),
                "Renombrar símbolo".into(),
                "F2".into(),
            ),
            (
                "symbol.complete".into(),
                "Completar identificador".into(),
                "Ctrl+Espacio".into(),
            ),
            (
                "diag.run".into(),
                "Diagnosticar archivo activo".into(),
                "Ctrl+Shift+D".into(),
            ),
            ("view.settings".into(), "Ajustes".into(), "Ctrl+,".into()),
            (
                "git.refresh".into(),
                "Actualizar estado de git".into(),
                String::new(),
            ),
            (
                "git.init".into(),
                "Inicializar repositorio git".into(),
                String::new(),
            ),
            (
                "ai.explain".into(),
                "IA: explicar selección".into(),
                String::new(),
            ),
            ("ai.tests".into(), "IA: generar tests".into(), String::new()),
            (
                "ai.review".into(),
                "IA: revisar archivo".into(),
                String::new(),
            ),
            (
                "ai.commit".into(),
                "IA: redactar mensaje de commit".into(),
                String::new(),
            ),
            (
                "ai.focus".into(),
                "Abrir colaborador IA".into(),
                "Ctrl+J".into(),
            ),
            (
                "perf.auto".into(),
                "Rendimiento: automático".into(),
                String::new(),
            ),
            (
                "perf.brisa".into(),
                "Rendimiento: Brisa (mínimo)".into(),
                String::new(),
            ),
            (
                "perf.marea".into(),
                "Rendimiento: Marea (equilibrado)".into(),
                String::new(),
            ),
            (
                "perf.tormenta".into(),
                "Rendimiento: Tormenta (máximo)".into(),
                String::new(),
            ),
            (
                "notch.toggle".into(),
                "Mostrar/ocultar Notch".into(),
                "Ctrl+Shift+N".into(),
            ),
            ("help.about".into(), "Acerca de Vela".into(), String::new()),
            ("app.quit".into(), "Salir de Vela".into(), String::new()),
        ];
        if self.settings.ai.strict_local {
            v.push((
                "ai.strict_off".into(),
                "Desactivar Modo Marea estricto".into(),
                "permite proveedores en la nube".into(),
            ));
        } else {
            v.push((
                "ai.strict_on".into(),
                "Activar Modo Marea estricto".into(),
                "solo IA local".into(),
            ));
        }
        v
    }

    pub fn run_command(&mut self, id: &str, ctx: &Context) {
        if let Some(word) = id.strip_prefix("insert:") {
            self.insert_completion(word);
            return;
        }
        match id {
            "file.save" => self.save_active(),
            "file.saveAll" => self.save_all(),
            "file.new" => {
                let dir = self
                    .active_tab()
                    .and_then(|t| t.rel.rsplit_once('/').map(|(d, _)| d.to_string()))
                    .unwrap_or_default();
                self.modal = Some(Modal::NewFile {
                    dir,
                    name: String::new(),
                });
            }
            "file.newFolder" => {
                let dir = self
                    .active_tab()
                    .and_then(|t| t.rel.rsplit_once('/').map(|(d, _)| d.to_string()))
                    .unwrap_or_default();
                self.modal = Some(Modal::NewFolder {
                    dir,
                    name: String::new(),
                });
            }
            "file.reload" => {
                if !self.tabs.is_empty() {
                    self.actions.push(Action::ReloadTab(self.active));
                }
            }
            "ws.open" => self.actions.push(Action::OpenWorkspaceDialog),
            "ws.refresh" => self.actions.push(Action::RefreshWorkspace),
            "ws.map" => self.actions.push(Action::StartMap),
            "ws.exportSession" => self.export_session(),
            "ws.importSession" => self.import_session(),
            "view.split" => self.toggle_split(),
            "view.explorer" => self.set_view("explorer"),
            "view.search" => self.set_view("search"),
            "view.session" => self.set_view("session"),
            "view.plugins" => self.set_view("plugins"),
            "view.console" => self.set_view("console"),
            "view.references" => self.find_references(),
            "view.debug" => {
                self.main_view = MainView::Editor;
                self.set_view("debug");
            }
            "debug.start" => self.actions.push(Action::DebugStart),
            "debug.step_over" => self.actions.push(Action::DebugStepOver),
            "debug.step_into" => self.actions.push(Action::DebugStepInto),
            "debug.stop" => self.actions.push(Action::DebugStop),
            "debug.breakpoint" => self.actions.push(Action::ToggleBreakpoint(None)),
            "symbol.goto" => self.actions.push(Action::GoToDefinition),
            "symbol.refs" => self.actions.push(Action::FindReferences),
            "symbol.rename" => self.actions.push(Action::RenameSymbol),
            "symbol.complete" => self.open_completion(),
            "diag.run" => self.actions.push(Action::RunDiagnostics),
            "view.settings" => {
                self.main_view = MainView::Settings;
                self.sidebar_visible = false;
            }
            "git.refresh" => self.actions.push(Action::GitRefresh),
            "git.init" => self.actions.push(Action::GitInit),
            "ai.explain" => self.actions.push(Action::AskAi("explain")),
            "ai.tests" => self.actions.push(Action::AskAi("tests")),
            "ai.review" => self.actions.push(Action::AskAi("review")),
            "ai.commit" => self.actions.push(Action::AskAi("commit")),
            "ai.focus" => {
                self.settings.dock_open = true;
                self.focus_ai = true;
                self.settings_dirty = true;
            }
            "perf.auto" => self.set_perf(PerfMode::Auto),
            "perf.brisa" => self.set_perf(PerfMode::Brisa),
            "perf.marea" => self.set_perf(PerfMode::Marea),
            "perf.tormenta" => self.set_perf(PerfMode::Tormenta),
            "notch.toggle" => self.actions.push(Action::ToggleNotch),
            "help.about" => self.show_about = true,
            "app.quit" => {
                self.save_settings();
                self.save_session();
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            "ai.strict_on" => {
                self.settings.ai.strict_local = true;
                self.settings_dirty = true;
                self.toast(
                    "Modo Marea estricto activado: solo proveedores locales",
                    ToastKind::Ok,
                );
            }
            "ai.strict_off" => {
                self.settings.ai.strict_local = false;
                self.settings_dirty = true;
                self.toast(
                    "Modo estricto desactivado. Revisa el registro de privacidad.",
                    ToastKind::Warn,
                );
            }
            other if other.starts_with("file:") => {
                self.actions
                    .push(Action::OpenFile(other[5..].to_string(), None));
            }
            other if other.starts_with("theme:") => {
                self.set_palette(&other[6..], ctx);
                self.palette_ui.open = false;
            }
            other if other.starts_with("plugin:") => {
                let mut it = other.split(':').skip(1);
                let p = it.next().and_then(|s| s.parse::<usize>().ok());
                let c = it.next().and_then(|s| s.parse::<usize>().ok());
                if let (Some(p), Some(c)) = (p, c) {
                    self.invoke_plugin(p, c);
                }
            }
            other if other.starts_with("task:") => {
                if let Ok(i) = other[5..].parse::<usize>() {
                    if let Some(t) = self.console.tasks.get(i).cloned() {
                        self.actions.push(Action::RunTask(t.cmd));
                    }
                }
            }
            other if other.starts_with("goto:") => {
                if let Ok(line) = other[5..].parse::<usize>() {
                    if let Some(root) = self.ws.root.clone() {
                        let _ = root;
                    }
                    self.editor.pending_goto = Some(offset_of_line(
                        self.active_tab().map(|t| t.buffer.as_str()).unwrap_or(""),
                        line,
                    ));
                    self.main_view = MainView::Editor;
                }
            }
            _ => {}
        }
    }

    pub fn set_perf(&mut self, mode: PerfMode) {
        self.settings.perf_mode = mode;
        self.settings_dirty = true;
        let e = self.perf.label();
        self.toast(format!("Perfil de rendimiento: {e}"), ToastKind::Info);
    }

    pub fn invoke_plugin(&mut self, pi: usize, ci: usize) {
        let path = self.active_tab().map(|t| t.rel.clone()).unwrap_or_default();
        let selection = self.editor.selection.clone();
        let file = self.active_tab().map(|t| t.buffer.clone());
        let ok = self
            .plugins
            .invoke(pi, ci, &path, &selection, file.as_deref());
        if !ok {
            self.toast("El plugin no respondió", ToastKind::Warn);
        }
    }

    pub fn open_file(&mut self, rel: String, line: Option<usize>) {
        if let Some(idx) = self.tabs.iter().position(|t| t.rel == rel) {
            self.activate_tab(idx);
            if let Some(l) = line {
                self.editor.pending_goto = Some(offset_of_line(&self.tabs[idx].buffer, l));
            }
            self.editor.pending_scroll_y = Some(self.tabs[idx].scroll_y);
            return;
        }
        match self.ws.read(&rel) {
            Ok(text) => {
                let huge = text.len() > self.perf.budget_bytes() * 3;
                let id = self.next_id;
                self.next_id += 1;
                let mut tab = Tab::new(id, &rel, text, huge);
                if let Some(l) = line {
                    tab.cursor = offset_of_line(&tab.buffer, l);
                    self.editor.pending_goto = Some(tab.cursor);
                }
                self.tabs.push(tab);
                self.active = self.tabs.len() - 1;
                self.main_view = MainView::Editor;
                self.session_dirty = true;
                self.status = format!("Abierto {rel}");
            }
            Err(e) => self.toast(format!("No se pudo abrir {rel}: {e}"), ToastKind::Error),
        }
    }

    pub fn save_tab(&mut self, idx: usize) {
        let Some(tab) = self.tabs.get(idx) else {
            return;
        };
        let rel = tab.rel.clone();
        let content = tab.buffer.clone();
        match self.ws.write(&rel, &content) {
            Ok(_) => {
                if let Some(t) = self.tabs.get_mut(idx) {
                    t.mark_saved();
                }
                self.status = format!("Guardado {rel}");
                if let Some(root) = self.ws.root.clone() {
                    self.git.refresh(&root);
                }
                self.map.built_for = None;
            }
            Err(e) => self.toast(format!("No se pudo guardar {rel}: {e}"), ToastKind::Error),
        }
    }

    pub fn save_active(&mut self) {
        if !self.tabs.is_empty() {
            let idx = self.active;
            self.save_tab(idx);
        }
    }

    pub fn save_all(&mut self) {
        for i in 0..self.tabs.len() {
            if self.tabs[i].dirty {
                self.save_tab(i);
            }
        }
    }

    pub fn close_tab(&mut self, idx: usize) {
        if idx >= self.tabs.len() {
            return;
        }
        if self.tabs[idx].dirty {
            self.modal = Some(Modal::CloseTab(idx));
            return;
        }
        let closes_focused = idx == self.active;
        let closes_other = self.split_tab == Some(idx);
        self.tabs.remove(idx);
        if closes_focused || closes_other {
            self.split_tab = None;
            self.split_focus = false;
        } else if let Some(other) = self.split_tab {
            if other > idx {
                self.split_tab = Some(other - 1);
            }
        }
        if idx < self.active {
            self.active -= 1;
        }
        if self.active >= self.tabs.len() {
            self.active = self.tabs.len().saturating_sub(1);
        }
        if self.split_tab == Some(self.active) {
            self.split_tab = None;
            self.split_focus = false;
        }
        self.session_dirty = true;
    }

    pub fn open_workspace(&mut self, path: PathBuf) {
        if !path.is_dir() {
            self.toast("La carpeta no existe", ToastKind::Error);
            return;
        }
        self.tabs.clear();
        self.active = 0;
        self.split_tab = None;
        self.split_focus = false;
        self.split_editor = EditorState::default();
        self.notes.clear();
        self.debugger.stop();
        self.debugger.load_breakpoints(&path);
        self.ws.open(path.clone(), &self.settings.ignored);
        self.settings.push_recent(&path);
        self.settings_dirty = true;
        self.save_settings();
        self.git.refresh(&path);
        self.console.tasks = settings::load_tasks(&path);
        if !settings::tasks_path(&path).exists() {
            // Deja el archivo visible para que el usuario pueda versionarlo o editarlo.
            let _ = settings::save_tasks(&path, &self.console.tasks);
        }
        self.tasks_editing = false;
        self.tasks_dirty = false;
        self.console.cwd = Some(path.clone());
        self.map.invalidate();
        self.plugins.discover(Some(&path));
        self.plugins.start_trusted(&self.settings);
        self.status = format!("Carpeta abierta: {}", path.display());
        self.main_view = MainView::Editor;
        self.load_session(&path);
        self.session_dirty = false;
        self.last_session_save = Instant::now();
    }

    pub fn load_session(&mut self, root: &std::path::Path) {
        let Some(s) = PortableSession::load(root) else {
            return;
        };
        self.notes = s.notes.clone();
        let mut tabs = Vec::new();
        for rel in s.tabs {
            if let Ok(text) = self.ws.read(&rel) {
                let id = self.next_id;
                self.next_id += 1;
                let tab = Tab::new(id, &rel, text, false);
                tabs.push(tab);
            }
        }
        self.tabs = tabs;
        if let Some(idx) = self.tabs.iter().position(|t| t.rel == s.active) {
            self.active = idx;
        } else {
            self.active = 0;
        }
    }

    pub fn save_session(&mut self) {
        let Some(root) = self.ws.root.clone() else {
            return;
        };
        let mut s = PortableSession::new(&self.ws.name, &root.to_string_lossy());
        s.tabs = self.tabs.iter().map(|t| t.rel.clone()).collect();
        s.active = self.active_tab().map(|t| t.rel.clone()).unwrap_or_default();
        s.notes = self.notes.clone();
        s.save(&root);
        self.session_dirty = false;
        self.last_session_save = Instant::now();
    }

    pub fn export_session(&mut self) {
        let Some(root) = self.ws.root.clone() else {
            self.toast(
                "Abre una carpeta antes de exportar la sesión",
                ToastKind::Warn,
            );
            return;
        };
        let mut s = PortableSession::new(&self.ws.name, &root.to_string_lossy());
        s.tabs = self.tabs.iter().map(|t| t.rel.clone()).collect();
        s.active = self.active_tab().map(|t| t.rel.clone()).unwrap_or_default();
        s.notes = self.notes.clone();
        let default_name = format!("{}.vela.json", self.ws.name);
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Sesión de Vela", &["json", "vela"])
            .set_file_name(&default_name)
            .save_file()
        {
            if let Ok(text) = serde_json::to_string_pretty(&s) {
                match std::fs::write(&path, text) {
                    Ok(_) => self.toast("Sesión exportada", ToastKind::Ok),
                    Err(e) => self.toast(format!("No se pudo exportar: {e}"), ToastKind::Error),
                }
            }
        }
    }

    pub fn import_session(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Sesión de Vela", &["json", "vela"])
            .pick_file()
        else {
            return;
        };
        let Ok(text) = std::fs::read_to_string(&path) else {
            self.toast("No se pudo leer el archivo de sesión", ToastKind::Error);
            return;
        };
        let Ok(s) = serde_json::from_str::<PortableSession>(&text) else {
            self.toast(
                "El archivo no es una sesión de Vela válida",
                ToastKind::Error,
            );
            return;
        };
        let root = PathBuf::from(&s.workspace);
        if root.is_dir() && self.ws.root.as_ref() != Some(&root) {
            self.open_workspace(root);
        }
        self.notes = s.notes;
        self.tabs.clear();
        for rel in s.tabs {
            if let Ok(text) = self.ws.read(&rel) {
                let id = self.next_id;
                self.next_id += 1;
                self.tabs.push(Tab::new(id, &rel, text, false));
            }
        }
        if let Some(idx) = self.tabs.iter().position(|t| t.rel == s.active) {
            self.active = idx;
        }
        self.main_view = MainView::Editor;
        self.toast("Sesión restaurada", ToastKind::Ok);
    }

    pub fn refresh_git(&mut self) {
        if let Some(root) = self.ws.root.clone() {
            self.git.refresh(&root);
        }
        self.refresh_git_diff();
    }

    /// Recalcula el diff solo cuando la vista previa está visible.
    pub fn refresh_git_diff(&mut self) {
        if !self.git_show_diff {
            return;
        }
        if let Some(root) = self.ws.root.clone() {
            self.git_diff = self.git.diff_all(&root);
        }
    }

    pub fn save_tasks(&mut self) {
        let Some(root) = self.ws.root.clone() else {
            self.toast("Abre una carpeta antes de guardar tareas", ToastKind::Warn);
            return;
        };
        match settings::save_tasks(&root, &self.console.tasks) {
            Ok(()) => {
                self.tasks_dirty = false;
                self.toast(
                    format!(
                        "Tareas guardadas en {}",
                        settings::tasks_path(&root).display()
                    ),
                    ToastKind::Ok,
                );
            }
            Err(e) => self.toast(e, ToastKind::Error),
        }
    }

    pub fn start_map_if_needed(&mut self) {
        let Some(root) = self.ws.root.clone() else {
            self.toast("Abre una carpeta para ver su constelación", ToastKind::Warn);
            return;
        };
        self.main_view = MainView::Map;
        if self.map.built_for.as_ref() != Some(&root) && !self.map.building {
            self.map
                .start(root, self.settings.ignored.clone(), self.perf.max_nodes());
        }
    }

    pub fn save_settings(&mut self) {
        self.settings.ai_show_ledger = self.ai.show_ledger;
        self.settings.save();
        self.settings_dirty = false;
    }

    pub fn send_ai(&mut self, kind: &str, prompt: String, ctx: &Context) {
        if self.ai.streaming {
            self.toast(
                "Espera a que termine la respuesta actual o deténla",
                ToastKind::Warn,
            );
            return;
        }
        if self.settings.ai.strict_local && !ai::is_local(&self.settings.ai.base_url) {
            self.ai.error =
                Some("Modo Marea estricto activo: la URL del proveedor no es local.".into());
            return;
        }
        if std::env::var("VELA_API_KEY").is_ok() && self.settings.ai.api_key.is_empty() {
            self.settings.ai.api_key = std::env::var("VELA_API_KEY").unwrap_or_default();
        }

        let mut context = String::new();
        if let Some(tab) = self.active_tab() {
            let text = if !self.editor.selection.trim().is_empty() {
                self.editor.selection.clone()
            } else {
                tab.buffer.clone()
            };
            context.push_str(&ai::context_block(
                &tab.rel,
                &text,
                self.settings.ai.context_chars,
            ));
        }
        for rel in self.ai.context_files.clone() {
            if let Ok(text) = self.ws.read(&rel) {
                context.push_str(&ai::context_block(
                    &rel,
                    &text,
                    self.settings.ai.context_chars / 2,
                ));
            }
        }
        if kind == "commit" {
            if let Some(root) = self.ws.root.clone() {
                let diff = self.git.diff_all(&root);
                if !diff.trim().is_empty() {
                    context.push_str(&format!(
                        "Diff actual:\n```diff\n{}\n```\n",
                        ai::truncate_chars(&diff, 8000)
                    ));
                }
            }
        }

        let mut msgs: Vec<Msg> = vec![Msg::new(
            Role::System,
            self.settings.ai.system_prompt.clone(),
        )];
        if kind == "chat" {
            let start = self.ai.messages.len().saturating_sub(10);
            for m in &self.ai.messages[start..] {
                msgs.push(m.clone());
            }
        }
        msgs.push(Msg::new(
            Role::User,
            if context.is_empty() {
                prompt.clone()
            } else {
                format!("{prompt}\n\nContexto del proyecto:\n{context}")
            },
        ));

        match ai::stream(&self.settings.ai, &msgs, kind, ctx.clone()) {
            Ok((rx, cancel, _sent)) => {
                self.ai.messages.push(Msg::new(Role::User, prompt));
                self.ai
                    .messages
                    .push(Msg::new(Role::Assistant, String::new()));
                self.ai.rx = Some(rx);
                self.ai.cancel = cancel;
                self.ai.streaming = true;
                self.ai.error = None;
                self.ai.kind = kind.to_string();
                self.settings.dock_open = true;
                self.settings_dirty = true;
            }
            Err(e) => {
                self.ai.error = Some(e);
                self.settings.dock_open = true;
            }
        }
    }

    pub fn quick_ai(&mut self, kind: &str, ctx: &Context) {
        let prompt = match kind {
            "explain" => {
                let has_sel = !self.editor.selection.trim().is_empty();
                if has_sel {
                    "Explica con precisión el fragmento seleccionado: qué hace, qué supuestos tiene y qué podría fallar. Responde en español y sin repetir el código.".to_string()
                } else {
                    "Explica la arquitectura y el propósito del archivo abierto. Señala riesgos y puntos de mejora concretos.".to_string()
                }
            }
            "tests" => "Genera tests útiles para el archivo abierto. Usa el framework estándar del lenguaje, incluye casos límite y explica brevemente cómo ejecutarlos.".to_string(),
            "review" => "Revisa el archivo abierto como si fueras a aprobar un pull request. Prioriza bugs reales, seguridad y legibilidad. Propón parches solo cuando sean seguros.".to_string(),
            "commit" => "Redacta un mensaje de commit en español, en formato convencional (tipo: resumen). Máximo 72 caracteres en la primera línea y luego viñetas si hace falta. No inventes cambios que no estén en el diff.".to_string(),
            _ => String::new(),
        };
        if prompt.is_empty() {
            return;
        }
        self.send_ai(kind, prompt, ctx);
    }

    fn poll_ai(&mut self) {
        let mut events = Vec::new();
        let mut disconnected = false;
        if let Some(rx) = self.ai.rx.as_ref() {
            loop {
                match rx.try_recv() {
                    Ok(e) => events.push(e),
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }
        if disconnected {
            self.ai.streaming = false;
            self.ai.rx = None;
        }
        for e in events {
            match e {
                AiEvent::Delta(text) => {
                    if let Some(last) = self.ai.messages.last_mut() {
                        if last.role == Role::Assistant {
                            last.content.push_str(&text);
                        } else {
                            self.ai.messages.push(Msg::new(Role::Assistant, text));
                        }
                    }
                }
                AiEvent::Done { sent, received } => {
                    self.ai.streaming = false;
                    self.ai.rx = None;
                    let entry = LedgerEntry {
                        at: settings::now_secs(),
                        provider: format!("{:?}", self.settings.ai.kind).to_lowercase(),
                        host: ai::host_of(&self.settings.ai.base_url),
                        model: self.settings.ai.model.clone(),
                        sent,
                        received,
                        local: ai::is_local(&self.settings.ai.base_url),
                        kind: self.ai.kind.clone(),
                    };
                    ai::append_ledger(&entry);
                    self.ai.ledger.push(entry);
                    if self.ai.ledger.len() > 200 {
                        self.ai.ledger.remove(0);
                    }
                }
                AiEvent::Error(msg) => {
                    self.ai.streaming = false;
                    self.ai.rx = None;
                    self.ai.error = Some(msg);
                }
            }
        }
    }

    fn handle_plugin_events(&mut self) {
        let events = self.plugins.take_events();
        for e in events {
            match e {
                PluginEvent::Notify(t) => self.toast(t, ToastKind::Info),
                PluginEvent::Insert(t) => {
                    let slot = self
                        .active_tab()
                        .map(|tab| tab.cursor.min(tab.buffer.len()));
                    if let Some(at) = slot {
                        let active = self.active;
                        if let Some(tab) = self.tabs.get_mut(active) {
                            tab.buffer.insert_str(at, &t);
                            tab.cursor = at + t.len();
                            tab.touch();
                        }
                        self.editor.pending_goto = Some(at + t.len());
                        self.session_dirty = true;
                    } else {
                        self.toast("Abre un archivo para insertar texto", ToastKind::Warn);
                    }
                }
                PluginEvent::AiPrompt(p) => {
                    if let Some(ctx) = self.last_ctx.clone() {
                        self.send_ai("chat", p, &ctx);
                    }
                }
                PluginEvent::Log(t) => self.status = t,
            }
        }
    }

    fn tick(&mut self, ctx: &Context) {
        self.last_ctx = Some(ctx.clone());
        self.perf.update(ctx, &self.settings);
        if self.ws.poll() {
            self.session_dirty = true;
            self.search.max = self.perf.max_search();
        }
        if self.search.poll() {
            self.status = format!("{} resultados", self.search.results.len());
        }
        if self.map.poll() {
            self.status = format!("Constelación lista en {} ms", self.map.last_ms);
        }
        self.poll_ai();
        self.console.poll();
        self.plugins.poll();
        self.handle_plugin_events();

        let dp = self.debugger.poll();
        if dp.snapshot {
            let file = self.debugger.current_file.clone();
            let line = self.debugger.current_line;
            let func = self.debugger.current_func.clone();
            if !file.is_empty() && line > 0 {
                self.open_file(file.clone(), Some(line));
            }
            self.main_view = MainView::Editor;
            self.set_view("debug");
            self.status = format!("Depurador · {file}:{line} · {func}()");
            ctx.request_repaint();
        }
        if let Some(code) = dp.finished {
            let status = self.debugger.status.clone();
            self.status = format!("Depurador · {status}");
            self.toast(
                format!("Depurador: {status}"),
                if code == 0 {
                    ToastKind::Ok
                } else {
                    ToastKind::Error
                },
            );
        }

        if self.diagnostics.poll() {
            let errors = self.diagnostics.error_count();
            let warnings = self.diagnostics.warning_count();
            self.status = format!("Diagnóstico · {errors} error(es), {warnings} aviso(s)");
            let kind = if errors > 0 {
                ToastKind::Error
            } else if warnings > 0 {
                ToastKind::Warn
            } else {
                ToastKind::Ok
            };
            self.toast(
                format!("Diagnóstico: {errors} error(es), {warnings} aviso(s)"),
                kind,
            );
        }

        if self.settings.autosave {
            let now = Instant::now();
            for i in 0..self.tabs.len() {
                if !self.tabs[i].dirty {
                    continue;
                }
                if let Some(last) = self.tabs[i].last_edit {
                    if now.duration_since(last) > Duration::from_millis(self.settings.autosave_ms) {
                        self.save_tab(i);
                    }
                }
            }
        }

        if self.settings_dirty && self.settings_edited.elapsed() > Duration::from_millis(900) {
            self.save_settings();
        }
        if self.session_dirty && self.last_session_save.elapsed() > Duration::from_secs(20) {
            self.save_session();
        }

        while let Some(t) = self.toasts.first() {
            if Instant::now() > t.until {
                self.toasts.remove(0);
            } else {
                break;
            }
        }
        if self.settings.notch && crate::notch::show(ctx, self.notch_data(), self.palette) {
            // El usuario cerró el Notch desde su propia ventana.
            self.settings.notch = false;
            self.settings_dirty = true;
        }
        if self.ws.scanning
            || self.map.building
            || self.ai.streaming
            || self.console.running
            || self.diagnostics.running
            || self.debugger.is_running()
        {
            ctx.request_repaint_after(Duration::from_millis(120));
        }
    }

    fn notch_data(&self) -> crate::notch::NotchData {
        crate::notch::NotchData {
            workspace: if self.ws.name.is_empty() {
                "sin carpeta".into()
            } else {
                self.ws.name.clone()
            },
            branch: if self.git.repo {
                self.git.branch.clone()
            } else {
                String::new()
            },
            changes: self.git.dirty_count(),
            ai: if self.ai.streaming {
                "ia pensando".into()
            } else if self.settings.ai.strict_local {
                "ia local".into()
            } else {
                "ia nube".into()
            },
            mode: self.perf.label().to_string(),
            fps: self.perf.fps,
            saved: !self.tabs.iter().any(|t| t.dirty),
        }
    }

    fn handle_keys(&mut self, ctx: &Context) {
        let mut close_overlay = false;
        let mut actions: Vec<Action> = Vec::new();

        // Los atajos salen de Ajustes → Atajos (`settings.shortcuts`). Las
        // combinaciones con más modificadores se consumen primero:
        // Ctrl+Shift+P antes que Ctrl+P, o Shift+F12 antes que F12. egui compara
        // modificadores "lógicamente", así que sin este orden las variantes con
        // Shift nunca se alcanzarían.
        let mut shortcuts: Vec<(usize, Modifiers, Key, String)> = self
            .settings
            .shortcuts
            .iter()
            .filter_map(|(id, combo)| {
                let (mods, key) = crate::shortcuts::parse(combo)?;
                Some((
                    crate::shortcuts::modifier_count(mods),
                    mods,
                    key,
                    id.clone(),
                ))
            })
            .collect();
        shortcuts.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.3.cmp(&b.3)));

        ctx.input_mut(|i| {
            for (_, mods, key, id) in shortcuts {
                if !i.consume_key(mods, key) {
                    continue;
                }
                match id.as_str() {
                    "palette.files" => self.open_palette(PaletteMode::Files),
                    "palette.commands" | "palette.commands.alt" => {
                        self.open_palette(PaletteMode::Commands)
                    }
                    "palette.goto" => self.open_palette(PaletteMode::Goto),
                    "complete" => self.open_completion(),
                    "save" => {
                        if !self.tabs.is_empty() {
                            actions.push(Action::SaveTab(self.active));
                        }
                    }
                    "save.all" => actions.push(Action::SaveAll),
                    "tab.close" => {
                        if !self.tabs.is_empty() {
                            actions.push(Action::CloseTab(self.active));
                        }
                    }
                    "tab.next" => {
                        if !self.tabs.is_empty() {
                            let next = (self.active + 1) % self.tabs.len();
                            self.activate_tab(next);
                        }
                    }
                    "view.split" => self.toggle_split(),
                    "sidebar.toggle" => self.sidebar_visible = !self.sidebar_visible,
                    "dock.toggle" => {
                        self.settings.dock_open = !self.settings.dock_open;
                        self.focus_ai = self.settings.dock_open;
                        self.settings_dirty = true;
                    }
                    "find.file" => self.editor.open_find(),
                    "find.workspace" => {
                        self.set_view("search");
                        self.focus_search = true;
                    }
                    "workspace.open" => actions.push(Action::OpenWorkspaceDialog),
                    "workspace.refresh" => actions.push(Action::RefreshWorkspace),
                    "view.map" => actions.push(Action::StartMap),
                    "view.console" => self.set_view("console"),
                    "notch.toggle" => actions.push(Action::ToggleNotch),
                    "goto.definition" => actions.push(Action::GoToDefinition),
                    "find.references" => actions.push(Action::FindReferences),
                    "rename.symbol" => actions.push(Action::RenameSymbol),
                    "diagnostics.run" => actions.push(Action::RunDiagnostics),
                    "debug.start" => actions.push(Action::DebugStart),
                    "debug.step_over" => actions.push(Action::DebugStepOver),
                    "debug.step_into" => actions.push(Action::DebugStepInto),
                    "debug.stop" => actions.push(Action::DebugStop),
                    "debug.breakpoint" => actions.push(Action::ToggleBreakpoint(None)),
                    "settings" => self.main_view = MainView::Settings,
                    "overlay.close" => close_overlay = true,
                    _ => {}
                }
            }
        });

        if close_overlay {
            if self.palette_ui.open {
                self.palette_ui.open = false;
            } else if self.modal.is_some() {
                self.modal = None;
            } else if self.editor.find_open {
                self.editor.find_open = false;
            } else if self.main_view == MainView::Map {
                self.main_view = MainView::Editor;
            } else if self.show_about {
                self.show_about = false;
            }
        }
        self.actions.extend(actions);
    }

    fn handle_actions(&mut self, ctx: &Context) {
        let actions = std::mem::take(&mut self.actions);
        for a in actions {
            match a {
                Action::OpenFile(rel, line) => self.open_file(rel, line),
                Action::CloseTab(i) => self.close_tab(i),
                Action::SaveTab(i) => self.save_tab(i),
                Action::SaveAll => self.save_all(),
                Action::ReloadTab(i) => {
                    if let Some(tab) = self.tabs.get(i) {
                        let rel = tab.rel.clone();
                        match self.ws.read(&rel) {
                            Ok(text) => {
                                if let Some(t) = self.tabs.get_mut(i) {
                                    t.buffer = text;
                                    t.mark_saved();
                                    t.huge = false;
                                }
                                self.toast("Archivo recargado", ToastKind::Ok);
                            }
                            Err(e) => {
                                self.toast(format!("No se pudo recargar: {e}"), ToastKind::Error)
                            }
                        }
                    }
                }
                Action::ToggleDir(rel) => {
                    self.ws.toggle(&rel);
                }
                Action::RefreshWorkspace => {
                    if let Some(root) = self.ws.root.clone() {
                        self.ws.start_scan(&self.settings.ignored);
                        self.git.refresh(&root);
                        self.map.invalidate();
                        self.toast("Árbol refrescado", ToastKind::Ok);
                    }
                }
                Action::OpenWorkspaceDialog => {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        self.open_workspace(dir);
                    }
                }
                Action::OpenWorkspace(p) => self.open_workspace(p),
                Action::SetView(v) => self.set_view(&v),
                Action::StartMap => self.start_map_if_needed(),
                Action::NewFile(dir) => {
                    self.modal = Some(Modal::NewFile {
                        dir,
                        name: String::new(),
                    })
                }
                Action::NewFolder(dir) => {
                    self.modal = Some(Modal::NewFolder {
                        dir,
                        name: String::new(),
                    })
                }
                Action::Rename(rel) => {
                    let name = rel.rsplit('/').next().unwrap_or(&rel).to_string();
                    self.modal = Some(Modal::Rename { rel, name });
                }
                Action::Delete(path, is_dir) => self.modal = Some(Modal::Delete { path, is_dir }),
                Action::RunTask(cmd) => {
                    self.set_view("console");
                    if let Some(root) = self.ws.root.clone() {
                        self.console.run(&root, &cmd);
                    }
                }
                Action::GitRefresh => self.refresh_git(),
                Action::GitInit => {
                    if let Some(root) = self.ws.root.clone() {
                        match self.git.init(&root) {
                            Ok(_) => self.toast("Repositorio git inicializado", ToastKind::Ok),
                            Err(e) => self.toast(format!("git: {e}"), ToastKind::Error),
                        }
                    }
                }
                Action::OpenSettings => self.main_view = MainView::Settings,
                Action::ToggleNotch => {
                    self.settings.notch = !self.settings.notch;
                    self.settings_dirty = true;
                    if !self.settings.notch {
                        ctx.send_viewport_cmd_to(
                            crate::notch::viewport_id(),
                            ViewportCommand::Close,
                        );
                    }
                }
                Action::PluginStart(i) => self.plugins.spawn(i),
                Action::RunCommand(id) => self.run_command(&id, ctx),
                Action::ApplyPatch(path, content, full) => {
                    let old = self.ws.read(&path).unwrap_or_default();
                    self.modal = Some(Modal::Patch(PendingPatch {
                        path,
                        old,
                        new: content,
                        full,
                    }));
                }
                Action::Quit(save) => {
                    if save {
                        self.save_all();
                    }
                    self.save_settings();
                    self.save_session();
                    self.quitting = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
                Action::AskAi(kind) => self.quick_ai(kind, ctx),
                Action::GoToDefinition => self.goto_definition(),
                Action::FindReferences => self.find_references(),
                Action::RenameSymbol => self.start_rename_symbol(),
                Action::RunDiagnostics => self.run_diagnostics(),
                Action::DebugStart => self.debug_start(),
                Action::DebugStepOver => self.debug_step_over(),
                Action::DebugStepInto => self.debug_step_into(),
                Action::DebugStop => self.debug_stop(),
                Action::ToggleBreakpoint(line) => {
                    if let Some(tab) = self.active_tab() {
                        let rel = tab.rel.clone();
                        let line = line.unwrap_or_else(|| tab.line_col().0);
                        self.toggle_breakpoint_for(&rel, line);
                    } else {
                        self.toggle_breakpoint_at_cursor();
                    }
                }
            }
        }
    }
}

impl eframe::App for VelaApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.quitting {
            if self.tabs.iter().any(|t| t.dirty) {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                self.modal = Some(Modal::Quit);
            } else {
                self.quitting = true;
                self.save_settings();
                self.save_session();
            }
        }

        self.tick(ctx);
        // Permite peticiones de repintado continuas para streaming y procesos.
        self.handle_keys(ctx);
        self.handle_actions(ctx);

        crate::ui::top_bar(self, ctx);
        crate::ui::status_bar(self, ctx);
        crate::ui::rail(self, ctx);
        if self.sidebar_visible && self.main_view != MainView::Settings {
            crate::ui::sidebar(self, ctx);
        }
        if self.settings.dock_open {
            crate::ui::dock(self, ctx);
        }
        crate::ui::main_area(self, ctx);
        crate::ui::overlays(self, ctx);

        if self.perf.degraded() && !self.settings.reduce_motion {
            self.status = "Gobernador: modo Brisa temporal por carga alta".into();
        }
        let _ = self.started;
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.debugger.stop();
        self.save_settings();
        self.save_session();
        self.plugins.stop_all();
    }
}

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b >= 0x80
}

/// Prefijo del identificador que termina en `cursor`.
fn prefix_at(text: &str, cursor: usize) -> String {
    let bytes = text.as_bytes();
    let mut end = cursor.min(bytes.len());
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    let mut start = end;
    while start > 0 && is_ident_byte(bytes[start - 1]) {
        start -= 1;
    }
    while start > 0 && !text.is_char_boundary(start) {
        start -= 1;
    }
    text[start..end].to_string()
}
