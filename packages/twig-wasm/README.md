# twig-wasm

Twig 3.31 for JavaScript: the Rust engine of [twig-rs](https://github.com/renickbuettner/twig-rs) compiled to WebAssembly.
Rendering is synchronous; instantiation is async (or sync with `createTwigSync`). Node >= 20, Bun and browsers (ES modules).
Layout of the Rust side: [docs/architecture.md](../../docs/architecture.md).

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

| Import | Size (gzip) | Contains |
| --- | --- | --- |
| `twig-wasm` | 330 KB | `date` with host-supplied timezone data; UTF-8 only |
| `twig-wasm/minimal` | 275 KB | no `date`, no charsets |
| `twig-wasm/full` | 537 KB | IANA database and legacy charsets compiled in; `convert_encoding` |
| `twig-wasm/sync` | | `createTwigSync({ wasmBytes })` |

Sizes, variants and the exact regex dialect (`matches` runs on a compact PCRE matcher in every wasm build): [docs/wasm-size.md](../../docs/wasm-size.md).

| Topic | Detail |
| --- | --- |
| `.wasm` file | read with `fs` in Node/Bun; fetched via `new URL(..., import.meta.url)` in browsers (Vite/webpack emit it as an asset); override with `wasmBytes`, `wasmModule` or `wasmUrl` |
| IANA zones (default build) | need data: a non-UTC `timezone` option or `tzdata: true` loads `dist/tzdata.bin` (57 KB gzip, also `twig-wasm/tzdata.bin`); or pass the pack bytes, or a function `(zone) => Uint8Array \| null` |
| `twig-wasm/tzdata` | exports `loadTzdata()` and `tzdataProvider(bytes)` |

## Values

JS to Twig:

| JS | Twig |
| --- | --- |
| `null`, `undefined` | null |
| `number` | Int when integer-valued within +-2^53, else Float |
| `bigint` | Int (range-checked) |
| arrays | lists |
| plain objects, `Map`s | mappings in iteration order (JS puts integer-like object keys first; use a `Map` for PHP-style order) |
| `Date` | DateTimeImmutable |
| `markup(html)` | safe for the escaper |
| functions, other objects (class instances, `Set`, typed arrays, generators) | lazy proxies: properties and getters, methods (`getX`/`isX` fallbacks included), `toString`, iteration (capped at 1 000 000 items), `length`/`size`, all read when the template asks |

Twig to JS (callbacks) is the inverse: mappings become plain objects, `Date`s come back as `Date`, Ints beyond 2^53 as `bigint`.

## Callables

`addFilter/addFunction/addTest(name, fn, options)`:

| Option | Meaning |
| --- | --- |
| `params` | names or `{ name, default, required }`; unsupplied optional ones arrive as `undefined`, so JS defaults work. Without `params`, all arguments are passed positionally |
| `variadic` | variadic callable |
| `needsContext` | context object first |
| `isSafe`, `preservesSafety`, `preEscape` | escaper behaviour |

Names with `*` pass the matched parts first. Thrown exceptions become `TwigError` (`kind: "runtime"`, `cause` = the original). Callbacks may call `render`; they cannot reconfigure the engine while it renders.

## Loading

| Need | Use |
| --- | --- |
| cache freshness | optional `loader.isFresh(name, loadedAt)` lets `autoReload` detect changed sources |
| sync sources | `loader.getSource(name)` and optional `exists`; synchronous because `include`/`extends` names may be dynamic |
| async sources | `await twig.renderAsync(name, ctx, async (name) => source \| null)` |

`renderAsync` prefetches `twig.staticDependencies(name)` (literal `extends`/`include`/`embed`/`import`/`from`/`use`/`include()`/`source()` names) and retries on missing templates; the render restarts after each fetch, bounded by `maxFetches` (default 100).

## Errors and limits

`TwigError` fields: `kind` (`syntax|runtime|loader|security|unsupported|api|internal`), `templateName`, `line`, `column`, `rawMessage`, `missingTemplate`, `cause`.

| Limit | Default |
| --- | --- |
| `maxNesting` | 128 |
| `maxSteps` | 50M |
| `maxRegexBacktracks` | 1M |
| `maxOutputBytes` | 64 MiB |
| `maxRange` | 1M |
| `maxValueDepth` | 128 |

`Infinity` or `null` lifts the existing numeric limits; `maxRegexBacktracks` and `templateCacheBytes` accept `null` for unlimited. Exceeding a limit fails with a `TwigError`; the instance stays usable. The template cache is unlimited by default and `templateCacheBytes` bounds its approximate size in bytes. `autoReload` and `relativeTemplateNames` mirror core environment options. `kind: "internal"` means the wasm instance trapped (out of memory): create a new one.
Other options: `charset`, `debug`, `timezone` (IANA, `"local"`), `now`, `random`, `onDeprecation`.

Known differences from PHP Twig: `render` returns a JS string (no charset conversion); the sandbox API is not exposed yet.

## Development

| Task | Command |
| --- | --- |
| build | `tools/wasm-build.sh [default minimal full conformance tzdata]` |
| tests | `npm test` (Node `node:test`; also green with `bun test`) |
| Rust tests under Node | `cargo test -p twig-wasm --target wasm32-unknown-unknown` |
| size budget | `tools/wasm-size-check.sh` |
| benchmark | `node bench/bench.mjs` |

Publishing is done by the maintainers, not by these scripts. `test/browser/index.html` is a manual smoke page (serve the package directory over HTTP); it was not run in this change.
