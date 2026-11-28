# twig-rs implementation plan

Status: proposal, 2026-12-08. Parity baseline: **Twig v3.31.1** (released 2026-11-24; Twig 4.0.0-beta1 was released the same day).

Evidence labels: **[verified]** = checked in the Twig 3.31.1 source tree, in the crates.io/npm registries, or by running the PHP reference (PHP 8.5.12, `precision=14`, `serialize_precision=-1`); **[measured]** = counted with a script, with the stated error margin; **[assumed]** = reasoned but not measured; **[unknown]** = needs a spike.

## 0. Summary, confidence, and the alternative

**Recommendation.** Build a from-scratch engine as one core crate (hand-written lexer, Pratt parser, AST, node visitors, tree-walking interpreter over a resolved IR, core extension, escaper, sandbox, loaders), one WASM glue crate published to npm, and one conformance crate that runs Twig's own 488 `.test` fixtures plus oracle-generated golden corpora from the PHP reference running in podman. Parity is a ratcheting pass count against those fixtures, not a feature checklist. PHP scalar semantics (loose comparison, float printing, array keys, string conversion) are a separate, oracle-pinned module because that is where every "almost-Twig" engine diverges.

**Confidence: high** on architecture, measurement strategy and crate layout (all claims below are checked against the 3.31.1 source and the running reference); **medium** on the WASM packaging details and size budget (not yet built); **low** on effort estimates per milestone (no estimates are given on purpose; the ratchet makes progress visible instead).

**If you decide otherwise** and build on MiniJinja or Tera: keep the conformance crate and the PHP oracle regardless. They are engine-independent and will show within days how far the fork has to drift from its upstream; that number is the real cost of the alternative.

## 1. Why from scratch

- **Existing Rust ports are dead.** crates.io `twig` 0.1.0 was last updated 2015-12-11 and is owned by user `Nercury` **[verified via crates.io API]**. Its GitHub lineage (Nercury/twig-rs, colin-kiegel/twig-rust, rust-web/twig) describes itself as an unfinished parser and stopped in 2015 **[search results; repositories not re-inspected]**. `oak-twig` is a parser only. All of them tried to port the PHP class structure 1:1 and stalled.
- **MiniJinja (3.1.0, 2026-11-07) and Tera (2.4.0, 2026-09-11) implement Jinja2 semantics** **[versions verified; current feature sets not re-inspected]**. The gap is not syntax but runtime semantics that real Twig templates rely on: `CoreExtension::compare` (`src/Extension/CoreExtension.php:1123`; `"1e3" == "1000"` is true, `"abc" == 0` is false **[verified with oracle]**), PHP truthiness (`"0"` is false, `"0.0"` is true **[verified]**), PHP float printing (`0.1 + 0.2` prints `0.3`, `2**63` prints `9.2233720368548E+18` **[verified]**), ordered PHP arrays with key normalisation, the `getAttribute` resolution order, the escaper safe-analysis (`is_safe`/`pre_escape`/`preserves_safety`), `embed`/`use`/`apply`/`guard`/`types`, macro scoping, the sandbox, and byte-identical error messages including "Did you mean" suggestions (`src/Error/SyntaxError.php:32-44` **[verified]**). Retrofitting these means forking the upstream runtime; the current cms-rs `src/twig` wrapper shows the ceiling of the thin-wrapper approach (no Twig semantics at all).
- **JS engines do not cover the Rust target.** npm `twig` (twig.js) 3.0.0 (2026-03-26) says in its README that it "supports a limited subset of the Twig templating language" **[verified on npm]**. `twing` 7.3.1 (2026-02-09) describes itself as a "first-class JavaScript Twig compiler" **[verified on npm; its actual parity is unknown]**. Neither can serve Rust apps; one Rust core serving both Rust and the browser is the point of this project.
- **The reference is scriptable.** The pinned Twig clone runs under `docker.io/library/php:8.5-cli` via podman with a 5-line PSR-4 autoloader and no composer (`mbstring`, `ctype`, `iconv` are present) **[verified: rendered templates, `Twig\Environment::VERSION` = 3.31.1]**. Differential testing is therefore cheap, and it is the only credible basis for a parity claim.

## 2. Architecture

### 2.1 Pipeline

```
Source ─Lexer─> Tokens ─Parser(+Environment)─> AST
   ─NodeVisitors (safe-analysis, sandbox, optimizer)─> AST
   ─Lowering─> Program (slot-resolved variables, interned names, block/macro tables)
   ─Interpreter(Environment, Context, Output)─> String | Writer
```

