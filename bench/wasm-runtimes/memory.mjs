// Node / Bun memory entry: `node bench/wasm-runtimes/memory.mjs <small|medium|large> [iters]` (one JSON line).
import { readFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { createTwig } from "../../packages/twig-wasm/src/index.js";
import { readTemplates } from "../../packages/twig-wasm/test/helpers.js";
import { runMemory } from "./mem-core.js";

const root = join(dirname(fileURLToPath(import.meta.url)), "../..");
const ex = join(root, "examples/complex-layout");
const size = process.argv[2] ?? "medium";
const iters = Number(process.argv[3] ?? 200);
const data = { [size]: JSON.parse(readFileSync(join(ex, "data", `${size}.json`), "utf8")) };
const MB = 1 / 1048576;
const probe = () => {
  const m = process.memoryUsage();
  let peak = null;
  try { peak = process.resourceUsage().maxRSS / 1024; } catch {} // KB -> MB
  return { rss_mb: m.rss * MB, heap_used_mb: m.heapUsed * MB, external_mb: m.external * MB, peak_rss_mb: peak };
};
const res = await runMemory({ createTwig, templates: readTemplates(join(ex, "templates")), data, size, iters, probe });
const bun = typeof Bun !== "undefined";
console.log(JSON.stringify({ runtime: bun ? "bun" : "node", version: bun ? Bun.version : process.versions.node, size, ...res }));
