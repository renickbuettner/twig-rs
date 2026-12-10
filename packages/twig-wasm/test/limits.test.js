import { test } from "node:test";
import assert from "node:assert/strict";
import { createTwig, TwigError } from "../src/index.js";
import { twigWith } from "./helpers.js";

// A hostile template must fail with a TwigError, quickly, and leave the instance usable.

async function alive(twig) {
  twig.addTemplates({ ok: "still {{ 1 + 1 }}" });
  assert.equal(twig.render("ok"), "still 2");
}

test("deeply nested expressions are rejected at parse time and the instance survives", async () => {
  const twig = await twigWith({
    parens: `{{ ${"(".repeat(200000)}1${")".repeat(200000)} }}`,
    chain: `{{ 1${" + 1".repeat(200000)} }}`,
    arrays: `{{ ${"[".repeat(100000)}1${"]".repeat(100000)} }}`,
    tags: `${"{% if 1 %}".repeat(100000)}x${"{% endif %}".repeat(100000)}`,
    filters: `{{ 1${"|abs".repeat(200000)} }}`,
  });
  for (const name of ["parens", "chain", "arrays", "tags", "filters"]) {
    assert.throws(() => twig.render(name), (e) => e instanceof TwigError && e.kind === "syntax" && /nested more than/.test(e.message), name);
  }
  await alive(twig);
});

test("nesting below the limit works within the 1 MiB wasm stack", async () => {
  const twig = await twigWith({
    parens: `{{ ${"(".repeat(60)}7${")".repeat(60)} }}`,
    chain: `{{ 1${" + 1".repeat(110)} }}`,
    tags: `${"{% if 1 %}".repeat(60)}x${"{% endif %}".repeat(60)}`,
    mixed: `${"{% if 1 %}".repeat(40)}{{ ${"(".repeat(40)}7${")".repeat(40)} }}${"{% endif %}".repeat(40)}`,
  });
  assert.equal(twig.render("parens"), "7");
  assert.equal(twig.render("chain"), "111");
  assert.equal(twig.render("tags"), "x");
  assert.equal(twig.render("mixed"), "7");
});

test("maxNesting is configurable", async () => {
  const twig = await twigWith({ t: `{{ ${"(".repeat(20)}1${")".repeat(20)} }}` }, { limits: { maxNesting: 10 } });
  assert.throws(() => twig.render("t"), (e) => e.kind === "syntax" && /nested more than 10/.test(e.message));
});

test("endless and quadratic loops hit the step budget", async () => {
  const twig = await twigWith(
    {
      nested: "{% for i in 1..100000 %}{% for j in 1..100000 %}x{% endfor %}{% endfor %}",
      empty: "{% for i in 1..900000 %}{% endfor %}",
      macro: "{% macro f(n) %}{% if n > 0 %}{{ _self.f(n - 1) }}{{ _self.f(n - 1) }}{% endif %}{% endmacro %}{{ _self.f(60) }}",
      closure: "{{ (1..900000)|map(x => x * 2)|length }}",
    },
    { limits: { maxSteps: 100000 } },
  );
  for (const name of ["nested", "empty", "macro", "closure"]) {
    const started = Date.now();
    assert.throws(() => twig.render(name), (e) => e.kind === "runtime" && /execution limit/.test(e.message), name);
    assert.ok(Date.now() - started < 3000, `${name} stopped quickly`);
  }
  await alive(twig);
});

test("runaway output hits the output budget", async () => {
  const twig = await twigWith({ t: "{% for i in 1..1000000 %}0123456789{% endfor %}" }, { limits: { maxOutputBytes: 1 << 20 } });
  assert.throws(() => twig.render("t"), (e) => e.kind === "runtime" && /output exceeded/.test(e.message));
  await alive(twig);
});

test("range() and the .. operator refuse huge ranges", async () => {
  const twig = await twigWith({ a: "{{ range(1, 100000000)|length }}", b: "{{ (1..100000000)|length }}", ok: "{{ (1..1000)|length }}" });
  for (const n of ["a", "b"]) assert.throws(() => twig.render(n), (e) => e.kind === "runtime", n);
  assert.equal(twig.render("ok"), "1000");
});

test("array nesting built by a template is bounded", async () => {
  const twig = await twigWith({ t: "{% set a = [] %}{% for i in 1..10000 %}{% set a = [a] %}{% endfor %}x" });
  assert.throws(() => twig.render("t"), (e) => e.kind === "runtime" && /nested more than/.test(e.message));
  await alive(twig);
});

test("limits can be lifted with Infinity or null", async () => {
  const twig = await twigWith({ t: "{% for i in 1..200000 %}{% endfor %}done" }, { limits: { maxSteps: Infinity, maxOutputBytes: null } });
  assert.equal(twig.render("t"), "done");
});

test("defaults still allow realistic work", async () => {
  const twig = await twigWith({ t: "{% for i in 1..50000 %}{% if i is divisible by(10000) %}{{ i }},{% endif %}{% endfor %}" });
  assert.equal(twig.render("t"), "10000,20000,30000,40000,50000,");
});

test("maxRegexBacktracks bounds the matches operator", async () => {
  const twig = await twigWith(
    { t: "{{ 'aX' matches '/^(a+)+$/' }}" },
    { limits: { maxRegexBacktracks: 1 } },
  );
  assert.throws(
    () => twig.render("t"),
    (e) => e instanceof TwigError && e.kind === "runtime" && /Backtrack limit exhausted/.test(e.message),
  );
});

test("new wasm options reject invalid types and non-integer or negative values", async () => {
  for (const options of [
    { templateCacheBytes: -1 },
    { templateCacheBytes: 1.5 },
    { templateCacheBytes: "10" },
    { autoReload: "true" },
    { relativeTemplateNames: 1 },
    { limits: { maxRegexBacktracks: -1 } },
    { limits: { maxRegexBacktracks: 0.5 } },
    { limits: { maxRegexBacktracks: "10" } },
    { templateCacheBytes: Infinity },
    { limits: { maxRegexBacktracks: Infinity } },
  ]) {
    await assert.rejects(createTwig(options), (e) => e.kind === "api");
  }
});

test("hostile JS values: cycles, deep nesting and huge iterators are handled", async () => {
  const twig = await twigWith({ t: "{{ v|length }}" });
  const cyc = [];
  cyc.push(cyc);
  assert.throws(() => twig.render("t", { v: cyc }), (e) => e.kind === "api" && /cycle|nested/.test(e.message));
  let deep = [];
  for (let i = 0; i < 100000; i++) deep = [deep];
  assert.throws(() => twig.render("t", { v: deep }), (e) => e.kind === "api");
  await alive(twig);
});

test("memory stays bounded across many failing renders (no leak of the arena)", async () => {
  const twig = await twigWith({ t: "{% for i in 1..100000 %}{% endfor %}" }, { limits: { maxSteps: 1000 } });
  for (let i = 0; i < 300; i++) assert.throws(() => twig.render("t"), TwigError);
  await alive(twig);
});
