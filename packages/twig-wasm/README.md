# twig-wasm

Twig 3.31 for JavaScript: the from-scratch Rust engine of [twig-rs](https://github.com/renickbuettner/twig-rs) compiled to WebAssembly. Rendering is synchronous; instantiation is async (or sync with `createTwigSync`). Node >= 20, Bun and browsers (ES modules).

```js
import { createTwig, TwigError, markup } from "twig-wasm";

const twig = await createTwig({
  loader: { getSource: (name) => sources.get(name) ?? null }, // synchronous
  strictVariables: true,
  autoescape: "html",
  globals: { app },
});
twig.addFilter("money", (v, cur = "EUR") => `${v} ${cur}`, { params: ["cur"], isSafe: ["html"] });
twig.addFunction("asset", (path) => `/static/${path}`);
twig.addTest("multiple of", (v, n) => v % n === 0, { params: ["n"] });
twig.addTemplates({ "base.html.twig": "..." });
const html = twig.render("page.html.twig", { user, items });
twig.load("page.html.twig").renderBlock("sidebar", ctx);
try { twig.render("x"); } catch (e) { if (e instanceof TwigError && e.kind === "loader") console.log(e.missingTemplate); }
```

## Entry points

`twig-wasm` (default, 338 KB gzip: `date` with host-supplied timezone data, UTF-8 only), `twig-wasm/minimal` (282 KB: no `date`, no charsets), `twig-wasm/full` (544 KB: IANA database and legacy charsets compiled in, `convert_encoding`), `twig-wasm/sync` (`createTwigSync({ wasmBytes })`). The `.wasm` file is read with `fs` in Node/Bun and fetched via `new URL(..., import.meta.url)` in browsers (Vite/webpack pick it up as an asset); override with `wasmBytes`, `wasmModule` or `wasmUrl`. In the default build IANA zone names need data: a non-UTC `timezone` option or `tzdata: true` loads `dist/tzdata.bin` (57 KB gzip, also `twig-wasm/tzdata.bin`), or pass the pack bytes / a function `(zone) => Uint8Array | null`; `twig-wasm/tzdata` exports `loadTzdata()` and `tzdataProvider(bytes)`. `matches` runs on a compact PCRE matcher in every wasm build (see `docs/wasm-size.md` for sizes, variants and the exact dialect).

## Values

JS to Twig: `null`/`undefined` null; `number` is an Int when integer-valued within +-2^53 else Float; `bigint` is an Int (range-checked); arrays are lists; plain objects and `Map`s are mappings in iteration order (JS puts integer-like object keys first; use a `Map` to keep PHP-style order); `Date` is a DateTimeImmutable; `markup(html)` is safe for the escaper; functions and every other object (class instances, `Set`, typed arrays, generators) are lazy proxies: properties and getters, methods (`getX`/`isX` fallbacks included), `toString`, iteration (capped at 1 000 000 items), `length`/`size` are read when the template asks. Twig to JS (callbacks): the inverse; mappings become plain objects, `Date`s come back as `Date`, Ints beyond 2^53 as `bigint`.

## Callables

`addFilter/addFunction/addTest(name, fn, options)`: `params` (names or `{ name, default, required }`; unsupplied optional ones arrive as `undefined`, so JS defaults work), `variadic`, `needsContext` (context object first), `isSafe`, `preservesSafety`, `preEscape`. Without `params`, all arguments are passed positionally. Names with `*` pass the matched parts first. Thrown exceptions become `TwigError` (`kind: "runtime"`, `cause` = the original). Callbacks may call `render`; they cannot reconfigure the engine while it renders.

## Loading

`loader.getSource(name)` (and optional `exists`) is synchronous because `include`/`extends` names may be dynamic. For async sources use `await twig.renderAsync(name, ctx, async (name) => source | null)`: it prefetches `twig.staticDependencies(name)` (literal `extends`/`include`/`embed`/`import`/`from`/`use`/`include()`/`source()` names) and retries on missing templates (bounded by `maxFetches`, default 100; the render restarts after each fetch).

## Errors and limits

`TwigError`: `kind` (`syntax|runtime|loader|security|unsupported|api|internal`), `templateName`, `line`, `column`, `rawMessage`, `missingTemplate`, `cause`. Hostile templates are bounded by `limits` (`maxNesting` 128, `maxSteps` 50M, `maxOutputBytes` 64 MiB, `maxRange` 1M, `maxValueDepth` 128; `Infinity`/`null` lifts one) and fail with a `TwigError`; the instance stays usable. A `kind: "internal"` error means the wasm instance trapped (out of memory): create a new one. Other options: `charset`, `debug`, `timezone` (IANA, `"local"`), `now`, `random`, `onDeprecation`.

Known differences from PHP Twig: `render` returns a JS string (no charset conversion); the sandbox API is not exposed yet.

## Development

`tools/wasm-build.sh [default minimal full conformance tzdata]`, `npm test` (Node `node:test`; also green with `bun test`), `cargo test -p twig-wasm --target wasm32-unknown-unknown` (Rust tests under Node), `tools/wasm-size-check.sh`, `node bench/bench.mjs`. Publishing is done by the maintainers, not by these scripts. `test/browser/index.html` is a manual smoke page for browsers (serve the package directory over HTTP); it was not run in this change.
