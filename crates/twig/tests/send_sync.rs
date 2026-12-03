//! Compile-time guarantee that the engine can be shared across threads.
use twig_rs::{Environment, Value};
fn assert_send_sync<T: Send + Sync>() {}
#[test]
fn environment_and_values_are_thread_safe() {
    assert_send_sync::<Environment>();
    assert_send_sync::<Value>();
    assert_send_sync::<twig_rs::env::CacheLimit>();
    assert_send_sync::<twig_rs::env::CacheStats>();
    // a bounded environment is the same type, but make the cache's own state explicit
    let env = Environment::with_options(twig_rs::env::EnvironmentOptions {
        template_cache_limit: Some(twig_rs::env::CacheLimit::mib(1)),
        ..Default::default()
    });
    std::thread::scope(|s| {
        s.spawn(|| env.cache_stats());
    });
}
