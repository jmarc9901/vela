# Vela

**IDE nativo, local-first, con privacidad visible.**
Escrito en Rust + egui. Sin webview, sin Electron, sin cuentas, sin telemetría.

> Creado por **Juan Marcos Bravo Medina — JMArc** · Santiago de Cuba
> [linktr.ee/iam_jmarc](https://linktr.ee/iam_jmarc)

---

## Por qué existe

La mayoría de los IDE modernos son aplicaciones web empaquetadas: consumen cientos de
megabytes de RAM antes de abrir un archivo y envían datos a servicios que no controlas.
Vela toma el camino opuesto:

- **Un solo ejecutable nativo** (Rust, sin webview). Arranca rápido en equipos modestos.
- **Todo local por defecto.** El único tráfico de red posible es el que tú inicias hacia tu
  proveedor de IA, y queda registrado.
- **IA como colaborador lateral**, no como centro de la experiencia.
- **Extensiones sin tienda.** Tú escribes, auditas e instalas tus plugins; Vela los ejecuta
  aislados en procesos separados y con permisos explícitos.

## Identidad visual: *Marea*

Paleta de abismo profundo con acento bioluminiscente menta. Cuatro temas incluidos y temas
propios en JSON que solo pueden **recolorear** la interfaz, nunca cambiar su comportamiento.

| Tema | Carácter |
|---|---|
| **Marea** | Abismo azul-verdoso, acento menta |
| **Abismo** | Azul profundo, acento cian |
| **Amanecer** | Claro, papel cálido, verde tinta |
| **Alto contraste** | Negro puro, acento amarillo (accesibilidad) |

## Lo que hace diferente a Vela

### Constelación
El proyecto como mapa: cada archivo es un nodo, las importaciones son aristas, el calor indica
recencia de edición y el color identifica la extensión. Zoom, arrastre, clic para abrir.
Sirve para orientarse en repositorios grandes sin leer un árbol infinito.

### Marea — libro de privacidad
Cada llamada a IA se registra en `ledger.jsonl`: hora, proveedor, modelo, tamaño del prompt,
tokens estimados, si fue local o nube. Con **modo estricto local** activado, Vela rechaza
cualquier endpoint que no sea `localhost`, y lo dice en pantalla.

### Gobernador de recursos
Tres perfiles —**Brisa**, **Marea**, **Tormenta**— más un modo automático que degrada la
animación y limita escaneos e indexación cuando el equipo va justo. Pensado para portátiles
viejos sin renunciar a la experiencia en equipos potentes.

### Navegación y diagnóstico
Mientras el LSP completo llega, Vela incluye un núcleo propio que hace visible lo que el editor
entiende: un índice tolerante del archivo activo (Rust, Python, JavaScript/TypeScript y Go) que
ignora comentarios, cadenas, palabras clave y BOM. Con él funcionan ir a definición (`F12`, doble
clic o `Ctrl+clic`), buscar referencias (`Shift+F12`), renombrar con vista previa (`F2`) y
completar identificadores (`Ctrl+Espacio`). El diagnóstico (`Ctrl+Shift+D`) corre en segundo
plano y muestra filas clicables que saltan a la línea exacta: `cargo check` para Rust, validación
de sintaxis con Python (`ast.parse`), `node --check` para JavaScript, `tsc --noEmit` para
TypeScript (si está instalado) y validación de JSON. El editor también se puede dividir en dos
paneles con `Ctrl+Alt+S` (o el botón de columnas en la barra de pestañas); haz clic en un panel
para darle el foco.

### Depurador visual (Python, JavaScript y TypeScript)
Vela incluye un depurador propio sin DAP ni dependencias externas: `sys.settrace` embebido para
Python y el inspector integrado de Node para JavaScript/TypeScript (`.js`, `.mjs`, `.cjs`, `.ts`,
`.tsx`). Sobre un archivo soportado, pulsa `F5` para iniciar: el editor abre el archivo activo,
resalta la línea actual en la canaleta y marca los puntos de interrupción con un punto rojo.
Desde el panel **Depurador** puedes continuar (`F5`), avanzar (`F10`), entrar en una llamada
(`F11`), detener (`Shift+F5`) y alternar puntos de interrupción (`F9` o clic en el margen). Cada
pausa actualiza la pila de llamadas, las variables locales —marcando con `★` las que cambiaron
respecto al paso anterior—, una traza clicable con línea, función y resumen de variables, y la
salida del programa. Los puntos de interrupción se guardan en `<proyecto>/.vela/breakpoints.json`.

Límites honestos: Python requiere Python 3 en el `PATH` (o `VELA_PYTHON`); JavaScript/TypeScript
requieren Node.js (o `VELA_NODE`) y el soporte de TypeScript depende de la versión de Node. El
programa no debe leer de `stdin` durante la sesión; el host de Node corta programas asíncronos
que sigan vivos tras 80 ms después de cargar el módulo. Rust sigue cubierto por diagnóstico,
símbolos y consola, no por el depurador visual.

### Plugins aislados
Cada plugin es un **proceso externo** que habla JSON-RPC por stdio. Puede estar escrito en
Python, Node, Go, Rust o lo que prefieras. Vela le concede permisos explícitos
(`editor:read`, `editor:write`, `workspace:read`, `ai`) y pide confirmación la primera vez
(TOFU): si cambian la versión o los permisos, vuelve a preguntar.

### Consola
Terminal sin PTY: ejecuta comandos reales (`cmd /C`, `sh -c`), transmite stdout/stderr y
permite presets editables en `.vela/tasks.json` desde el propio panel. Sin ventanas negras
parpadeando en Windows.

### Notch
Una vista compacta *always-on-top* con estado de build, rama Git, pruebas y consumo. Útil
para vigilar el proyecto mientras trabajas en otra ventana.

## Estado del proyecto

Vela está en desarrollo activo. Esta es la verdad, sin adornos:

**Funciona hoy**
- Editor con resaltado de sintaxis, gutter, búsqueda/reemplazo, undo/redo, selección múltiple de línea base y vista dividida en dos paneles (`Ctrl+Alt+S`).
- Árbol de proyecto, búsqueda de texto, pestañas, guardado, sesión persistente.
- Command palette, ir a línea, paleta de archivos.
- Constelación del proyecto.
- Ir a definición, referencias, renombre y completado básico por archivo activo.
- Diagnóstico multilingüe en el panel de referencias (Rust, Python, JS/TS y JSON).
- Depurador visual para Python, JavaScript y TypeScript: puntos de interrupción, pasos, pila, variables con cambios, traza y salida.
- Atajos configurables en Ajustes → Atajos.
- Git por CLI: estado, diff, staging, commit e historial reciente.
- Consola con tareas editables y persistentes en `.vela/tasks.json`.
- IA local (Ollama) y compatible OpenAI, con streaming y ledger.
- Plugins por proceso con permisos y confianza TOFU.
- Temas incluidos y personalizados.

**Todavía no**
- LSP completo (resolución de tipos y módulos, autocompletado semántico entre archivos).
- Depurador nativo para Rust (el depurador visual cubre Python y JS/TS).
- Multi-workspace en la misma ventana (los splits de editor ya están disponibles).
- Soporte remoto (SSH/WSL).
- Firma de código efectiva: el workflow de release incluye firma/notarización condicional, pero hacen falta certificados y secretos; ver [`docs/RELEASE.md`](docs/RELEASE.md).

El roadmap vive en [`docs/ROADMAP.md`](docs/ROADMAP.md).

## Compilar

Requisitos: Rust estable (1.78+). En Windows puedes usar el toolchain **GNU** o **MSVC**.

```powershell
# desarrollo
cargo run

# release optimizado
cargo run --release
```

Si usas el toolchain GNU y el enlazador se queja de `dlltool.exe`, instala MinGW-w64
(por ejemplo [WinLibs](https://winlibs.com/)) y añade su carpeta `bin` al `PATH`. Con MSVC
necesitas *Visual Studio Build Tools* con la carga de trabajo de C++.

Vela usa TLS nativo del sistema (`native-tls`): Schannel en Windows, Security.framework en
macOS, OpenSSL del sistema en Linux. No compila anillos criptográficos propios ni requiere
un compilador de C.

## Uso rápido

```powershell
# abrir una carpeta
vela-ide.exe "C:\ruta\al\proyecto"
```

| Atajo | Acción |
|---|---|
| `Ctrl+P` | Paleta de archivos |
| `Ctrl+Shift+P` / `Ctrl+K` | Paleta de comandos |
| `Ctrl+G` | Ir a línea |
| `Ctrl+S` / `Ctrl+Shift+S` | Guardar / guardar todo |
| `Ctrl+W` | Cerrar pestaña |
| `Ctrl+Tab` | Siguiente pestaña |
| `Ctrl+B` | Mostrar/ocultar barra lateral |
| `Ctrl+J` | Panel de IA |
| `Ctrl+F` / `Ctrl+Shift+F` | Buscar en archivo / en proyecto |
| `Ctrl+,` | Ajustes |
| `Ctrl+Shift+O` | Abrir carpeta |
| `Ctrl+Shift+M` | Constelación |
| `Ctrl+Shift+J` | Consola |
| `Ctrl+Shift+N` | Notch |
| `Ctrl+Espacio` | Completar identificador |
| `F12` | Ir a definición |
| `Shift+F12` | Buscar referencias |
| `F2` | Renombrar símbolo |
| `Ctrl+Shift+D` | Diagnosticar archivo activo (Rust/Python/JS/TS/JSON) |
| `Ctrl+Alt+S` | Dividir / unir editor en dos paneles |
| `F5` | Depurar archivo Python/JS/TS / continuar |
| `F9` | Alternar punto de interrupción en la línea actual |
| `F10` | Depurador: siguiente línea |
| `F11` | Depurador: entrar en la llamada |
| `Shift+F5` | Depurador: detener sesión |
| `Ctrl+R` | Refrescar proyecto |
| `Esc` | Cerrar superposición |

Todos los atajos se pueden cambiar o desactivar en **Ajustes → Atajos**; los valores se guardan
en `config.json` y nunca requieren editar el código de Vela.

## Configuración

Todo vive en `%APPDATA%\Vela\` (Windows), `~/.config/Vela/` (Linux) o
`~/Library/Application Support/Vela/` (macOS):

```
Vela/
  config.json      ajustes, confianza de plugins
  ledger.jsonl     libro de privacidad de IA
  themes/*.json    temas propios
  plugins/*/       plugins globales (manifest.json + tu código)
```

La sesión del proyecto se guarda en `<proyecto>/.vela/session.json`, las tareas en
`<proyecto>/.vela/tasks.json` y los puntos de interrupción en
`<proyecto>/.vela/breakpoints.json`. Copia `.vela/` y tendrás una sesión portable.

El depurador busca `python` / `py -3` en Windows y `python3` / `python` en Unix; para Node usa
`node` / `nodejs`. Puedes forzar los ejecutables con `VELA_PYTHON` y `VELA_NODE`. El diagnóstico
de TypeScript usa `tsc` si está en el `PATH`.

**Tu clave de API de IA nunca se escribe en disco.** Vive en memoria durante la sesión; puedes
inyectarla con la variable de entorno `VELA_API_KEY`.

## Personalizar sin tocar el código oficial

- **Temas** → `themes/*.json` (ver [`docs/CUSTOMIZATION.md`](docs/CUSTOMIZATION.md))
- **Plugins** → `plugins/*/manifest.json` (ver [`docs/PLUGINS.md`](docs/PLUGINS.md))
- **Tareas** → `.vela/tasks.json` (o Consola → Editar)
- **Puntos de interrupción** → `.vela/breakpoints.json` (o `F9` / clic en el margen)
- **Atajos** → Ajustes → Atajos (`shortcuts` en `config.json`)
- **Ajustes** → `config.json` o la vista de Ajustes

Nada de esto requiere modificar el código de Vela ni recompilar. Si actualizas Vela, tus
personalizaciones siguen ahí.

## Seguridad

- Sin telemetría, sin CDNs, sin cuentas.
- La IA solo contacta el endpoint que configures; el modo estricto local lo verifica.
- Los plugins son procesos, no código enlazado: un plugin roto no tumba el IDE.
- Los permisos se aplican en el host, no se confían al plugin.
- Las claves no se persisten.

Detalles y modelo de amenazas en [`docs/SECURITY-MODEL.md`](docs/SECURITY-MODEL.md).

## Documentación

- [Arquitectura](docs/ARCHITECTURE.md)
- [Plugins](docs/PLUGINS.md)
- [Personalización](docs/CUSTOMIZATION.md)
- [IA y privacidad](docs/AI.md)
- [Diseño](docs/DESIGN.md)
- [Modelo de seguridad](docs/SECURITY-MODEL.md)
- [Roadmap](docs/ROADMAP.md)

## Contribuir

Lee [`CONTRIBUTING.md`](CONTRIBUTING.md). Se aceptan correcciones, mejoras de rendimiento,
temas, plugins de ejemplo y traducciones. No se aceptan cambios que introduzcan telemetría,
publicidad o dependencias de una tienda.

## Licencia

MIT © 2026 Juan Marcos Bravo Medina (JMarc). Ver [LICENSE](LICENSE) y [NOTICE](NOTICE).
La atribución al autor debe conservarse en forks y redistribuciones.

---

<p align="center">
  <strong>Vela</strong> · hecho en Santiago de Cuba · <a href="https://linktr.ee/iam_jmarc">JMarc</a>
</p>
