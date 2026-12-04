//! `TemplateDir` (the loader behind `templates!`) with a bounded template cache.
#![cfg(feature = "embed")]

use twig_rs::embed::TemplateDir;
use twig_rs::env::{CacheLimit, EnvironmentOptions};
use twig_rs::{Array, Environment};

static T: &[(&str, &str)] = &[("a.twig", "A{% include 'b.twig' %}"), ("b.twig", "B")];

fn env(dir: TemplateDir, limit: CacheLimit) -> Environment {
    let mut env = Environment::with_options(EnvironmentOptions {
        template_cache_limit: Some(limit),
        ..EnvironmentOptions::default()
    });
    env.set_loader(dir);
    env
}

#[test]
fn embedded_variant() {
    for limit in [CacheLimit::bytes(1), CacheLimit::mib(1)] {
        let env = env(TemplateDir::embedded(T), limit);
        for _ in 0..3 {
            assert_eq!(env.render("a.twig", Array::new()).unwrap(), "AB");
        }
    }
}

#[test]
fn disk_variant() {
    let dir = TemplateDir::disk(env!("CARGO_MANIFEST_DIR"), "tests/cache_templates");
    let env = env(dir, CacheLimit::mib(1));
    for _ in 0..3 {
        assert_eq!(env.render("a.twig", Array::new()).unwrap(), "disk-a");
    }
    assert_eq!(env.cache_stats().entries, 1);
}
