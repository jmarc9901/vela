# Cambios

Todas las versiones notables de Vela. Formato basado en Keep a Changelog; versionado
semántico mientras el proyecto lo permita.

## [0.3.0] — 2026-12-21

Depurador visual para JavaScript/TypeScript, diagnóstico multilingüe, editor dividido, CI macOS, firma condicional y limpieza total de avisos.

### Añadido

- **Depurador visual para JavaScript y TypeScript** (`src/debugger.rs`): host embebido con el
  inspector de Node (`inspector.Session`), sin DAP ni dependencias npm. Reutiliza el mismo panel,
  atajos, puntos de interrupción persistentes, pila, variables con cambios, traza y salida que el
  trazador de Python. Se detecta por extensión (`.js`, `.mjs`, `.cjs`, `.ts`, `.tsx`) y se puede
  forzar el ejecutable con `VELA_NODE`. Test end-to-end real incluido (se omite si no hay Node).
- **Diagnóstico multilingüe** (`src/diagnostics.rs`): el archivo activo se diagnostica según su
  extensión —`cargo check` para Rust, `ast.parse` de Python, `node --check` para JavaScript,
  `tsc --noEmit` para TypeScript si está instalado y validación sintáctica de JSON— en un hilo
  aparte, con filas clicables.
- **Editor dividido** en dos paneles (`Ctrl+Alt+S` o botón en la barra de pestañas), con foco por
  panel, estado de edición independiente y soporte para abrir/cambiar/cerrar pestañas sin
  duplicar la misma pestaña en ambos lados.
- **CI y release macOS** (`macos-latest`), además de Windows y Linux.
- **Firma y notarización condicionales** en el workflow de release: Authenticode en Windows, GPG
  opcional en Linux y codesign + notarytool + staple en macOS cuando existen los secretos;
  documentado en [`docs/RELEASE.md`](docs/RELEASE.md).

### Cambiado

- Acciones actualizadas a versiones con Node 24 (`actions/checkout@v7`,
  `actions/upload-artifact@v7`, `actions/download-artifact@v8`); la publicación usa `gh release`
  en lugar de una acción de terceros.
- Eliminados los avisos de future-incompatibility de literales `f32`, los avisos de Clippy y los
  avisos de código muerto de la build (0 avisos en `cargo clippy --all-targets`).
- Versión `0.3.0`; descripción del paquete actualizada.

### Conocido

- El LSP completo, el depurador nativo de Rust y el multi-workspace en una ventana siguen
  pendientes.
- El host de Node soporta programas síncronos y asíncronos que terminen pronto; tras cargar el
  módulo espera 80 ms antes de cerrar el proceso.
- Sin certificados configurados, los artefactos se publican sin firmar ni notarizar.

---

## [0.2.0] — 2026-12-21

Depurador visual de Python, navegación de código, diagnósticos básicos y flujos de trabajo editables sin tocar el código oficial.

### Añadido

- **Depurador visual de Python** (`src/debugger.rs`): lanza el archivo activo con un trazador
  `sys.settrace` embebido y muestra en el panel Depurador la línea actual, la pila de llamadas,
  las variables locales (con `★` en las que cambiaron respecto al paso anterior), una traza
  clicable y la salida del programa. Controles: iniciar/continuar (`F5`), siguiente línea (`F10`),
  entrar en la llamada (`F11`), detener (`Shift+F5`) y alternar punto de interrupción (`F9` o clic
  en la canaleta). La canaleta resalta la línea en pausa y los puntos de interrupción; los puntos
  se guardan por proyecto en `.vela/breakpoints.json`. La salida del programa va por un canal
  separado del protocolo JSON, con consola oculta en Windows.

- Índice de símbolos tolerante por archivo activo (`src/symbols.rs`): detecta definiciones y usos
  en Rust, Python, JavaScript/TypeScript y Go, ignorando comentarios, cadenas, palabras clave y
  UTF-8/BOM. Se desactiva en archivos marcados como enormes.
- Ir a definición con `F12`, doble clic o `Ctrl+clic`; buscar referencias con `Shift+F12`; renombrar
  símbolos con `F2` y vista previa de cambios.
- Diagnósticos con `cargo check --message-format=short` en hilo aparte, con filas clicables que
  saltan a la línea y columna indicadas.
- Completado de identificadores con `Ctrl+Espacio` usando la paleta filtrada solo por el identificador;
  inserta reemplazando la palabra completa.
- Atajos configurables desde Ajustes → Atajos y persistidos en `config.json`; se pueden vaciar
  para desactivar, restaurar por defecto y validar en la interfaz.
- Editor visual de tareas de consola en el panel Consola; guarda `.vela/tasks.json` en formato JSON
  portable y lo crea con los valores por defecto al abrir un proyecto nuevo.
