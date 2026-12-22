# Arquitectura de Vela

Vela es una aplicación nativa Rust. No hay navegador embebido, ni JavaScript, ni servidor
local. El binario abre una ventana con `eframe`/`egui` y dibuja todo con la GPU mediante
`wgpu` (DX12 en Windows, con WARP como respaldo; `VELA_RENDERER=glow` fuerza OpenGL).

```
┌──────────────────────────────────────────────────────────┐
│ main.rs        arranque, icono, ventana nativa           │
├──────────────────────────────────────────────────────────┤
│ app.rs         estado, acciones, atajos, persistencia     │
│ ui/            dibujo de paneles, paletas, modales        │
├──────────────────────────────────────────────────────────┤
│ editor, syntax, symbols, diagnostics, debugger, workspace, │
│ git, console, ai, constellation, plugins, perf, notch,     │
│ theme, settings, shortcuts, logging                        │
└──────────────────────────────────────────────────────────┘
```

## Principios

1. **Un solo hilo de UI.** egui exige que todo el dibujo ocurra en el hilo principal.
   Cualquier trabajo lento (lectura de disco, red, procesos) vive en hilos y se comunica por
   canales `std::sync::mpsc`.
2. **Estado explícito y serializable.** Lo que debe sobrevivir a un reinicio está en
   `settings.rs` (`Settings`, `PortableSession`) y se guarda como JSON legible.
3. **Fallo contenido.** Un plugin caído, un tema inválido o un archivo ilegible no detienen la
   aplicación; se registra el error y se sigue.
4. **Sin dependencias de plataforma innecesarias.** El sistema operativo se toca solo donde
   aporta algo concreto: `creation_flags` para ocultar consolas en Windows, rutas de fuentes
   del sistema, `native-tls`.

## Módulos

### `main.rs`
Configura `NativeOptions` (1360×860, mínimo 980×620), genera el icono en memoria —una vela
con tres estrellas— y lanza `VelaApp`. En release usa `windows_subsystem = "windows"` para no
abrir consola.

### `app.rs`
El corazón. Mantiene:

- `tabs: Vec<Tab>` con buffer, ruta, cursor, scroll, historial de undo y estado sucio.
- `ws` (árbol de archivos), `search`, `map` (constelación), `plugins`, `perf`, `ai`.
- `settings` y `session_dirty`/`settings_dirty` para guardado diferido.
- `modal`, `palette_ui`, `toasts`, `main_view`.

Flujo por fotograma:

```
input → atajos → acciones → tick()
tick: perf.update → ws.poll → search.poll → map.poll → poll_ai → plugins.poll
      → procesar eventos → autoguardado (solo si hay cambios)
dibujo: barra superior, rail, panel lateral, dock IA, editor/mapa, barra de estado
```

Los atajos se leen de `settings.shortcuts` y se interpretan con `shortcuts::parse`; se consume
primero la combinación con más modificadores (`Ctrl+Shift+P` antes que `Ctrl+P`, `Shift+F12`
antes que `F12`) con `ctx.input_mut(|i| i.consume_key(...))`, de modo que un campo de texto con
foco no dispara comandos globales.

### `ui/`
- `mod.rs`: barra superior, rail lateral, pestañas, migas de pan, bienvenida, mapa, paletas,
  modales (commit, plugin, renombrar, borrar, about), toasts y barra de estado.
- `ui/sidebar.rs`: explorador, búsqueda, sesión portable, plugins, consola, referencias y
  depurador visual.
- `dock.rs`: chat de IA y libro de privacidad.
- `settings.rs`: vista de ajustes por secciones.

La UI no muta el modelo directamente: emite `Action`, y `app.rs` las aplica. Esto mantiene un
único punto donde ocurren los cambios y hace triviales el undo y el autoguardado.

### `shortcuts.rs`
Tabla única de acciones, etiquetas y combinaciones por defecto. `parse()` convierte texto como
`Ctrl+Shift+P`, `Alt+K`, `F12` o `Escape` en `egui::Modifiers` + `egui::Key`, rechaza teclas de
escritura sin modificador y permite desactivar una acción con cadena vacía. La vista de Ajustes
usa la misma tabla para editar y validar, y `Settings::load` añade las acciones nuevas sin
sobrescribir las que el usuario ya cambió.

### `editor.rs`
Editor de texto propio sobre `egui::TextEdit` en modo multilínea, con capa adicional para
gutter (números de línea), resaltado por líneas visibles, búsqueda/reemplazo, selección y
desplazamiento recordado. Los archivos por encima de tres veces el presupuesto del perfil
(≈600 KB en Marea) se abren marcados como *grandes*: se desactiva el resaltado pero se puede
seguir editando. El límite duro de apertura es 8 MB.

