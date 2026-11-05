// examples/complex-layout rendered in Node must be byte-identical to the native render
// (which bench/verify.sh proves byte-identical to PHP Twig 3.31.1).
import { test } from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync, existsSync } from "node:fs";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { createTwig } from "../src/index.js";
import { here, repoRoot, readTemplates } from "./helpers.js";

const example = join(repoRoot, "examples/complex-layout");
const nativeBin = join(repoRoot, "bench/rust-bench/target/release/rust-bench");
const golden = new Map(
  readFileSync(join(here, "golden/complex-layout.sha256"), "utf8")
    .trim()
    .split("\n")
    .map((l) => l.split(/\s+/).reverse()),
);
const sha = (s) => createHash("sha256").update(s).digest("hex");

async function renderLayout(size) {
  const templates = readTemplates(join(example, "templates"));
  const twig = await createTwig({ strictVariables: false });
  twig.addTemplates(templates);
  const data = JSON.parse(readFileSync(join(example, "data", `${size}.json`), "utf8"));
  return twig.render("pages/articles.twig", data);
}

for (const size of ["small", "medium", "large"]) {
  test(`complex-layout ${size}: byte-identical to the native render`, async () => {
    const out = await renderLayout(size);
    assert.equal(sha(Buffer.from(out, "utf8")), golden.get(size), `sha256 differs from the recorded native render for ${size}`);
    if (existsSync(nativeBin)) {
      const native = spawnSync(nativeBin, ["render", "--templates", join(example, "templates"), "--data", join(example, "data", `${size}.json`)], {
        maxBuffer: 64 * 1024 * 1024,
      });
      assert.equal(native.status, 0, native.stderr?.toString());
      assert.ok(Buffer.from(out, "utf8").equals(native.stdout), `wasm output differs from ${nativeBin}`);
    }
  });
}

test("complex-layout renders repeatedly and renderBlock works on it", async () => {
  const twig = await createTwig({});
  twig.addTemplates(readTemplates(join(example, "templates")));
  const data = JSON.parse(readFileSync(join(example, "data", "small.json"), "utf8"));
  const first = twig.render("pages/articles.twig", data);
  assert.equal(twig.render("pages/articles.twig", data), first);
  assert.deepEqual(twig.load("pages/articles.twig").blockNames(), ["content"]);
  assert.ok(twig.staticDependencies("pages/articles.twig").includes("layouts/listing.twig"));
  // Macros imported in a template body are unavailable to `renderBlock` (same rule as PHP Twig).
  assert.throws(() => twig.renderBlock("pages/articles.twig", "content", data), (e) => e.kind === "runtime" && /body was not rendered/.test(e.message));
  assert.ok(twig.load("base.twig").blockNames().length > 2);
});