- Panel de git ampliado: actualizar estado, rama actual (incluidos repositorios sin commits),
  vista previa del diff completo (incluye archivos sin seguimiento), últimos commits y errores en línea.

### Cambiado

- Versión `0.2.0`; metadatos del paquete corregidos para apuntar a `jmarc9901/vela`.
- CI se ejecuta en `master`, `main` y pull requests; el formato se aplica a todo `src/`.
- Release empaquetado con `CHANGELOG.md` y sumas SHA-256 para Windows x64 y Linux x64.
- El editor convierte correctamente índices de carácter de egui a bytes al mover cursor, saltar a
  diagnósticos y seleccionar texto; evita cortes en identificadores Unicode.
- La consola recibe los atajos globales desde la tabla de `shortcuts.rs`.
- Los registros internos de `wgpu_core`, `wgpu_hal`, `naga` y `egui_wgpu` en nivel INFO/DEBUG se
  silencian para no inundar la terminal; se conservan avisos y errores.

### Corregido

- El escáner de símbolos ya no confunde BOM ni signos Unicode con identificadores.
- El filtrado del completado ya no mezcla pistas como «función» o «variable» con el prefijo escrito.
- La rama de un repositorio recién inicializado se muestra como `master`/`main` en lugar de «No».
- El listado de cambios de git usa `-uall` para mostrar archivos individuales dentro de carpetas sin seguimiento.

### Conocido

- El índice de símbolos es una aproximación tolerante por archivo, no un LSP: no resuelve tipos,
  módulos externos ni ámbitos.
- Los diagnósticos cubren Rust mediante `cargo check`; otros lenguajes aún no tienen motor.
- El completado es léxico y local al archivo activo.
- El depurador visual cubre Python (requiere Python 3 en el `PATH` o `VELA_PYTHON`); Rust y
  JavaScript/TypeScript aún no tienen depurador nativo. Durante la sesión el programa no debe
  leer de `stdin`; las excepciones pausan cuando se avanza paso a paso.
- El CI emite avisos de clippy en módulos heredados; no se bloquea el merge por avisos.

---

## [0.1.0] — 2026-12-13

Primera versión funcional. Núcleo nativo completo, identidad Marea, IA con ledger y plugins
por proceso.

### Añadido

- Ventana nativa con `eframe`/`egui` (sin webview, sin Electron).
- Editor multilínea con gutter, resaltado por lenguaje visible, búsqueda/reemplazo, undo/redo
  y autoguardado opcional.
- Árbol de proyecto con filtros de carpetas ignoradas y búsqueda de texto en hilo aparte.
- Pestañas con estado sucio, guardado individual y global.
- Sesión portable en `.vela/session.json`.
- Paleta de archivos (`Ctrl+P`), comandos (`Ctrl+Shift+P`) e ir a línea (`Ctrl+G`).
- Temas Marea, Abismo, Amanecer y Alto contraste; temas propios en JSON.
- Constelación del proyecto con aristas de importación, calor por recencia y pan/zoom.
- Panel de IA con streaming para Ollama y endpoints compatibles OpenAI.
- Ledger de privacidad en `ledger.jsonl` y modo estricto local por defecto.
- Acciones rápidas: explicar, tests, revisión y mensaje de commit a partir del diff.
- Propuestas `vela-file` / `vela-patch` con vista de diff antes de aplicar.
- Git por CLI: estado, diff, staging, commit y rama actual.
- Consola sin PTY con presets en `.vela/tasks.json` y salida en vivo.
- Plugins por proceso con JSON-RPC, permisos aplicados en el host y confianza TOFU.
- Ejemplos de plugins en Python y Node.
- Gobernador de recursos con perfiles Brisa/Marea/Tormenta y degradación automática.
- Notch always-on-top con estado del proyecto.
- Icono generado en código; sin recursos binarios empaquetados.
- TLS nativo del sistema (`native-tls`), sin compilador de C.

### Seguridad

- La clave de IA nunca se escribe en disco; se admite `VELA_API_KEY`.
- `insert` y `prompt` de plugins se bloquean si falta `editor:write` o `ai`.
- Los temas solo pueden recolorear tokens conocidos.
- Escritura atómica de `config.json`.

### Conocido

- Sin LSP ni depuración.
- Sin splits ni multi-workspace en una ventana.
- Los atajos aún no son configurables.
- El notch requiere soporte de ventanas siempre-encima del sistema.

---

## Cómo se documenta un cambio

- **Añadido** para funciones nuevas.
- **Cambiado** para comportamiento distinto.
- **Corregido** para bugs.
- **Seguridad** para cualquier cosa que afecte al modelo de seguridad.
- **Eliminado** para funciones retiradas.
