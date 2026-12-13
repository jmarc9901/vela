// Plugin de ejemplo para Vela: convierte la selección en un slug.
// Instalación: copia esta carpeta a %APPDATA%\Vela\plugins\slugify
// Requiere Node.js en el PATH.

const readline = require("readline");

const send = (method, params) =>
  process.stdout.write(JSON.stringify({ jsonrpc: "2.0", method, params }) + "\n");

const slugify = (text) =>
  text
    .toLowerCase()
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .slice(0, 120);

send("register", {
  commands: [{ id: "slug", title: "Convertir selección en slug" }],
});

const rl = readline.createInterface({ input: process.stdin });

rl.on("line", (line) => {
  if (!line.trim()) return;
  let msg;
  try {
    msg = JSON.parse(line);
  } catch {
    return;
  }

  if (msg.method === "invoke" && msg.params && msg.params.command === "slug") {
    const text = msg.params.selection || "";
    if (!text.trim()) {
      send("notify", { text: "Selecciona texto primero" });
      return;
    }
    send("insert", { text: slugify(text) });
  } else if (msg.method === "deactivate") {
    process.exit(0);
  }
});