- **Lexer: hand-written state machine** mirroring Twig's states `DATA`, `BLOCK`, `VAR`, `STRING`, `INTERPOLATION` (`src/Lexer.php:45-49` **[verified]**). Must reproduce whitespace control `-` and line-trim `~` on both sides (`:108-110`), `#{...}` interpolation in double-quoted strings, `{% verbatim %}`, inline `#` comments inside tags (`REGEX_INLINE_COMMENT`), number syntax with `_` separators and exponents (`REGEX_NUMBER`, `:54-61`; `{{ 1_000 }}` prints `1000` **[verified]**), and configurable delimiters. Tokens carry line and column.
- **Parser: Pratt parser** with the operator table from `CoreExtension::getExpressionParsers()` (`:344-407` **[verified]**): `?:` 5, `or` 10, `xor` 12, `and` 15, `b-or` 16, `b-xor` 17, `b-and` 18, comparisons/`in`/`not in`/`matches`/`starts with`/`ends with`/`has some`/`has every`/`===`/`!==` 20, `..` 25, `+ -` 30, `~` 40, `* / // %` 60, `**` 200 (right), `??` 300 (right), unary `not` 50, unary `- +` 500. Twig 3.15 registered `PrecedenceChange`s for 4.0 (`~` 27, `??` 5, `not` 70) and emits deprecations when a parse would differ **[verified]**; implement 3.x precedence plus the diagnostic, and the 4.0 table under `Dialect::Twig4`.
- **The parser needs the `Environment`.** Unknown filters, functions, tests and tags are compile-time `SyntaxError`s (`src/Parser.php:510-569`; fixtures expect `Unknown "foobar" function` **[verified]**). Registration therefore precedes parsing, exactly as in Twig, and the harness can classify a fixture as "not yet implemented" from that error alone (see 3.1).
- **AST is public behind an `unstable-ast` feature** so node visitors (escaper, sandbox, optimizer, future extensions) can live outside the core.
- **Execution: tree-walking interpreter over a lowered IR; no bytecode VM, no Rust codegen.** Twig's cost is runtime semantics, not dispatch; templates must load dynamically in WASM; and the PHP compiled-template model (per-template class, `block_*` methods, parent chain, `use` traits, macros) maps 1:1 onto a `Program` with block and macro tables, which is the simplest way to get `parent()`, `block()`, `embed` and `use` right. A VM is a later optimisation behind the same `Program` boundary **[assumed]**.
- **Output** goes to a `twig::Output` sink (`String`, `fmt::Write`, `io::Write`, JS callback). `render()` returns the string; `display()` streams; Twig's "sandbox may fail mid-stream" caveat (`doc/sandbox.rst:102-106` **[verified]**) applies identically.
- **Errors**: one `twig::Error` with `kind: Syntax | Runtime | Loader | Security`, message, template name, line, column, source context, and a `Display` that renders Twig's exact wording (`... in "index.twig" at line 2.`). Deprecations go to a `DeprecationSink` on the environment.

### 2.2 Value and data model

```rust
pub enum Value {
    Null, Bool(bool), Int(i64), Float(f64),
    Str(Arc<str>),            // UTF-8 only (risk 5)
    Array(Arc<Array>),        // one ordered-map type for sequences and mappings
    Markup(Arc<Markup>),      // string + strategies it is safe for (3.31 per-strategy safety)
    Object(Arc<dyn Object>),  // host structs, DateTime/Interval, closures, enums, JS proxies
}
```

- **One `Array` type** (`IndexMap<Key, Value>`, `Key::{Int(i64), Str(Arc<str>)}`) with PHP key normalisation and a next-index counter; `sequence`/`mapping` tests use the `array_is_list` rule; copy-on-write via `Arc::make_mut`. No separate list type: `merge`, `keys`, `sort`, `batch`, `slice(preserve_keys)`, `column` and `loop` all depend on the unified behaviour.
- **`Object` trait** (`get_attr`, `call_method`, `has_attr`, `to_string`, `iter`, `len`, `type_name`, `as_any`) is the single host extension point. All calls go through one `Access` chokepoint that consults the sandbox policy (built in M2, see risk 12). `twig::to_value` from `serde::Serialize` (feature `serde`), `#[derive(TwigObject)]` later.
- **`getAttribute` port**: array lookup, then property, then `name()`, `getName()`, `isName()`, `hasName()` (`CoreExtension.php:1908` **[verified]**), `strict_variables`, `DateTimeInterface` special-casing (`:1882`), and the exact error wording.
- **`twig::php` module**, pinned by oracle golden tables. Measured on the reference **[verified]**, so these are facts to encode, not recollections:
  - truthiness: `"0"` and `-0.0` false; `"0.0"`, `"00"` true; `[]`, `null`, `""`, `0`, `0.0` false;
  - comparison: `null == false`, `[] == false`, `"" == null`, `1 == "1 "`, `" 1" == 1`, `"1" == "01"`, `"10" == "1e1"`, `100 == "1e2"`, `[1,2] == [1,2]` are true; `"abc" == 0`, `0 == ""`, `0 == "a"`, `0.1+0.2 == 0.3` are false; `null <=> ""` = 0, `true <=> "a"` = 0, `[1,2] <=> [1,3]` = -1, `null < -1` true;
  - arithmetic: `6/3` = `2`, `1/2` = `0.5`, `7//2` = `3`, `-7//2` = `-4`, `7.5//2` = `3`, `-7%3` = `-1`, `7%2.5` = `1` (float operand truncated, PHP deprecation), `2**-1` = `0.5`, `2**63` and `PHP_INT_MAX+1` overflow to float `9.2233720368548E+18`, `"5"+3` = `8`, `"5 apples"+3` = `8` (PHP warning, not an error), `"abc"+1` → `RuntimeError("Unsupported operand types: string + int")`;
  - string conversion: `true ~ ""` = `1`, `false`/`null` → empty, `1.0` → `1`, `1.0E+25` stays, `100000000000000000000` → `1.0E+20`, `[1,2] ~ ""` → `Array` with a warning (`precision=14`);
  - `json_encode`: `0.1+0.2` → `0.3`, `1.5` → `1.5` (`serialize_precision=-1`, shortest round-trip);
  - `same as` for `Markup` vs string: **[unknown]**, needs `StringLoaderExtension` in the oracle batch;
  - string filters are `mb_*` on code points; `"ß"|upper` = `SS` **[verified]**, matching Rust `str::to_uppercase`.

### 2.3 Crate layout

