# Política de seguridad

## Versiones soportadas

Vela está en 0.x. Solo la última versión publicada recibe correcciones de seguridad.

| Versión | Soporte |
|---|---|
| 0.1.x | Sí |
| < 0.1 | No |

## Reportar una vulnerabilidad

**No abras un issue público.** Escribe a través del enlace de contacto del autor:

[linktr.ee/iam_jmarc](https://linktr.ee/iam_jmarc)

Incluye:

- Versión de Vela y sistema operativo.
- Descripción del problema y su impacto.
- Pasos mínimos para reproducirlo.
- Prueba de concepto si la tienes (sin datos reales de terceros).
- Si lo deseas, tu nombre para acreditar el hallazgo.

## Qué esperar

- Confirmación de recepción en un plazo razonable.
- Evaluación y, si procede, corrección en la siguiente versión.
- Crédito en el `CHANGELOG` salvo que prefieras el anonimato.

## Alcance

Dentro del alcance:

- Ejecución de código o escape de aislamiento de plugins.
- Elusión de los permisos `editor:read`, `editor:write`, `workspace:read`, `ai`.
- Envío de datos a un host no configurado, o elusión del modo estricto local.
- Persistencia de la clave API en disco.
- Corrupción de archivos del usuario por escrituras no atómicas.
- Inyección en el parser de temas o de manifiestos que provoque ejecución de código.

Fuera del alcance:

- Un plugin que hace lo que el usuario aprobó (incluido leer archivos por su cuenta).
- Ataques que requieren control previo del sistema operativo.
- Ingeniería social.
- Falta de funciones aún no implementadas (LSP, firma de binarios) ya documentadas.

## Divulgación

Trabajamos con divulgación coordinada: te pedimos no publicar detalles hasta que exista una
corrección o hayan pasado 90 días, lo que ocurra primero.
