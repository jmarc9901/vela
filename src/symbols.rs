//! Índice ligero de símbolos y usos.
//!
//! No pretende ser un compilador: es un escáner tolerante que permite tres cosas
//! concretas y visibles para quien depura:
//!
//! * saber qué identificador hay bajo el cursor,
//! * saltar a su definición dentro del archivo,
//! * listar cada uso con línea, columna y fragmento.
//!
//! El escáner ignora comentarios y cadenas, y reconoce las formas de definición
//! habituales de Rust, Python, JavaScript/TypeScript y Go. Todo ocurre en el
//! hilo de UI sobre el buffer abierto (no toca disco ni lanza procesos).

use std::collections::HashMap;

use crate::syntax::Lang;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolKind {
    Function,
    Struct,
    Enum,
    Trait,
    Type,
    Module,
    Constant,
    Static,
    Variable,
    Class,
    Interface,
    Macro,
    Unknown,
}

impl SymbolKind {
    pub fn label(self) -> &'static str {
        match self {
            SymbolKind::Function => "función",
            SymbolKind::Struct => "estructura",
            SymbolKind::Enum => "enum",
            SymbolKind::Trait => "trait",
            SymbolKind::Type => "tipo",
            SymbolKind::Module => "módulo",
            SymbolKind::Constant => "constante",
            SymbolKind::Static => "estática",
            SymbolKind::Variable => "variable",
            SymbolKind::Class => "clase",
            SymbolKind::Interface => "interfaz",
            SymbolKind::Macro => "macro",
            SymbolKind::Unknown => "símbolo",
        }
    }

    pub fn badge(self) -> &'static str {
        match self {
            SymbolKind::Function => "fn",
            SymbolKind::Struct => "struct",
            SymbolKind::Enum => "enum",
            SymbolKind::Trait => "trait",
            SymbolKind::Type => "type",
            SymbolKind::Module => "mod",
            SymbolKind::Constant => "const",
            SymbolKind::Static => "static",
            SymbolKind::Variable => "var",
            SymbolKind::Class => "class",
            SymbolKind::Interface => "interface",
            SymbolKind::Macro => "macro",
            SymbolKind::Unknown => "sym",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Occurrence {
    pub name: String,
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub col: usize,
}

#[derive(Clone, Debug)]
pub struct Definition {
    pub name: String,
    pub kind: SymbolKind,
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub col: usize,
    pub preview: String,
}

pub struct SymbolIndex {
    pub lang: Lang,
    pub words: Vec<Occurrence>,
    definitions: HashMap<String, Vec<Definition>>,
    usage: HashMap<String, Vec<usize>>,
}

impl SymbolIndex {
    pub fn build(text: &str, lang: Lang) -> Self {
        let tokens = tokenize(text, lang);
        let lines: Vec<&str> = text.lines().collect();
        let mut words = Vec::with_capacity(tokens.len());
        let mut usage: HashMap<String, Vec<usize>> = HashMap::new();
        let mut definitions: HashMap<String, Vec<Definition>> = HashMap::new();

        for (i, token) in tokens.iter().enumerate() {
            words.push(Occurrence {
                name: token.text.clone(),
                start: token.start,
                end: token.end,
                line: token.line,
                col: token.col,
            });
            usage.entry(token.text.clone()).or_default().push(i);

            if is_keyword(&token.text, lang) {
                continue;
            }
            let Some(kind) = definition_kind(&tokens, i, lang) else {
                continue;
            };
            let preview = lines
                .get(token.line.saturating_sub(1))
                .map(|l| l.trim())
                .unwrap_or("")
                .chars()
                .take(120)
                .collect::<String>();
            definitions
                .entry(token.text.clone())
                .or_default()
                .push(Definition {
                    name: token.text.clone(),
                    kind,
                    start: token.start,
                    end: token.end,
                    line: token.line,
                    col: token.col,
                    preview,
                });
        }

        Self {
            lang,
            words,
            definitions,
            usage,
        }
    }

    /// Identificador bajo `offset` (los extremos cuentan).
    pub fn word_at(&self, offset: usize) -> Option<&str> {
        if self.words.is_empty() {
            return None;
        }
        let idx = self.words.partition_point(|o| o.start <= offset);
        if idx > 0 {
            let o = &self.words[idx - 1];
            if offset >= o.start && offset <= o.end && !is_keyword(&o.name, self.lang) {
                return Some(o.name.as_str());
            }
        }
        if idx < self.words.len() {
            let o = &self.words[idx];
            if offset >= o.start && offset <= o.end && !is_keyword(&o.name, self.lang) {
                return Some(o.name.as_str());
            }
        }
        None
    }

    pub fn definitions(&self, name: &str) -> &[Definition] {
        self.definitions
            .get(name)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    pub fn occurrence_indices(&self, name: &str) -> &[usize] {
        self.usage.get(name).map(|v| v.as_slice()).unwrap_or(&[])
    }

    pub fn occurrences(&self, name: &str) -> Vec<Occurrence> {
        self.occurrence_indices(name)
            .iter()
            .filter_map(|&i| self.words.get(i).cloned())
            .collect()
    }

    pub fn usage_count(&self, name: &str) -> usize {
        self.occurrence_indices(name).len()
    }

    pub fn is_definition_offset(&self, name: &str, offset: usize) -> bool {
        self.definitions(name).iter().any(|d| d.start == offset)
    }
}

struct Token {
    start: usize,
    end: usize,
    text: String,
    line: usize,
    col: usize,
}

/// Longitud en bytes del carácter identificador que empieza en `i`, si lo hay.
fn ident_len_at(bytes: &[u8], i: usize, first: bool) -> Option<usize> {
    let b = *bytes.get(i)?;
    if b < 0x80 {
        let ok = if first {
            b.is_ascii_alphabetic() || b == b'_'
        } else {
            b.is_ascii_alphanumeric() || b == b'_'
        };
        return ok.then_some(1);
    }
    let ch = std::str::from_utf8(&bytes[i..]).ok()?.chars().next()?;
    if ch.is_alphanumeric() || ch == '_' {
        Some(ch.len_utf8())
    } else {
        None
    }
}

fn tokenize(text: &str, lang: Lang) -> Vec<Token> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    let mut line = 1usize;
    let mut line_start = 0usize;
    let hash_comments = matches!(lang, Lang::Python | Lang::Shell | Lang::Yaml | Lang::Toml);
    // En Rust, `'a` es un tiempo de vida, no una cadena.
    let apostrophe_is_string = !matches!(lang, Lang::Rust);

    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\n' {
            line += 1;
            i += 1;
            line_start = i;
            continue;
        }
        // Comentario de línea.
        if (b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/')
            || (b == b'#' && hash_comments)
        {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        // Comentario de bloque.
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                if bytes[i] == b'\n' {
                    line += 1;
                    line_start = i + 1;
                }
                i += 1;
            }
            i = (i + 2).min(bytes.len());
            continue;
        }
        // Cadenas con triple comilla (Python).
        if matches!(lang, Lang::Python)
            && i + 2 < bytes.len()
            && ((bytes[i] == b'"' && bytes[i + 1] == b'"' && bytes[i + 2] == b'"')
                || (bytes[i] == b'\'' && bytes[i + 1] == b'\'' && bytes[i + 2] == b'\''))
        {
            let q = bytes[i];
            i += 3;
            while i + 2 < bytes.len() && !(bytes[i] == q && bytes[i + 1] == q && bytes[i + 2] == q)
            {
                if bytes[i] == b'\n' {
                    line += 1;
                    line_start = i + 1;
                }
                i += 1;
            }
            i = (i + 3).min(bytes.len());
            continue;
        }
        // Cadenas y caracteres.
        if b == b'"' || b == b'`' || (b == b'\'' && apostrophe_is_string) {
            let quote = b;
            i += 1;
            while i < bytes.len() {
                let c = bytes[i];
                if c == b'\\' {
                    i = (i + 2).min(bytes.len());
                    continue;
                }
                if c == quote {
                    i += 1;
                    break;
                }
                if c == b'\n' {
                    line += 1;
                    line_start = i + 1;
                }
                i += 1;
            }
            continue;
        }
        if let Some(first_len) = ident_len_at(bytes, i, true) {
            let start = i;
            i += first_len;
            while let Some(n) = ident_len_at(bytes, i, false) {
                i += n;
            }
            let text = std::str::from_utf8(&bytes[start..i])
                .unwrap_or("")
                .to_string();
            let col = start - line_start + 1;
            out.push(Token {
                start,
                end: i,
                text,
                line,
                col,
            });
            continue;
        }
        i += 1;
    }
    out
}