### `syntax.rs`
Resaltador ligero por lenguaje (Rust, JS/TS, Python, C/C++, C#, Go, shell, JSON, TOML, CSS,
Markdown). Trabaja línea a línea y solo sobre el rango visible, con un presupuesto de bytes
según el perfil de rendimiento. No es un parser: es rápido y suficiente para orientarse.

### `workspace.rs`
Escaneo del árbol con `walkdir`, ignorando `.git`, `node_modules`, `target`, `dist`, etc.
Búsqueda de texto en hilo aparte con tope de resultados según el perfil. Devuelve rutas
relativas normalizadas para que la sesión sea portable entre sistemas.

### `symbols.rs`
Índice tolerante del archivo activo. Recorre bytes/UTF-8 reconociendo palabras y palabras clave
de Rust, Python, JS/TS y Go, y descarta comentarios, cadenas, BOM y palabras reservadas. Expone
definiciones, ocurrencias y `word_at(offset)` para ir a definición, buscar referencias, renombrar
y completar. No es un compilador ni un LSP; si el archivo es enorme o supera 1 MB se desactiva
para no gastar presupuesto.

### `diagnostics.rs`
Lanza `cargo check --message-format=short --quiet`, `ast.parse` (Python), `node --check` (JS),
`tsc --noEmit` (TS) o `serde_json` (JSON) en un hilo aparte y parsea los diagnósticos a
filas con severidad, archivo, línea, columna y mensaje. La UI los muestra en el panel Referencias
y permite saltar a la ubicación; se cancela o reinicia si cambia el proyecto.

### `debugger.rs`
Depurador visual sin DAP ni bibliotecas externas. Python lanza `python -u -X utf8 -c <trazador>`
con el archivo objetivo y un entorno con la raíz del proyecto y los puntos de interrupción
(`VELA_DEBUG_BP`). El trazador embebido usa `sys.settrace` y `runpy.run_path`, filtra archivos
fuera del proyecto, y en cada pausa emite una instantánea JSON (motivo, archivo relativo, línea,
función, locales serializados de forma segura y pila) por el descriptor original de `stdout`.
Antes redirige `stdout` a `stderr` y reemplaza `sys.stdin` por `/dev/null`, de modo que la salida
del programa y el protocolo nunca se mezclan y el programa no consume comandos del depurador.

El hilo lector de `stdout` envía instantáneas por canal; otro lee `stderr` como salida del
programa. `DebuggerState::poll()` drena eventos, calcula qué variables cambiaron respecto a la
instantánea anterior, arma una traza acotada y detecta el fin del proceso. Continuar, siguiente
línea, entrar y detener se escriben por `stdin` del proceso hijo; los cambios de puntos de
interrupción en pausa se envían como comando `bps`. El proceso se oculta con `creation_flags` en
Windows y se mata al cambiar de proyecto o cerrar la aplicación. Los puntos se persisten en
`.vela/breakpoints.json`. La UI integra el marcado en la canaleta del editor y un panel con
controles, pila, variables, traza y salida.

### `git.rs`
Integración por CLI: `git status --porcelain=v1 -b -uall`, `git diff`, `git add`, `git commit`,
`git log`, `git branch --show-current`. El diff completo añade los archivos sin seguimiento
enumerados por git. Se ejecuta sin ventana de consola en Windows. Si git no está instalado, la
interfaz lo indica y desactiva las acciones en vez de fallar.

### `console.rs`
Ejecuta un comando en un proceso hijo y lee stdout/stderr línea a línea en un hilo, enviando
eventos por canal. No hay PTY: es deliberado, porque un PTY multiplataforma añade dependencia
nativa y fragilidad. Los presets de `.vela/tasks.json` permiten lanzar tareas de build con un
clic y se editan desde el panel Consola, que persiste el JSON.

### `ai.rs`
Cliente HTTP con `ureq` y `native-tls`. Construye la petición según el proveedor:

| Proveedor | Endpoint | Formato |
|---|---|---|
| Ollama | `{base}/api/chat` | NDJSON en streaming |
| OpenAI / Custom | `{base}/chat/completions` | SSE `data:` |

`stream()` corre en un hilo y emite `AiEvent` (delta, fin, error, uso). El ledger se escribe
en modo *append* a `ledger.jsonl`; se conservan las últimas 200 entradas al leer.