| Path | Published | Purpose |
| --- | --- | --- |
| `crates/twig` | crates.io as `twig-rs` | Core. Features: `serde` (default), `regex` (default), `date` (default, `jiff`), `tzdb-bundled` (default, compiled-in IANA database), `fs-loader` (default, off on wasm), `pcre-fancy` (default; off selects the compact in-house matcher, used on wasm), `encoding`, `unstable-ast`. |
| `crates/twig-conformance` | no | `.test` parser, harness, PHP-literal `--DATA--` parser, DATA shims, test extension port, golden-corpus loader, status ratchet. Compiles for wasm32 too (M7). |
| `crates/twig-wasm` | npm as `twig-wasm` | `cdylib`, wasm-bindgen glue, marshalling, JS loader/callback bridges. |
| `crates/twig-extra-*` (M8) | crates.io | html-extra and string-extra equivalents, opt-in. |
| `vendor/twig` | git submodule at `v3.31.1` | single source of truth for fixtures (`tests/Fixtures`), unit-test ports and the oracle. No vendored copy. |
| `tools/php-oracle/` | no | podman wrapper and `oracle.php`; regenerates `conformance/golden/*.json`. |

No `twig-lexer`/`twig-parser`/`twig-value` split: the parser depends on the environment registry **[verified]** and the value type is used everywhere; revisit only if a third party needs the parser alone (LSP).

### 2.4 Names

- crates.io: `twig` is taken (0.1.0, 2015, owner `Nercury`) **[verified]**; `twig-rs` is free **[verified 2026-12-08]**. **Decision: the package is `twig-rs`** (lib `twig_rs`; directory stays `crates/twig`). No transfer of `twig` is pursued.
- npm: `twig` is twig.js **[verified]**; `twig-wasm` is free **[verified]**. **Decision: `twig-wasm`**, same version as the crate.

## 3. Measuring parity

### 3.1 Upstream fixtures (primary metric)

`vendor/twig/tests/Fixtures` holds 488 `.test` files: autoescape 3, exceptions 14, expressions 55, extensions 2, filters 72, functions 70, macros 30, operators 5, regression 10, tags 195, tests 26, whitespace 6 **[verified]**. Markers: `--TEST--`, `--CONDITION--` (15), `--DEPRECATION--` (21), `--TEMPLATE--`/`--TEMPLATE(name)--` (682 templates; 147 multi-template files), `--DATA--` (483), `--CONFIG--` (19), `--EXPECT--` (399), `--EXCEPTION--` (103) **[verified]**. The defining regexes are in `src/Test/IntegrationTestCase.php:191-204, 390` and are ported literally.

The harness reproduces what `tests/IntegrationTest.php` registers **[verified]**: `DebugExtension`, `SandboxExtension` with a policy allowing only `dump`, `StringLoaderExtension`, `TwigTestExtension` (filters `§`, `escape_and_nl2br`, `nl2br` with `pre_escape`, `escape_something`, `preserves_safety`, wildcards `*_path`/`*_foo_*_bar`, `not`, `anon_foo`, `static_call_*`, `magic_call_*`; functions `safe_br`, `unsafe_br`, `deprecated_function`; tests `multi word`, `test_*`; token parser `§`), an attribute-based lazy extension, and stubs (`TwigTestFoo`, `MagicCallStub`, `ToStringStub`, `CountableStub`, `IteratorAggregateStub`). 20 fixtures reference these **[measured by grep]**; port them in M0.

**`--DATA--` is PHP code.** Heuristic classification of the 488 files **[measured; regex-based, so an upper bound for "plain"]**: at most 395 are plain `return [...]` literals, at least 73 contain classes/closures/`$twig->` calls/`mktime`, 1 other, 19 have no DATA. Pipeline:
1. A Rust PHP-literal subset parser handles plain literals so `cargo test` needs no PHP. Fallback for literals the parser rejects: the oracle exports typed JSON (`conformance/golden/data/<fixture>.json`), checked in.
2. Code-bearing DATA gets hand-written shims in `twig-conformance/src/shims/` that build the equivalent values/objects and apply config calls (`setTimezone`, `setDateFormat`, `setNumberFormat`); the unexpressible ones are `skip` with a reason.
3. `--CONDITION--` is PHP-version/xdebug gating **[verified]**: evaluate as PHP ≥ 8.1, no xdebug.
4. `--EXCEPTION--` compares `Class: message`; `Error::kind` maps to `Twig\Error\{Syntax,Runtime,Loader,Security}Error`.
5. `--DEPRECATION--` compares the collected deprecation messages; `.legacy.test` files run in a separate, non-gating job.

**Acceptance is defined per fixture by requirements, not by directory.** When the parser throws `Unknown "x" filter/function/tag/test` for a built-in that is not implemented yet, the harness records `skip: not-yet(x)`; a milestone is accepted when every fixture that is not skipped passes and the milestone's feature set has removed its share of `not-yet` skips. Directory names below are therefore indicative: of the 55 `expressions/` fixtures, 6 use tags beyond `set`/`if`/`do`, 10 use filters, 2 use functions; of the 26 `tests/` fixtures, 8 use other tags and 6 use functions **[measured]**.

**Ratchet**: `conformance/status.toml` holds the expected result per fixture; CI fails if a `pass` regresses or a new pass is not promoted. The badge reads "N/488 upstream fixtures passing, M skipped (reasons)".

### 3.2 Non-fixture upstream tests to port

