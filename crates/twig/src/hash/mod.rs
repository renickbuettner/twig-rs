//! In-house hash functions, so that the engine crate has no third-party runtime dependency.
//!
//! - [`FoldState`]: the hasher behind `Array` (`value::ordmap`), a folded-multiply hasher.
//! - [`xxh3`]: scalar XXH3 (64 and 128 bit, unseeded) for the `createTemplate` name and the embedded
//!   loader cache key; the output must match PHP's `xxh128` bit for bit.
//!
//! See `docs/hashing.md` for the design, the licence notes and the performance gate.

mod fold;
pub(crate) mod xxh3;

pub(crate) use fold::FoldState;

#[cfg(test)]
mod fold_probe_tests;
#[cfg(test)]
mod fold_tests;
