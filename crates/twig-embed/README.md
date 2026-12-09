# twig-embed

`twig-embed` is the dependency-free procedural-macro crate used by [`twig-rs`](https://github.com/renickbuettner/twig-rs). It provides `embed_dir!`, `#[derive(ToValue)]`, and `#[derive(Template)]`; most applications should depend on `twig-rs` and enable its `derive` and/or `embed` feature instead of depending on this implementation crate directly.

`embed_dir!` reads a crate-relative directory at compile time, selects its `.twig` files, sorts them by name, and expands to a table using `include_str!`. The derive macros build template contexts and render methods for structs. This crate uses only the standard library and `proc_macro`.

Directory additions need a Cargo rebuild trigger; see the [embedding guide](https://github.com/renickbuettner/twig-rs/blob/main/docs/embedding.md). Derive syntax and behavior are described in the [derive guide](https://github.com/renickbuettner/twig-rs/blob/main/docs/derive.md).

The workspace is pre-release and this crate remains `publish = false`. See the [MIT license](https://github.com/renickbuettner/twig-rs/blob/main/crates/twig-embed/LICENSE-MIT) and [third-party notices](https://github.com/renickbuettner/twig-rs/blob/main/crates/twig-embed/THIRD_PARTY_NOTICES.md).
