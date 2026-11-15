// Static server for the manual browser page: node bench/wasm-runtimes/serve.mjs [port]
// then open http://127.0.0.1:8099/bench/wasm-runtimes/page.html in any browser (Firefox, Safari, Ladybird, ...).
import { createServer } from "node:http";
import { readFileSync, readdirSync, existsSync, statSync } from "node:fs";
import { join, dirname, extname } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "../..");
const port = Number(process.argv[2] ?? 8099);
const MIME = { ".js": "text/javascript", ".mjs": "text/javascript", ".wasm": "application/wasm", ".json": "application/json", ".html": "text/html" };
const tdir = join(root, "examples/complex-layout/templates");
const templates = {};
(function walk(d) {
  for (const e of readdirSync(d, { withFileTypes: true })) {
    const p = join(d, e.name);
    if (e.isDirectory()) walk(p);
    else if (e.name.endsWith(".twig")) templates[p.slice(tdir.length + 1)] = readFileSync(p, "utf8");
  }
})(tdir);

createServer((req, res) => {
  const path = decodeURIComponent(new URL(req.url, "http://x").pathname);
  if (path === "/__templates.json") return res.writeHead(200, { "content-type": "application/json" }).end(JSON.stringify(templates));
  const file = join(root, path);
  if (!file.startsWith(root) || !existsSync(file) || !statSync(file).isFile()) return res.writeHead(404).end("not found");
  res.writeHead(200, { "content-type": MIME[extname(file)] ?? "application/octet-stream" }).end(readFileSync(file));
}).listen(port, "127.0.0.1", () => console.log(`serving ${root} on http://127.0.0.1:${port}/bench/wasm-runtimes/page.html`));
