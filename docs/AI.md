# IA y privacidad

Vela integra IA como colaborador lateral. No hay agente autónomo, ni indexación remota, ni
llamadas en segundo plano. Cada petición nace de una acción tuya y queda registrada.

## Proveedores

### Local (recomendado)

[Ollama](https://ollama.com/) en `http://127.0.0.1:11434`. Vela habla su API de chat con
streaming NDJSON.

```powershell
ollama pull qwen2.5-coder:7b
ollama serve
```

También sirve `llama.cpp` con un servidor compatible OpenAI (`llama-server`), o LM Studio.
En ese caso elige **Personalizado** y apunta a `http://127.0.0.1:8080/v1`.

### Nube / compatible OpenAI

Cualquier endpoint que acepte `POST /chat/completions` con streaming SSE: OpenAI, Groq,
Mistral, Together, OpenRouter, un proxy propio. Configura base, modelo y clave.

### La clave API

- Vive **solo en memoria** durante la sesión. `config.json` nunca la contiene.
- Puedes inyectarla al arrancar:

```powershell
$env:VELA_API_KEY = "sk-..."
cargo run --release
```

- Se envía como `Authorization: Bearer ...` únicamente al host configurado.

## Modo estricto local

Activado por defecto (`ai.strict_local: true`). Antes de abrir un socket, Vela comprueba el
host:

```
localhost, 127.0.0.0/8, ::1, 0.0.0.0, nombres sin punto (LAN)
```

Si no coincide, la petición se cancela y el error aparece en el dock. No hay excepción ni
"aceptar una vez". Para usar la nube hay que desactivar el modo a propósito, en Ajustes → IA.

Esto no es una promesa de marketing: está implementado en `ai::stream()` y en
`app::send_ai()`, y es la primera comprobación de ambas rutas.

## Qué se envía

- Instrucción del sistema (editable en Ajustes → IA).
- Tu mensaje.
- Contexto: la selección activa si existe, o el archivo abierto truncado a
  `context_chars` (12 000 por defecto), más los archivos que añadas al contexto del chat
  (cada uno a la mitad de ese límite).
- En la acción de mensaje de commit: el `git diff` actual, truncado a 8000 caracteres.
- Historial: los últimos 10 mensajes del chat.

Nada más. No se envían rutas absolutas, nombres de usuario, variables de entorno ni el resto
del proyecto.

## El libro de privacidad (ledger)

Cada respuesta completada escribe una línea en `%APPDATA%\Vela\ledger.jsonl`:

```json
{"at":1760000000,"provider":"ollama","host":"127.0.0.1","model":"qwen2.5-coder:7b","sent":18432,"received":5120,"local":true,"kind":"chat"}
```

| Campo | Significado |
|---|---|
| `at` | Segundos desde epoch. |
| `provider` | `ollama`, `openai` o `custom`. |
| `host` | Host del endpoint (sin ruta ni credenciales). |
| `model` | Modelo usado. |
| `sent` | Bytes del cuerpo enviado. |
| `received` | Bytes de la respuesta en streaming. |
| `local` | Si el host es local según `is_local`. |
| `kind` | `chat`, `explain`, `tests`, `review`, `commit`. |

El panel **Marea** en el dock muestra las últimas 200 entradas con hora legible, y permite
borrar el archivo. Es histograma de tu propia actividad, no un informe para terceros.

Un error de red o una respuesta rechazada **no** genera entrada de ledger, porque no hubo
intercambio completo. El error sí se muestra en pantalla.

## Acciones rápidas

| Acción | Qué pide |
|---|---|
| Explicar | Explica la selección o la arquitectura del archivo. |
| Tests | Propone tests con el framework estándar del lenguaje. |
| Revisar | Revisión tipo PR: bugs, seguridad, legibilidad. |
| Mensaje de commit | Mensaje convencional a partir del diff. |

Los botones están en el dock y en la paleta de comandos.

## Propuestas de cambio

El prompt del sistema pide dos formatos:

````
```vela-file ruta/al/archivo
contenido completo del archivo
```
````

o

````
```vela-patch
fragmento exacto
```
````

Vela detecta esos bloques en la respuesta y ofrece **ver diff** antes de aplicar. Un archivo
propuesto se compara con el actual (`preview_diff`) y un parche se aplica solo si el fragmento
coincide exactamente con el original (`apply_patch_text`); si no coincide, se rechaza con un
mensaje claro en vez de corromper el archivo.

Ningún cambio se escribe en disco sin que lo apruebes, y aun aprobándolo queda en el buffer
hasta que guardes.

## Coste y límites

- `max_tokens` (1200 por defecto) limita la respuesta.
- `temperature` (0.2) mantiene respuestas sobrias.
- La conexión tiene 8 s de timeout y la lectura 180 s; puedes cancelar en cualquier momento.
- No hay reintentos automáticos: un fallo se muestra, no se martillea al proveedor.

## Modelos que funcionan bien

| Equipo | Sugerencia |
|---|---|
| 8 GB de RAM, sin GPU | `qwen2.5-coder:1.5b` o `deepseek-coder:1.3b` |
| 16 GB, GPU modesta | `qwen2.5-coder:7b` (Q4) |
| 32 GB, GPU decente | `qwen2.5-coder:14b` |
| Nube | el modelo que ya pagues; Vela no impone ninguno |

Con el perfil **Brisa**, usa modelos pequeños y respuestas cortas: el gobernador no acelera el
modelo, pero mantiene la interfaz fluida mientras responde.
