//! `auto_reload`: a changed template file is re-parsed on the next render.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use twig_rs::env::EnvironmentOptions;
use twig_rs::loader::{FilesystemLoader, Loader};
use twig_rs::{Array, Environment, Error, Source};

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("twig-reload-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

fn env(dir: &PathBuf, auto_reload: bool) -> Environment {
    let mut env = Environment::with_options(EnvironmentOptions {
        auto_reload,
        ..EnvironmentOptions::default()
    });
    env.set_loader(FilesystemLoader::from_dir(dir).expect("dir"));
    env
}

fn render(env: &Environment, name: &str) -> String {
    env.render(name, Array::new())
        .unwrap_or_else(|e| e.to_string())
}

#[test]
fn changed_file_is_reparsed_including_nested_includes() {
    let dir = temp_dir("fs");
    fs::write(dir.join("a.twig"), "A{% include 'b.twig' %}").expect("w");
    fs::write(dir.join("b.twig"), "b1").expect("w");
    let env = env(&dir, true);
    assert_eq!(render(&env, "a.twig"), "Ab1");
    // same size, later mtime
    std::thread::sleep(std::time::Duration::from_millis(30));
    fs::write(dir.join("b.twig"), "b2").expect("w");
    assert_eq!(render(&env, "a.twig"), "Ab2");
    fs::write(dir.join("a.twig"), "X{% include 'b.twig' %}!").expect("w");
    assert_eq!(render(&env, "a.twig"), "Xb2!");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn option_off_keeps_the_cached_template() {
    let dir = temp_dir("off");
    fs::write(dir.join("a.twig"), "one").expect("w");
    let env = env(&dir, false);
    assert_eq!(render(&env, "a.twig"), "one");
    fs::write(dir.join("a.twig"), "two-longer").expect("w");
    assert_eq!(render(&env, "a.twig"), "one");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn deleted_file_reports_the_loader_error() {
    let dir = temp_dir("del");
    fs::write(dir.join("a.twig"), "one").expect("w");
    let env = env(&dir, true);
    assert_eq!(render(&env, "a.twig"), "one");
    fs::remove_file(dir.join("a.twig")).expect("rm");
    assert!(render(&env, "a.twig").contains("a.twig"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_template_that_appears_later_is_found() {
    let dir = temp_dir("late");
    fs::write(
        dir.join("a.twig"),
        "A{% include 'late.twig' ignore missing %}{% include ['x.twig', 'y.twig'] ignore missing %}",
    )
    .expect("w");
    let env = env(&dir, true);
    assert!(render(&env, "late.twig").contains("Unable to find template"));
    assert!(!env.template_exists("late.twig"));
    assert_eq!(render(&env, "a.twig"), "A");
    fs::write(dir.join("late.twig"), "late").expect("w");
    fs::write(dir.join("y.twig"), "y").expect("w");
    assert!(env.template_exists("late.twig"));
    assert_eq!(render(&env, "late.twig"), "late");
    assert_eq!(render(&env, "a.twig"), "Alatey");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_file_in_an_earlier_directory_takes_over() {
    let dir = temp_dir("order");
    fs::create_dir_all(dir.join("theme")).expect("mkdir");
    fs::create_dir_all(dir.join("base")).expect("mkdir");
    fs::write(dir.join("base/a.twig"), "base").expect("w");
    let mut env = Environment::with_options(EnvironmentOptions {
        auto_reload: true,
        ..EnvironmentOptions::default()
    });
    env.set_loader(
        FilesystemLoader::new([dir.join("theme"), dir.join("base")], None).expect("dirs"),
    );
    assert_eq!(render(&env, "a.twig"), "base");
    fs::write(dir.join("theme/a.twig"), "theme").expect("w");
    assert_eq!(render(&env, "a.twig"), "theme");
    fs::remove_file(dir.join("theme/a.twig")).expect("rm");
    assert_eq!(render(&env, "a.twig"), "base");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn option_off_keeps_the_lookups_until_the_loader_is_cleared() {
    let dir = temp_dir("lookups-off");
    let loader = Arc::new(FilesystemLoader::from_dir(&dir).expect("dir"));
    let mut env = Environment::new();
    env.set_loader(loader.clone());
    assert!(render(&env, "late.twig").contains("Unable to find template"));
    fs::write(dir.join("late.twig"), "late").expect("w");
    assert!(render(&env, "late.twig").contains("Unable to find template"));
    assert!(!env.template_exists("late.twig"));
    loader.clear_cache();
    assert_eq!(render(&env, "late.twig"), "late");
    let _ = fs::remove_dir_all(&dir);
}

/// Counts `is_fresh` calls: at most one per template per render.
struct Counting {
    fresh_calls: Arc<AtomicUsize>,
}

impl Loader for Counting {
    fn source(&self, name: &str) -> Result<Source, Error> {
        match name {
            "main" => Ok(Source::new(
                "{% include 'part' %}{% include 'part' %}{% include 'part' %}",
                name,
            )),
            "part" => Ok(Source::new("p", name)),
            _ => Err(Error::loader("nope")),
        }
    }
    fn exists(&self, name: &str) -> bool {
        matches!(name, "main" | "part")
    }
    fn is_fresh(&self, _name: &str, _time: i64) -> Result<bool, Error> {
        self.fresh_calls.fetch_add(1, Ordering::SeqCst);
        Ok(true)
    }
}

#[test]
fn one_freshness_check_per_template_per_render() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut env = Environment::with_options(EnvironmentOptions {
        auto_reload: true,
        ..EnvironmentOptions::default()
    });
    env.set_loader(Counting {
        fresh_calls: calls.clone(),
    });
    assert_eq!(render(&env, "main"), "ppp");
    assert_eq!(
        calls.load(Ordering::SeqCst),
        0,
        "first render parses, no check"
    );
    assert_eq!(render(&env, "main"), "ppp");
    // main (top-level load) + part (once, although included three times)
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[test]
fn no_freshness_calls_when_off() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut env = Environment::new();
    env.set_loader(Counting {
        fresh_calls: calls.clone(),
    });
    render(&env, "main");
    render(&env, "main");
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}
