use std::collections::BTreeMap;

use egui::{
    Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Margin, Rounding, Shadow,
    Stroke, Style, TextStyle, Vec2, Visuals,
};

/// Tokens de diseño de Vela ("Marea"). Todo se deriva de aquí para que un tema
/// personalizado no pueda romper la interfaz, solo recolorearla.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub name: &'static str,
    pub label: &'static str,
    pub dark: bool,
    pub bg: Color32,
    pub bg_panel: Color32,
    pub bg_elev: Color32,
    pub bg_input: Color32,
    pub bg_hover: Color32,
    pub line: Color32,
    pub line_soft: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub text_faint: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub blue: Color32,
    pub amber: Color32,
    pub red: Color32,
    pub green: Color32,
    pub sel: Color32,
    pub gutter: Color32,
    pub editor_bg: Color32,
    pub shadow: Color32,
}

const fn c(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

impl Palette {
    pub const MAREA: Palette = Palette {
        name: "marea",
        label: "Marea",
        dark: true,
        bg: c(6, 10, 16),
        bg_panel: c(10, 17, 24),
        bg_elev: c(14, 24, 34),
        bg_input: c(11, 20, 29),
        bg_hover: c(19, 34, 47),
        line: c(27, 43, 58),
        line_soft: c(20, 33, 45),
        text: c(220, 233, 244),
        text_muted: c(143, 166, 185),
        text_faint: c(91, 113, 131),
        accent: c(79, 227, 184),
        accent_soft: c(27, 58, 54),
        blue: c(127, 180, 255),
        amber: c(255, 184, 107),
        red: c(255, 107, 122),
        green: c(79, 227, 184),
        sel: c(30, 74, 68),
        gutter: c(81, 103, 122),
        editor_bg: c(7, 13, 19),
        shadow: c(0, 0, 0),
    };

    pub const ABISMO: Palette = Palette {
        name: "abismo",
        label: "Abismo",
        dark: true,
        bg: c(4, 8, 18),
        bg_panel: c(7, 14, 28),
        bg_elev: c(10, 20, 40),
        bg_input: c(8, 16, 32),
        bg_hover: c(16, 30, 54),
        line: c(24, 44, 74),
        line_soft: c(15, 29, 50),
        text: c(214, 231, 250),
        text_muted: c(133, 160, 196),
        text_faint: c(86, 110, 145),
        accent: c(96, 214, 255),
        accent_soft: c(18, 48, 72),
        blue: c(140, 190, 255),
        amber: c(255, 196, 120),
        red: c(255, 112, 132),
        green: c(96, 224, 190),
        sel: c(22, 58, 90),
        gutter: c(74, 100, 136),
        editor_bg: c(5, 10, 22),
        shadow: c(0, 0, 0),
    };

    pub const AMANECER: Palette = Palette {
        name: "amanecer",
        label: "Amanecer",
        dark: false,
        bg: c(244, 241, 234),
        bg_panel: c(251, 249, 244),
        bg_elev: c(255, 255, 255),
        bg_input: c(239, 234, 224),
        bg_hover: c(233, 227, 215),
        line: c(221, 213, 198),
        line_soft: c(230, 223, 210),
        text: c(26, 35, 43),
        text_muted: c(92, 107, 120),
        text_faint: c(138, 151, 162),
        accent: c(14, 140, 110),
        accent_soft: c(207, 233, 224),
        blue: c(44, 99, 200),
        amber: c(180, 105, 29),
        red: c(194, 65, 79),
        green: c(14, 140, 110),
        sel: c(207, 233, 224),
        gutter: c(138, 151, 162),
        editor_bg: c(251, 249, 244),
        shadow: c(60, 50, 30),
    };

    pub const CONTRASTE: Palette = Palette {
        name: "contraste",
        label: "Alto contraste",
        dark: true,
        bg: c(0, 0, 0),
        bg_panel: c(0, 0, 0),
        bg_elev: c(10, 10, 10),
        bg_input: c(16, 16, 16),
        bg_hover: c(32, 32, 32),
        line: c(120, 120, 120),
        line_soft: c(70, 70, 70),
        text: c(255, 255, 255),
        text_muted: c(200, 200, 200),
        text_faint: c(160, 160, 160),
        accent: c(255, 228, 92),
        accent_soft: c(60, 52, 10),
        blue: c(120, 200, 255),
        amber: c(255, 208, 120),
        red: c(255, 120, 120),
        green: c(140, 255, 180),
        sel: c(70, 64, 16),
        gutter: c(150, 150, 150),
        editor_bg: c(0, 0, 0),
        shadow: c(0, 0, 0),
    };

    pub const BUILTIN: [Palette; 4] = [
        Palette::MAREA,
        Palette::ABISMO,
        Palette::AMANECER,
        Palette::CONTRASTE,
    ];

    pub fn by_name(name: &str) -> Palette {
        Palette::BUILTIN
            .iter()
            .copied()
            .find(|p| p.name == name)
            .unwrap_or(Palette::MAREA)
    }

    pub fn is_light(&self) -> bool {
        !self.dark
    }

    /// Aplica una lista de claves `#RRGGBB[AA]` sobre el tema base. Las claves
    /// desconocidas se ignoran: un tema no puede inyectar comportamiento.
    pub fn with_overrides(mut self, map: &BTreeMap<String, String>) -> Palette {
        for (k, v) in map {
            let Some(col) = parse_color(v) else { continue };
            match k.as_str() {
                "bg" => self.bg = col,
                "bg_panel" => self.bg_panel = col,
                "bg_elev" => self.bg_elev = col,
                "bg_input" => self.bg_input = col,
                "bg_hover" => self.bg_hover = col,
                "line" => self.line = col,
                "line_soft" => self.line_soft = col,
                "text" => self.text = col,
                "text_muted" => self.text_muted = col,
                "text_faint" => self.text_faint = col,
                "accent" => self.accent = col,
                "accent_soft" => self.accent_soft = col,
                "blue" => self.blue = col,
                "amber" => self.amber = col,
                "red" => self.red = col,
                "green" => self.green = col,
                "sel" => self.sel = col,
                "gutter" => self.gutter = col,
                "editor_bg" => self.editor_bg = col,
                "shadow" => self.shadow = col,
                _ => {}
            }
        }
        self
    }
}

pub fn parse_color(s: &str) -> Option<Color32> {
    let h = s.trim().trim_start_matches('#');
    let byte = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
    match h.len() {
        6 => Some(Color32::from_rgb(byte(0)?, byte(2)?, byte(4)?)),
        8 => Some(Color32::from_rgba_unmultiplied(
            byte(0)?,
            byte(2)?,
            byte(4)?,
            byte(6)?,
        )),
        _ => None,
    }
}

pub const R_SM: f32 = 4.0;
pub const R_MD: f32 = 8.0;
pub const R_LG: f32 = 12.0;

pub fn install_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();

    let proportional = first_existing(&[
        "C:/Windows/Fonts/segoeui.ttf",
        "C:/Windows/Fonts/SegUIVar.ttf",
        "/System/Library/Fonts/SFNS.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
    ]);
    let mono = first_existing(&[
        "C:/Windows/Fonts/CascadiaMono.ttf",
        "C:/Windows/Fonts/consola.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    ]);

    if let Some(bytes) = proportional {
        fonts
            .font_data
            .insert("vela-ui".into(), FontData::from_owned(bytes));
        if let Some(f) = fonts.families.get_mut(&FontFamily::Proportional) {
            f.insert(0, "vela-ui".into());
        }
    }
    if let Some(bytes) = mono {
        fonts
            .font_data
            .insert("vela-mono".into(), FontData::from_owned(bytes));
        if let Some(f) = fonts.families.get_mut(&FontFamily::Monospace) {
            f.insert(0, "vela-mono".into());
        }
    }
    ctx.set_fonts(fonts);
}

fn first_existing(paths: &[&str]) -> Option<Vec<u8>> {
    for p in paths {
        if let Ok(bytes) = std::fs::read(p) {
            if !bytes.is_empty() {
                return Some(bytes);
            }
        }
    }
    None
}

pub fn apply(ctx: &Context, p: &Palette, font_size: f32) {
    let mut style = Style::default();
    let mut v = if p.dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    v.override_text_color = Some(p.text);
    v.panel_fill = p.bg_panel;
    v.window_fill = p.bg_elev;
    v.extreme_bg_color = p.bg;
    v.faint_bg_color = p.bg_hover;
    v.code_bg_color = p.bg_input;
    v.selection.bg_fill = p.sel;
    v.selection.stroke = Stroke::new(1.0_f32, p.text);
    v.hyperlink_color = p.blue;
    v.window_stroke = Stroke::new(1.0_f32, p.line);
    v.window_rounding = Rounding::same(R_LG);
    v.menu_rounding = Rounding::same(R_MD);
    v.window_shadow = Shadow {
        offset: Vec2::new(0.0, 10.0),
        blur: 28.0,
        spread: 0.0,
        color: Color32::from_black_alpha(if p.dark { 120 } else { 40 }),
    };
    v.popup_shadow = Shadow {
        offset: Vec2::new(0.0, 6.0),
        blur: 18.0,
        spread: 0.0,
        color: Color32::from_black_alpha(if p.dark { 100 } else { 30 }),
    };

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = p.bg_panel;
    w.noninteractive.weak_bg_fill = p.bg_panel;
    w.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.line_soft);
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_muted);
    w.noninteractive.rounding = Rounding::same(R_MD);

    w.inactive.bg_fill = p.bg_input;
    w.inactive.weak_bg_fill = p.bg_input;
    w.inactive.bg_stroke = Stroke::new(1.0_f32, p.line_soft);
    w.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
    w.inactive.rounding = Rounding::same(R_MD);
    w.inactive.expansion = 0.0;

    w.hovered.bg_fill = p.bg_hover;
    w.hovered.weak_bg_fill = p.bg_hover;
    w.hovered.bg_stroke = Stroke::new(1.0_f32, p.line);
    w.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
    w.hovered.rounding = Rounding::same(R_MD);
    w.hovered.expansion = 0.0;

    w.active.bg_fill = p.sel;
    w.active.weak_bg_fill = p.sel;
    w.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    w.active.fg_stroke = Stroke::new(1.0_f32, p.text);
    w.active.rounding = Rounding::same(R_MD);
    w.active.expansion = 0.0;

    w.open.bg_fill = p.bg_hover;
    w.open.weak_bg_fill = p.bg_hover;
    w.open.bg_stroke = Stroke::new(1.0_f32, p.line);
    w.open.fg_stroke = Stroke::new(1.0_f32, p.text);
    w.open.rounding = Rounding::same(R_MD);

    style.visuals = v;
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(10.0, 6.0);
    style.spacing.interact_size = Vec2::new(28.0, 24.0);
    style.spacing.indent = 14.0;
    style.spacing.window_margin = Margin::same(12.0);
    style.spacing.menu_margin = Margin::same(6.0);
    style.spacing.scroll.bar_width = 9.0;
    style.spacing.scroll.floating = true;
    style.spacing.scroll.bar_inner_margin = 3.0;
    style.spacing.scroll.bar_outer_margin = 4.0;

    style
        .text_styles
        .insert(TextStyle::Heading, FontId::proportional(17.0));
    style
        .text_styles
        .insert(TextStyle::Body, FontId::proportional(12.5));
    style
        .text_styles
        .insert(TextStyle::Button, FontId::proportional(12.5));
    style
        .text_styles
        .insert(TextStyle::Small, FontId::proportional(11.0));
    style
        .text_styles
        .insert(TextStyle::Monospace, FontId::monospace(font_size));
    style.text_styles.insert(
        TextStyle::Name("mono_small".into()),
        FontId::monospace((font_size - 1.0).max(9.0)),
    );

    ctx.set_style(style);
}

