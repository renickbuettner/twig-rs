import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, existsSync } from "node:fs";
import { join } from "node:path";
import { here } from "./helpers.js";
import * as main from "../src/index.js";
import * as sync from "../src/sync.js";

const pkgDir = join(here, "..");
const pkg = JSON.parse(readFileSync(join(pkgDir, "package.json"), "utf8"));

test("package.json exports resolve to files", () => {
  const paths = [];
  const collect = (v) => (typeof v === "string" ? paths.push(v) : Object.values(v).forEach(collect));
  collect(pkg.exports);
  for (const p of paths) assert.ok(existsSync(join(pkgDir, p)), `${p} exists`);
  assert.equal(pkg.type, "module");
  assert.ok(pkg.exports["."] && pkg.exports["./minimal"] && pkg.exports["./sync"] && pkg.exports["./twig_wasm_bg.wasm"]);
});

test("the public API of the main entry point", () => {
  for (const name of ["createTwig", "createTwigSync", "TwigError", "markup", "Markup", "Twig", "Template"]) assert.ok(name in main, name);
});

test("createTwig accepts wasmBytes, a compiled module or a file URL", async () => {
  const file = join(pkgDir, "dist/default/twig_wasm_bg.wasm");
  const bytes = readFileSync(file);
  const twig = await main.createTwig({ wasmBytes: bytes });
  twig.addTemplates({ t: "{{ 1 + 1 }}" });
  assert.equal(twig.render("t"), "2");
  const viaModule = await main.createTwig({ wasmModule: await WebAssembly.compile(bytes) });
  assert.ok(viaModule);
  const viaUrl = await main.createTwig({ wasmUrl: new URL(`file://${file}`) });
  assert.ok(viaUrl);
});

test("several instances are independent", async () => {
  const [a, b] = await Promise.all([main.createTwig({ globals: { g: "a" } }), main.createTwig({ globals: { g: "b" } })]);
  a.addTemplates({ t: "{{ g }}" });
  b.addTemplates({ t: "{{ g }}" });
  a.addFilter("f", () => "fa");
  assert.equal(a.render("t"), "a");
  assert.equal(b.render("t"), "b");
  b.addTemplates({ u: "{{ 1|f }}" });
  assert.throws(() => b.render("u"), (e) => e.kind === "syntax" && /Unknown "f" filter/.test(e.message));
});

test("sync entry point: createTwigSync with bytes, no await", () => {
  const twig = sync.createTwigSync({ wasmBytes: readFileSync(join(pkgDir, "dist/default/twig_wasm_bg.wasm")) });
  twig.addTemplates({ t: "{{ 'x'|upper }}" });
  assert.equal(twig.render("t"), "X");
});

test("sync entry point without bytes explains what is missing", async () => {
  const minimal = await import("../src/minimal.js");
  assert.throws(() => minimal.createTwigSync({}), /wasmBytes/);
});

test("timezone option: IANA zone, local zone, hooks for now and random", async () => {
  const at = Date.UTC(2021, 5, 15, 12, 0, 0);
  const berlin = await main.createTwig({ timezone: "Europe/Berlin", now: () => at });
  berlin.addTemplates({ t: "{{ 'now'|date('Y-m-d H:i T') }}|{{ d|date('H:i') }}|{{ d|date('H:i', 'Asia/Tokyo') }}" });
  assert.equal(berlin.render("t", { d: new Date(at) }), "2021-06-15 14:00 CEST|14:00|21:00");
  const local = await main.createTwig({ timezone: "local", now: () => at });
  local.addTemplates({ t: "{{ 'now'|date('c') }}" });
  assert.match(local.render("t"), /^2021-06-15T/);
  local.setTimezone("UTC");
  assert.equal(local.render("t"), "2021-06-15T12:00:00+00:00");
  const fixed = await main.createTwig({ random: () => 0.5, now: () => new Date(at) });
  fixed.addTemplates({ t: "{{ random(1000) }}|{{ 'now'|date('U') }}" });
  const [r, now] = fixed.render("t").split("|");
  assert.equal(now, "1623758400");
  assert.ok(Number(r) >= 0 && Number(r) <= 1000);
  assert.equal(fixed.render("t"), `${r}|1623758400`, "a constant random source gives a constant draw");
});

test("default clock and random are live (Date.now / Math.random)", async () => {
  const twig = await main.createTwig({});
  twig.addTemplates({ t: "{{ 'now'|date('U') }}|{{ random(1000000) }}" });
  const [t1, r1] = twig.render("t").split("|").map(Number);
  assert.ok(Math.abs(t1 - Date.now() / 1000) < 5);
  const draws = new Set(Array.from({ length: 5 }, () => twig.render("t").split("|")[1]));
  assert.ok(draws.size > 1 && r1 >= 0);
});

test("setTimezone rejects unknown zones", async () => {
  const twig = await main.createTwig({});
  assert.throws(() => twig.setTimezone("Not/AZone"), (e) => e.kind === "api");
});
