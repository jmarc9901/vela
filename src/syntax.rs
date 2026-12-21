use egui::text::LayoutJob;
use egui::{Color32, FontId, TextFormat};

use crate::theme::Palette;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Rust,
    JavaScript,
    TypeScript,
    Python,
    Json,
    Toml,
    Markdown,
    Css,
    Html,
    Cpp,
    CSharp,
    Go,
    Shell,
    Yaml,
    Plain,
}

impl Lang {
    pub fn from_path(path: &str) -> Lang {
        let ext = path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        match ext.as_str() {
            "rs" => Lang::Rust,
            "js" | "mjs" | "cjs" => Lang::JavaScript,
            "ts" | "tsx" | "jsx" => Lang::TypeScript,
            "py" | "pyw" => Lang::Python,
            "json" | "jsonc" => Lang::Json,
            "toml" => Lang::Toml,
            "md" | "mdx" | "markdown" => Lang::Markdown,
            "css" | "scss" | "less" => Lang::Css,
            "html" | "htm" | "xml" | "svg" => Lang::Html,
            "c" | "h" | "cpp" | "cc" | "cxx" | "hpp" => Lang::Cpp,
            "cs" => Lang::CSharp,
            "go" => Lang::Go,
            "sh" | "bash" | "zsh" | "ps1" | "bat" | "cmd" => Lang::Shell,
            "yml" | "yaml" => Lang::Yaml,
            _ => Lang::Plain,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Lang::Rust => "Rust",
            Lang::JavaScript => "JavaScript",
            Lang::TypeScript => "TypeScript",
            Lang::Python => "Python",
            Lang::Json => "JSON",
            Lang::Toml => "TOML",
            Lang::Markdown => "Markdown",
            Lang::Css => "CSS",
            Lang::Html => "HTML",
            Lang::Cpp => "C/C++",
            Lang::CSharp => "C#",
            Lang::Go => "Go",
            Lang::Shell => "Shell",
            Lang::Yaml => "YAML",
            Lang::Plain => "Texto",
        }
    }
}

#[derive(Clone, Copy)]
pub struct SyntaxColors {
    pub kw: Color32,
    pub str_: Color32,
    pub com: Color32,
    pub num: Color32,
    pub typ: Color32,
    pub fun: Color32,
    pub lit: Color32,
    pub punct: Color32,
    pub text: Color32,
}

impl SyntaxColors {
    pub fn from(p: &Palette) -> Self {
        Self {
            kw: p.blue,
            str_: crate::theme::mix(p.green, p.text, 0.30),
            com: p.text_faint,
            num: p.amber,
            typ: p.accent,
            fun: p.blue,
            lit: p.amber,
            punct: p.text_muted,
            text: p.text,
        }
    }
}

