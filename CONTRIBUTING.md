# Cómo contribuir a Vela

Gracias por querer mejorar Vela. Está hecho en Santiago de Cuba, sin equipo grande, así que
cada aporte cuenta — y cada aporte debe respetar tres cosas: **rendimiento nativo**,
**privacidad por defecto** y **atribución al autor**.

## Antes de escribir código

1. Abre un issue describiendo el problema o la mejora. Para bugs, incluye sistema operativo,
   versión de Vela y pasos para reproducir.
2. Espera una respuesta: puede que ya exista un plan o que la idea no encaje en el roadmap.
3. Para cambios grandes, acuerda el enfoque antes de invertir horas.

## Entorno

```powershell
rustup toolchain install stable
git clone <tu-fork>
cd IDE
cargo check
cargo run
```

Windows con toolchain MSVC necesita *Visual Studio Build Tools* (C++). Con GNU necesitas
MinGW-w64 en el `PATH` para `dlltool.exe`. Ambos caminos están soportados.

## Estilo

- Rust estable, edición 2021. `cargo fmt` antes de enviar.
- `cargo clippy` sin errores nuevos.
- Español en comentarios, mensajes de UI y documentación. Inglés en identificadores.
- Comentarios que expliquen **por qué**, no qué. El código ya dice qué hace.
- Nada de dependencias nuevas sin justificarlo en el PR. Cada crate es superficie de ataque y
  peso de compilación.

## Reglas de diseño

- La UI no muta el modelo: emite `Action`.
- El trabajo lento va a un hilo y vuelve por canal.
- Un error no debe cerrar la aplicación ni perder el buffer del usuario.
- Nada de telemetría, analítica, publicidad, CDNs ni cuentas.
- Nada de descargas en tiempo de ejecución.
- Los plugins siguen siendo procesos externos; no se enlazan en el binario.
- La atribución a JMArc se conserva en la UI, el README, `LICENSE` y `NOTICE`.

## Pruebas

Vela aún tiene poca cobertura automatizada. Si añades lógica pura (parseo, resolución de
importaciones, diff, rutas), añade tests unitarios en el mismo módulo. Para UI, describe en el
PR cómo lo probaste a mano y en qué sistema.

Checklist mínimo antes de un PR:

```powershell
cargo fmt --check
cargo clippy --all-targets
cargo check
cargo run   # abrir un proyecto, editar, guardar, buscar, abrir paleta
```

## Commits

Formato convencional, en español o inglés, consistente:

```
feat(plugins): bloquear insert sin permiso editor:write
fix(editor): no perder cursor al cambiar de pestaña
docs(ai): aclarar el modo estricto local
```

Un commit, un cambio lógico. Si tocas UI y lógica, sepáralos.

## Pull requests

- Describe el problema y la solución.
- Enlaza el issue.
- Incluye capturas si cambia la interfaz (tema Marea por defecto).
- Indica si afecta rendimiento en equipos modestos.
- No mezcles refactors masivos con correcciones.

## Lo que no se acepta

- Telemetría, analítica o "mejora de experiencia" que envíe datos.
- Integración con tiendas de extensiones.
- Dependencias de webview o Electron.
- Cambios que eliminen la atribución al autor.
- Código generado sin revisar.

## Documentación y traducciones

La documentación vive en `docs/`. Las correcciones de claridad son tan valiosas como el
código. Si traduces, mantén el español como fuente de verdad y abre el PR con el nuevo idioma
en una carpeta separada.

## Licencia de tu aporte

Al enviar un PR aceptas que tu contribución se licencie bajo MIT, con la atribución del
proyecto a Juan Marcos Bravo Medina (JMarc).
