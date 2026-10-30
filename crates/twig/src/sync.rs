//! `MaybeSendSync`: `Send + Sync` everywhere except single-threaded WebAssembly.
//!
//! Host callables (loaders, objects, natives, clock/rng hooks) are stored in `Arc<dyn ..>`
//! registries. Natively they must be `Send + Sync` so an [`Environment`](crate::Environment)
//! can be shared between threads. On `wasm32` without the `atomics` target feature there is
//! exactly one thread, and JS handles (`js_sys::Function`, `JsValue`) are not `Send`; the
//! bound is then empty, so no `unsafe impl Send` is needed in the glue crate.

/// `Send + Sync` off single-threaded wasm, no requirement on it.
#[cfg(not(all(target_arch = "wasm32", not(target_feature = "atomics"))))]
pub trait MaybeSendSync: Send + Sync {}

#[cfg(not(all(target_arch = "wasm32", not(target_feature = "atomics"))))]
impl<T: ?Sized + Send + Sync> MaybeSendSync for T {}

/// `Send + Sync` off single-threaded wasm, no requirement on it.
#[cfg(all(target_arch = "wasm32", not(target_feature = "atomics")))]
pub trait MaybeSendSync {}

#[cfg(all(target_arch = "wasm32", not(target_feature = "atomics")))]
impl<T: ?Sized> MaybeSendSync for T {}

#[cfg(test)]
mod tests {
    use super::MaybeSendSync;

    fn needs<T: MaybeSendSync>() {}

    #[test]
    fn plain_data_satisfies_the_bound() {
        needs::<String>();
        needs::<std::sync::Arc<Vec<u8>>>();
    }
}
