import { test } from "node:test";
import assert from "node:assert/strict";
import { createTwig, TwigError } from "../src/index.js";
import { twigWith } from "./helpers.js";

const sources = {
  "base.twig": "[{% block body %}base{% endblock %}]",
  "page.twig": "{% extends 'base.twig' %}{% block body %}page+{{ parent() }}+{% include 'part.twig' %}{% endblock %}",
  "part.twig": "part({{ x }})",
};

test("the loader contract is synchronous getSource(name) -> string | null", async () => {
  const calls = [];
  const twig = await createTwig({
    loader: {
      getSource(name) {
        calls.push(name);
        return sources[name] ?? null;
      },
    },
  });
  assert.equal(twig.render("page.twig", { x: 1 }), "[page+base+part(1)]");
  assert.deepEqual(calls.sort(), ["base.twig", "page.twig", "part.twig"]);
  // Compiled templates are cached: no further loader calls.
  calls.length = 0;
  twig.render("page.twig", { x: 2 });
  assert.deepEqual(calls, []);
  twig.clearCache();
  twig.render("page.twig", { x: 3 });
  assert.equal(calls.length, 3);
});

test("loaders may be class instances (this is preserved) and may define exists()", async () => {
  class Store {
    constructor() {
      this.map = new Map(Object.entries(sources));
    }
    getSource(name) {
      return this.map.get(name) ?? null;
    }
    exists(name) {
      return this.map.has(name);
    }
  }
  const twig = await createTwig({ loader: new Store() });
  assert.equal(twig.render("page.twig", { x: 1 }), "[page+base+part(1)]");
  assert.equal((await twigWith({ t: "{{ include('nope.twig', ignore_missing=true) }}ok" }, { loader: new Store() })).render("t"), "ok");
});

test("a missing template is a loader TwigError naming it", async () => {
  const twig = await createTwig({ loader: { getSource: () => null } });
  assert.throws(
    () => twig.render("ghost.twig"),
    (e) => e instanceof TwigError && e.kind === "loader" && e.missingTemplate === "ghost.twig" && /ghost\.twig/.test(e.message),
  );
});

test("a template missing inside another reports both names", async () => {
  const twig = await createTwig({ loader: { getSource: (n) => (n === "a.twig" ? "\n{% include 'b.twig' %}" : null) } });
  assert.throws(
    () => twig.render("a.twig"),
    (e) => e.kind === "loader" && e.missingTemplate === "b.twig" && e.templateName === "a.twig" && e.line === 2,
  );
});

test("getSource must return a string, null or undefined", async () => {
  const twig = await createTwig({ loader: { getSource: () => 42 } });
  assert.throws(() => twig.render("x"), (e) => e.kind === "loader" && /must return a string/.test(e.message));
});

test("an exception inside getSource becomes a loader error carrying the cause", async () => {
  const boom = new Error("disk on fire");
  const twig = await createTwig({
    loader: {
      getSource() {
        throw boom;
      },
    },
  });
  assert.throws(
    () => twig.render("x"),
    (e) => e.kind === "loader" && /disk on fire/.test(e.message) && e.cause === boom,
  );
});

test("the loader needs getSource", async () => {
  await assert.rejects(createTwig({ loader: {} }), (e) => e.kind === "api" && /getSource/.test(e.message));
});

test("addTemplates wins over the loader and refreshes the cache", async () => {
  const twig = await createTwig({ loader: { getSource: () => "from loader" } });
  assert.equal(twig.render("a"), "from loader");
  twig.addTemplates({ a: "from addTemplates" });
  assert.equal(twig.render("a"), "from addTemplates");
  twig.addTemplates({ a: "changed" });
  assert.equal(twig.render("a"), "changed");
});

test("setLoader swaps the source of templates", async () => {
  const twig = await createTwig({});
  assert.throws(() => twig.render("a"), (e) => e.kind === "loader");
  twig.setLoader({ getSource: () => "late" });
  assert.equal(twig.render("a"), "late");
});

test("templateCacheBytes can disable compiled-template caching", async () => {
  let calls = 0;
  const twig = await createTwig({
    templateCacheBytes: 0,
    loader: { getSource: () => { calls++; return "cached"; } },
  });
  assert.equal(twig.render("t"), "cached");
  assert.equal(twig.render("t"), "cached");
  assert.equal(calls, 2);
});

test("autoReload picks up changed loader sources", async () => {
  let source = "first";
  const twig = await createTwig({
    autoReload: true,
    loader: { getSource: () => source, isFresh: () => false },
  });
  assert.equal(twig.render("t"), "first");
  source = "changed";
  assert.equal(twig.render("t"), "changed");
});

