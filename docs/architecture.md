# Architecture

How the workspace is split and how one `render` call flows through the engine.
Read this before changing the engine; the public surface is in [api.md](api.md),
conventions in [conventions.md](conventions.md).

## 1. Crates

```mermaid
flowchart LR
    core["twig-rs core: crates/twig"]
    embed["twig-embed: proc macros"]
    wasm["twig-wasm: wasm bindings"]
    conf["twig-conformance: fixture runner"]
    embedtests["twig-embed-tests"]
    tzpack["twig-tzpack: tz data pack"]
    enc["twig-encoding: WHATWG charset conversion"]
    xtask["xtask: workspace tooling"]
    bench["bench/rust-bench"]
    npm["packages/twig-wasm: npm wrapper"]
    core -. "features derive, embed" .-> embed
    core --> wasm
    core --> conf
    core --> embedtests
    core --> bench
    wasm -. "feature conformance" .-> conf
    wasm --> npm
    tzpack -. "tzdata.bin" .-> npm
    enc -. "charset conversion" .-> core
    xtask --> core
    xtask --> conf
    xtask --> wasm

```
| Crate | Path | Role | Depends on |
| --- | --- | --- | --- |
| `twig-rs` | `crates/twig` | the engine: lexer, parser, AST, interpreter, loaders, extensions | no external third-party dependencies, including with default or all features |
| `twig-embed` | `crates/twig-embed` | proc macros: `#[derive(ToValue)]`, `#[derive(Template)`, `templates!`, `embed_templates!`, `template!`; std `proc_macro` only (no `syn`/`quote`) | nothing |
| `twig-wasm` | `crates/twig-wasm` | Rust side of wasm build (`Engine` class); npm wrapper adds ESM loader, `TwigError`, `renderAsync` | wasm bindings and `twig-rs` without defaults |
| `twig-conformance` | `crates/twig-conformance` | upstream `.test` fixtures and golden files; ratchet in `conformance/status.toml` ([parity.md](parity.md)) | `twig-rs` and test/tool dependencies |
| `twig-embed-tests` | `crates/twig-embed-tests` | tests for the macros | `twig-rs` with `embed` |
| `twig-tzpack` | `crates/twig-tzpack` | builds timezone pack shipped next to default wasm build | timezone data tooling |
| `twig-encoding` | `crates/twig-encoding` | WHATWG charset conversion, including `convert_encoding` | charset implementation dependencies isolated from `twig-rs` |
| `xtask` | `xtask` | workspace checks and maintenance commands | tooling dependencies only |
| `bench/rust-bench` | `bench/rust-bench` | benchmark binary (own workspace) ([benchmarks.md](benchmarks.md)) | benchmark-only dependencies |

`twig-rs` has zero external third-party dependencies in both its default and `--all-features` builds. Hashing and the ordered map are in-house ([hashing.md](hashing.md), [ordmap.md](ordmap.md)); optional derives use the dependency-free workspace `twig-embed` proc-macro crate.


## 2. Render pipeline

```mermaid
flowchart LR
    src["Source"] --> lex["lexer"]
    lex --> tok["TokenStream"]
    tok --> parse["parser"]
    parse --> ast["AST: Module"]
    ast --> esc["escape pass"]
    esc --> tpl["Template: cached"]
    tpl --> interp["interpreter"]
    ctx["context: Array"] --> interp
    interp --> out["String output"]
```

| Stage | Module (`crates/twig/src/`) | What it does |
| --- | --- | --- |
| Source | `source` | template name plus code |
| Lexer | `lexer`, `token` | `Lexer` and `LexerOptions` produce a `TokenStream`; operators come from the registered extensions |
| Parser | `parser` (`tags/` one file per core tag) | builds `Node`/`NodeKind` (one kind per PHP node class); runs `ast::visitors` while parsing (`CorrectnessNodeVisitor`); collects deprecations |
| AST | `ast` (feature `unstable-ast` makes it public) | node tree, visitors, `ast::dump` |
| Escape pass | `runtime/escape_pass.rs` | port of Twig's `EscaperNodeVisitor`: inserts `escape` into prints that are not statically safe |
| Lowering | `runtime/interp/lower.rs` | per-node data derived on first visit and cached on the node: constants, interned variable keys, resolved callables |
| Interpreter | `runtime` (`interp/`) | tree walk; blocks, macros, `include`, `embed`, loops; calls natives with `Params` |
| Escaper | `escaper` | `escape_html`, `escape_js`, `escape_css`, `escape_url`, `escape_html_attr`, `EscaperRuntime` |
| Output | `runtime/api.rs` | `render` returns `String`; WHATWG charset conversion and `render_bytes` are provided by the separate `twig-encoding` crate |

There is no PHP code generation: the interpreter walks the AST directly.

## 3. One `Environment::render` call

```mermaid
sequenceDiagram
    participant H as Host
    participant E as Environment
    participant C as Template cache
    participant L as Loader
    participant I as Interpreter
    H->>E: render name, context
    E->>C: get_or_load name
    alt cache hit
        C-->>E: Arc Template
    else miss
        C->>L: source name
        L-->>C: Source
        C->>E: compile Source
        E-->>C: Arc Template
    end
    E->>I: run Template with context
    I-->>H: String
```

| Fact | Detail |
| --- | --- |
| Compile | `Environment::compile`: parse, enum-call check, escape pass, `render_sandboxed` finalisation, embedded-template collection |
| Cache | by template name; unbounded by default, optional byte limit (`CacheLimit`, [template-cache.md](template-cache.md)) |
| `auto_reload` | a cache hit is checked with `Loader::is_fresh` and reloaded when stale |
| Errors | not cached; one `Error` with an `ErrorKind` and the `Source` |
| Sharing | `Environment` is `Send + Sync`; one instance can serve many threads ([parallelism.md](parallelism.md)) |