fn definition_kind(tokens: &[Token], i: usize, lang: Lang) -> Option<SymbolKind> {
    let prev = if i > 0 {
        tokens[i - 1].text.as_str()
    } else {
        ""
    };
    match lang {
        Lang::Rust => match prev {
            "fn" => Some(SymbolKind::Function),
            "struct" => Some(SymbolKind::Struct),
            "enum" => Some(SymbolKind::Enum),
            "trait" => Some(SymbolKind::Trait),
            "type" => Some(SymbolKind::Type),
            "mod" => Some(SymbolKind::Module),
            "const" => Some(SymbolKind::Constant),
            "static" => Some(SymbolKind::Static),
            "let" => Some(SymbolKind::Variable),
            "mut" if i >= 2 && tokens[i - 2].text == "let" => Some(SymbolKind::Variable),
            "macro_rules" => Some(SymbolKind::Macro),
            _ => None,
        },
        Lang::Python => match prev {
            "def" => Some(SymbolKind::Function),
            "class" => Some(SymbolKind::Class),
            _ => {
                let next_is_assign = tokens
                    .get(i + 1)
                    .map(|t| t.text == "=" || t.text == ":=")
                    .unwrap_or(false);
                let first_on_line = i == 0 || tokens[i - 1].line != tokens[i].line;
                if next_is_assign && first_on_line {
                    Some(SymbolKind::Variable)
                } else {
                    None
                }
            }
        },
        Lang::JavaScript | Lang::TypeScript => match prev {
            "function" => Some(SymbolKind::Function),
            "class" => Some(SymbolKind::Class),
            "interface" => Some(SymbolKind::Interface),
            "type" => Some(SymbolKind::Type),
            "enum" => Some(SymbolKind::Enum),
            "const" => Some(SymbolKind::Constant),
            "let" | "var" => Some(SymbolKind::Variable),
            _ => None,
        },
        Lang::Go => match prev {
            "func" => Some(SymbolKind::Function),
            "type" => Some(SymbolKind::Type),
            "var" => Some(SymbolKind::Variable),
            "const" => Some(SymbolKind::Constant),
            _ => None,
        },
        _ => None,
    }
}