test("relativeTemplateNames resolves ./ includes from the requesting template", async () => {
  const requested = [];
  const twig = await createTwig({
    relativeTemplateNames: true,
    loader: {
      getSource(name) {
        requested.push(name);
        return ({ "pages/main.twig": "{% include './partial.twig' %}", "pages/partial.twig": "partial" })[name] ?? null;
      },
    },
  });
  assert.equal(twig.render("pages/main.twig"), "partial");
  assert.deepEqual(requested, ["pages/main.twig", "pages/partial.twig"]);
});

test("staticDependencies lists literal extends/include/embed/import/from/use names", async () => {
  const twig = await twigWith({
    t: "{% extends 'base.twig' %}{% use 'blocks.twig' %}{% block body %}{% include 'a.twig' %}{% embed 'e.twig' %}{% endembed %}{% import 'm.twig' as m %}{% from 'f.twig' import x %}{{ include('fn.twig') }}{% include dyn %}{% endblock %}",
  });
  assert.deepEqual([...twig.staticDependencies("t")].sort(), ["a.twig", "base.twig", "blocks.twig", "e.twig", "f.twig", "fn.twig", "m.twig"]);
});

test("staticDependencies surfaces syntax errors", async () => {
  const twig = await twigWith({ t: "{% if %}" });
  assert.throws(() => twig.staticDependencies("t"), (e) => e.kind === "syntax");
});

test("renderAsync prefetches static dependencies, then retries dynamic ones", async () => {
  const dyn = { ...sources, "dyn.twig": "dyn!", "root.twig": "{% include 'part.twig' %}/{% include which %}" };
  const fetched = [];
  const twig = await createTwig({});
  const out = await twig.renderAsync("root.twig", { x: 1, which: "dyn.twig" }, async (name) => {
    fetched.push(name);
    await new Promise((r) => setTimeout(r, 1));
    return dyn[name] ?? null;
  });
  assert.equal(out, "part(1)/dyn!");
  assert.deepEqual(fetched, ["root.twig", "part.twig", "dyn.twig"]);
  // Already known templates are not fetched again.
  fetched.length = 0;
  assert.equal(await twig.renderAsync("root.twig", { x: 2, which: "dyn.twig" }, async (n) => (fetched.push(n), dyn[n])), "part(2)/dyn!");
  assert.deepEqual(fetched, []);
});

test("renderAsync follows inheritance chains through static prefetch", async () => {
  const fetched = [];
  const twig = await createTwig({});
  const out = await twig.renderAsync("page.twig", { x: 9 }, async (n) => (fetched.push(n), sources[n] ?? null));
  assert.equal(out, "[page+base+part(9)]");
  assert.deepEqual(fetched.sort(), ["base.twig", "page.twig", "part.twig"]);
});

test("renderAsync rethrows when the fetcher has no such template", async () => {
  const twig = await createTwig({});
  await assert.rejects(
    twig.renderAsync("a.twig", {}, async (n) => (n === "a.twig" ? "{% include 'zzz.twig' %}" : null)),
    (e) => e instanceof TwigError && e.kind === "loader" && e.missingTemplate === "zzz.twig",
  );
  await assert.rejects(twig.renderAsync("nothing.twig", {}, async () => null), (e) => e.kind === "loader");
});

test("renderAsync is bounded: a fetcher that always produces new includes cannot loop forever", async () => {
  const twig = await createTwig({});
  let n = 0;
  await assert.rejects(
    twig.renderAsync("t0", {}, async () => `{% include 't${++n}' %}`, { maxFetches: 5 }),
    (e) => e.kind === "loader" && /maxFetches/.test(e.message),
  );
  assert.ok(n <= 6);
});

test("renderAsync propagates fetcher exceptions", async () => {
  const twig = await createTwig({});
  await assert.rejects(twig.renderAsync("a", {}, async () => { throw new Error("network down"); }), /network down/);
});

test("load() returns a template handle with renderBlock/hasBlock/blockNames", async () => {
  const twig = await twigWith({ t: "{% block a %}A{{ x }}{% endblock %}{% block b %}B{% endblock %}" });
  const tpl = twig.load("t");
  assert.equal(tpl.name, "t");
  assert.deepEqual(tpl.blockNames().sort(), ["a", "b"]);
  assert.equal(tpl.renderBlock("a", { x: 1 }), "A1");
  assert.equal(tpl.render({ x: 2 }), "A2B");
  assert.equal(tpl.hasBlock("b"), true);
  assert.equal(tpl.hasBlock("zz"), false);
  assert.throws(() => tpl.renderBlock("zz", {}), (e) => e.kind === "runtime" || e.kind === "loader");
  assert.throws(() => twig.load("missing"), (e) => e.kind === "loader");
  assert.equal(twig.renderBlock("t", "b", {}), "B");
});
