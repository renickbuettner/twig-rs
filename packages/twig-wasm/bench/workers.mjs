// Throughput of N worker_threads, each with its own wasm instance of twig-wasm (share-nothing).
// Usage: taskset -c <cpus> node bench/workers.mjs --workers N [--size medium] [--secs 4] [--warm 1]
// Prints one JSON object. Each worker's output is hashed against a main-thread golden render.
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { createTwigSync } from "../src/sync.js";
import { readTemplates, repoRoot } from "../test/helpers.js";

const ex = join(repoRoot, "examples/complex-layout");
const wasmBytes = readFileSync(new URL("../dist/default/twig_wasm_bg.wasm", import.meta.url));
const sha = (s) => createHash("sha1").update(s).digest("hex");

if (isMainThread) {
  const a = process.argv.slice(2);
  const opt = (k, d) => (a.includes(`--${k}`) ? a[a.indexOf(`--${k}`) + 1] : d);
  const n = Number(opt("workers", 1)), size = opt("size", "medium"), secs = Number(opt("secs", 4)), warm = Number(opt("warm", 1));
  const data = JSON.parse(readFileSync(join(ex, "data", `${size}.json`), "utf8"));
  const templates = readTemplates(join(ex, "templates"));
  const twig = createTwigSync({ wasmBytes });
  twig.addTemplates(templates);
  const golden = sha(twig.render("pages/articles.twig", data));
  const t0 = performance.now();
  const sab = new SharedArrayBuffer(4); // 0 warm, 1 measure, 2 stop
  const flag = new Int32Array(sab);
  const workers = [], results = [];
  let ready = 0;
  const done = new Promise((resolve) => {
    for (let i = 0; i < n; i++) {
      const w = new Worker(new URL(import.meta.url), { workerData: { sab, data, templates, size, golden } });
      w.on("message", (m) => {
        if (m.ready) { ready++; if (ready === n) go(); } else { results.push(m); if (results.length === n) resolve(); }
      });
      workers.push(w);
    }
  });
  let startupMs = 0;
  async function go() {
    startupMs = performance.now() - t0;
    workers.forEach((w) => w.postMessage("go"));
    await new Promise((r) => setTimeout(r, warm * 1000));
    const m0 = performance.now();
    Atomics.store(flag, 0, 1);
    await new Promise((r) => setTimeout(r, secs * 1000));
    Atomics.store(flag, 0, 2);
    window = (performance.now() - m0) / 1000;
  }
  let window = secs;
  await done;
  const iters = results.reduce((s, r) => s + r.iters, 0);
  const lat = results.flatMap((r) => r.lat).sort((x, y) => x - y);
  const pct = (p) => lat[Math.min(lat.length - 1, Math.floor(lat.length * p))] ?? 0;
  console.log(JSON.stringify({ mode: "wasm-workers", workers: n, size, startup_ms: +startupMs.toFixed(1), window_s: +window.toFixed(3), iters, renders_per_s: +(iters / window).toFixed(1), p50_ms: pct(0.5), p99_ms: pct(0.99), mismatches: results.reduce((s, r) => s + r.bad, 0), rss_mb: Math.round(process.memoryUsage().rss / 1048576) }));
  process.exit(0);
} else {
  const { sab, data, templates, golden } = workerData;
  const flag = new Int32Array(sab);
  const twig = createTwigSync({ wasmBytes });
  twig.addTemplates(templates);
  twig.render("pages/articles.twig", data);
  parentPort.postMessage({ ready: true });
  parentPort.once("message", () => {
    let iters = 0, bad = 0;
    const lat = [];
    for (;;) {
      const p = Atomics.load(flag, 0);
      if (p === 2) break;
      const t = performance.now();
      const out = twig.render("pages/articles.twig", data);
      const dt = performance.now() - t;
      if (p === 1) {
        iters++;
        lat.push(dt);
        if (iters % 16 === 1 && sha(out) !== golden) bad++;
      }
    }
    parentPort.postMessage({ iters, bad, lat });
  });
}