pub fn highlight(
    text: &str,
    lang: Lang,
    colors: &SyntaxColors,
    font_size: f32,
    wrap_width: f32,
) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = wrap_width;
    let font = FontId::monospace(font_size);

    if lang == Lang::Plain {
        job.append(text, 0.0, fmt(font.clone(), colors.text, false));
        return job;
    }
    if lang == Lang::Markdown {
        markdown(text, &mut job, colors, font.clone());
        return job;
    }

    let spec = spec_of(lang);
    let bytes = text.as_bytes();
    let mut i = 0usize;
    let mut plain_start = 0usize;

    while i < bytes.len() {
        let c = bytes[i];

        // comentario de línea
        if !spec.line_comment.is_empty() && text[i..].starts_with(spec.line_comment) {
            flush(text, plain_start, i, &mut job, colors, font.clone());
            let end = text[i..].find('\n').map(|p| i + p).unwrap_or(bytes.len());
            job.append(&text[i..end], 0.0, fmt(font.clone(), colors.com, true));
            i = end;
            plain_start = i;
            continue;
        }

        // comentario de bloque
        if let Some((open, close)) = spec.block_comment {
            if text[i..].starts_with(open) {
                flush(text, plain_start, i, &mut job, colors, font.clone());
                let end = text[i + open.len()..]
                    .find(close)
                    .map(|p| i + open.len() + p + close.len())
                    .unwrap_or(bytes.len());
                job.append(&text[i..end], 0.0, fmt(font.clone(), colors.com, true));
                i = end;
                plain_start = i;
                continue;
            }
        }

        // cadenas
        if let Some(q) = spec.quotes.iter().find(|q| q.as_bytes()[0] == c) {
            if c == b'\'' && lang == Lang::Rust {
                // lifetime / char: solo tratar como cadena si cierra en la misma línea
                let rest = &text[i + 1..];
                if !rest.chars().take(24).any(|ch| ch == '\'') {
                    i += 1;
                    continue;
                }
            }
            flush(text, plain_start, i, &mut job, colors, font.clone());
            let qb = q.as_bytes()[0];
            let mut j = i + 1;
            while j < bytes.len() {
                if bytes[j] == b'\\' {
                    j += 2;
                    continue;
                }
                if bytes[j] == qb {
                    j += 1;
                    break;
                }
                if bytes[j] == b'\n' {
                    break;
                }
                j += 1;
            }
            job.append(
                &text[i..j.min(bytes.len())],
                0.0,
                fmt(font.clone(), colors.str_, false),
            );
            i = j.min(bytes.len());
            plain_start = i;
            continue;
        }

        // números
        if c.is_ascii_digit() {
            flush(text, plain_start, i, &mut job, colors, font.clone());
            let mut j = i;
            while j < bytes.len()
                && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'.' || bytes[j] == b'_')
            {
                j += 1;
            }
            job.append(&text[i..j], 0.0, fmt(font.clone(), colors.num, false));
            i = j;
            plain_start = i;
            continue;
        }

        // identificadores
        if c.is_ascii_alphabetic() || c == b'_' || c == b'$' {
            flush(text, plain_start, i, &mut job, colors, font.clone());
            let mut j = i + 1;
            while j < bytes.len()
                && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_' || bytes[j] == b'$')
            {
                j += 1;
            }
            let word = &text[i..j];
            let color = if spec.keywords.contains(&word) {
                colors.kw
            } else if spec.types.contains(&word) {
                colors.typ
            } else if spec.literals.contains(&word) {
                colors.lit
            } else {
                let mut k = j;
                while k < bytes.len() && (bytes[k] == b' ' || bytes[k] == b'\t') {
                    k += 1;
                }
                if k < bytes.len() && bytes[k] == b'(' {
                    colors.fun
                } else if c.is_ascii_uppercase() {
                    colors.typ
                } else {
                    colors.text
                }
            };
            job.append(word, 0.0, fmt(font.clone(), color, false));
            i = j;
            plain_start = i;
            continue;
        }

        if matches!(
            c,
            b'(' | b')'
                | b'{'
                | b'}'
                | b'['
                | b']'
                | b';'
                | b','
                | b':'
                | b'='
                | b'<'
                | b'>'
                | b'&'
                | b'|'
                | b'+'
                | b'-'
                | b'*'
                | b'/'
                | b'!'
                | b'?'
                | b'.'
                | b'#'
        ) {
            flush(text, plain_start, i, &mut job, colors, font.clone());
            job.append(&text[i..i + 1], 0.0, fmt(font.clone(), colors.punct, false));
            i += 1;
            plain_start = i;
            continue;
        }

        i += char_len(bytes[i]);
    }
    flush(
        text,
        plain_start,
        bytes.len(),
        &mut job,
        colors,
        font.clone(),
    );
    job
}

fn flush(
    text: &str,
    from: usize,
    to: usize,
    job: &mut LayoutJob,
    colors: &SyntaxColors,
    font: FontId,
) {
    if from < to {
        job.append(&text[from..to], 0.0, fmt(font.clone(), colors.text, false));
    }
}

fn fmt(font: FontId, color: Color32, italics: bool) -> TextFormat {
    TextFormat {
        font_id: font,
        color,
        italics,
        ..Default::default()
    }
}

fn char_len(b: u8) -> usize {
    if b < 0x80 {
        1
    } else if b < 0xE0 {
        2
    } else if b < 0xF0 {
        3
    } else {
        4
    }
}

struct Spec {
    line_comment: &'static str,
    block_comment: Option<(&'static str, &'static str)>,
    quotes: &'static [&'static str],
    keywords: &'static [&'static str],
    types: &'static [&'static str],
    literals: &'static [&'static str],
}

