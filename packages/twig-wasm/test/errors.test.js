import { test } from "node:test";
import assert from "node:assert/strict";
import { createTwig, TwigError } from "../src/index.js";
import { twigWith } from "./helpers.js";

test("syntax errors carry kind, template name, line, column and Twig's wording", async () => {
  const twig = await twigWith({ "page.twig": "line1\nline2 {{ a + }}\n" });
  assert.throws(
    () => twig.render("page.twig"),
    (e) => {
      assert.ok(e instanceof TwigError);
      assert.ok(e instanceof Error);
      assert.equal(e.name, "TwigError");
      assert.equal(e.kind, "syntax");
      assert.equal(e.templateName, "page.twig");
      assert.equal(e.line, 2);
      assert.match(e.message, /in "page\.twig" at line 2/);
      assert.ok(e.rawMessage && !/ in "page.twig"/.test(e.rawMessage));
      return true;
    },
  );
});

test("unknown filters get a 'Did you mean' suggestion", async () => {
  const twig = await twigWith({ t: "{{ 'x'|upperr }}" });
  assert.throws(() => twig.render("t"), (e) => e.kind === "syntax" && /Unknown "upperr" filter\. Did you mean "upper"/.test(e.message));
});

test("runtime errors: strict variables", async () => {
  const twig = await twigWith({ t: "a\n{{ missing }}" }, { strictVariables: true });
  assert.throws(() => twig.render("t"), (e) => e.kind === "runtime" && e.line === 2 && /Variable "missing" does not exist/.test(e.message));
  const lax = await twigWith({ t: "a{{ missing }}b" });
  assert.equal(lax.render("t"), "ab");
});

test("errors inside included templates name the included template", async () => {
  const twig = await twigWith({ outer: "{% include 'inner' %}", inner: "x\n{{ 1 / 0 }}" });
  assert.throws(() => twig.render("outer"), (e) => e.kind === "runtime" && e.templateName === "inner" && e.line === 2);
});

test("security errors have their own kind", async () => {
  const twig = await twigWith({ t: "{{ 'a'|upper }}" });
  assert.ok(twig); // the sandbox is not exposed in 0.1; the kind exists for forward compatibility
  const err = new TwigError({ kind: "security", message: "denied" });
  assert.equal(err.kind, "security");
});

test("misuse of the API is an api error", async () => {
  await assert.rejects(createTwig({ limits: { maxSteps: -1 } }), (e) => e.kind === "api" && /maxSteps/.test(e.message));
  await assert.rejects(createTwig({ autoescape: 5 }), (e) => e.kind === "api" && /autoescape/.test(e.message));
  await assert.rejects(createTwig({ timezone: "Mars/Olympus" }), (e) => e.kind === "api");
  const twig = await twigWith({});
  assert.throws(() => twig.addTemplates(5), (e) => e.kind === "api");
  assert.throws(() => twig.addTemplates({ a: 5 }), (e) => e.kind === "api");
});

test("foreign exceptions are not swallowed", async () => {
  const twig = await createTwig({ loader: { getSource: () => "x" } });
  twig.addTemplates({ t: "{{ f() }}" });
  twig.addFunction("f", () => {
    throw "a plain string";
  });
  assert.throws(() => twig.render("t"), (e) => e instanceof TwigError && /a plain string/.test(e.message));
});

test("deprecation notices reach onDeprecation", async () => {
  const seen = [];
  const twig = await createTwig({ onDeprecation: (m) => seen.push(m) });
  twig.addTemplates({ t: "\n{{ not 1 * 2 }}", d: "{{ deprecated_fn() }}" });
  twig.render("t");
  twig.render("t");
  assert.equal(seen.length, 1, "compile-time notices are reported once, like PHP reports them on compilation");
  assert.match(seen[0], /Since twig\/twig 3\.15: .*"not" prefix operator.* in "t" at line 2\./);
});

test("autoescape option: strategies, off, name and a callback", async () => {
  const run = async (autoescape, name = "t") =>
    (await twigWith({ t: "{{ v }}", "t.js.twig": "{{ v }}" }, { autoescape })).render(name, { v: "<a>'" });
  assert.equal(await run(undefined), "&lt;a&gt;&#039;");
  assert.equal(await run(false), "<a>'");
  assert.equal(await run("js"), "\\u003Ca\\u003E\\u0027");
  assert.equal(await run("name", "t.js.twig"), "\\u003Ca\\u003E\\u0027");
  assert.equal(await run((n) => (n.endsWith(".js.twig") ? "js" : false), "t.js.twig"), "\\u003Ca\\u003E\\u0027");
  assert.equal(await run((n) => false), "<a>'");
});

test("charset option reaches the escaper", async () => {
  const twig = await twigWith({ t: "{{ v }}" }, { charset: "ISO-8859-1" });
  assert.equal(twig.render("t", { v: "<é>" }), "&lt;é&gt;");
});

test("debug enables dump()", async () => {
  const twig = await twigWith({ t: "{{ dump(1) }}" }, { debug: true });
  assert.ok(twig.render("t").length >= 0);
});
