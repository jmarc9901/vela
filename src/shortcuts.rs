//! Atajos de teclado: tabla única, valores por defecto y lectura desde texto.
//!
//! El usuario puede cambiarlos en Ajustes → Atajos. Se guardan en
//! `config.json`; nunca se modifica el código fuente de Vela.

use std::collections::BTreeMap;

use egui::{Key, Modifiers};

pub struct ShortcutDef {
    pub id: &'static str,
    pub label: &'static str,
    pub default: &'static str,
}

pub const DEFS: &[ShortcutDef] = &[
    ShortcutDef {
        id: "palette.files",
        label: "Abrir archivo",
        default: "Ctrl+P",
    },
    ShortcutDef {
        id: "palette.commands",
        label: "Paleta de comandos",
        default: "Ctrl+Shift+P",
    },
    ShortcutDef {
        id: "palette.commands.alt",
        label: "Paleta de comandos (alternativa)",
        default: "Ctrl+K",
    },
    ShortcutDef {
        id: "palette.goto",
        label: "Ir a línea",
        default: "Ctrl+G",
    },
    ShortcutDef {
        id: "complete",
        label: "Completar identificador",
        default: "Ctrl+Space",
    },
    ShortcutDef {
        id: "save",
        label: "Guardar archivo",
        default: "Ctrl+S",
    },
    ShortcutDef {
        id: "save.all",
        label: "Guardar todo",
        default: "Ctrl+Shift+S",
    },
    ShortcutDef {
        id: "tab.close",
        label: "Cerrar pestaña",
        default: "Ctrl+W",
    },
    ShortcutDef {
        id: "tab.next",
        label: "Siguiente pestaña",
        default: "Ctrl+Tab",
    },
    ShortcutDef {
        id: "view.split",
        label: "Dividir / unir editor",
        default: "Ctrl+Alt+S",
    },
    ShortcutDef {
        id: "sidebar.toggle",
        label: "Mostrar/ocultar barra lateral",
        default: "Ctrl+B",
    },
    ShortcutDef {
        id: "dock.toggle",
        label: "Mostrar/ocultar colaborador IA",
        default: "Ctrl+J",
    },
    ShortcutDef {
        id: "find.file",
        label: "Buscar en el archivo",
        default: "Ctrl+F",
    },
    ShortcutDef {
        id: "find.workspace",
        label: "Buscar en el proyecto",
        default: "Ctrl+Shift+F",
    },
    ShortcutDef {
        id: "workspace.open",
        label: "Abrir carpeta",
        default: "Ctrl+Shift+O",
    },
    ShortcutDef {
        id: "workspace.refresh",
        label: "Refrescar proyecto",
        default: "Ctrl+R",
    },
    ShortcutDef {
        id: "view.map",
        label: "Constelación del proyecto",
        default: "Ctrl+Shift+M",
    },
    ShortcutDef {
        id: "view.console",
        label: "Consola",
        default: "Ctrl+Shift+J",
    },
    ShortcutDef {
        id: "notch.toggle",
        label: "Notch",
        default: "Ctrl+Shift+N",
    },
    ShortcutDef {
        id: "goto.definition",
        label: "Ir a definición",
        default: "F12",
    },
    ShortcutDef {
        id: "find.references",
        label: "Buscar referencias",
        default: "Shift+F12",
    },
    ShortcutDef {
        id: "rename.symbol",
        label: "Renombrar símbolo",
        default: "F2",
    },
    ShortcutDef {
        id: "diagnostics.run",
        label: "Ejecutar diagnóstico",
        default: "Ctrl+Shift+D",
    },
    ShortcutDef {
        id: "debug.start",
        label: "Depurar / continuar",
        default: "F5",
    },
    ShortcutDef {
        id: "debug.step_over",
        label: "Depurador: siguiente línea",
        default: "F10",
    },
    ShortcutDef {
        id: "debug.step_into",
        label: "Depurador: entrar en llamada",
        default: "F11",
    },
    ShortcutDef {
        id: "debug.stop",
        label: "Depurador: detener",
        default: "Shift+F5",
    },
    ShortcutDef {
        id: "debug.breakpoint",
        label: "Depurador: alternar punto de interrupción",
        default: "F9",
    },
    ShortcutDef {
        id: "settings",
        label: "Ajustes",
        default: "Ctrl+,",
    },
    ShortcutDef {
        id: "overlay.close",
        label: "Cerrar panel o diálogo",
        default: "Escape",
    },
];