The integration fixtures contain **no non-legacy sandbox fixture** (all `tags/sandbox/*` and `functions/include/sandbox*` are `.legacy.test` **[verified]**), so sandbox and escaper parity must come from PHPUnit ports. Files **[verified list]**, in priority order: `LexerTest`, `ExpressionParserTest`, `ParserTest`, `TokenStreamTest`, `Extension/CoreTest` (slice/batch/sort/compare tables), `Extension/EscaperTest` and `Runtime/EscaperRuntimeTest` (security-critical escaping tables), `NodeVisitor/SafeAnalysisTest`, `NodeVisitor/EscaperTest`, `NodeVisitor/SandboxTest`, `Sandbox/SandboxTest`, `Extension/SandboxTest`, `Extension/SandboxBridgeExtensionTest`, `Extension/SandboxDeprecationsTest`, `Extension/SandboxStateChangeTest`, `TemplateTest` (`getAttribute` matrix), `TemplateEscapeStrategyTest`, `FileExtensionEscapingStrategyTest`, `Loader/{Array,Chain,Filesystem}Test`, `MarkupTest`, `ErrorTest`, `EnvironmentTest`, `TwigMacroTest`, `CallMacroTest`, `BlockChainTest`, `TokenParser/{Block,Guard,Types}TokenParserTest`, `Util/*`. N/A: `Node/*` (PHP code generation), `Compiler`, `Cache/*`, `Profiler/*`, runtime-loader tests.

### 3.3 Differential testing against the PHP reference

`tools/php-oracle/oracle.php` runs under `podman run --rm -v vendor/twig:/twig:ro,z docker.io/library/php:8.5-cli` **[verified to boot and render]**, takes JSON `{templates, data, config}` and returns `{output | error}`.
- **Golden corpora** for the `php` module: cross-products of operators × a value pool (`null, true, false, 0, 1, -1, 0.0, -0.0, 1.5, "", "0", "0.0", "1e3", " 1", "1 ", "abc", [], [1], {"a":1}`), filters × inputs, `date` formats × inputs, `format`/`number_format`/`round`/`json_encode` edge cases, escaper tables. Stored under `conformance/golden/`; `just oracle-refresh` regenerates and diffs. The oracle records PHP version, Twig version, `precision` and `serialize_precision` in each file.
- **Grammar-driven fuzzing** (from M5, nightly): a `proptest` template generator over the same pool; mismatches are minimised into golden cases.
- Bumping PHP or Twig is an explicit PR carrying the golden diff.

### 3.4 Scope table

| Bucket | Items | Handling |
| --- | --- | --- |
| Core filters **[verified from `CoreExtension.php`/`EscaperExtension.php`]** | `date date_modify format replace number_format abs round url_encode json_encode convert_encoding title capitalize upper lower striptags trim nl2br spaceless join split sort merge batch column filter map reduce find reverse shuffle length slice first last default keys invoke escape e raw` | port (M3/M5) |
| Core functions | `dump parent block attribute max min range constant cycle random date include include_only source enum_cases enum template_from_string render_sandboxed` | port; `constant`/`enum`/`enum_cases` via host registries; `dump` with `var_dump` format |
| Core tests | `even odd defined same as none null divisible by constant empty iterable sequence mapping true` | port (M2) |
| Core tags **[verified from `doc/tags`]** | `apply autoescape block deprecated do embed extends flush for from guard if import include macro sandbox set types use verbatim with` | port (M3/M4/M6); `flush` is a no-op |
| Extras (separate PHP packages, `extra/`) | html-extra: `data_uri html_attr_merge html_attr_type html_classes html_cva html_attr`; string-extra: `u slug plural singular`; intl-extra: `format_* *_name *_names country_timezones collate timezone_name`; markdown/inky/cssinliner: `markdown_to_html html_to_markdown inky_to_html inline_css`; cache-extra: `cache` tag | M8, opt-in crates; intl is a separate decision (open question 5) |
| PHP-only | `constant('Class::X')` on PHP classes, PHP enums, method calls on PHP objects, `attribute()` on PHP objects, `dump` of PHP objects, `__call`/`ArrayAccess` on PHP classes | mapped to `Object`/registries where a Rust equivalent exists; otherwise `skip: php-only`, counted separately |

### 3.5 Release definitions

- 0.1.0: ≥ 95 % of non-php-only fixtures pass; every skip has a reason in `docs/parity.md`.
- 1.0.0: 100 % of non-php-only fixtures; all golden corpora green; the ten sandbox-related fixes in the 3.31.1 changelog **[verified count]** have dedicated regression tests.

## 4. Extension API (Rust)

```rust
let mut env = Environment::builder()
    .loader(FilesystemLoader::new("templates").with_namespace("admin", "src/admin/views"))
    .autoescape(Autoescape::Html)              // or ::Strategy(fn(&str) -> Strategy) or ::Off
    .strict_variables(true).debug(cfg!(debug_assertions))
    .dialect(Dialect::Twig3)                   // Twig4 later; Extended for beyond-parity features
    .build();

env.add_filter(Filter::new("money", |v: &Value, args: Args| -> Result<Value> { ... })
    .params(&["currency", "decimals"]).default("decimals", 2)   // named arguments need declared names: no reflection in Rust
    .is_safe(&["html"]).needs_env().needs_context().variadic());
env.add_function(Function::new("asset", ...).is_safe(&["html"]));
env.add_test(Test::new("multi word", ...));
env.add_extension(MyExtension);   // trait Extension { filters, functions, tests, tag_parsers, node_visitors, operators, globals }
env.add_global("app", app_value);
env.add_constant("JSON_PRETTY_PRINT", 128);

let html = env.render("page.html.twig", context!{ user => user })?;
let tpl = env.load("page.html.twig")?; tpl.render_block("sidebar", &ctx)?; tpl.has_block("x");
env.create_template("Hello {{ name }}")?.render(&ctx)?;
```