pub fn alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        f(a.r(), b.r()),
        f(a.g(), b.g()),
        f(a.b(), b.b()),
        f(a.a(), b.a()),
    )
}

/// Tema definido por el usuario en `themes/*.json`.
#[derive(serde::Deserialize, Clone)]
pub struct ThemeFile {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub base: String,
    #[serde(default)]
    pub colors: BTreeMap<String, String>,
}

pub fn palette_from_file(file: &ThemeFile) -> Palette {
    let base = if file.base.is_empty() {
        "marea"
    } else {
        file.base.as_str()
    };
    let mut p = Palette::by_name(base).with_overrides(&file.colors);
    let name_src = if file.name.is_empty() {
        "personalizado".to_string()
    } else {
        file.name.clone()
    };
    let label_src = if file.label.is_empty() {
        name_src.clone()
    } else {
        file.label.clone()
    };
    let name: &'static str = Box::leak(name_src.into_boxed_str());
    let label: &'static str = Box::leak(label_src.into_boxed_str());
    p.name = name;
    p.label = label;
    p
}

/// Carga `themes/*.json` del directorio de configuración. Devuelve solo temas
/// válidos; un archivo roto se ignora sin afectar al resto.
pub fn load_user_palettes() -> Vec<Palette> {
    let dir = crate::settings::themes_dir();
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().map(|e| e != "json").unwrap_or(true) {
            continue;
        }
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(file) = serde_json::from_str::<ThemeFile>(&text) {
                if !file.colors.is_empty() {
                    out.push(palette_from_file(&file));
                }
            }
        }
    }
    out.sort_by(|a, b| a.label.cmp(b.label));
    out
}
