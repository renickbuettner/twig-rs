//! Values crossing the boundary (plan section 5, "Marshalling").
//!
//! JS to Twig ([`to_value`]): `null`/`undefined` are null; a `number` is an `Int` when it is
//! integer-valued within +-2^53, else a `Float`; a `bigint` is an `Int` (range-checked); arrays are
//! lists; `Map`s and plain objects are mappings in iteration order (JS orders integer-like object
//! keys first, which PHP does not: use a `Map` to avoid it); `Date` is a `DateTimeImmutable`;
//! `Markup` instances are safe strings; functions and every other object become lazy proxies
//! ([`JsObject`](super::proxy::JsObject)) that read properties and call methods on demand.
//!
//! Twig to JS ([`to_js`]): the inverse; mappings become plain objects.

mod to_js;
mod to_value;

pub use to_js::{set_markup_factory, to_js};
pub use to_value::{to_array, to_value};

/// Nesting depth at which a conversion gives up (cyclic data, or hostile depth).
pub const MAX_DEPTH: usize = 64;

/// Integers up to this magnitude are exactly representable as JS numbers.
pub const MAX_SAFE: f64 = 9_007_199_254_740_992.0;