- Callable metadata mirrors Twig's option set (`src/AbstractTwigCallable.php`, `TwigFilter.php`, `TwigFunction.php`, `TwigTest.php` **[verified]**): `needs_environment`, `needs_context`, `needs_charset`, `needs_is_sandboxed`, `is_variadic`, `deprecated`/`deprecating_package`/`alternative`/`deprecation_info`, `always_allowed_in_sandbox`, `is_safe`, `is_safe_callback`, `pre_escape`, `preserves_safety`, `node_class` (as a custom-node hook), `parser_callable` (functions parsing their own arguments), `one_mandatory_argument` (tests), plus `params`/defaults that PHP derives from reflection. Wildcard names (`*_path`) are supported.
- **`Loader`**: `get_source`, `cache_key`, `is_fresh`, `exists`; `ArrayLoader`, `FilesystemLoader` (namespaces, 3.31 path-normalisation fixes), `ChainLoader`. Programs cached in memory by `cache_key`; `auto_reload` via `is_fresh`. No on-disk compiled cache in v1.
- **Tags**: `trait TagParser { tag(); parse(&mut Parser, Token) -> Result<Node>; always_allowed_in_sandbox() }`, with `parse_expression`, `subparse(until)`, `expect`, `stream` on the parser, the same surface as `AbstractTokenParser`.
- **Sandbox**: `trait SecurityPolicy { check_security(tags, filters, functions, tests); check_method_allowed; check_property_allowed }` (`src/Sandbox/SecurityPolicyInterface.php` **[verified]**), allow-list `SecurityPolicy` with `strict`, `{% sandbox %}`, `render_sandboxed()`, environment-wide mode. **Defaults follow 3.31.1 in `Dialect::Twig3`** (`doc/sandbox.rst:143-147`, `doc/deprecated.rst:372-411` **[verified]**): the built-in tests `defined divisible by empty even iterable mapping none null odd same as sequence true` are always allowed; `extends`/`use` tags, the `parent`/`block`/`attribute` functions and user-defined tests are allowed by default **with the 3.x deprecation emitted**; the wider 4.0 always-allowed list (`doc/sandbox.rst:149-161`) applies only under `Dialect::Twig4`.
- **Thread safety**: `Environment: Send + Sync` natively. Callables are `Arc<dyn Callable>` where `trait Callable: MaybeSendSync`, and `MaybeSendSync` is a cfg-gated supertrait with a blanket impl (`Send + Sync` off wasm32, empty on wasm32). This keeps `js_sys::Function` closures in the same registry without an `unsafe impl Send`.
- **Environment hooks** for `Clock` (now), `Rng` (`random`, `shuffle`), and local timezone; defaults use the platform, the harness injects fixed values (see risk 13).
- **Dialects**: `Twig3` (default, strict parity), `Twig4` (precedence, sandbox and `for`/`loop` changes once 4.0 is final), `Extended` (goal 2 features, defined later). Parity mode rejects extended syntax with a `SyntaxError`.

## 5. WASM / npm

- **Toolchain**: `wasm-bindgen` 0.2.130 and `wasm-pack` 0.15.1, both released 2026-10-30 **[verified on crates.io]**; the rustwasm GitHub org was sunset in 2025 but both tools keep shipping under new maintainers. Profile: `opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip`, then `wasm-opt -Oz`; size measured with `twiggy`.
- **Packaging**: `wasm-bindgen --target web` output plus a hand-written ESM wrapper (`index.js`/`index.d.ts`) that loads the `.wasm` via `fs` in Node, `fetch(import.meta.url)` in browsers, or explicit `wasmBytes`/`wasmUrl`; `exports`: `"."` (wrapper), `"./sync"` (`initSync`), `"./twig_bg.wasm"`. One artifact, validated in M7 with Node 20+, Bun, Vite, Next.js and a plain `<script type=module>` **[assumed until built]**.
- **JS API** (sync rendering, async instantiation):

```ts
import { createTwig, TwigError } from "twig-wasm";
const twig = await createTwig({
  loader: { getSource: (name) => sources.get(name) ?? null },   // synchronous contract
  strictVariables: true, autoescape: "html", globals: { app },
});
twig.addFilter("money", (v, cur = "EUR") => ..., { params: ["cur"], isSafe: ["html"] });
twig.addFunction("asset", (p) => ..., { isSafe: ["html"] });
twig.addTest("multi word", (v) => ...);
twig.addTemplates({ "base.html.twig": "..." });
const html = twig.render("page.html.twig", { user, items });
twig.load("page.html.twig").renderBlock("sidebar", ctx);
try { ... } catch (e) { if (e instanceof TwigError && e.kind === "loader") retry(e.templateName); }
```

- **Loader contract is synchronous**: rendering is synchronous and `include`/`extends` names can be dynamic, so dependencies cannot be pre-resolved. For async sources the wrapper offers `renderAsync(name, ctx, fetchSource)` (catch `LoaderError`, await `fetchSource(missing)`, add, retry, bounded) and `twig.staticDependencies(name)` for the literal `extends`/`include` names the parser can see.
- **Marshalling**: `null`/`undefined` → `Null`; `boolean`; `number` → `Int` if integer-valued within ±2^53 else `Float`; `bigint` → `Int` (range-checked); `string`; `Array` → list; plain object/`Map` → mapping in insertion order (JS reorders integer-like keys, PHP does not: documented); `Date` → DateTime object; functions → callable `Object`; class instances → lazy proxy `Object` (`Reflect.get`, method call, `toString`, iterator, `length`/`size`). Plain data converts eagerly via `serde-wasm-bindgen`, proxies on demand; `Value` → JS symmetric for callback arguments and return values.
- **Callbacks**: JS filters/functions/tests are `js_sys::Function` in the shared registry; thrown JS errors become `RuntimeError`s.
- **Robustness**: with `panic = "abort"` a panic kills the instance, so the core has a no-panic policy (`clippy::unwrap_used`/`expect_used` denied) and explicit depth/size limits (parser nesting, inheritance chain, include/embed depth, macro recursion, value nesting, `range`/`batch`/`split` sizes) that return `RuntimeError`s. `console_error_panic_hook` in debug builds only.
- **Size** **[assumed; measure in M7]**: drivers are `regex` with Unicode tables, the `jiff` tzdb bundle, and `serde`. Gates: `regex` → `regex-lite`, `date`/tzdb optional. Budget: ≤ 350 KB gzip default, ≤ 150 KB `minimal`; CI fails on regressions.
- **Conformance in WASM**: compile `twig-conformance` itself to wasm32 and run it under Node (the DATA shims and the test extension are Rust; a JS re-port would be a second implementation). A small separate JS-API suite covers marshalling, proxies, callbacks and the loader bridge.
- **Publishing**: on tag `vX.Y.Z`, CI runs `cargo publish`, builds the wasm, assembles the package, and runs `npm publish --provenance --access public`. Crate and package versions are identical.