pub fn keywords(lang: Lang) -> &'static [&'static str] {
    const RUST: &[&str] = &[
        "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn",
        "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
        "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe",
        "use", "where", "while", "async", "await", "dyn",
    ];
    const PY: &[&str] = &[
        "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class",
        "continue", "def", "del", "elif", "else", "except", "finally", "for", "from", "global",
        "if", "import", "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return",
        "try", "while", "with", "yield",
    ];
    const JS: &[&str] = &[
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
        "false",
        "finally",
        "for",
        "function",
        "if",
        "import",
        "in",
        "instanceof",
        "let",
        "new",
        "null",
        "return",
        "super",
        "switch",
        "this",
        "throw",
        "true",
        "try",
        "typeof",
        "var",
        "void",
        "while",
        "with",
        "yield",
        "async",
        "await",
    ];
    const GO: &[&str] = &[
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
    ];
    match lang {
        Lang::Rust => RUST,
        Lang::Python => PY,
        Lang::JavaScript | Lang::TypeScript => JS,
        Lang::Go => GO,
        _ => &[],
    }
}

fn is_keyword(word: &str, lang: Lang) -> bool {
    keywords(lang).contains(&word)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtra_palabras_clave() {
        let idx = SymbolIndex::build("fn main() {}", Lang::Rust);
        assert_eq!(idx.word_at(0), None);
        assert_eq!(idx.word_at(1), None);
        assert_eq!(idx.word_at(4), Some("main"));
    }

    #[test]
    fn reconoce_rust_por_ruta() {
        let idx = SymbolIndex::build("fn main() {}", Lang::from_path("src/main.rs"));
        assert_eq!(idx.word_at(1), None);
        assert_eq!(idx.word_at(4), Some("main"));
    }

    #[test]
    fn ignora_bom() {
        let idx = SymbolIndex::build("\u{feff}fn main() {}", Lang::Rust);
        assert_eq!(idx.word_at(4), None);
        assert_eq!(idx.word_at(7), Some("main"));
    }

    #[test]
    fn demo_real() {
        let src = "fn main() {\n    let mensaje = \"hola desde Vela\";\n    println!(\"{mensaje}\");\n}\n";
        let idx = SymbolIndex::build(src, Lang::Rust);
        assert!(is_keyword("fn", Lang::Rust));
        assert_eq!(idx.word_at(1), None);
        assert_eq!(idx.word_at(2), None);
        assert_eq!(idx.word_at(5), Some("main"));
        assert_eq!(idx.word_at(20), Some("mensaje"));
    }
}
