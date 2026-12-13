"""Plugin de ejemplo para Vela: cuenta palabras y líneas.

Instalación:
    copia esta carpeta a %APPDATA%\\Vela\\plugins\\contar-palabras
    (o a <proyecto>\\.vela\\plugins\\contar-palabras)

Requiere Python 3 en el PATH.
"""

import json
import sys


def send(method, params):
    sys.stdout.write(json.dumps({"jsonrpc": "2.0", "method": method, "params": params}) + "\n")
    sys.stdout.flush()


def main():
    send(
        "register",
        {"commands": [{"id": "contar", "title": "Contar palabras y líneas"}]},
    )

    for raw in sys.stdin:
        raw = raw.strip()
        if not raw:
            continue
        try:
            msg = json.loads(raw)
        except json.JSONDecodeError:
            send("log", {"text": "línea no válida: " + raw[:80]})
            continue

        method = msg.get("method")
        params = msg.get("params") or {}

        if method == "invoke" and params.get("command") == "contar":
            text = params.get("selection") or params.get("file") or ""
            words = len(text.split())
            lines = text.count("\n") + (1 if text and not text.endswith("\n") else 0)
            chars = len(text)
            send("notify", {"text": f"{words} palabras · {lines} líneas · {chars} caracteres"})
        elif method == "deactivate":
            break


if __name__ == "__main__":
    main()