## 6. Milestones

Every milestone ends with `conformance/status.toml` ratcheted and `docs/parity.md` regenerated. Acceptance is "all non-skipped fixtures pass, and the milestone's features have removed their `not-yet` skips" (3.1); the directories named are where most of those skips sit.

| # | Scope | Acceptance |
| --- | --- | --- |
| M0 Foundations | Workspace members; CI (fmt, clippy with unwrap/expect denied, test, `cargo check --target wasm32-unknown-unknown`); submodule `vendor/twig@v3.31.1`; `.test` parser; PHP-literal parser; test-extension port; status ratchet; podman oracle script; `THIRD_PARTY_NOTICES.md`; `docs/plan.md`, `docs/parity.md` generator. | Harness lists all 488 fixtures (all `fail`/`skip`); oracle job round-trips a template in CI (optional on PRs). |
| M1 Front end | Lexer, token stream, Pratt parser with the full operator table, all core tag parsers to AST, `Error` with Twig wording and "Did you mean", whitespace control, `verbatim`, interpolation, inline comments, `types`/`guard`/`deprecated` parsing. | Every fixture template parses or fails with its byte-identical `SyntaxError`; `LexerTest`/`ParserTest`/`ExpressionParserTest`/`TokenStreamTest` ports pass; `exceptions/*` pass. |
| M2 Values and expressions | `Value`, `Array`, `Object`, `Access` chokepoint with sandbox plumbing (`needs_is_sandboxed`, policy hooks; policy itself is a no-op until M6), `php` module with golden corpora, expression interpreter, operators, core tests, `getAttribute`, `strict_variables`, arrow functions, spread, named args, `{{ }}` output. | `expressions/*`, `operators/*`, `tests/*` fixtures not needing later features pass (49/55, 18/26, 5/5 by the usage counts above); golden corpora green. |
| M3 Simple tags and escaping | `set`, `if`, `for` (with `loop`, `else`, the `if` deprecation), `with`, `do`, `apply`, `autoescape`, `verbatim`, `flush`; escaper runtime (html/js/css/url/html_attr/html_attr_relaxed, custom escapers, file-extension strategy); safe-analysis visitor; `Markup`; `raw`/`escape`/`e`; `EscaperTest`, `EscaperRuntimeTest`, `SafeAnalysisTest`, `NodeVisitor/EscaperTest` ports. | `autoescape/*`, `whitespace/*`, the listed `tags/*` subtrees; escaper unit tables green. |
| M4 Inheritance and macros | `extends`, `block`, `parent()`, `block()`, `use`, `embed`, `include`/`include_only`, `source`, `macro`/`import`/`from`/`_self`, `guard`, `deprecated`, `types`, `template_from_string`, `TemplateWrapper`, `ChainLoader`/`FilesystemLoader`. | Remaining `tags/*`, `macros/*`, inheritance-related `functions/*`; `--DEPRECATION--` fixtures; `Loader/*`, `TwigMacroTest`, `CallMacroTest`, `BlockChainTest`, `TemplateTest` ports green. **Status:** macro/import/from, embed, include/source/template_from_string, dynamic/array extends, `use`, guard/deprecated/types and `BlockChain` are done and oracle-verified (332-case `render-ext.golden`); `BlockChainTest`, `TemplateTest` getAttribute matrix, `TwigMacroTest`/`CallMacroTest` semantics ported; `ChainLoader`/`FilesystemLoader`/`Loader/*` ports are not part of this status (owned elsewhere, not verified here). See docs/parity.md. |
| M5 Filters and functions | All core filters/functions from the scope table: `date`/`date_modify`/`date()` on `jiff`, `format` (sprintf port), `number_format`, `round`, `json_encode`, `replace`, `split`, `slice`, `sort` with arrows, `map/filter/reduce/find`, `column`, `batch`, `striptags`, `url_encode`, `convert_encoding` (feature), `cycle`, `random`, `range`, `max/min`, `constant`/`enum` registries, `dump`, `invoke`. Nightly fuzzing starts. | `filters/*`, `functions/*` except `php-only`; overall ≥ 95 % of non-php-only fixtures; date/format/number_format corpora green. |
| M6 Sandbox policy, API freeze, 0.1.0 | `SecurityPolicy`, `{% sandbox %}`, `render_sandboxed`, 3.x defaults with deprecations, regression tests for the ten 3.31.1 sandbox fixes; the six sandbox PHPUnit ports; `Environment` API freeze for 0.x; docs; `criterion` benchmarks vs MiniJinja; publish. | Sandbox ports green; benchmark within 3× of MiniJinja render throughput **[assumed target]**; `cargo doc` clean; crate published. **Status:** `SecurityPolicy` (strict + 3.x defaults with deprecations), `{% sandbox %}`, `render_sandboxed`, `Sandbox`, `needs_is_sandboxed` and the `Access`-chokepoint checks are implemented and match the PHP oracle on 120+ sandbox cases; `Sandbox/SandboxTest` and `SandboxBridgeExtensionTest` are ported; `Extension/SandboxTest` (3000 lines) is covered via oracle goldens rather than ported 1:1; `SandboxStateChangeTest`/`SandboxDeprecationsTest` are N/A by design (see docs/parity.md). Not done: API freeze, benchmarks, publish. |
| M7 WASM/npm 0.1.x | `twig-wasm`, marshalling, proxies, JS callbacks, loader bridge, `renderAsync`, TS types, size-budget job, `twig-conformance` on wasm32 under Node, JS-API suite, publish. | Same fixture pass set as native minus documented wasm skips; works in Node 20+, Bun, Vite, Next.js, plain browser; under budget; provenance publish from CI. **Status:** `crates/twig-wasm` + `packages/twig-wasm` implemented; Node 20/22/24 and Bun run the suites; all 488 fixtures give the native status through wasm (483/0/5); complex-layout byte-identical. **Size:** default 338 KB gzip (budget 350 KB **met**: compact in-house PCRE matcher on wasm, tz database supplied by the host via `tzdata`), `full` 544 KB (opt-in: bundled tz + charset tables), `minimal` 282 KB vs the 150 KB target **not met** (measured floor ~270 KB for the whole engine; see docs/wasm-size.md). **Not met:** minimal size target; Vite, Next.js and browser unverified; not published. |
| M8 Extras and ergonomics | `twig-extra-html`, `twig-extra-string` (subset), `#[derive(TwigObject)]`, `tracing` feature, cms-rs integration replacing the MiniJinja wrapper. | Ported subset of `extra/*/Tests` passes; cms-rs admin renders on `twig-rs`. |
| M9 Beyond parity | `Dialect::Extended` features; `Dialect::Twig4` once 4.0 is final. | Parity-mode fixture set unchanged. |

