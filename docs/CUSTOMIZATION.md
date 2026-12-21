# Personalización segura

La regla de Vela: **puedes cambiar cómo se ve y cómo se comporta sin tocar el código oficial**.
Nada de lo que sigue requiere editar `src/` ni recompilar, y sobrevive a las actualizaciones.

## 1. Temas propios

Coloca archivos `.json` en `%APPDATA%\Vela\themes\` (`~/.config/Vela/themes/` en Linux,
`~/Library/Application Support/Vela/themes/` en macOS). Vela los carga al arrancar y aparecen
en Ajustes → Apariencia.

```json
{
  "name": "bruma",
  "label": "Bruma",
  "base": "marea",
  "colors": {
    "bg": "#0a0f14",
    "bg_panel": "#0d141b",
    "bg_elev": "#121c26",
    "text": "#dee9f2",
    "text_muted": "#8fa6b9",
    "accent": "#7fe3c8",
    "accent_soft": "#1c3a36",
    "sel": "#1e4a44",
    "editor_bg": "#080d12"
  }
}
```

### Campos

| Campo | Uso |
|---|---|
| `name` | Identificador que se guarda en `config.json` (`theme`). Sin espacios. |
| `label` | Nombre visible. Si falta, se usa `name`. |
| `base` | Paleta de partida: `marea`, `abismo`, `amanecer` o `contraste`. Por defecto `marea`. |
| `colors` | Mapa de token → color. Solo se aplican claves conocidas. |

### Tokens disponibles

`bg`, `bg_panel`, `bg_elev`, `bg_input`, `bg_hover`, `line`, `line_soft`, `text`,
`text_muted`, `text_faint`, `accent`, `accent_soft`, `blue`, `amber`, `red`, `green`, `sel`,
`gutter`, `editor_bg`, `shadow`.

Los colores aceptan `#RRGGBB` o `#RRGGBBAA`. Un valor inválido se ignora y se conserva el del
tema base.

### Por qué esto es seguro

Un tema **no es código**. No puede añadir atajos, ejecutar comandos ni cambiar flujos. Solo
recolorea tokens que la interfaz ya usa. Las claves desconocidas se descartan, los archivos
inválidos se ignoran y el resto de temas sigue funcionando. Lo peor que puede pasar es que un
tema se vea feo.

Recomendación de contraste: mantén al menos 4.5:1 entre `text` y `bg`. Si usas un fondo claro,
parte de `base: "amanecer"` para que los estados de egui (hover, selección, sombras) sean
coherentes.

## 2. Ajustes persistentes

`%APPDATA%\Vela\config.json`. Vela lo reescribe al cambiar ajustes; puedes editarlo con la
aplicación cerrada.

```json
{
  "theme": "marea",
  "font_size": 13.0,
  "tab_size": 4,
  "wrap": false,
  "autosave": true,
  "autosave_ms": 1500,
  "perf_mode": "auto",
  "notch": false,
  "show_status_hud": true,
  "reduce_motion": false,
  "sidebar_view": "explorer",
  "sidebar_width": 286.0,
  "dock_open": false,
  "dock_width": 392.0,
  "ignored": [".git", "target", "node_modules"],
  "recent": [],
  "last_workspace": null,
  "plugin_trust": {},
  "ai": {
    "kind": "ollama",
    "base_url": "http://127.0.0.1:11434",
    "model": "qwen2.5-coder:7b",
    "temperature": 0.2,
    "max_tokens": 1200,
    "context_chars": 12000,
    "strict_local": true,
    "system_prompt": "..."
  },
  "ai_show_ledger": false,
  "shortcuts": {
    "palette.files": "Ctrl+P",
    "palette.commands": "Ctrl+Shift+P",
    "complete": "Ctrl+Space",
    "goto.definition": "F12"
  }
}
```

Notas:

