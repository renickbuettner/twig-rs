# Examples

Runnable use cases; each directory has its own README with run commands and expected output.
The JavaScript examples import `twig-wasm` from this repository and need the wasm build
(`cd packages/twig-wasm && npm run build`).

```mermaid
flowchart LR
    core["twig-rs"] --> cli["rust-cli"]
    core --> http["rust-http"]
    core --> cl["complex-layout: benchmark"]
    wasm["twig-wasm"] --> node["node"]
    wasm --> browser["browser"]
    wasm --> react["twig-react"]
    react --> app["react-app"]
```

## Which example for which use case

| Use case | Example | Run |
| --- | --- | --- |
| Render templates from a Rust program or CLI | [`rust-cli`](../examples/rust-cli) | `cargo run`, `cargo test` |
| Serve pages from a Rust server, one engine shared across threads | [`rust-http`](../examples/rust-http) | `cargo run`, `cargo test` |
| Render on a Node server or in a script | [`node`](../examples/node) | `node basic.mjs`, `npm test` |
| Render client-side in a plain page, no bundler | [`browser`](../examples/browser) | `node serve.mjs` |
| Render Twig output inside a React app | [`react-app`](../examples/react-app), [`packages/twig-react`](../packages/twig-react) | `npm run dev` |
| Benchmark with a realistic template set | [`complex-layout`](../examples/complex-layout) | see its README |

## What each one shows

| Example | Shows |
| --- | --- |
| `rust-cli` | `FilesystemLoader`; inheritance, a macro and an include; context from a `#[derive(ToValue, Template)]` struct (feature `derive`), the same page via `context!`; a test that parses every template |
| `rust-http` | framework-free server on `std::net`; one `Environment` in an `Arc` shared by worker threads; `GET /` rendered from a template |
| `node` | directory loader, `addTemplates`, autoescape, `TwigError` with line numbers, a `node:http` server |
| `browser` | static page, no build step; templates fetched into `addTemplates`; form input rendered into `innerHTML` safely (autoescape) |
| `twig-react` | `<TwigTemplate>`, `TwigProvider`, `useTwig`; sync and async builds, fallback, `onError` |
| `react-app` | minimal Vite + React page using `twig-react` |
| `complex-layout` | the large layout used by the benchmarks |

## CI-runnable checks

| Where | Command |
| --- | --- |
| `examples/rust-cli` | `cargo test --manifest-path examples/rust-cli/Cargo.toml` |
| `examples/rust-http` | `cargo test --manifest-path examples/rust-http/Cargo.toml` |
| `examples/node`, `packages/twig-react` | `npm test` |
| `examples/react-app` | `npm install && npm run build` |

## Browser check for `obfuscate_script`

`cargo run -p twig-rs --example obfuscate_pages -- <dir>` writes pages whose anchors say what the script of `ObfuscateMode::Script` must make of them. `bench/wasm-runtimes/obfuscate.mjs` opens them in real browsers and checks the restored links, the scheme policy against hand-written payloads, both `readyState` paths, a `script-src` nonce policy and malformed payloads. It is a local check, not a CI job.

| Run | Command |
| --- | --- |
| All four browsers, none installed on the host (Playwright image for Chromium, Firefox and WebKit; `localhost/twig-bench-ladybird` for Ladybird) | `bench/wasm-runtimes/obfuscate-podman.sh` |
| One browser from the host's Playwright cache, or Ladybird | `node bench/wasm-runtimes/obfuscate.mjs chromium` (`firefox`, `webkit`, `ladybird`, `all`) |

Last run (2026-12-10): Chromium 156.0, Firefox 157.0, WebKit 27.2 and Ladybird 2026.50.0 pass all six checks. Ladybird enforces the nonce policy; it gives no console access over WebDriver, so "no errors" rests on the page's own `error` listener there.