Order rationale: expressions before tags (tags are thin once expressions are right); the sandbox chokepoint in M2 because retrofitting policy checks into `getAttribute`/`__toString` paths is how the 3.31.1 bypasses happened; escaping before inheritance because safe-analysis affects every later tag; filters last because they are many but independent; policy and release together so the API freeze includes the sandbox surface.

## 7. Risks and pitfalls (with decisions)

1. **`date` family = PHP `DateTime` + `strtotime`.** `convertDate` accepts `DateTimeInterface`, `DateInterval`, timestamps, numeric strings and free-form strings via `new \DateTime($string)` (`CoreExtension.php:585-622` **[verified]**). Decision: `jiff` for instants/zones/formatting with a hand-ported PHP format-character table (`d j N S w z W F m M n t L o Y y a A B g G h H i s u v e I O P p T Z c r U`), a hand-written parser for ISO/RFC/`@ts`/common absolute formats plus a documented subset of relative formats; everything else is `RuntimeError("Unsupported date string")`. Interval formatting (`%d days`) ported. Supported grammar listed in `docs/parity.md`.
2. **`format` is raw `sprintf`** (`:560-562` **[verified]**). Port PHP's spec (`%[argnum$][flags][width][.precision]{b c d e E f F g G h H o s u x X %}`, `'x` padding, `-`/`+`/space) and its `ValueError`/`ArgumentCountError` messages. Golden-tested.
3. **`number_format` and `round`** are PHP's (`:702`): half-away-from-zero on the float, `(float)` string cast, no negative zero; `round` has `common`/`ceil`/`floor`. Golden-tested.
4. **Regex dialect.** `matches` is `preg_match` with PHP delimiters and flags (`:1182-1197` **[verified]**); `replace`/`split` are not regex; `striptags` is `strip_tags`. Decision: parse delimiter + flags (`i m s x u D U`), translate to `regex` syntax, reject what `regex` lacks (lookaround, backreferences, possessive quantifiers, `\K`, recursion) with Twig's own wording; `fancy-regex` feature for lookaround/backreferences.
5. **Bytes vs UTF-8.** PHP strings are bytes. Decision (confirmed 2026-12-08): the engine is UTF-8 internally, but charsets are handled at the boundaries so non-UTF-8 content, in particular for China (GB18030, GBK, Big5), is supported from the start rather than retrofitted. `encoding_rs` (WHATWG encodings, includes GB18030/GBK/Big5/Shift_JIS/EUC-KR/ISO-8859-x/Windows-125x) is a default-on feature `encoding`, not an afterthought. Design:
   - `Environment::charset` (default `UTF-8`). A `Loader` may declare a per-template charset; sources are decoded to UTF-8 on load (BOM sniffing, malformed input is a `LoaderError` with offset). Parser, interpreter and values only ever see UTF-8.
   - Output: `render_bytes()` / `Output` sinks encode to the environment charset at the end; `render()` returns UTF-8 `String`. Characters not representable in the target charset are replaced by HTML numeric references in HTML contexts and `?` elsewhere (documented; PHP's behaviour is configurable per function, so this is a golden-tested approximation).
   - `convert_encoding` filter and the `charset` argument of `escape`/`needs_charset` callables work on the same table; `mb_*`-style filters operate on code points of the decoded text.
   - Not supported: UTF-16/32 as template or output charsets, and binary-safe (non-text) strings; both documented as limits.
   - Tests: golden corpus with GB18030/GBK/Big5 round trips, 4-byte GB18030 sequences, unmappable characters, BOMs; included in the wasm size budget check (encoding tables are the main cost, so a `encoding-cjk` feature split is allowed if the budget requires it).
6. **Case mapping.** `upper`/`lower` match Rust std (full mapping, verified on `ß`); `title` needs `MB_CASE_TITLE` word rules; `capitalize` is first-code-point upper + rest lower. Multilingual golden corpus; small titlecase table instead of ICU.
7. **Escaping.** Port `EscaperRuntime` literally (html, js `\uXXXX` with surrogates and the `,._` allow-list, css `\XX `, html_attr named entities + `&#xHH;`, url rawurlencode, strategy aliasing `html_attr` → `html_attr_relaxed` → `html` at `:28-29` **[verified]**), file-extension strategy, per-strategy `Markup` safety, safe-analysis visitor, 4.0's sticky `raw` only under `Twig4`. Own fuzz corpus against the oracle; this is where silent XSS lives.
8. **PHP-only features** (scope table): registries and the `Object` trait where possible; the rest is `skip: php-only`, counted separately, never silently emulated.
9. **Error-message parity** is a feature: suggestions (`levenshtein`, same ranking), nested template line numbers, debug source excerpts. Every divergence is a fixture failure by design.
10. **Deprecation and 4.0 drift.** 3.31 emits deprecations for 4.0 changes (precedence, macro call rules, sandbox defaults, `spaceless`) **[verified in `doc/deprecated.rst`]**; 4.0-beta1 changes `for ... else`, `loop` variables, `raw` stickiness, escape characters and the sandbox defaults **[verified in the 4.x changelog]**. Decision: `Twig3` = 3.31.1 behaviour including deprecated-but-working paths the fixtures need, with identical deprecation messages; `docs/twig4.md` ledger of deltas feeding `Dialect::Twig4`.
11. **Performance.** PHP-semantics checks on every operator cost more than MiniJinja's design. Mitigations: slot-resolved variables, interned attribute names, `Arc<str>` outputs, ASCII fast paths in escapers, no per-call `HashMap` for args. Measure in M6; VM only if profiles show dispatch overhead.
12. **Sandbox correctness.** 3.31.1 lists ten sandbox-related fixes **[verified count]**, all of the form "a path reached `__toString`/property access without a policy check". Decision: one `Access` chokepoint for `to_string`, `get_attr`, `call_method` built in M2; `Object` trait methods are `#[doc(hidden)]` and only called through it; regression tests for each 3.31.1 entry.
13. **Clock, entropy and timezone on `wasm32-unknown-unknown`.** `std::time::SystemTime::now()` is unavailable on that target **[assumed from std docs; confirm in M0 wasm check]**; `jiff` offers a `js` feature for JS-backed now/zone and `tzdb-bundle-always` **[feature names verified on crates.io]**; `getrandom` 0.4 needs `wasm_js` **[verified]**. Decision: `Clock`, `Rng` and local-timezone are environment hooks (4.), wired to JS in `twig-wasm`; the harness injects fixed values, which also makes date/random fixtures deterministic natively.
14. **WASM instance corruption and size** (5.): depth limits, no-panic policy, feature gates, CI size budget.
15. **Licensing.** Twig is BSD-3-Clause; the submodule carries its `LICENSE`; ported tables and messages are acknowledged in `THIRD_PARTY_NOTICES.md`.

