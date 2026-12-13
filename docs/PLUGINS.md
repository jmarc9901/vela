# Plugins

Vela no tiene tienda ni servidor de extensiones. Un plugin es **una carpeta con un
`manifest.json` y tu programa**. Vela lo arranca como proceso hijo y habla con él por
JSON-RPC sobre `stdin`/`stdout`. Puedes escribirlo en Python, Node, Go, Rust, C# o cualquier
lenguaje que sepa leer líneas de texto y escribir líneas de texto.

Esta decisión es la clave del aislamiento: un plugin no puede corromper la memoria del IDE,
colgarse no cuelga Vela, y puede morir sin arrastrar la aplicación. El precio es que no hay
acceso directo a estructuras internas; solo a lo que el protocolo expone.

## Ubicaciones

| Ámbito | Ruta |
|---|---|
| Global (todos los proyectos) | `%APPDATA%\Vela\plugins\<carpeta>\manifest.json` |
| Proyecto | `<proyecto>\.vela\plugins\<carpeta>\manifest.json` |

Si dos plugins comparten `id`, gana el primero encontrado (global antes que proyecto) y el
otro se ignora.

## Manifiesto

```json
{
  "id": "ejemplo.contar-palabras",
  "name": "Contar palabras",
  "version": "1.0.0",
  "description": "Cuenta palabras de la selección o del archivo.",
  "command": "python",
  "args": ["plugin.py"],
  "permissions": ["editor:read"],
  "homepage": "https://linktr.ee/iam_jmarc"
}
```

| Campo | Obligatorio | Notas |
|---|---|---|
| `id` | sí | Identificador estable. Cambiarlo invalida la confianza. |
| `name` | sí | Nombre visible. |
| `version` | no | Forma parte de la clave de confianza. |
| `description` | no | Se muestra en el panel de plugins. |
| `command` | sí para ejecutar | Ejecutable o comando en `PATH`. |
| `args` | no | Argumentos. Las rutas relativas se resuelven dentro de la carpeta del plugin. |
| `permissions` | no | Ver abajo. Sin permisos, el plugin solo puede notificar. |
| `homepage` | no | Enlace informativo. |

`command` + `args` se ejecutan con el directorio del plugin como directorio de trabajo. En
Windows la ventana de consola se oculta.

## Permisos

| Permiso | Concede |
|---|---|
| `editor:read` | Recibe `path` y `selection` en cada invocación. |
| `workspace:read` | Además recibe `file` con el contenido del archivo activo (máx. 200 000 caracteres). |
| `editor:write` | Puede emitir `insert` para escribir en el cursor. |
| `ai` | Puede emitir `prompt` para enviar una petición al proveedor de IA configurado. |

`notify` y `log` no requieren permiso. Todo lo demás se bloquea y queda en el registro del
plugin (`bloqueado: «insert» requiere el permiso «editor:write»`).

Los permisos se aplican en Vela, no en el plugin. Un plugin que intente `insert` sin
`editor:write` no consigue nada.

## Confianza (TOFU)

La primera vez que Vela ve un plugin pide confirmación mostrando nombre, id, versión y
permisos. Si aceptas, guarda una clave `id@version@permisos` en `config.json`. Si el plugin
cambia de versión o **pide un permiso nuevo**, la clave deja de coincidir y Vela vuelve a
preguntar. Así, una actualización no puede ampliar privilegios en silencio.

Revocar la confianza: Ajustes → Plugins, o borrar la entrada `plugin_trust` de
`config.json`.

## Protocolo

Una línea JSON por mensaje. Vela escribe en el `stdin` del plugin; el plugin escribe en su
`stdout`. `stderr` se descarta.

### Vela → plugin

**`activate`** se envía al arrancar:

```json
{"jsonrpc":"2.0","id":1,"method":"activate","params":{
  "host":"vela","version":"0.1.0",
  "workspace":"C:\\proyectos\\mi-app",
  "permissions":["editor:read"]
}}
```

