//! Compile-time guarantee that the engine can be shared across threads.
use twig_rs::{Environment, Value};
fn assert_send_sync<T: Send + Sync>() {}
#[test]
fn environment_and_values_are_thread_safe() {
    assert_send_sync::<Environment>();
    assert_send_sync::<Value>();
}
