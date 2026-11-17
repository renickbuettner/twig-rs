// node server.mjs [port] : GET /?name=... renders page.twig. The instance is created once and reused.
import { TwigError } from "../../packages/twig-wasm/src/index.js"; // "twig-wasm" in your project
import { createServer } from "node:http";
import { pathToFileURL } from "node:url";
import { createEngine } from "./engine.mjs";

export async function makeServer() {
  const twig = await createEngine();
  return createServer((req, res) => {
    const url = new URL(req.url, "http://localhost");
    if (url.pathname !== "/") return res.writeHead(404).end("not found\n");
    try {
      const name = url.searchParams.get("name") ?? "world"; // untrusted: autoescape handles it
      const html = twig.render("page.twig", { user: { name, tags: ["http"] }, bio: "served by node:http" });
      res.writeHead(200, { "content-type": "text/html; charset=utf-8" }).end(html);
    } catch (e) {
      console.error(e instanceof TwigError ? `${e.kind} ${e.templateName}:${e.line} ${e.rawMessage}` : e);
      res.writeHead(500).end("internal error\n"); // do not leak template details to clients
    }
  });
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const port = Number(process.argv[2] ?? 8081);
  (await makeServer()).listen(port, "127.0.0.1", () => console.log(`http://127.0.0.1:${port}/?name=Ada`));
}
