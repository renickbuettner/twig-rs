# Examples

Copy-pasteable use cases. Each directory has its own README with run commands and expected output.
The JavaScript examples import `twig-wasm` from this repository; they need the wasm build
(`cd packages/twig-wasm && npm run build`).

* [`examples/rust-cli`](../examples/rust-cli): a Rust program that loads templates from a directory with
  `FilesystemLoader` and renders inheritance, a macro and an include with a context built in Rust: a struct with `#[derive(ToValue, Template)]` (feature `derive`), the same page via `context!`, and a test that parses every template. `cargo run`, `cargo test`.
* [`examples/rust-http`](../examples/rust-http): a framework-free HTTP server on `std::net`; one `Environment`
  in an `Arc` shared by worker threads, `GET /` rendered from a template.
* [`examples/node`](../examples/node): Node ESM scripts with `twig-wasm`: directory loader, `addTemplates`,
  autoescape, `TwigError` with line numbers, and a `node:http` server.
* [`examples/browser`](../examples/browser): a static page without a build step; templates are fetched into
  `addTemplates`, form input is rendered and inserted into `innerHTML` safely (autoescape). Served by `node serve.mjs`.
* [`packages/twig-react`](../packages/twig-react): `<TwigTemplate>`, `TwigProvider` and `useTwig` for React
  (sync and async builds, fallback, `onError`).
* [`examples/react-app`](../examples/react-app): a minimal Vite + React page using `twig-react`.
* [`examples/complex-layout`](../examples/complex-layout): the large layout used by the benchmarks.

| Use case | Example |
| --- | --- |
| Render templates from a Rust program or CLI | `rust-cli` |
| Serve rendered pages from a Rust server, share one engine across threads | `rust-http` |
| Render on a Node server or in a script | `node` |
| Render client-side in a plain page, no bundler | `browser` |
| Render Twig output inside a React app | `react-app`, `packages/twig-react` |
| Benchmark with a realistic template set | `complex-layout` |

CI-runnable checks: `cargo test --manifest-path examples/rust-cli/Cargo.toml`,
`cargo test --manifest-path examples/rust-http/Cargo.toml`, `npm test` in `examples/node` and
`packages/twig-react`, `npm install && npm run build` in `examples/react-app`.
