# Publicación y firma de Vela

Este documento describe cómo se generan los artefactos de una release y qué
credenciales hacen falta para firmarlos o notarizarlos. **Sin esas credenciales
el workflow publica artefactos sin firmar** y lo deja anotado en el resumen del
job; no hay forma de obtener una firma válida solo con el código.

## Flujo de release

1. Los cambios entran en `master` mediante Pull Request con los checks de CI en
   verde (`Check (windows-latest)`, `Check (ubuntu-latest)` y
   `Check (macos-latest)`).
2. Se actualiza la versión en `Cargo.toml`, `Cargo.lock` y `CHANGELOG.md`.
3. Se crea un tag anotado y se empuja:

   ```sh
   git tag -a v0.3.0 -m "Vela 0.3.0"
   git push origin v0.3.0
   ```

4. El workflow `Release` compila Windows, Linux y macOS, empaqueta, genera
   `.sha256`, aplica firma si existen secretos y publica un único GitHub Release
   con `gh release create` (sin acciones de terceros para publicar).

## Activos publicados

| Plataforma | Archivo | Verificación |
| --- | --- | --- |
| Windows x64 | `Vela-<tag>-windows-x64.zip` | `.zip.sha256` |
| Linux x64 | `Vela-<tag>-linux-x64.tar.gz` | `.tar.gz.sha256`; `.asc` si hay GPG |
| macOS x64 | `Vela-<tag>-macos-x64.tar.gz` | `.tar.gz.sha256` |

Verificación local:

```powershell
Get-FileHash -Algorithm SHA256 .\Vela-v0.3.0-windows-x64.zip
```

```sh
sha256sum -c Vela-v0.3.0-linux-x64.tar.gz.sha256
gpg --verify Vela-v0.3.0-linux-x64.tar.gz.asc Vela-v0.3.0-linux-x64.tar.gz
```

## Secretos de firma

Configúralos en **Settings → Secrets and variables → Actions** del repositorio.
Todos son opcionales: si faltan, el job continúa y marca el artefacto como no
firmado.

### Windows (Authenticode)

| Secreto | Contenido |
| --- | --- |
| `WINDOWS_CERT_PFX_BASE64` | Certificado `.pfx` de code signing en base64 (`[Convert]::ToBase64String([IO.File]::ReadAllBytes('cert.pfx'))`). |
| `WINDOWS_CERT_PASSWORD` | Contraseña del `.pfx`. |

El workflow localiza `signtool.exe` con `vswhere` (o en `PATH`), firma
`Vela.exe` con SHA-256 y timestamp de DigiCert, y borra el `.pfx` temporal en un
bloque `finally`. Usa un certificado de una CA reconocida (OV/EV); un
certificado autofirmado no evita SmartScreen.

### macOS (codesign + notarización)

Requisitos: cuenta de Apple Developer, certificado **Developer ID Application**
exportado como `.p12` y contraseña de aplicación específica para `notarytool`.

| Secreto | Contenido |
| --- | --- |
| `APPLE_CERTIFICATE_P12_BASE64` | Certificado `.p12` en base64. |
| `APPLE_CERTIFICATE_PASSWORD` | Contraseña del `.p12`. |
| `APPLE_SIGNING_IDENTITY` | Nombre exacto de la identidad (por ejemplo `Developer ID Application: Nombre (TEAMID)`). |
| `APPLE_ID` | Apple ID usado para notarizar. |
| `APPLE_TEAM_ID` | Team ID de 10 caracteres. |
| `APPLE_APP_PASSWORD` | Contraseña de aplicación de Apple ID. |

El job importa el certificado en un keychain temporal, firma `Vela.app` con
hardened runtime, envía un zip a `notarytool --wait`, aplica `stapler staple` a
la app y empaqueta el `.tar.gz` final. El keychain y el `.p12` temporales se
eliminan al terminar. La identidad y el perfil deben incluir los entitlements
que necesite la app; si en el futuro se añaden capacidades (por ejemplo acceso a
red o notificaciones), añade un `.entitlements` al repositorio y pásalo a
`codesign`.

### Linux (GPG opcional)

| Secreto | Contenido |
| --- | --- |
| `GPG_PRIVATE_KEY` | Clave privada GPG en base64 (preferiblemente solo de firma). |
| `GPG_PASSPHRASE` | Frase de paso de la clave. |

El workflow importa la clave, firma el `.tar.gz` y su `.sha256` con firmas
ASCII desacopladas `.asc` usando `--pinentry-mode loopback` y publica ambos.
Publica tu clave pública en un lugar verificable (por ejemplo keys.openpgp.org)
independientemente del repositorio.

## Rotación y revocación

- Si se filtra un certificado o contraseña, revócalo en la CA/Apple/GPG,
  elimina o rota el secreto en GitHub y publica una nueva release. Nunca subas
  certificados, `.p12`, `.pfx` ni claves privadas al repositorio.
- Los secretos solo están disponibles para jobs de release en tags; el workflow
  no los imprime. Aun así, revisa los logs antes de compartirlos.
- Las releases antiguas no se re-firman automáticamente: si hace falta, borra y
  recrea el tag con el mismo commit y vuelve a ejecutar el workflow.

## Estado actual sin credenciales

Mientras el repositorio no tenga configurados los secretos, los builds de
Windows, Linux y macOS se publican **sin firma ni notarización**. Windows
SmartScreen y macOS Gatekeeper pueden mostrar advertencias; el usuario debe
comparar el SHA-256 publicado antes de ejecutar el binario.
