// The upstream Twig fixtures, run by the Rust conformance harness compiled to wasm32 (feature
// `conformance`), compared with conformance/status.toml (the native result).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync, existsSync } from "node:fs";
import { join, relative } from "node:path";
import { repoRoot, here, hasFixtures } from "./helpers.js";

const artifact = join(here, "..", "dist", "conformance");
const available = hasFixtures && existsSync(join(artifact, "twig_wasm_bg.wasm"));

/** Fixtures whose outcome differs from the native run, with the reason (see docs/wasm-size.md). */
function knownDifferences() {
  const file = join(here, "wasm-known-differences.txt");
  const out = new Map();
  for (const line of readFileSync(file, "utf8").split("\n")) {
    const m = line.match(/^([^#\s][^\s]*)\s+(\w+)\s+#\s*(.*)$/);
    if (m) out.set(m[1], { status: m[2], reason: m[3] });
  }
  return out;
}

function nativeStatus() {
  const out = new Map();
  for (const m of readFileSync(join(repoRoot, "conformance/status.toml"), "utf8").matchAll(/^"([^"]+)" = "(\w+)"/gm)) out.set(m[1], m[2]);
  return out;
}

function fixtureFiles(dir) {
  const out = [];
  const walk = (d) => {
    for (const e of readdirSync(d, { withFileTypes: true })) {
      const p = join(d, e.name);
      if (e.isDirectory()) walk(p);
      else if (p.endsWith(".test")) out.push(p);
    }
  };
  walk(dir);
  return out.sort();
}

test("upstream fixtures through the wasm build match the native result", { skip: !available && "needs vendor/twig and `tools/wasm-build.sh conformance`" }, async () => {
  const glue = await import(join(artifact, "twig_wasm.js"));
  await glue.default({ module_or_path: readFileSync(join(artifact, "twig_wasm_bg.wasm")) });
  const dataDir = join(repoRoot, "conformance/golden/data");
  for (const f of readdirSync(dataDir)) glue.preloadExport(f, readFileSync(join(dataDir, f), "utf8"));

  const base = join(repoRoot, "vendor/twig/tests/Fixtures");
  const native = nativeStatus();
  const known = knownDifferences();
  const counts = { pass: 0, fail: 0, skip: 0 };
  const problems = [];
  const files = fixtureFiles(base);
  for (const file of files) {
    const name = relative(base, file).split("\\").join("/");
    const raw = glue.runFixture(name, readFileSync(file, "utf8"));
    const sep = raw.indexOf("|");
    const status = raw.slice(0, sep);
    counts[status] += 1;
    const expected = native.get(name);
    const allowed = known.get(name);
    if (allowed) {
      if (allowed.status !== status) problems.push(`${name}: documented as ${allowed.status} but is ${status} (${raw.slice(sep + 1)})`);
    } else if (expected !== status) {
      problems.push(`${name}: native ${expected}, wasm ${status} ${raw.slice(sep + 1)}`);
    }
  }
  const nativePass = [...native.values()].filter((s) => s === "pass").length;
  console.log(`wasm conformance: ${files.length} fixtures, ${counts.pass} pass / ${counts.fail} fail / ${counts.skip} skip (native: ${nativePass} pass)`);
  assert.equal(files.length, native.size, "same fixture set as status.toml");
  assert.deepEqual(problems, []);
  assert.ok(counts.pass >= nativePass - known.size);
});
