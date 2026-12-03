import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { createElement as h } from "react";
import { renderToString } from "react-dom/server";
import { createTwigSync } from "twig-wasm/sync";
import { TwigProvider, TwigTemplate, useTwig } from "../src/index.js";
import { start } from "../src/create.js";

const wasmBytes = readFileSync(fileURLToPath(import.meta.resolve("twig-wasm/twig_wasm_bg.wasm")));
// A sync `create` makes the first render complete (also what renderToString needs).
const create = (options) => createTwigSync({ wasmBytes, ...options });

test("sync build renders inline source and escapes data", () => {
  const html = renderToString(
    h(TwigTemplate, { create, template: "hi.twig", source: "<p>Hi {{ name }}</p>", data: { name: "<b>Ada</b>" }, className: "box" }),
  );
  assert.equal(html, '<div class="box"><p>Hi &lt;b&gt;Ada&lt;/b&gt;</p></div>');
});

test("provider shares one instance with templates and inheritance; as= changes the wrapper", () => {
  const templates = { "base.twig": "[{% block b %}{% endblock %}]", "page.twig": '{% extends "base.twig" %}{% block b %}{{ x }}{% endblock %}' };
  const html = renderToString(
    h(TwigProvider, { create, templates }, h(TwigTemplate, { template: "page.twig", data: { x: "1 < 2" }, as: "section" })),
  );
  assert.equal(html, "<section>[1 &lt; 2]</section>");
});

test("a loader on the component works without a provider", () => {
  const loader = { getSource: (n) => (n === "a.twig" ? "A{{ 1 + 1 }}" : null) };
  assert.equal(renderToString(h(TwigTemplate, { create, loader, template: "a.twig" })), "<div>A2</div>");
});

test("async create shows the fallback on the first render", () => {
  const create = () => new Promise(() => {}); // never resolves
  assert.equal(renderToString(h(TwigTemplate, { create, template: "x", source: "x", fallback: h("i", null, "loading") })), "<i>loading</i>");
});

test("errors: thrown for an error boundary without onError, errorFallback with onError", () => {
  const props = { create, template: "bad.twig", source: "a\nb\n{% oops %}" };
  assert.throws(() => renderToString(h(TwigTemplate, props)), (e) => e.name === "TwigError" && e.line === 3);
  const html = renderToString(h(TwigTemplate, { ...props, onError() {}, errorFallback: (e) => h("em", null, `line ${e.line}`) }));
  assert.equal(html, "<em>line 3</em>");
});

test("useTwig() reads the provider instance", () => {
  function Probe() {
    const { twig, loading } = useTwig();
    return h("span", null, `${loading} ${twig.render("t", { n: 2 })}`);
  }
  const html = renderToString(h(TwigProvider, { create, templates: { t: "n={{ n }}" } }, h(Probe)));
  assert.equal(html, "<span>false n=2</span>");
});

test("start() resolves async factories and registers templates", async () => {
  const s = start({ create: async (o) => createTwigSync({ wasmBytes, ...o }), templates: { t: "ok" } });
  assert.equal(s.twig, null);
  assert.equal((await s.promise).render("t"), "ok");
  assert.ok(start({ create() { throw new Error("boom"); } }).error);
});
