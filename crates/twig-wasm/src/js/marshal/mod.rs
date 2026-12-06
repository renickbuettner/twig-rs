//! Values crossing the boundary. JS to Twig ([`to_value`]): integers within +-2^53 become `Int`,
//! other numbers `Float`; `Map` keeps insertion order (plain objects put integer-like keys first,
//! unlike PHP); functions and other objects become lazy proxies ([`JsObject`](super::proxy::JsObject)).
//! Twig to JS ([`to_js`]) is the inverse.

mod to_js;
mod to_value;

pub use to_js::{set_markup_factory, to_js};
pub use to_value::{to_array, to_value};

/// Nesting depth at which a conversion gives up (cyclic data, or hostile depth).
pub const MAX_DEPTH: usize = 64;

/// Integers up to this magnitude are exactly representable as JS numbers.
pub const MAX_SAFE: f64 = 9_007_199_254_740_992.0;
