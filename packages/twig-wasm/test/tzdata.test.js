import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { here } from "./helpers.js";
import { createTwig, createTwigSync } from "../src/index.js";
import * as full from "../src/full.js";
import * as sync from "../src/sync.js";
import { tzdataProvider, loadTzdata } from "../src/tzdata.js";

const pack = readFileSync(join(here, "..", "dist", "tzdata.bin"));
const wasmBytes = readFileSync(join(here, "..", "dist", "default", "twig_wasm_bg.wasm"));
const at = Date.UTC(2024, 6, 1, 0, 0, 0); // CEST in Paris, CST in Shanghai
const src = "{{ 'now'|date('Y-m-d H:i T P') }}|{{ 0|date('H:i e', 'Asia/Shanghai') }}";

// Must run first: a registered provider stays installed for the life of the wasm instance.
test("default build: without tzdata only UTC, offsets and abbreviations resolve, with a hint", async () => {
  const twig = await createTwig({ now: () => at });
  twig.addTemplates({ ok: "{{ 0|date('H:i', '+02:00') }} {{ 0|date('H:i', 'UTC') }}", bad: "{{ 0|date('H:i', 'Europe/Paris') }}" });
  assert.equal(twig.render("ok"), "02:00 00:00");
  assert.throws(() => twig.render("bad"), /Unknown or bad timezone \(Europe\/Paris\).*no timezone database/s);
});

test("default build: a non-UTC `timezone` loads the shipped pack on demand", async () => {
  const twig = await createTwig({ timezone: "Europe/Paris", now: () => at });
  twig.addTemplates({ t: "{{ 'now'|date('Y-m-d H:i T P') }}" });
  assert.equal(twig.render("t"), "2024-07-01 02:00 CEST +02:00");
});

test("default build: zones named in templates resolve through `tzdata: true`, case-insensitively", async () => {
  const twig = await createTwig({ tzdata: true, now: () => at });
  twig.addTemplates({ t: "{{ 0|date('H:i e', 'asia/shanghai') }}" });
  assert.equal(twig.render("t"), "08:00 asia/shanghai");
});

test("default build: `tzdata` may be the pack bytes or a custom provider; unknown zones stay unknown", async () => {
  const viaBytes = await createTwig({ tzdata: pack });
  viaBytes.addTemplates({ t: "{{ 0|date('H:i', 'Europe/Paris') }}" });
  assert.equal(viaBytes.render("t"), "01:00");
  const asked = [];
  const provider = tzdataProvider(pack);
  const viaFn = await createTwig({ tzdata: (name) => (asked.push(name), provider(name)) });
  viaFn.addTemplates({ t: "{{ 0|date('H:i', 'Europe/Paris') }}{{ 0|date('H:i', 'Europe/Paris') }}", u: "{{ 0|date('H:i', 'Mars/Base') }}" });
  assert.equal(viaFn.render("t"), "01:0001:00");
  assert.deepEqual(asked, ["Europe/Paris"], "zones are parsed once and cached");
  assert.throws(() => viaFn.render("u"), /Unknown or bad timezone \(Mars\/Base\)/);
});

test("createTwigSync takes the pack bytes; `tzdata: true` needs I/O and is rejected", () => {
  const twig = sync.createTwigSync({ wasmBytes, tzdata: pack, timezone: "Asia/Shanghai", now: () => at });
  twig.addTemplates({ t: "{{ 'now'|date('H:i') }}" });
  assert.equal(twig.render("t"), "08:00");
  assert.throws(() => createTwigSync({ wasmBytes, tzdata: true }), /needs I\/O/);
});

test("full build has the tz database compiled in and needs no tzdata", async () => {
  const twig = await full.createTwig({ timezone: "Europe/Paris", now: () => at });
  twig.addTemplates({ t: src });
  assert.equal(twig.render("t"), "2024-07-01 02:00 CEST +02:00|08:00 Asia/Shanghai");
});

test("the pack is validated", async () => {
  assert.throws(() => tzdataProvider(new Uint8Array([1, 2, 3, 4, 5, 6, 7, 8])), /TZP1/);
  assert.equal(typeof (await loadTzdata()), "function");
  assert.equal(tzdataProvider(pack)("Nowhere/Land"), null);
});

function fixedTzif(offset, abbreviation) {
  const chars = Buffer.from(`${abbreviation}\0`);
  const header = Buffer.alloc(44);
  header.write("TZif", 0, "ascii");
  header.writeUInt32BE(1, 36);
  header.writeUInt32BE(chars.length, 40);
  const type = Buffer.alloc(6);
  type.writeInt32BE(offset, 0);
  return new Uint8Array(Buffer.concat([header, type, chars]));
}

test("engines keep their own custom timezone providers", async () => {
  const zone = "TwigTest/EngineIsolation";
  const first = await createTwig({
    tzdata: (name) => (name === zone ? fixedTzif(3600, "ONE") : null),
  });
  const second = await createTwig({
    tzdata: (name) => (name === zone ? fixedTzif(-7200, "TWO") : null),
  });
  const templates = { t: `{{ 0|date('H:i P', '${zone}') }}` };
  first.addTemplates(templates);
  second.addTemplates(templates);

  assert.equal(first.render("t"), "01:00 +01:00");
  assert.equal(second.render("t"), "22:00 -02:00");
  assert.equal(first.render("t"), "01:00 +01:00");
});
