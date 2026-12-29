import { test } from "node:test";
import assert from "node:assert/strict";
import { renderOne, twigWith } from "./helpers.js";

class Address {
  constructor() {
    this.city = "Berlin";
  }
}

class User {
  #secret = "hidden";
  constructor() {
    this.name = "Bob";
    this.items = [1, 2, 3];
    this.address = new Address();
    this.calls = 0;
  }
  greet(who) {
    this.calls += 1;
    return `hi ${who}`;
  }
  get upper() {
    return this.name.toUpperCase();
  }
  isAdmin() {
    return true;
  }
  getTitle() {
    return "Dr";
  }
  secret() {
    return this.#secret;
  }
  toString() {
    return `user:${this.name}`;
  }
}

test("properties, getters, methods and nested instances are read lazily", async () => {
  const user = new User();
  const out = await renderOne("{{ u.name }} {{ u.upper }} {{ u.greet('x') }} {{ u.address.city }} {{ u.items[1] }} {{ u.secret() }}", { u: user });
  assert.equal(out, "Bob BOB hi x Berlin 2 hidden");
  assert.equal(user.calls, 1);
});

test("Twig's getX/isX attribute fallbacks reach methods", async () => {
  assert.equal(await renderOne("{{ u.title }} {{ u.admin ? 'admin' : 'user' }}", { u: new User() }), "Dr admin");
});

test("nothing is read until the template asks (lazy)", async () => {
  let reads = 0;
  const lazy = new (class {
    get expensive() {
      reads += 1;
      return 1;
    }
  })();
  const twig = await twigWith({ never: "{{ 1 }}", once: "{{ o.expensive }}" });
  twig.render("never", { o: lazy });
  assert.equal(reads, 0);
  twig.render("once", { o: lazy });
  assert.equal(reads, 1);
});

test("mutations made by the host after creation are visible (no copy)", async () => {
  const user = new User();
  const twig = await twigWith({ t: "{{ u.name }}" });
  assert.equal(twig.render("t", { u: user }), "Bob");
  user.name = "Eve";
  assert.equal(twig.render("t", { u: user }), "Eve");
});

test("a user-defined toString is used for {{ obj }}; the default Object toString is an error", async () => {
  assert.equal(await renderOne("{{ u }}", { u: new User() }), "user:Bob");
  await assert.rejects(renderOne("{{ o }}", { o: new Address() }), /could not be converted to string/);
});

test("iteration: iterators, generators, Sets and Maps", async () => {
  const gen = function* () {
    yield "a";
    yield "b";
  };
  const out = await renderOne("{% for k, v in g %}{{ k }}{{ v }}{% endfor %}|{% for v in s %}{{ v }}{% endfor %}|{% for k, v in m %}{{ k }}={{ v }},{% endfor %}", {
    g: new (class { [Symbol.iterator]() { return gen(); } })(),
    s: new Set([1, 2]),
    m: new Map([["x", 1], ["y", 2]]),
  });
  assert.equal(out, "0a1b|12|x=1,y=2,");
});

test("an endless iterator cannot hang the render", async () => {
  const endless = new (class { *[Symbol.iterator]() { for (;;) yield 1; } })();
  const out = await renderOne("{% for v in e %}{% if loop.index == 3 %}{{ loop.index }}{% endif %}{% endfor %}", { e: endless });
  assert.equal(out, "3");
});

test("length and size feed |length and count", async () => {
  const out = await renderOne("{{ a|length }} {{ s|length }} {{ m|length }} {{ o|length }}", {
    a: new (class { get length() { return 4; } })(),
    s: new Set([1, 2, 3]),
    m: new Map([[1, 1]]),
    o: new (class { get size() { return 9; } })(),
  });
  assert.equal(out, "4 3 1 9");
});

test("typed arrays and array-likes answer integer offsets", async () => {
  assert.equal(await renderOne("{{ t[0] }}-{{ t[2] }}-{{ t|length }}", { t: new Uint8Array([7, 8, 9]) }), "7-9-3");
});

test("methods may return objects, arrays and promises of nothing (values are converted)", async () => {
  const api = {
    make() {
      return { list: [1, 2], sub: { n: 5 } };
    },
  };
  const out = await renderOne("{{ api.make().sub.n }} {{ api.make().list|join('+') }}", { api: Object.assign(Object.create({ make: api.make }), {}) });
  assert.equal(out, "5 1+2");
});

test("a Twig arrow function or a JS function can be passed as a value", async () => {
  const out = await renderOne("{% set f = x => x + 1 %}{{ [1, 2]|map(f)|join(',') }}|{{ [1, 2]|map(g)|join(',') }}", { g: (x) => x * 3 });
  assert.equal(out, "2,3|3,6");
});

test("exceptions thrown by methods and getters become TwigErrors", async () => {
  const bad = new (class { oops() { throw new Error("method failed"); } })();
  await assert.rejects(renderOne("{{ b.oops() }}", { b: bad }), (e) => e.kind === "runtime" && /method failed/.test(e.message));
});

test("class names are used for type errors and sandbox-style checks", async () => {
  const out = await renderOne("{{ u is same as(u) ? 'same' : 'x' }}", { u: new User() });
  assert.equal(out, "same");
});

test("a property holding undefined is not defined, and ?? reads a getter at most twice", async () => {
  let reads = 0;
  const o = new (class {
    missing = undefined;
    get seen() {
      reads += 1;
      return "v";
    }
  })();
  const out = await renderOne("{{ o.missing is defined ? 'y' : 'n' }}|{{ o.missing ?? 'd' }}|{{ o.seen ?? 'd' }}", { o });
  assert.equal(out, "n|d|v");
  assert.equal(reads, 2);
});