**`invoke`** se envía al ejecutar un comando registrado:

```json
{"jsonrpc":"2.0","method":"invoke","params":{
  "command":"contar",
  "path":"src/main.rs",
  "selection":"fn main() {}",
  "file":"fn main() {}\n"
}}
```

`path` y `selection` llegan vacíos sin `editor:read`/`workspace:read`; `file` solo con
`workspace:read`.

**`deactivate`** se envía antes de cerrar el proceso (también se mata el proceso).

### Plugin → Vela

Todas son notificaciones; `id` es opcional y se ignora.

| Método | Params | Efecto |
|---|---|---|
| `register` | `{"commands":[{"id":"contar","title":"Contar palabras"}]}` | Añade comandos a la paleta |
| `notify` | `{"text":"..."}` | Aviso breve en pantalla |
| `insert` | `{"text":"..."}` | Inserta en el cursor (requiere `editor:write`) |
| `prompt` | `{"text":"..."}` | Envía al chat de IA (requiere `ai`) |
| `log` | `{"text":"..."}` | Línea en el registro del plugin |

Cualquier otra línea que no sea JSON válido se muestra como salida cruda en el registro, lo
que ayuda a depurar sin romper nada.

### Ciclo mínimo

```
Vela                          Plugin
 │  activate ────────────────▶  │
 │  ◀────────────── register    │
 │  invoke ──────────────────▶  │
 │  ◀──────────────── notify    │
 │  deactivate ──────────────▶  │
```

## Ejemplo en Python

`examples/plugins/contar-palabras`:

```python
import json, sys

def send(method, params):
    sys.stdout.write(json.dumps({"jsonrpc": "2.0", "method": method, "params": params}) + "\n")
    sys.stdout.flush()

send("register", {"commands": [{"id": "contar", "title": "Contar palabras"}]})

for line in sys.stdin:
    line = line.strip()
    if not line:
        continue
    msg = json.loads(line)
    method = msg.get("method")
    if method == "invoke":
        p = msg.get("params", {})
        text = p.get("selection") or p.get("file") or ""
        words = len(text.split())
        send("notify", {"text": f"{words} palabras"})
    elif method == "deactivate":
        break
```

## Ejemplo en Node

```js
const rl = require("readline").createInterface({ input: process.stdin });
const send = (method, params) =>
  process.stdout.write(JSON.stringify({ jsonrpc: "2.0", method, params }) + "\n");

send("register", {
  commands: [{ id: "slug", title: "Convertir selección en slug" }],
});

rl.on("line", (line) => {
  if (!line.trim()) return;
  let msg;
  try { msg = JSON.parse(line); } catch { return; }
  if (msg.method === "invoke") {
    const text = msg.params.selection || "";
    const slug = text.toLowerCase().normalize("NFD")
      .replace(/[\u0300-\u036f]/g, "")
      .replace(/[^a-z0-9]+/g, "-")
      .replace(/^-+|-+$/g, "");
    send("insert", { text: slug });
  }
});
```

## Depurar

En el panel **Plugins** de la barra lateral cada plugin muestra su estado y su registro:
líneas enviadas, invocaciones, bloqueos de permisos y errores de arranque. Si el proceso no
arranca verás el mensaje con el comando exacto que se intentó.

Comprobaciones rápidas:

- ¿Escribes una línea completa por mensaje y haces `flush`? Sin `flush`, el búfer no llega.
- ¿Estás escribiendo en `stdout` y no en `stderr`? `stderr` se descarta.
- ¿El `command` está en `PATH`? Usa ruta absoluta si dudas.
- ¿Los permisos del manifiesto coinciden con lo que emites?

## Reglas de la casa

- Nada de plugins que exfiltren el workspace. Si necesitas red, dilo en la descripción.
- Nada de plugins que modifiquen archivos a espaldas del usuario; usa `insert` y deja que la
  persona guarde.
- Un comando debe hacer una cosa y decirlo en su título.
