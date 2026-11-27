// Render time of examples/complex-layout in Node (wasm) next to the native rust-bench numbers.
// Usage: node bench/bench.mjs [--iters N] [--json]   (needs bench/rust-bench built with --release)
import { readFileSync, existsSync } from "node:fs";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { createTwig } from "../src/index.js";
import { readTemplates, repoRoot } from "../test/helpers.js";

const args = process.argv.slice(2);
const iters = Number(args[args.indexOf("--iters") + 1]) || 30;
const ex = join(repoRoot, "examples/complex-layout");
const templates = readTemplates(join(ex, "templates"));
const stats = (xs) => {
  const s = [...xs].sort((a, b) => a - b);
  return { min: s[0], median: s[s.length >> 1], p95: s[Math.min(s.length - 1, Math.floor(s.length * 0.95))] };
};
const rows = [];
for (const size of ["small", "medium", "large"]) {
  const data = JSON.parse(readFileSync(join(ex, "data", `${size}.json`), "utf8"));
  const run = async (mode) => {
    const samples = [];
    let bytes = 0;
    let twig = await createTwig({});
    twig.addTemplates(templates);
    twig.render("pages/articles.twig", data);
    for (let i = 0; i < iters + 5; i++) {
      if (mode === "cold") {
        twig = await createTwig({});
        twig.addTemplates(templates);
      }
      const t = performance.now();
      const out = twig.render("pages/articles.twig", data);
      const dt = performance.now() - t;
      bytes = out.length;
      if (i >= 5) samples.push(dt);
    }
    return { ...stats(samples), bytes };
  };
  const warm = await run("warm");
  const cold = await run("cold");
  let native = null;
  const bin = join(repoRoot, "bench/rust-bench/target/release/rust-bench");
  if (existsSync(bin)) {
    const nativeOf = (mode) => {
      const r = spawnSync(bin, ["bench", "--templates", join(ex, "templates"), "--data", join(ex, "data", `${size}.json`), "--mode", mode, "--iters", String(iters)], { maxBuffer: 1 << 26 });
      return JSON.parse(r.stdout.toString());
    };
    native = { warm: nativeOf("warm"), cold: nativeOf("cold") };
  }
  rows.push({ size, warm, cold, native });
}
if (args.includes("--json")) console.log(JSON.stringify({ node: process.version, iters, rows }, null, 1));
else for (const r of rows) console.log(r.size, "warm median ms", r.warm.median.toFixed(2), "cold", r.cold.median.toFixed(2), "native", r.native ? JSON.stringify(r.native.warm).slice(0, 200) : "n/a");
