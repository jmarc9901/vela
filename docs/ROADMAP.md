# Roadmap

Vela se construye por fases con criterios de salida verificables. Lo importante no es la
fecha, sino no declarar terminado lo que no lo está.

## Fase 0 — Núcleo nativo ✅

Ventana nativa, árbol de proyecto, pestañas, editor, guardado, sesión, búsqueda, paleta de
comandos, consola. Sin webview.

**Criterio de salida:** abrir un proyecto, editar, guardar, buscar y ejecutar comandos sin
fricción. *Cumplido.*

## Fase 1 — Identidad y control

- ✅ Temas Marea / Abismo / Amanecer / Alto contraste y temas JSON.
- ✅ Gobernador de recursos (Brisa / Marea / Tormenta / Auto).
- ✅ Constelación del proyecto.
- ✅ Librería de iconos de trazo generados en código.
- ✅ Notch always-on-top.
- ✅ Atajos configurables desde Ajustes y `config.json`.
- 🟡 Splits de editor (dos paneles) listos; 🔜 multi-workspace en una ventana.

## Fase 2 — IA como colaborador

- ✅ Streaming local (Ollama) y compatible OpenAI.
- ✅ Ledger de privacidad y modo estricto local.
- ✅ Explicar, tests, revisión, mensaje de commit.
- ✅ Propuestas `vela-file` / `vela-patch` con diff previo.
- ✅ Contexto por archivo y selección.
- 🔜 Búsqueda semántica local del proyecto (embeddings en disco).
- 🔜 Selección de proveedor por proyecto.

## Fase 3 — Extensiones sin tienda

- ✅ Plugins por proceso con JSON-RPC.
- ✅ Permisos aplicados en el host.
- ✅ Confianza TOFU por `id@version@permisos`.
- ✅ Plugins globales y por proyecto.
- ✅ Ejemplos en Python y Node.
- 🔜 API de lectura del workspace por consulta (hoy el contenido llega en la invocación).
- 🔜 Diagnóstico de plugins con captura de `stderr` opcional.

## Fase 4 — Inteligencia de código

- ⬜ LSP por stdio para Rust, TypeScript y Python.
- 🟡 Núcleo propio sin LSP: índice de símbolos tolerante por archivo activo, ir a definición,
  referencias, renombre y completado léxico.
- 🟡 Diagnósticos multilingües en hilo aparte y panel clicable (Rust, Python, JS/TS y JSON).
- ✅ Depurador visual propio para Python (`sys.settrace`) y JavaScript/TypeScript (inspector de Node):
  puntos de interrupción, pasos, pila, variables con cambios, traza y salida en panel integrado.
- ⬜ LSP y depurador nativo para Rust.
- ⬜ Formateo y linting externos con presets.
- ⬜ Git: staging por hunks y ramas desde la UI.

El LSP se integrará por protocolo estándar, no reinventando un servidor de lenguaje.

## Fase 5 — Flujos controlados

- ⬜ Agente de solo lectura sobre el repositorio.
- ⬜ Ejecución de comandos con aprobación explícita.
- ⬜ Diffs del agente revisados antes de aplicar (la base ya existe).
- ⬜ Asistencia de configuración de toolchains y build systems.

Criterio: el agente propone, tú dispones. Ninguna acción destructiva sin aprobación.

## Fase 6 — Plataformas y distribución

- 🟡 Windows x86_64 (objetivo principal, ya compila y se empaqueta en release).
- 🟡 Linux x86_64 (compilación y tests en CI; paquete tar.gz en release).
- 🟡 macOS (CI y paquete en release; firma/notarización condicional y binario aún x64).
- ⬜ Modo portable real (config junto al ejecutable).
- 🟡 Firma/notarización condicional en el workflow (Authenticode, GPG, codesign+notarytool) y sumas SHA-256; faltan certificados/secretos reales (ver `docs/RELEASE.md`).
- ⬜ Accesibilidad auditada con lector de pantalla.

## Fase 7 — Diferenciación profunda

- 🟡 Depuración multi-lenguaje con UI propia (Python y JS/TS operativos; Rust pendiente).
- ⬜ Integración con el ecosistema de utilidades Windows del autor.
- ⬜ Modo enfoque: solo editor y consola.
- ⬜ Perfiles de rendimiento por proyecto.

## Fuera de alcance (por ahora)

- Tienda de extensiones o cuentas.
- Telemetría de cualquier tipo.
- Webview, Electron o servidor local.
- Colaboración en tiempo real.
- Hospedaje de modelos.

## Cómo se prioriza

1. Que el editor diario sea sólido antes que cualquier función vistosa.
2. Que funcione en un portátil de 8 GB antes que brillar en uno de 64.
3. Que nada nuevo rompa la promesa de privacidad.
4. Que cada función tenga una salida clara, no una demo.

---

Hecho por **Juan Marcos Bravo Medina (JMarc)** · Santiago de Cuba ·
[linktr.ee/iam_jmarc](https://linktr.ee/iam_jmarc)