/// Mapa acción → combinación, con los valores de fábrica.
pub fn defaults() -> BTreeMap<String, String> {
    DEFS.iter()
        .map(|d| (d.id.to_string(), d.default.to_string()))
        .collect()
}

/// Convierte `Ctrl+Shift+P`, `F12` o `Escape` en modificadores y tecla.
///
/// Se aceptan `Ctrl`/`Cmd`/`Command` como el modificador de comando de egui
/// (Ctrl en Windows/Linux, ⌘ en macOS). Una tecla sin modificadores solo es
/// válida si es de función, Escape o Tab, para que nunca bloquee la escritura.
pub fn parse(text: &str) -> Option<(Modifiers, Key)> {
    let raw = text.trim();
    if raw.is_empty() {
        return None;
    }
    let mut mods = Modifiers::NONE;
    let mut key: Option<Key> = None;
    for part in raw.split('+').map(str::trim).filter(|p| !p.is_empty()) {
        let low = part.to_ascii_lowercase();
        match low.as_str() {
            "ctrl" | "control" | "cmd" | "command" | "meta" | "super" => {
                mods.command = true;
            }
            "alt" | "option" | "opt" => mods.alt = true,
            "shift" => mods.shift = true,
            _ => {
                if key.is_some() {
                    return None;
                }
                key = Key::from_name(part).or_else(|| Key::from_name(&low));
                key?;
            }
        }
    }
    let key = key?;
    let has_mod = mods.alt || mods.shift || mods.command || mods.ctrl || mods.mac_cmd;
    if !has_mod && !is_safe_bare(key) {
        return None;
    }
    Some((mods, key))
}

/// Cantidad de modificadores; sirve para consumir primero las combinaciones
/// más específicas (Ctrl+Shift+P antes que Ctrl+P).
pub fn modifier_count(m: Modifiers) -> usize {
    [m.alt, m.ctrl, m.shift, m.mac_cmd, m.command]
        .iter()
        .filter(|v| **v)
        .count()
}

fn is_safe_bare(key: Key) -> bool {
    if matches!(key, Key::Escape | Key::Tab) {
        return true;
    }
    let name = key.name();
    name.len() > 1 && name.starts_with('F') && name[1..].chars().all(|c| c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todos_los_atajos_por_defecto_son_validos() {
        for def in DEFS {
            assert!(
                parse(def.default).is_some(),
                "atajo inválido para {}: {}",
                def.id,
                def.default
            );
        }
        assert_eq!(defaults().len(), DEFS.len());
    }

    #[test]
    fn interpreta_combinaciones() {
        let (m, k) = parse("Ctrl+Shift+P").unwrap();
        assert!(m.command && m.shift && !m.alt);
        assert_eq!(k, Key::P);

        let (m, k) = parse("Ctrl+,").unwrap();
        assert!(m.command && !m.shift);
        assert_eq!(k, Key::Comma);

        let (m, k) = parse("F12").unwrap();
        assert!(m.is_none());
        assert_eq!(k, Key::F12);

        let (m, k) = parse("Shift+F12").unwrap();
        assert_eq!(modifier_count(m), 1);
        assert_eq!(k, Key::F12);

        let (_, k) = parse("Ctrl+Space").unwrap();
        assert_eq!(k, Key::Space);
    }

    #[test]
    fn rechaza_teclas_escritura_sin_modificador() {
        assert!(parse("").is_none());
        assert!(parse("A").is_none());
        assert!(parse("Ctrl").is_none());
        assert!(parse("Ctrl+A+B").is_none());
        assert!(parse("NoExiste").is_none());
        assert!(parse("Escape").is_some());
        assert!(parse("Tab").is_some());
        assert!(parse("Alt+F4").is_some());
    }
}