`is_local()` decide si un endpoint es local: `localhost`, `127.0.0.0/8`, `::1`, `0.0.0.0` y
nombres de host sin punto (red local). El modo estricto local rechaza el resto **antes** de
enviar nada.

### `constellation.rs`
Construye un grafo dirigido archivo→importación detectando patrones (`use`, `import`,
`require`, `#include`, `mod`) y resuelve rutas relativas. Aplica una simulación de fuerzas
simple (repulsión + resortes + gravedad central) durante N iteraciones al construir, y luego
dibuja con `egui::Painter`: pan, zoom, hover y clic para abrir. El calor de un nodo depende de
su mtime, el color de su extensión.

### `plugins.rs`
Descubre `manifest.json` en `%APPDATA%\Vela\plugins` y `<workspace>/.vela/plugins`, arranca
procesos con `stdin/stdout` en tubería y habla JSON-RPC. Los permisos se comprueban en el
host:

- `editor:read` / `workspace:read` → el plugin recibe ruta y selección; `workspace:read`
  además recibe el contenido del archivo.
- `editor:write` → puede emitir `insert`.
- `ai` → puede emitir `prompt`.
- `notify` y `log` no requieren permiso.

La confianza se guarda como `id@version@permisos`; cambiar cualquiera invalida el permiso.

### `perf.rs`
Gobernador de recursos. Lee `stable_dt`, calcula FPS suavizado y decide el perfil efectivo.
Con `Auto`, detecta 120 fotogramas lentos consecutivos y degrada a **Brisa** durante 20
segundos. Los presupuestos afectan búsqueda, nodos de la constelación, tamaño de archivo y
animaciones.

| Perfil | Presupuesto de archivo | Resultados de búsqueda | Nodos del mapa |
|---|---|---|---|
| Brisa | 180 KB | 120 | 140 (mapa desactivado) |
| Marea | 700 KB | 300 | 300 |
| Tormenta | 3 MB | 800 | 520 |

### `notch.rs`
Ventana secundaria compacta, siempre encima, sin decoración. Muestra rama, estado sucio,
resultado de pruebas y uso de recursos. Se abre con `Ctrl+Shift+N`.

### `theme.rs`
Tokens de color → `Palette`. `apply()` traduce la paleta a `Visuals` y `Style` de egui. Los
temas de usuario parten de una paleta base y aplican solo claves conocidas; cualquier otra se
ignora, lo que impide que un tema altere el comportamiento.

### `settings.rs`
Rutas, estructuras persistentes, constantes de marca (autor, ciudad, enlace) y utilidades de
tiempo. `ensure_dirs()` crea la carpeta de configuración al arrancar.

## Persistencia

| Archivo | Contenido | Cuándo se escribe |
|---|---|---|
| `%APPDATA%\Vela\config.json` | Ajustes, confianza de plugins | Al cambiar ajustes (diferido) |
| `%APPDATA%\Vela\ledger.jsonl` | Llamadas de IA | Tras cada llamada |
| `%APPDATA%\Vela\themes\*.json` | Temas del usuario | Solo lectura |
| `<ws>/.vela/session.json` | Pestañas, archivo activo, vista | Tras cambios |
| `<ws>/.vela/tasks.json` | Presets de consola | Al editar tareas |
| `<ws>/.vela/breakpoints.json` | Líneas de interrupción por archivo | Al alternar con `F9` o clic en el margen |

La configuración se escribe con *write-then-rename* (temporal + `rename`) para evitar
archivos truncados si el proceso muere a mitad. La sesión y el ledger se escriben
directamente; si la escritura falla, Vela lo reporta en la barra de estado y no pierde el
buffer en memoria.

## Decisiones y porqués

- **egui en lugar de un webview.** Arranque de milisegundos, un binario, control total del
  dibujo. El coste es escribir la UI a mano.
- **Editor propio en lugar de integrar un componente.** Los componentes tipo Monaco son
  web; los nativos de Rust aún no ofrecen la madurez necesaria. El editor de Vela es
  deliberadamente sobrio y se apoya en `TextEdit` de egui para la entrada de texto.
- **Git por CLI en lugar de `libgit2`.** Menos código, misma semántica que el usuario espera,
  y no añade un compilador de C al build.
- **Plugins por proceso en lugar de WASM.** Cualquier lenguaje, aislamiento real, sin
  runtime embebido.
- **`native-tls` en lugar de rustls.** En Windows usa Schannel, que ya está en el sistema: no
  hace falta `ring` ni un compilador de C, y el toolchain GNU enlaza sin fricción.
