# Public API map (`twig-rs`)

Status: 0.x, `publish = false`. Everything below is the surface of the `twig-rs` crate
(`crates/twig`). `#![warn(missing_docs)]` is on and `cargo doc --workspace --no-deps` is
warning-free (CI runs it with `-D warnings`). Names follow Twig 3.31.1; where a PHP method
has a counterpart, its doc comment says so.

## Quick start

```rust
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, Value};

let mut env = Environment::new();
env.set_loader(ArrayLoader::with_templates([("hello.twig", "Hello {{ name|upper }}!")]));
let mut ctx = Array::new();
ctx.insert_str("name", Value::str("world"));
assert_eq!(env.render("hello.twig", &ctx)?, "Hello WORLD!");
```

The same snippet is the crate-level doctest in `crates/twig/src/lib.rs`.

## Modules

| Module | Purpose | Stability |
| --- | --- | --- |
| root re-exports | `Environment`, `Module`, `Error`, `ErrorKind`, `Source`, `Value`, `Array`, `Key`, `Markup`, `Object`, `InvalidUtf8`, `Lexer`, `LexerOptions`, `OperatorSet`, `Token*`, `TemplateRef`, `RenderOutput`, `BlockChain`, `ChainEntry`, `Sandbox*`, `SecurityPolicy`, `Deprecation` | the intended entry points |
| `env` | `Environment` configuration (`EnvironmentOptions`, `Autoescape`, `Limits`, `CoreConfig`, `Clock`, `Rng`), the `Extension` trait, `Filter`/`Function`/`Test` builders and their `CallableOptions`, `ExtensionSet`, `OrderedMap` | stable shape, 0.x |
| `loader` | `Loader` trait; `ArrayLoader`, `FilesystemLoader` (namespaces, 3.31 name normalisation), `ChainLoader`, `BytesLoader` (feature `encoding`) | stable |
| `value` | `Value`, `Array` (ordered PHP array), `Key`, `Markup`, the host-object trait `Object`, `Access`/`Policy` | stable |
| `runtime` | `TemplateRef`, `RenderOutput`, `BlockChain`, and the native-callable plumbing `Natives`, `Native`, `NativeFn`, `Params`, `Param`, `Arg`, `Call` used to give filters/functions/tests a Rust body | stable except as noted below |
| `error` | `Error`, `ErrorKind`, `SecurityDetail`, `levenshtein` | stable |
| `sandbox`, `ext::SandboxExtension` | `SecurityPolicy` allow-lists, `SandboxConfig`, `Sandbox` / `SandboxRuntime` (dedicated sandbox for `render_sandboxed()`) | stable |
| `escaper` | `escape_html`, `escape_js`, `escape_css`, `escape_url`, `escape_html_attr`, `EscaperRuntime`, `guess_strategy` | stable |
| `derive` (feature `derive`) | `DerivedTemplate`, `TemplateDesc`, `TemplateSet`, `render`/`render_to`; the macros are `twig_rs::{ToValue, Template}` | new, may change |
| `testing` | `check_templates`, `check_derived`: parse every template, report all failures | new, may change |
| `charset` (feature `encoding`) | decoding/encoding of non-UTF-8 sources and output | stable |
| `ext` | `CoreExtension`, `EscaperExtension`, `SandboxExtension`, `SandboxBridgeExtension`, `DebugExtension`, `StringLoaderExtension`; `ext::core::date` value types for the `date` feature | extensions stable; `ext::core::date` internals follow the host-value use in `twig-conformance` |
| `lexer`, `token`, `parser` | `Lexer`, `Token`, `TokenStream`, `Parser`, the `parser::tags::TokenParser` trait for custom tags | usable for extensions and tooling; may change before 1.0 |
| `ast` (feature `unstable-ast`) | `Node`, `NodeKind` (one per PHP node class), `Attr`, node visitors/traverser, `ast::dump` | **unstable**: follows Twig 3.31 node classes |
| `util` | `DeprecationCollector` (`collect`, `collect_dir`): the deprecations a set of templates would trigger, from parsing only | stable |
| `sync` | `MaybeSendSync` (see below) | stable |
| `deprecation` | `Deprecation` collected while compiling or rendering | stable |

### Hidden internals

