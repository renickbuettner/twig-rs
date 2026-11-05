import { test } from "node:test";
import assert from "node:assert/strict";
import { twigWith } from "./helpers.js";
import { TwigError } from "../src/index.js";

test("filters: positional, named and defaulted parameters (JS defaults apply)", async () => {
  const twig = await twigWith({
    t: "{{ 5|money }} | {{ 5|money('USD') }} | {{ 5|money(cur='GBP') }} | {{ 5|money(places=3) }}",
  });
  twig.addFilter("money", (v, cur = "EUR", places = 2) => `${Number(v).toFixed(places)} ${cur}`, { params: ["cur", "places"] });
  assert.equal(twig.render("t"), "5.00 EUR | 5.00 USD | 5.00 GBP | 5.000 EUR");
});

test("filters without declared params receive everything positionally", async () => {
  const twig = await twigWith({ t: "{{ 1|all(2, 3) }}" });
  twig.addFilter("all", (...args) => args.join(","));
  assert.equal(twig.render("t"), "1,2,3");
});

test("params entries may be objects with default and required", async () => {
  const twig = await twigWith({ ok: "{{ 'a'|pad(3) }}", missing: "{{ 'a'|pad }}", dflt: "{{ 'a'|pad(width=2) }}" });
  twig.addFilter("pad", (v, width, ch) => v + ch.repeat(width), {
    params: [{ name: "width", required: true }, { name: "ch", default: "." }],
  });
  assert.equal(twig.render("ok"), "a...");
  assert.equal(twig.render("dflt"), "a..");
  assert.throws(() => twig.render("missing"), (e) => e instanceof TwigError && e.kind === "syntax" && /width/.test(e.message));
});

test("unknown named arguments are a syntax error naming the parameters", async () => {
  const twig = await twigWith({});
  twig.addFilter("f", (v) => v, { params: ["a"] });
  twig.addTemplates({ t: "{{ 1|f(b=2) }}" });
  assert.throws(() => twig.render("t"), (e) => e.kind === "syntax" && /Unknown argument "b" for filter "f\(a\)"/.test(e.message));
});

test("isSafe: html keeps the output unescaped, otherwise it is escaped", async () => {
  const twig = await twigWith({ t: "{{ 'x'|safe_b }}|{{ 'x'|unsafe_b }}" });
  twig.addFilter("safe_b", (v) => `<b>${v}</b>`, { isSafe: ["html"] });
  twig.addFilter("unsafe_b", (v) => `<b>${v}</b>`);
  assert.equal(twig.render("t"), "<b>x</b>|&lt;b&gt;x&lt;/b&gt;");
});

test("preEscape and preservesSafety are honoured", async () => {
  const twig = await twigWith({ t: "{{ v|wrap }}|{{ v|raw|keep }}|{{ v|keep }}" });
  twig.addFilter("wrap", (v) => `[${v}]`, { preEscape: "html", isSafe: ["html"] });
  twig.addFilter("keep", (v) => `(${v})`, { preservesSafety: ["html"] });
  assert.equal(twig.render("t", { v: "<i>" }), "[&lt;i&gt;]|(<i>)|(&lt;i&gt;)");
});

test("functions with needsContext get the context first", async () => {
  const twig = await twigWith({ t: "{{ whoami() }}" });
  twig.addFunction("whoami", (ctx) => `${ctx.user}/${Object.keys(ctx).length}`, { needsContext: true });
  assert.equal(twig.render("t", { user: "ann" }), "ann/1");
});

test("variadic functions with named params", async () => {
  const twig = await twigWith({ t: "{{ join('-', 'a', 'b', 'c') }}" });
  twig.addFunction("join", (sep, ...rest) => rest.join(sep), { params: ["sep"], variadic: true });
  assert.equal(twig.render("t"), "a-b-c");
});

test("tests: single and multi word names, with arguments", async () => {
  const twig = await twigWith({ t: "{{ 4 is multiple of(2) ? 'y' : 'n' }} {{ 5 is multiple of(2) ? 'y' : 'n' }} {{ 3 is big ? 'y' : 'n' }}" });
  twig.addTest("multiple of", (v, n) => v % n === 0, { params: ["n"] });
  twig.addTest("big", (v) => v > 2);
  assert.equal(twig.render("t"), "y n y");
});

test("wildcard names pass the matched parts first", async () => {
  const twig = await twigWith({ t: "{{ 'x'|dyn_foo }} {{ dyn_bar() }}" });
  twig.addFilter("dyn_*", (kind, v) => `${kind}:${v}`);
  twig.addFunction("dyn_*", (kind) => `fn:${kind}`);
  assert.equal(twig.render("t"), "foo:x fn:bar");
});

test("an exception thrown by a callback becomes a RuntimeError with line and cause", async () => {
  const twig = await twigWith({ t: "a\nb\n{{ boom() }}" });
  const original = new RangeError("kaboom");
  twig.addFunction("boom", () => {
    throw original;
  });
  assert.throws(
    () => twig.render("t"),
    (e) => {
      assert.ok(e instanceof TwigError);
      assert.equal(e.kind, "runtime");
      assert.equal(e.templateName, "t");
      assert.equal(e.line, 3);
      assert.match(e.message, /kaboom/);
      assert.equal(e.cause, original);
      return true;
    },
  );
});

test("callbacks can render again (re-entrancy) but cannot reconfigure during a render", async () => {
  const twig = await twigWith({ outer: "{{ nested() }}", inner: "inner-{{ v }}", poke: "{{ poke() }}" });
  twig.addFunction("nested", () => twig.render("inner", { v: 7 }));
  assert.equal(twig.render("outer"), "inner-7");
  let message = "";
  twig.addFunction("poke", () => {
    try {
      twig.addFilter("late", (v) => v);
    } catch (e) {
      message = e.message;
    }
    return "done";
  });
  assert.equal(twig.render("poke"), "done");
  assert.match(message, /while a template is rendering/);
});

test("filters can be replaced and the compiled cache is refreshed", async () => {
  const twig = await twigWith({ t: "{{ 1|f }}" });
  twig.addFilter("f", () => "one");
  assert.equal(twig.render("t"), "one");
  twig.addFilter("f", () => "two");
  assert.equal(twig.render("t"), "two");
});

test("arrow functions and callable proxies work with map/filter/sort", async () => {
  const twig = await twigWith({ t: "{{ xs|map(double)|join(',') }}|{{ xs|filter(odd)|join(',') }}|{{ xs|map(x => x * 10)|join(',') }}" });
  assert.equal(twig.render("t", { xs: [1, 2, 3], double: (x) => x * 2, odd: (x) => x % 2 === 1 }), "2,4,6|1,3|10,20,30");
});

test("bad registrations are reported as api errors", async () => {
  const twig = await twigWith({});
  assert.throws(() => twig.addFilter("x", "not a function"), (e) => e.kind === "api" && /function/.test(e.message));
  assert.throws(() => twig.addFilter("x", () => 1, { params: "nope" }), (e) => e.kind === "api");
  assert.throws(() => twig.addFilter("x", () => 1, { isSafe: [1] }), (e) => e.kind === "api");
});