## 8. Immediate next steps

1. M0 as listed: add members, submodule, harness, oracle script, CI.
2. Extend the oracle batch with `StringLoaderExtension` to settle `Markup` identity semantics (open question 9).

## 9. Open questions

1. ~~Crate name~~ resolved: `twig-rs`.
2. **Async loaders in WASM**: is the sync contract plus `renderAsync` and `staticDependencies` enough for the CMS content editor, or is a full dependency pre-walk API needed?
3. **Relative date grammar**: which `strtotime` subset (`now`, `+N unit`, `next/last weekday`, `first/last day of`) must work in practice? Needs a list from real templates before M5.
4. **Regex dialect**: is `fancy-regex` sufficient, or do templates in the wild use PCRE features beyond lookaround/backreferences?
5. **intl-extra**: ICU4X natively (large), JS `Intl` in WASM (free, non-identical), or out of scope? Proposal: out of scope until M8, then both with separately measured parity.
6. ~~Twig 4.0 timing~~ resolved: target Twig 3 compatibility first; `Twig4` dialect only after 4.0 is final.
7. ~~Bytes vs UTF-8~~ resolved: UTF-8 internal, charset conversion at loader/output boundaries (risk 5).
8. **Thread model**: is `Environment: Send + Sync` with an interior `RwLock` program cache sufficient, or do hosts need cheap per-request clones? (4.0 removes environment cloning, which favours the former.)
9. **`Markup` identity**: is a `Markup` `same as` its string in PHP? Unmeasured; affects `Value::Markup` vs a flag on `Str`.
10. **Size budget**: are 350 KB / 150 KB gzip the right ceilings for the CMS's client-side rendering?

Sources (2026-12-08): Twig v3.31.1 source and `tests/` (git clone), Twig 4.x `CHANGELOG`, `doc/deprecated.rst`, `doc/sandbox.rst`; crates.io API (`twig` and owners, `minijinja`, `tera`, `wasm-pack`, `wasm-bindgen`, `jiff`, `getrandom`, `regex`); npm registry (`twig`, `twing`, `twig-wasm`); PHP 8.5.12 CLI via podman; [Twig docs](https://twig.symfony.com/doc/3.x/); [twigphp/Twig](https://github.com/twigphp/Twig); [rust-web/twig](https://github.com/rust-web/twig); [Nercury/twig-rs](https://github.com/Nercury/twig-rs); [oak-twig](https://docs.rs/crate/oak-twig/latest); [minijinja-js](https://app.unpkg.com/minijinja-js@2.14.0/files/README.md); [twing](https://github.com/ericmorand/twing); [Sunsetting the rustwasm GitHub org](https://blog.rust-lang.org/inside-rust/2025/07/21/sunsetting-the-rustwasm-github-org).