These are `pub` only because other workspace crates (the conformance harness, integration
tests) need them; they are `#[doc(hidden)]` and carry no stability promise:
`value::php` (PHP scalar semantics: comparison, arithmetic, float printing),
`parser::operators`, `ext::core::{filters, functions, tests}` (the core extension's native
implementations), and from `runtime` the interpreter plumbing `Interp`, `Scope`,
`BlockOwner`, `BlockTable`, `Macros`.

## Extension points

* **Filters, functions, tests**: build a `Filter`/`Function`/`Test` (`env::callable`) with
  its options (`needs_environment`, `needs_context`, `is_safe`, `pre_escape`,
  `preserves_safety`, `variadic`, `deprecated`, ...), register it with
  `Environment::add_filter` etc., and give it a body through `Environment::natives_mut()`
  (`Natives::filter/function/test` with `Params` declaring the argument names).
* **Extensions**: implement `env::Extension` (`filters`, `functions`, `tests`,
  `token_parsers`, node visitors, operators) and call `Environment::add_extension`.
* **Tags**: implement `parser::tags::TokenParser` and register it with
  `Environment::add_token_parser`.
* **Host objects**: implement `value::Object` (properties, methods, `ArrayAccess`,
  iteration, `Countable`, `__toString`, `iterate_lazy` for generator-like sources). All access
  goes through `Access`, which is where the sandbox policy is enforced.
* **Loaders**: implement `loader::Loader` (`source`, `exists`; optional `cache_key`,
  `is_fresh`).
* **Globals**: `Extension::globals()` (cached until `Environment::reset_globals()`) and
  `Environment::add_global` (wins on a name clash); `Environment::globals()` returns the merge.
* **Fallbacks**: `register_undefined_{filter,function,test,token_parser}_callback`.

## Error model

One `Error` struct with an `ErrorKind` (`Syntax`, `Runtime`, `Loader`, `Security`,
`NotImplemented`) instead of an exception hierarchy. Errors keep the `Source` they occurred in (`Error::source()`), and `Error::source_excerpt(n)` returns
the failing line with `n` lines of context for debug pages. `Display` reproduces Twig's wording
(`... in "index.twig" at line 3.`); `ErrorKind::php_class()` gives the PHP class name the
upstream fixtures compare against. `NotImplemented` is never raised by PHP Twig: it marks a
feature this engine lacks (see `docs/parity.md`). Engine code never panics:
`unwrap`/`expect`/`panic` are denied by clippy outside tests. Resource limits
(`env::Limits`) turn hostile templates into `Syntax`/`Runtime` errors.

## Thread safety

Host callables are stored in `Arc<dyn ...>` registries and must be `Send + Sync`, so an
`Environment` can be shared across threads. The bound is spelled `sync::MaybeSendSync`: it
is `Send + Sync` everywhere except `wasm32` without the `atomics` target feature (one
thread), where it is empty so JS handles can be held without `unsafe`.

## Feature flags

| Feature | Default | Effect |
| --- | --- | --- |
| `unstable-ast` | yes | makes `twig_rs::ast` public (without it the module is crate-private) |
| `date` | yes | `date` filter/function, `date_modify`, `DateTime`/`DateInterval` host values (`jiff`) |
| `tzdb-bundled` | yes | implies `date`; compiles the whole IANA tz database in (about 90 KB gzip in wasm). Without it only `UTC`, offsets and abbreviations resolve until the host calls `ext::core::date::set_tz_provider` |
| `encoding` | no | `convert_encoding`, charset handling at the render boundary, `BytesLoader` (`encoding_rs`) |
| `pcre-fancy` | no | `matches` runs on `fancy-regex` (full Unicode tables) instead of the in-house compact matcher. **Not additive**: it swaps the regex engine, so any crate in the dependency graph that enables it changes `matches` for every user of `twig-rs` in that build |
| `embed` | no | `templates!`, `embed_templates!`, `template!` (`twig_rs::embed`, pulls in the `twig-embed` proc-macro crate); not for wasm builds |

With a gated feature off the metadata stays registered, and using the filter or function fails with
`filter "date" requires the "date" Cargo feature of twig-rs` (likewise `date_modify`, `date()` and
`convert_encoding`/`encoding`). Opt in with e.g. `twig-rs = { version = "...", features = ["encoding"] }`;
opt out of the defaults with `default-features = false`.

The crate also builds for `wasm32-unknown-unknown` (checked in CI). It is not published to
crates.io or npm.