- `perf_mode`: `auto`, `brisa`, `marea` o `tormenta`.
- `ignored`: nombres de carpeta que el árbol y la búsqueda no recorren.
- `api_key` **no existe en disco**: se omite siempre al guardar. Usa `VELA_API_KEY`.
- `font_size` se limita a 9–30; anchos fuera de rango vuelven al valor por defecto.
- `shortcuts`: mapa acción → combinación (`Ctrl+Shift+P`, `Alt+K`, `F12`, `Shift+F12`, `Escape`…).
  Una cadena vacía desactiva la acción; una tecla sin modificador solo es válida si es de función
  (`F1`–`F35`), `Escape` o `Tab`. Lo más cómodo es editarlos en **Ajustes → Atajos**, que valida en
  vivo y permite restaurar los valores de fábrica.

## 3. Tareas de consola

`<proyecto>/.vela/tasks.json` es un array de presets:

```json
[
  { "name": "Compilar", "cmd": "cargo build" },
  { "name": "Probar", "cmd": "cargo test --all" },
  { "name": "Lint", "cmd": "cargo clippy -- -D warnings" },
  { "name": "Servir", "cmd": "npm run dev" },
  { "name": "Publicar", "cmd": "git push origin main" }
]
```

Si el archivo no existe, Vela lo crea con tres presets de Rust por defecto para que puedas
versionarlo o editarlo. También puedes añadir, editar, eliminar y guardar tareas desde el propio
panel **Consola → Editar**: los cambios se escriben en `.vela/tasks.json`. Los comandos se
ejecutan con `cmd /C` en Windows y `sh -c` en Unix, con el directorio del proyecto como
directorio de trabajo. La consola transmite la salida en vivo y guarda las últimas 4000
líneas.

Consejo: un preset por tarea real del proyecto. Si necesitas condicionales complejos, escribe
un script y llama al script.

## 4. Puntos de interrupción

`<proyecto>/.vela/breakpoints.json` guarda las líneas marcadas por archivo relativo:

```json
{
  "src/app.py": [12, 28, 41],
  "tools/importar.py": [7]
}
```

Lo normal es alternarlos con `F9` en la línea actual o haciendo clic en la canaleta del editor;
Vela reescribe el archivo al instante y lo recarga al abrir el proyecto. Si editas el JSON con la
aplicación cerrada, usa líneas 1-based y rutas relativas con `/` (las `\` también se toleran al
leer). Un archivo sin líneas se puede omitir. Este archivo solo afecta al depurador visual; no
ejecuta código ni cambia atajos.

## 5. Sesión portable

`<proyecto>/.vela/session.json` guarda el taller: pestañas abiertas, archivo activo, notas.

```json
{
  "format": "vela-session",
  "version": 1,
  "name": "mi-api",
  "workspace": "C:\\proyectos\\mi-api",
  "tabs": ["src/main.rs", "src/api.rs", "README.md"],
  "active": "src/api.rs",
  "notes": "Revisar el timeout del cliente antes de la demo.",
  "created_by": "Vela · Juan Marcos Bravo Medina (JMarc)",
  "saved_at": 1760000000
}
```

Puedes copiar `.vela/session.json` entre máquinas. Las rutas de pestañas son relativas al
proyecto, así que la sesión funciona aunque el proyecto esté en otra carpeta.

Si quieres una sesión para otra persona, escribe `notes` con lo que necesita saber y comparte
el archivo. Es texto legible, no un binario.

## 6. Plugins

Ver [`PLUGINS.md`](PLUGINS.md). Van en `%APPDATA%\Vela\plugins\` o
`<proyecto>/.vela/plugins/`, con manifiesto y permisos explícitos.

## 7. Lo que no se puede personalizar (a propósito)

- Los permisos de un plugin desde el plugin. Solo el usuario los concede.
- El destino del ledger. Siempre local.
- La atribución del autor. Forma parte de la licencia y de la identidad del proyecto.

Los atajos de teclado **sí** son tuyos: se cambian en Ajustes → Atajos o en la sección `shortcuts`
de `config.json` sin tocar el código oficial.

## Flujo recomendado para personalizar

1. Copia un tema incluido y ajusta colores.
2. Comprueba contraste con una herramienta de accesibilidad.
3. Si algo se ve mal, vuelve a `base` y cambia un token cada vez.
4. Para funcionalidad nueva, escribe un plugin antes de considerar modificar Vela.
5. Si de verdad necesitas cambiar el núcleo, haz un fork: la licencia MIT lo permite, y
   `NOTICE` te dice qué conservar.
