import { test } from "node:test";
import assert from "node:assert/strict";
import { renderOne, twigWith } from "./helpers.js";
import { markup, TwigError } from "../src/index.js";

test("numbers: integer-valued numbers are Int, others Float", async () => {
  const out = await renderOne(
    "{{ a is same as(1) ? 'int' : 'float' }} {{ b is same as(1.5) ? 'float' : 'int' }} {{ c is same as(3) ? 'int' : 'float' }} {{ d }} {{ e }}",
    { a: 1, b: 1.5, c: 3.0, d: 2 ** 53, e: 0.1 + 0.2 },
  );
  assert.equal(out, "int float int 9007199254740992 0.3");
});

test("numbers beyond 2^53, NaN and Infinity stay Float", async () => {
  const out = await renderOne("{{ big is same as(1e20) ? 'float' : 'int' }} {{ nan is same as(nan) ? 'same' : 'differs' }} {{ inf }}", {
    big: 1e20,
    nan: NaN,
    inf: Infinity,
  });
  assert.match(out, /^float differs INF$/);
});

test("negative zero is the integer 0", async () => {
  assert.equal(await renderOne("{{ z }}", { z: -0 }), "0");
});

test("bigint is an Int and is range-checked", async () => {
  assert.equal(await renderOne("{{ n + 1 }}", { n: 9007199254740993n }), "9007199254740994");
  assert.equal(await renderOne("{{ n }}", { n: -9223372036854775808n }), "-9223372036854775808");
  await assert.rejects(
    renderOne("{{ n }}", { n: 2n ** 70n }),
    (e) => e instanceof TwigError && e.kind === "api" && /64-bit/.test(e.message),
  );
});

test("Twig Int results above 2^53 come back as bigint in callbacks", async () => {
  const seen = [];
  const twig = await twigWith({ t: "{{ probe(9007199254740993 + 2) }}" });
  twig.addFunction("probe", (v) => (seen.push(v), "ok"));
  twig.render("t");
  assert.equal(seen[0], 9007199254740995n);
});

test("strings, booleans, null and undefined", async () => {
  const out = await renderOne("{{ s }}|{{ t ? 'T' : 'F' }}|{{ f ? 'T' : 'F' }}|{{ n is null ? 'null' : 'x' }}|{{ u is null ? 'null' : 'x' }}", {
    s: "héllo ☃ 𝄞",
    t: true,
    f: false,
    n: null,
    u: undefined,
  });
  assert.equal(out, "héllo ☃ 𝄞|T|F|null|null");
});

test("arrays are lists; holes and nesting work", async () => {
  const out = await renderOne("{% for x in a %}{{ loop.index0 }}:{{ x is null ? '-' : x }} {% endfor %}{{ a|length }}", {
    a: [1, , [2, 3].length, null],
  });
  assert.equal(out, "0:1 1:- 2:2 3:- 4");
});

test("plain objects keep insertion order", async () => {
  assert.equal(await renderOne("{% for k, v in m %}{{ k }}={{ v }};{% endfor %}", { m: { b: 1, a: 2, c: 3 } }), "b=1;a=2;c=3;");
});

test("JS reorders integer-like object keys, a Map keeps the order", async () => {
  const tpl = "{% for k, v in m %}{{ k }}={{ v }};{% endfor %}";
  assert.equal(await renderOne(tpl, { m: { b: 1, 2: "x", a: 2, 1: "y" } }), "1=y;2=x;b=1;a=2;");
  assert.equal(
    await renderOne(tpl, { m: new Map([["b", 1], [2, "x"], ["a", 2], [1, "y"]]) }),
    "b=1;2=x;a=2;1=y;",
  );
});

test("Map keys are normalised like PHP array keys", async () => {
  const out = await renderOne("{{ m[1] }} {{ m['1'] }} {{ m.k }}", { m: new Map([["1", "one"], ["k", "kay"]]) });
  assert.equal(out, "one one kay");
  await assert.rejects(renderOne("{{ m|length }}", { m: new Map([[{}, 1]]) }), /Map key/);
});

test("the context may be a Map", async () => {
  assert.equal(await renderOne("{{ a }}{{ b }}", new Map([["a", 1], ["b", 2]])), "12");
});

test("Date becomes a DateTime", async () => {
  const out = await renderOne("{{ d|date('Y-m-d H:i:s', 'UTC') }} {{ d|date('U') }}", { d: new Date(Date.UTC(2021, 1, 3, 4, 5, 6)) });
  assert.equal(out, "2021-02-03 04:05:06 1612325106");
  await assert.rejects(renderOne("{{ d }}", { d: new Date(NaN) }), /invalid Date/);
});

test("Date values come back to callbacks as Date", async () => {
  const seen = [];
  const twig = await twigWith({ t: "{{ probe('2020-02-03 04:05:06 UTC'|date_modify('+1 day')) }}" });
  twig.addFunction("probe", (d) => (seen.push(d), ""));
  twig.render("t");
  assert.ok(seen[0] instanceof Date);
  assert.equal(seen[0].toISOString(), "2020-02-04T04:05:06.000Z");
});

test("symbols and cycles are rejected with a clear message", async () => {
  await assert.rejects(renderOne("{{ x }}", { x: Symbol("s") }), /Symbol/);
  const a = {};
  a.self = a;
  await assert.rejects(renderOne("{{ x }}", { x: a }), (e) => e instanceof TwigError && /cycle|nested/.test(e.message));
});

test("mappings and lists survive a round trip through a callback", async () => {
  const twig = await twigWith({ t: "{{ id({a: 1, b: [1, 2, {c: 3}], d: 1.5, e: null})|json_encode|raw }}" });
  twig.addFunction("id", (v) => v);
  assert.equal(twig.render("t"), '{"a":1,"b":[1,2,{"c":3}],"d":1.5,"e":null}');
});

test("markup() values are not escaped, plain strings are", async () => {
  const out = await renderOne("{{ safe }}|{{ unsafe }}", { safe: markup("<b>x</b>"), unsafe: "<b>x</b>" });
  assert.equal(out, "<b>x</b>|&lt;b&gt;x&lt;/b&gt;");
});

test("Markup reaches callbacks as a Markup instance and keeps its strategies", async () => {
  const seen = [];
  const twig = await twigWith({ t: "{{ probe(m) }}|{{ probe(a) }}" });
  twig.addFunction("probe", (v) => (seen.push(v), v));
  assert.equal(twig.render("t", { m: markup("<b>", ["html"]), a: markup("<i>") }), "<b>|<i>");
  assert.equal(String(seen[0]), "<b>");
  assert.deepEqual(seen[0].strategies, ["html"]);
  assert.deepEqual(seen[1].strategies, ["all"]);
});

test("globals option and addGlobal", async () => {
  const twig = await twigWith({ t: "{{ site }} {{ n }}" }, { globals: { site: "S" } });
  twig.addGlobal("n", 3);
  assert.equal(twig.render("t"), "S 3");
  assert.equal(twig.render("t", { site: "override" }), "override 3");
});

test("the context must be an object", async () => {
  const twig = await twigWith({ t: "x" });
  assert.throws(() => twig.render("t", 5), (e) => e.kind === "api" && /plain object or a Map/.test(e.message));
});
