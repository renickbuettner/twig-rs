# twig-encoding

`twig-encoding` is the optional WHATWG character-encoding extension for [`twig-rs`](https://github.com/renickbuettner/twig-rs). It uses [`encoding_rs`](https://github.com/hsivonen/encoding_rs) and provides the `convert_encoding` filter plus the codec used by the engine's byte-oriented template and rendering APIs.

```rust
use twig_encoding::{codec, EncodingExtension};

env.add_extension(EncodingExtension::new())?;
let loader = BytesLoader::new("GBK").with_codec(codec());
```

`EncodingExtension::new()` provides its charset codec to that environment and registers `convert_encoding`. `codec()` returns a separate codec handle for `BytesLoader::with_codec`. The filter returns `false` for unknown labels or text that cannot be represented in the target encoding. `lookup_encoding` and `encode_text` are also available for host-side conversion.

The engine works with UTF-8 text internally; use `BytesLoader` and `Environment::render_bytes` for encoded input and output. See the [charset example](https://github.com/renickbuettner/twig-rs/blob/main/crates/twig-encoding/examples/charsets.rs) and [API documentation](https://github.com/renickbuettner/twig-rs/tree/main/docs).

The workspace is pre-release and this crate remains `publish = false`. See the [MIT license](https://github.com/renickbuettner/twig-rs/blob/main/crates/twig-encoding/LICENSE-MIT) and [third-party notices](https://github.com/renickbuettner/twig-rs/blob/main/crates/twig-encoding/THIRD_PARTY_NOTICES.md).