## 4. Loaders

```mermaid
flowchart LR
    env["Environment"] --> chain["ChainLoader"]
    chain --> arr["ArrayLoader"]
    chain --> fs["FilesystemLoader"]
    chain --> emb["EmbeddedLoader"]
    chain --> bytes["BytesLoader: feature encoding"]
    chain --> custom["your Loader"]
```

| Loader | Source of templates |
| --- | --- |
| `ArrayLoader` | in-memory map |
| `FilesystemLoader` | directories with namespaces, Twig 3.31 name normalisation, climbing out of the roots is a `LoaderError` |
| `ChainLoader` | first loader that knows the name wins |
| `EmbeddedLoader` | static `(name, code)` table compiled into the binary (`templates!`, [embedding.md](embedding.md)) |
| `BytesLoader` | available through the separate `twig-encoding` crate for non-UTF-8 templates |
| custom | implement `loader::Loader`: `source`, `exists`; optional `cache_key`, `is_fresh` ([loaders.md](loaders.md)) |

## 5. Environment, options, features

| Piece | Where | Notes |
| --- | --- | --- |
| `Environment::new()` / `builder()` | `env/environment.rs`, `env/builder.rs` | builder chains options, template directories and a loader |
| `EnvironmentOptions` | `env` | `Autoescape`, `charset`, `strict_variables`, `auto_reload`, `relative_template_names` ([relative-names.md](relative-names.md)) |
| `Limits` | `env/limits.rs` | resource limits turn hostile templates into `Syntax`/`Runtime` errors |
| `Clock`, `Rng` | `env` | injectable time and randomness |
| Cargo features | `crates/twig/Cargo.toml` | default: `unstable-ast`, `date`; opt-in: `derive`, `embed` (implies `derive`); charset conversion lives in `twig-encoding` ([api.md](api.md#feature-flags)) |
| `sync::MaybeSendSync` | `sync.rs` | `Send + Sync` except on single-threaded wasm |

## 6. Extension points

```mermaid
flowchart LR
    ext["Extension trait"] --> f["filters, functions, tests"]
    ext --> tags["token parsers: tags"]
    ext --> ops["operators, node visitors"]
    ext --> glob["globals"]
    f --> nat["Natives: Rust bodies with Params"]
    obj["Object trait"] --> acc["Access: property, method, iteration"]
    acc --> pol["sandbox SecurityPolicy"]
```

| Point | Trait or type | Registered with |
| --- | --- | --- |
| Filter, function, test | `Filter`/`Function`/`Test` metadata plus `Natives` body | `Extension::register_natives`, or `add_filter` and `natives_mut()` |
| Tag | `parser::tags::TokenParser` | `Extension::token_parsers`, `add_token_parser` |
| Operators, node visitors | `Extension` | `add_extension` |
| Globals | `Extension::globals`, `Environment::add_global` | the latter wins on a clash |
| Host data | `value::Object` | passed as a `Value`; every access goes through `Access` |
| Fallbacks | `register_undefined_{filter,function,test,token_parser}_callback` | dynamic names |

Built-in extensions (`ext`): `CoreExtension`, `EscaperExtension`, `SandboxExtension`,
`SandboxBridgeExtension`, `DebugExtension`, `StringLoaderExtension`.

## 7. Sandbox

| Part | Module | Role |
| --- | --- | --- |
| `SecurityPolicy` | `sandbox/policy.rs` | allow-lists for tags, filters, functions, methods, properties |
| `Usage` | `sandbox/usage.rs` | port of `SandboxNodeVisitor`: first line each tag, filter, function and test is used on |
| Enforcement | `runtime/interp/sandbox.rs` | on for every template (global mode) or inside `{% sandbox %}` / a sandboxed render |
| `Sandbox` | `sandbox/dedicated.rs` | a dedicated environment for `render_sandboxed()` |

## 8. WebAssembly path

```mermaid
flowchart LR
    js["JS or TS caller"] --> pkg["packages/twig-wasm: ESM wrapper"]
    pkg --> eng["Engine: crates/twig-wasm"]
    eng --> core["twig-rs core"]
    pkg -. "callbacks, Proxy objects" .-> eng
    tz["tzdata.bin"] -. "host timezone data" .-> core
```

| Fact | Detail |
| --- | --- |
| Build | `tools/wasm-build.sh`: profile `wasm` (opt-level z, fat LTO, `panic = "abort"`), then `wasm-bindgen` and `wasm-opt` |
| Variants | `default`, `minimal`, `full`, `sync` ([wasm-size.md](wasm-size.md)) |
| Regex | `matches` uses the in-house compact matcher in every wasm build |
| Host values | JS objects become lazy proxies implementing `Object` |
| Threads | single-threaded: `MaybeSendSync` is empty so JS handles need no `unsafe` |
| Not exposed | the sandbox API |

## 9. Verification

| What | How |
| --- | --- |
| Upstream behaviour | 488 upstream fixtures plus checked-in PHP-Twig golden files ([parity.md](parity.md)) |
| Unit tests | `cargo test --workspace`, no PHP needed |
| Size rule | `cargo xtask check-file-size`: Rust files under 500 lines |
| Performance | `bench/` ([benchmark-matrix.md](benchmark-matrix.md), [performance.md](performance.md)) |
