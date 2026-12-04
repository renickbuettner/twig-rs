//! The bounded template cache together with `auto_reload`, eviction and the shipped loaders.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use twig_rs::env::{CacheLimit, EnvironmentOptions};
use twig_rs::loader::{EmbeddedLoader, FilesystemLoader, Loader};
use twig_rs::{Array, Environment, Error, Source};

/// An in-memory loader whose templates can be edited; counts `source` and `is_fresh` calls.
#[derive(Default)]
struct Editable {
    codes: Mutex<HashMap<String, String>>,
    dirty: Mutex<HashSet<String>>,
    sources: AtomicUsize,
    fresh_checks: AtomicUsize,
}

impl Editable {
    fn set(&self, name: &str, code: &str) {
        self.codes
            .lock()
            .unwrap()
            .insert(name.to_owned(), code.to_owned());
        self.dirty.lock().unwrap().insert(name.to_owned());
    }
}

impl Loader for Editable {
    fn source(&self, name: &str) -> Result<Source, Error> {
        self.sources.fetch_add(1, SeqCst);
        self.dirty.lock().unwrap().remove(name);
        match self.codes.lock().unwrap().get(name) {
            Some(c) => Ok(Source::new(c.clone(), name)),
            None => Err(Error::loader(format!("no {name}"))),
        }
    }
    fn exists(&self, name: &str) -> bool {
        self.codes.lock().unwrap().contains_key(name)
    }
    fn is_fresh(&self, name: &str, _time: i64) -> Result<bool, Error> {
        self.fresh_checks.fetch_add(1, SeqCst);
        Ok(!self.dirty.lock().unwrap().contains(name))
    }
}

fn env_with(loader: &Arc<Editable>, limit: Option<CacheLimit>, auto_reload: bool) -> Environment {
    let mut env = Environment::with_options(EnvironmentOptions {
        template_cache_limit: limit,
        auto_reload,
        ..EnvironmentOptions::default()
    });
    env.set_loader(loader.clone());
    env
}

fn render(env: &Environment, name: &str) -> String {
    env.render(name, Array::new()).unwrap()
}

#[test]
fn stale_hit_is_dropped_and_recompiled() {
    let loader = Arc::new(Editable::default());
    loader.set("a", "v1");
    let env = env_with(&loader, Some(CacheLimit::mib(1)), true);
    assert_eq!(render(&env, "a"), "v1");
    assert_eq!(render(&env, "a"), "v1");
    assert_eq!(loader.sources.load(SeqCst), 1);
    loader.set("a", "v2");
    assert_eq!(render(&env, "a"), "v2");
    assert_eq!(render(&env, "a"), "v2");
    assert_eq!(loader.sources.load(SeqCst), 2);
    let s = env.cache_stats();
    assert_eq!((s.entries, s.misses, s.evictions), (1, 2, 0));
    assert_eq!(s.hits, 2);
}

#[test]
fn without_auto_reload_edits_are_not_seen_and_nothing_is_checked() {
    let loader = Arc::new(Editable::default());
    loader.set("a", "v1");
    let env = env_with(&loader, Some(CacheLimit::mib(1)), false);
    assert_eq!(render(&env, "a"), "v1");
    loader.set("a", "v2");
    assert_eq!(render(&env, "a"), "v1");
    assert_eq!(loader.fresh_checks.load(SeqCst), 0);
}

#[test]
fn eviction_and_reload_work_together() {
    let loader = Arc::new(Editable::default());
    loader.set("a", "A1");
    loader.set("b", "B1");
    // Learn the cost of one template, then allow roughly one and a half.
    let probe = env_with(&loader, Some(CacheLimit::mib(1)), true);
    render(&probe, "a");
    let unit = probe.cache_stats().approx_bytes;
    let env = env_with(&loader, Some(CacheLimit::bytes(unit + unit / 2)), true);
    let base = loader.sources.load(SeqCst);

    assert_eq!(render(&env, "a"), "A1"); // source #1
    assert_eq!(render(&env, "b"), "B1"); // source #2, evicts a
    assert_eq!(env.cache_stats().entries, 1);
    loader.set("b", "B2");
    assert_eq!(render(&env, "b"), "B2"); // stale hit: source #3
    assert_eq!(render(&env, "a"), "A1"); // evicted earlier: source #4, evicts b
    loader.set("a", "A2");
    assert_eq!(render(&env, "a"), "A2"); // stale hit: source #5
    assert_eq!(loader.sources.load(SeqCst) - base, 5);
    let s = env.cache_stats();
    assert_eq!(s.entries, 1);
    assert!(s.evictions >= 2, "{s:?}");
    assert!(s.approx_bytes <= unit + unit / 2);
}

#[test]
fn concurrent_stale_hits_recompile_once() {
    let loader = Arc::new(Editable::default());
    loader.set("a", "v1");
    let env = env_with(&loader, Some(CacheLimit::mib(1)), true);
    assert_eq!(render(&env, "a"), "v1");
    loader.set("a", "v2");
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| assert_eq!(render(&env, "a"), "v2"));
        }
    });
    // one initial load, one reload (a thread racing the reload may add at most a few more, but
    // never one per thread once the stale entry is gone)
    assert!(
        loader.sources.load(SeqCst) <= 3,
        "{}",
        loader.sources.load(SeqCst)
    );
}

#[test]
fn edited_file_is_seen_through_a_bounded_cache() {
    let dir = std::env::temp_dir().join(format!("twig-cache-reload-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("a.twig"), "A{% include 'b.twig' %}").unwrap();
    fs::write(dir.join("b.twig"), "b1").unwrap();
    let mut env = Environment::with_options(EnvironmentOptions {
        template_cache_limit: Some(CacheLimit::mib(1)),
        auto_reload: true,
        ..EnvironmentOptions::default()
    });
    env.set_loader(FilesystemLoader::from_dir(&dir).unwrap());
    assert_eq!(render(&env, "a.twig"), "Ab1");
    std::thread::sleep(std::time::Duration::from_millis(30));
    fs::write(dir.join("b.twig"), "b2").unwrap();
    assert_eq!(render(&env, "a.twig"), "Ab2");
    fs::write(dir.join("a.twig"), "X{% include 'b.twig' %}!").unwrap();
    assert_eq!(render(&env, "a.twig"), "Xb2!");
    let _ = fs::remove_dir_all(&dir);
}

static TABLE: &[(&str, &str)] = &[
    ("base.twig", "[{% block b %}base{% endblock %}]"),
    (
        "page.twig",
        "{% extends 'base.twig' %}{% block b %}page {{ parent() }}{% endblock %}",
    ),
];

#[test]
fn embedded_loader_works_with_a_tiny_and_a_large_budget() {
    for limit in [
        CacheLimit::bytes(1),
        CacheLimit::bytes(9000),
        CacheLimit::mib(1),
    ] {
        let mut env = Environment::with_options(EnvironmentOptions {
            template_cache_limit: Some(limit),
            auto_reload: true,
            ..EnvironmentOptions::default()
        });
        env.set_loader(EmbeddedLoader::new(TABLE));
        for _ in 0..3 {
            assert_eq!(render(&env, "page.twig"), "[page base]");
        }
    }
}
