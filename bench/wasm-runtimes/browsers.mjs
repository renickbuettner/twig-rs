// Browser runner: node bench/wasm-runtimes/browsers.mjs [chromium|firefox|webkit|all] [secs] [mem <size> <iters>]
// "mem" measures memory instead of time: RSS/PSS summed over every other process in the container (run it in the
// Playwright container, see bench/wasm-runtimes/podman.sh), sampled while a fresh page renders one size.
// No HTTP server: Playwright serves the repo from a fake origin via request routing.
// Browser executables come from the Playwright cache (~/.cache/ms-playwright) or $BROWSER_<NAME> paths.
import { readFileSync, readdirSync, existsSync, statSync } from "node:fs";
import { join, dirname, extname } from "node:path";
import { fileURLToPath } from "node:url";
import { homedir } from "node:os";
import { procMem } from "./proc-mem.mjs";
import { chromium, firefox, webkit } from "playwright-core";

const root = join(dirname(fileURLToPath(import.meta.url)), "../..");
const want = process.argv[2] ?? "all";
const secs = Number(process.argv[3] ?? 3);
const memMode = process.argv[4] === "mem";
const memSize = process.argv[5] ?? "medium";
const memIters = Number(process.argv[6] ?? 200);
const ORIGIN = "http://bench.test";
const MIME = { ".js": "text/javascript", ".mjs": "text/javascript", ".wasm": "application/wasm", ".json": "application/json", ".html": "text/html", ".twig": "text/plain" };

const cache = process.env.PLAYWRIGHT_BROWSERS_PATH ?? join(homedir(), ".cache/ms-playwright");
const newest = (prefix, rel) => {
  const dirs = existsSync(cache) ? readdirSync(cache).filter((d) => d.startsWith(prefix)).sort((a, b) => parseInt(b.split("-").pop()) - parseInt(a.split("-").pop())) : [];
  for (const d of dirs) { const p = join(cache, d, rel); if (existsSync(p)) return p; }
};
const targets = {
  chromium: { type: chromium, path: process.env.BROWSER_CHROMIUM ?? newest("chromium-", "chrome-linux64/chrome") },
  firefox: { type: firefox, path: process.env.BROWSER_FIREFOX ?? newest("firefox-", "firefox/firefox") },
  webkit: { type: webkit, path: process.env.BROWSER_WEBKIT ?? newest("webkit-", "pw_run.sh") },
};

const templates = {};
(function walk(d) {
  for (const e of readdirSync(d, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1))) {
    const p = join(d, e.name);
    if (e.isDirectory()) walk(p);
    else if (e.name.endsWith(".twig")) templates[p.slice(join(root, "examples/complex-layout/templates").length + 1)] = readFileSync(p, "utf8");
  }
})(join(root, "examples/complex-layout/templates"));

const pageSource = `
import { createTwig } from "/packages/twig-wasm/src/index.js";
import { runCore } from "/bench/wasm-runtimes/core.js";
import { runMemory } from "/bench/wasm-runtimes/mem-core.js";
window.runMem = async (templates, data, size, iters) => runMemory({
  createTwig, templates, data, size, iters,
  probe: () => ({ js_heap_mb: performance.memory ? performance.memory.usedJSHeapSize / 1048576 : null }),
});
window.run = async (templates, data, secs) => runCore({
  createTwig, templates, data, secs,
});
window.ready = true;`;

async function runOne(name) {
  const t = targets[name];
  if (!t.path) return { runtime: name, error: "browser executable not found" };
  // The content sandbox needs user namespaces, which some CI/containers deny; timing is unaffected.
  const env = { ...process.env, MOZ_DISABLE_CONTENT_SANDBOX: "1", MOZ_DISABLE_GMP_SANDBOX: "1", MOZ_DISABLE_RDD_SANDBOX: "1", MOZ_DISABLE_SOCKET_PROCESS_SANDBOX: "1" };
  const browser = await t.type.launch({ executablePath: t.path, headless: true, env, args: name === "chromium" ? ["--no-sandbox"] : [] });
  try {
    const ctx = await browser.newContext();
    const page = await ctx.newPage();
    await page.route(`${ORIGIN}/**`, async (route) => {
      const url = new URL(route.request().url());
      if (url.pathname === "/index.html") return route.fulfill({ contentType: "text/html", body: `<!doctype html><script type="module">${pageSource}</script>` });
      const file = join(root, decodeURIComponent(url.pathname));
      if (!file.startsWith(root) || !existsSync(file) || !statSync(file).isFile()) return route.fulfill({ status: 404, body: "not found" });
      return route.fulfill({ contentType: MIME[extname(file)] ?? "application/octet-stream", body: readFileSync(file) });
    });
    page.on("pageerror", (e) => console.error(name, "pageerror", e.message));
    await page.goto(`${ORIGIN}/index.html`);
    await page.waitForFunction(() => window.ready === true, null, { timeout: 30000 });
    const data = Object.fromEntries(["small", "medium", "large"].map((s) => [s, JSON.parse(readFileSync(join(root, "examples/complex-layout/data", `${s}.json`), "utf8"))]));
    const version = browser.version();
    const engine = { chromium: "V8", firefox: "SpiderMonkey", webkit: "JavaScriptCore" }[name];
    if (memMode) {
      await new Promise((r) => setTimeout(r, 1500)); // let start-up work settle
      const base = procMem(process.pid);
      let peak = base;
      const timer = setInterval(() => { const m = procMem(process.pid); if (m.rss_mb > peak.rss_mb) peak = m; }, 100);
      const res = await page.evaluate(([tp, d, s, n]) => window.runMem(tp, d, s, n), [templates, data, memSize, memIters]);
      clearInterval(timer);
      await new Promise((r) => setTimeout(r, 500));
      const end = procMem(process.pid);
      return { runtime: name === "chromium" ? "chrome" : name, version, engine, size: memSize, ...res, baseline: base, peak, end };
    }
    const res = await page.evaluate(([tp, d, s]) => window.run(tp, d, s), [templates, data, secs]);
    return { runtime: name === "chromium" ? "chrome" : name, version, engine, ...res };
  } finally {
    await browser.close();
  }
}

const names = want === "all" ? Object.keys(targets) : [want];
for (const n of names) {
  try { console.log(JSON.stringify(await runOne(n))); } catch (e) { console.log(JSON.stringify({ runtime: n, error: String(e).split("\n").slice(0, 6).join(" | ") })); }
}
