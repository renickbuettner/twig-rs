//! WebAssembly bindings for twig-rs.
//!
//! Everything that touches JavaScript lives behind `cfg(target_arch = "wasm32")`; the rest
//! (dependency analysis, error mapping, option parsing helpers) is plain Rust that is unit
//! tested natively. The npm wrapper in `packages/twig-wasm` adds the ESM loader, `TwigError`,
//! `renderAsync` and the TypeScript types on top of the `Engine` class exported here.
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]
// JS handles are `!Send`; on single-threaded wasm `MaybeSendSync` is empty, so `Arc` is fine.
#![cfg_attr(target_arch = "wasm32", allow(clippy::arc_with_non_send_sync))]

pub mod deps;
pub mod error;

#[cfg(target_arch = "wasm32")]
mod js;

#[cfg(target_arch = "wasm32")]
pub use js::Engine;