const RUST_KW: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
    "return", "self", "Self", "static", "struct", "super", "trait", "type", "unsafe", "use",
    "where", "while", "yield",
];
const RUST_TYPES: &[&str] = &[
    "bool", "char", "str", "String", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16",
    "i32", "i64", "i128", "isize", "f32", "f64", "Vec", "Option", "Result", "Box", "Arc", "Rc",
    "HashMap", "BTreeMap", "HashSet", "Some", "None", "Ok", "Err",
];
const JS_KW: &[&str] = &[
    "async",
    "await",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "debugger",
    "default",
    "delete",
    "do",
    "else",
    "export",
    "extends",
    "finally",
    "for",
    "from",
    "function",
    "if",
    "import",
    "in",
    "instanceof",
    "let",
    "new",
    "of",
    "return",
    "static",
    "super",
    "switch",
    "this",
    "throw",
    "try",
    "typeof",
    "var",
    "void",
    "while",
    "with",
    "yield",
];
const JS_TYPES: &[&str] = &[
    "true",
    "false",
    "null",
    "undefined",
    "NaN",
    "Infinity",
    "Object",
    "Array",
    "Promise",
    "String",
    "Number",
    "Boolean",
    "Map",
    "Set",
    "Date",
    "RegExp",
    "Error",
];
const PY_KW: &[&str] = &[
    "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif",
    "else", "except", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda",
    "nonlocal", "not", "or", "pass", "raise", "return", "try", "while", "with", "yield", "match",
    "case",
];
const PY_TYPES: &[&str] = &[
    "True",
    "False",
    "None",
    "int",
    "float",
    "str",
    "bool",
    "list",
    "dict",
    "tuple",
    "set",
    "bytes",
    "object",
    "Exception",
    "self",
];
const C_KW: &[&str] = &[
    "auto",
    "break",
    "case",
    "char",
    "const",
    "continue",
    "default",
    "do",
    "double",
    "else",
    "enum",
    "extern",
    "float",
    "for",
    "goto",
    "if",
    "inline",
    "int",
    "long",
    "register",
    "return",
    "short",
    "signed",
    "sizeof",
    "static",
    "struct",
    "switch",
    "typedef",
    "union",
    "unsigned",
    "void",
    "volatile",
    "while",
    "class",
    "namespace",
    "public",
    "private",
    "protected",
    "virtual",
    "override",
    "template",
    "typename",
    "using",
    "new",
    "delete",
    "nullptr",
    "constexpr",
    "auto",
    "bool",
    "true",
    "false",
];
const CS_KW: &[&str] = &[
    "abstract",
    "as",
    "async",
    "await",
    "base",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "default",
    "delegate",
    "do",
    "else",
    "enum",
    "event",
    "explicit",
    "extern",
    "finally",
    "fixed",
    "for",
    "foreach",
    "get",
    "if",
    "implicit",
    "in",
    "interface",
    "internal",
    "is",
    "lock",
    "namespace",
    "new",
    "null",
    "operator",
    "out",
    "override",
    "params",
    "private",
    "protected",
    "public",
    "readonly",
    "record",
    "ref",
    "return",
    "sealed",
    "set",
    "static",
    "struct",
    "switch",
    "this",
    "throw",
    "try",
    "typeof",
    "using",
    "var",
    "virtual",
    "void",
    "while",
    "yield",
    "true",
    "false",
];
const GO_KW: &[&str] = &[
    "break",
    "case",
    "chan",
    "const",
    "continue",
    "default",
    "defer",
    "else",
    "fallthrough",
    "for",
    "func",
    "go",
    "goto",
    "if",
    "import",
    "interface",
    "map",
    "package",
    "range",
    "return",
    "select",
    "struct",
    "switch",
    "type",
    "var",
    "nil",
    "true",
    "false",
];
const SHELL_KW: &[&str] = &[
    "if", "then", "else", "elif", "fi", "for", "while", "do", "done", "case", "esac", "function",
    "return", "in", "select", "until", "echo", "cd", "export", "set", "local",
];
const TOML_KW: &[&str] = &["true", "false"];
const CSS_KW: &[&str] = &[
    "important",
    "media",
    "import",
    "keyframes",
    "from",
    "to",
    "root",
];
const PLAIN: &[&str] = &[];

