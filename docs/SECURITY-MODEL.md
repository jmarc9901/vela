# Modelo de seguridad

Este documento describe qué protege Vela, qué no, y por qué. Preferimos límites honestos a
promesas grandes.

## Principios

1. **Local por defecto.** No hay servidor, cuenta, telemetría ni CDN. La aplicación funciona
   sin red.
2. **Consentimiento explícito.** La red se usa solo para el proveedor de IA que configures.
   Los plugins se ejecutan solo si los apruebas.
3. **Mínimo privilegio.** Un plugin recibe exactamente los datos que sus permisos declaran.
4. **Sin persistencia de secretos.** La clave de IA nunca se escribe en disco.
5. **Integridad del núcleo.** El código de Vela no carga código de terceros en su propio
   proceso.

## Superficies y qué las protege

| Superficie | Riesgo | Mitigación |
|---|---|---|
| Proveedor de IA | Exfiltración de código | Solo endpoint configurado; modo estricto local; ledger visible |
| Plugin | Ejecución de código de terceros | Proceso separado; permisos; confianza TOFU |
| Temas | Contenido malicioso | Solo tokens de color; claves desconocidas ignoradas |
| Tareas de consola | Comando arbitrario | Solo se ejecutan por acción del usuario; salida visible |
| Archivos del proyecto | Corrupción por escritura | Escritura atómica de config; guardado explícito |
| Configuración | Manipulación local | Sin secretos en disco; el archivo es del usuario |

## IA

- **Modo estricto local** activo por defecto: la petición se rechaza si el host no es local,
  antes de abrir el socket (`ai::is_local`).
- El contexto enviado se limita a la selección o al archivo abierto (truncado), los archivos
  añadidos manualmente y, en mensajes de commit, el diff.
- La clave se mantiene en memoria (`AiSettings.api_key` está marcado `#[serde(skip)]`), o se
  lee de `VELA_API_KEY`.
- Cada intercambio completo se registra en `ledger.jsonl` con host y tamaño, para que puedas
  auditar tu propio tráfico.
- TLS lo aporta el sistema operativo vía `native-tls`: Schannel (Windows), Security.framework
  (macOS), OpenSSL del sistema (Linux). Vela no implementa criptografía.

**Lo que no protege:** si configuras un endpoint en la nube, ese proveedor ve el contexto que
le envías. Vela no puede garantizar qué hace con él. Por eso el modo estricto local es el
valor por defecto y el ledger existe.

## Plugins

### Aislamiento

Cada plugin es un **proceso hijo independiente**:

- No comparte memoria con Vela.
- Un fallo o cuelgue no tumba el IDE: el proceso se detecta muerto y se retira.
- La comunicación es JSON-RPC por líneas sobre `stdin`/`stdout`; `stderr` se descarta.
- Se lanza con el directorio del plugin como `cwd` y sin ventana de consola en Windows.

### Permisos aplicados en el host

| Permiso | Qué datos cruzan |
|---|---|
| `editor:read` | `path` y `selection` en cada invocación |
| `workspace:read` | además `file`, el contenido del archivo (máx. 200 000 caracteres) |
| `editor:write` | el host acepta `insert` |
| `ai` | el host acepta `prompt` |

`insert` sin `editor:write` y `prompt` sin `ai` se descartan y se registran como bloqueo. El
plugin no puede auto-concederse nada: la comprobación ocurre en `plugins.rs`, del lado de
Vela.

### Confianza TOFU

Antes del primer arranque, Vela muestra id, versión y permisos. Al aprobar guarda
`id@version@permisos`. Cualquier cambio en esos tres campos invalida la aprobación y vuelve a
preguntar. Esto evita que una actualización silenciosa amplíe privilegios.

### Límite importante

**Un plugin se ejecuta con tus permisos de usuario en el sistema operativo.** Puede leer
archivos por su cuenta, abrir sockets o lanzar procesos, igual que cualquier programa que
ejecutes. Los permisos de Vela controlan **qué le entrega el IDE**, no lo que el sistema
operativo le permite hacer.

Por eso:

- Instala plugins de fuentes que entiendas. Lee su código; suelen ser cientos de líneas.
- No hay tienda que valide plugins por ti, y eso es intencional: la responsabilidad es
  explícita.
- Si necesitas aislamiento fuerte, ejecuta Vela dentro de una máquina virtual o un contenedor
  con el proyecto montado en solo lectura.

No prometemos un sandbox que no existe. Prometemos que Vela no cede su propio proceso ni sus
datos sin permiso.

## Temas

Un tema es un JSON con un mapa de token → color. Se ignoran claves desconocidas y valores
inválidos. No hay rutas, comandos ni código. El peor caso es una interfaz fea.

## Consola y tareas

Los comandos se ejecutan porque tú los escribes o porque pulsas un preset de
`.vela/tasks.json`. Ese archivo es parte del proyecto: **revísalo antes de ejecutar tareas en
un repositorio ajeno**, igual que revisarías un `Makefile`.

## Archivos y persistencia

- `config.json` se escribe con temporal + `rename` para evitar truncamientos.
- El ledger es *append-only* desde la aplicación; puedes borrarlo desde la UI.
- Las sesiones y tareas viven dentro del proyecto y son texto legible.
- No se escriben claves, tokens ni credenciales en ningún archivo.

## Cadena de suministro

- Dependencias fijadas en `Cargo.lock`.
- `Cargo.toml` con versión exacta de `eframe`/`egui` para evitar rupturas silenciosas.
- Sin dependencias que descarguen binarios en tiempo de ejecución.
- Release con LTO, `strip`, `panic = "abort"` y sin símbolos.
- Las actualizaciones firmadas están en el roadmap; hoy no hay auto-actualizador, así que no
  hay canal que comprometer.

## Qué no cubre este modelo

- Un sistema operativo comprometido.
- Un proveedor de IA malicioso o un proxy TLS interceptado por el usuario.
- Plugins maliciosos más allá de lo que el host les entrega.
- Fugas por el portapapeles si tú copias datos sensibles.
- Vulnerabilidades en dependencias de terceros (se actualizan cuando se reportan).

## Reportar un problema

Ver [`SECURITY.md`](../SECURITY.md). No abras un issue público con detalles explotables.
