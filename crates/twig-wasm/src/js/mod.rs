//! The JavaScript-facing half of the crate (wasm32 only).

mod callbacks;
#[cfg(feature = "conformance")]
mod conformance;
mod engine;
mod hooks;
mod loader;
mod marshal;
mod options;
mod proxy;
mod throw;

pub use engine::Engine;

use wasm_bindgen::prelude::*;

/// Registers the JS constructor behind `markup()` values: `(content, strategies) => Markup`.
/// Without it, safe strings reach callbacks as plain strings.
#[wasm_bindgen(js_name = registerMarkup)]
pub fn register_markup(factory: js_sys::Function) {
    marshal::set_markup_factory(factory);
}

#[wasm_bindgen(start)]
fn start() {
    #[cfg(feature = "panic-hook")]
    console_error_panic_hook::set_once();
}