fn spec_of(lang: Lang) -> Spec {
    match lang {
        Lang::Rust => Spec {
            line_comment: "//",
            block_comment: Some(("/*", "*/")),
            quotes: &["\"", "'"],
            keywords: RUST_KW,
            types: RUST_TYPES,
            literals: &["true", "false"],
        },
        Lang::JavaScript | Lang::TypeScript => Spec {
            line_comment: "//",
            block_comment: Some(("/*", "*/")),
            quotes: &["\"", "'", "`"],
            keywords: JS_KW,
            types: JS_TYPES,
            literals: &["true", "false", "null", "undefined"],
        },
        Lang::Python => Spec {
            line_comment: "#",
            block_comment: None,
            quotes: &["\"", "'"],
            keywords: PY_KW,
            types: PY_TYPES,
            literals: &["True", "False", "None"],
        },
        Lang::Json => Spec {
            line_comment: "",
            block_comment: None,
            quotes: &["\""],
            keywords: PLAIN,
            types: &[],
            literals: &["true", "false", "null"],
        },
        Lang::Toml => Spec {
            line_comment: "#",
            block_comment: None,
            quotes: &["\"", "'"],
            keywords: TOML_KW,
            types: &[],
            literals: &["true", "false"],
        },
        Lang::Css => Spec {
            line_comment: "",
            block_comment: Some(("/*", "*/")),
            quotes: &["\"", "'"],
            keywords: CSS_KW,
            types: &[],
            literals: &[],
        },
        Lang::Cpp => Spec {
            line_comment: "//",
            block_comment: Some(("/*", "*/")),
            quotes: &["\"", "'"],
            keywords: C_KW,
            types: &[],
            literals: &["true", "false", "nullptr"],
        },
        Lang::CSharp => Spec {
            line_comment: "//",
            block_comment: Some(("/*", "*/")),
            quotes: &["\"", "'"],
            keywords: CS_KW,
            types: &[
                "int",
                "string",
                "bool",
                "double",
                "float",
                "decimal",
                "object",
                "byte",
                "long",
                "Task",
                "List",
                "Dictionary",
            ],
            literals: &["true", "false", "null"],
        },
        Lang::Go => Spec {
            line_comment: "//",
            block_comment: Some(("/*", "*/")),
            quotes: &["\"", "`"],
            keywords: GO_KW,
            types: &[
                "int", "string", "bool", "error", "byte", "rune", "float64", "float32", "int64",
                "uint", "any",
            ],
            literals: &["nil", "true", "false"],
        },
        Lang::Shell => Spec {
            line_comment: "#",
            block_comment: None,
            quotes: &["\"", "'"],
            keywords: SHELL_KW,
            types: &[],
            literals: &["true", "false"],
        },
        Lang::Yaml => Spec {
            line_comment: "#",
            block_comment: None,
            quotes: &["\"", "'"],
            keywords: &[],
            types: &[],
            literals: &["true", "false", "null", "yes", "no"],
        },
        Lang::Html => Spec {
            line_comment: "",
            block_comment: Some(("<!--", "-->")),
            quotes: &["\"", "'"],
            keywords: &[
                "html", "head", "body", "div", "span", "script", "style", "link", "meta", "title",
                "a", "p", "ul", "li", "button", "input", "form", "img", "svg", "path",
            ],
            types: &[],
            literals: &[],
        },
        Lang::Markdown | Lang::Plain => Spec {
            line_comment: "",
            block_comment: None,
            quotes: &[],
            keywords: PLAIN,
            types: &[],
            literals: &[],
        },
    }
}

fn markdown(text: &str, job: &mut LayoutJob, c: &SyntaxColors, font: FontId) {
    let mut in_code = false;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_code = !in_code;
            job.append(line, 0.0, fmt(font.clone(), c.com, true));
            continue;
        }
        if in_code {
            job.append(line, 0.0, fmt(font.clone(), c.str_, false));
            continue;
        }
        if trimmed.starts_with('#') {
            job.append(line, 0.0, fmt(font.clone(), c.kw, false));
        } else if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
            job.append(line, 0.0, fmt(font.clone(), c.typ, false));
        } else if trimmed.starts_with('>') {
            job.append(line, 0.0, fmt(font.clone(), c.com, true));
        } else {
            job.append(line, 0.0, fmt(font.clone(), c.text, false));
        }
    }
}
