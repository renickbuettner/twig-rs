// node serve.mjs [port] : static server for the repository root (the page imports ../../packages/twig-wasm).
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { join, extname, sep } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url)).replace(/[\\/]$/, "");
const port = Number(process.argv[2] ?? 8082);
const types = { ".html": "text/html", ".js": "text/javascript", ".mjs": "text/javascript", ".wasm": "application/wasm", ".twig": "text/plain" };

createServer(async (req, res) => {
  const file = join(root, decodeURIComponent(new URL(req.url, "http://x").pathname));
  if (!file.startsWith(root + sep)) return res.writeHead(403).end("forbidden");
  try {
    const body = await readFile(file); // read first: a failure must happen before headers are sent
    res.writeHead(200, { "content-type": types[extname(file)] ?? "application/octet-stream" }).end(body);
  } catch {
    res.writeHead(404).end("not found");
  }
}).listen(port, "127.0.0.1", () => console.log(`http://127.0.0.1:${port}/examples/browser/index.html`));
