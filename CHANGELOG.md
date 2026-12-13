# Cambios

Todas las versiones notables de Vela. Formato basado en Keep a Changelog; versionado
semántico mientras el proyecto lo permita.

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
