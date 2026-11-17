//! Calibrates the template cache's size estimate (`CacheStats::approx_bytes`) against the heap
//! actually allocated by parsing templates, measured with a counting `#[global_allocator]`.
//! Its own test binary with a single test, so nothing else allocates concurrently.
//! The measured numbers are documented in `docs/template-cache.md`.

use std::alloc::{GlobalAlloc, Layout, System};
use std::path::Path;
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};
use twig_rs::env::{CacheLimit, EnvironmentOptions};
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, Value};

struct Counting;
static LIVE: AtomicIsize = AtomicIsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        LIVE.fetch_add(l.size() as isize, Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size() as isize, Relaxed);
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        LIVE.fetch_add(n as isize - l.size() as isize, Relaxed);
        unsafe { System.realloc(p, l, n) }
    }
}

#[global_allocator]
static A: Counting = Counting;

fn collect(dir: &Path, prefix: &str, out: &mut Vec<(String, String)>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = format!("{prefix}{}", e.file_name().to_string_lossy());
        if e.path().is_dir() {
            collect(&e.path(), &format!("{name}/"), out);
        } else {
            out.push((name, std::fs::read_to_string(e.path()).unwrap()));
        }
    }
}

/// (estimate, measured heap, source bytes) of compiling `templates` into a fresh cache.
fn measure(templates: Vec<(String, String)>, render: bool) -> (usize, usize, usize) {
    let names: Vec<String> = templates.iter().map(|(n, _)| n.clone()).collect();
    let source: usize = templates.iter().map(|(_, c)| c.len()).sum();
    let mut env = Environment::with_options(EnvironmentOptions {
        template_cache_limit: Some(CacheLimit::mib(512)),
        ..EnvironmentOptions::default()
    });
    env.set_loader(ArrayLoader::with_templates(templates));
    for n in &names {
        env.load(n).unwrap(); // warm every lazily initialised global before measuring
    }
    env.clear_cache();
    let before = LIVE.load(Relaxed);
    for n in &names {
        env.load(n).unwrap();
    }
    if render {
        // The first render fills lazily lowered node data that the estimate does not cover.
        let mut ctx = Array::new();
        ctx.insert_str("name", Value::from("x"));
        for n in &names {
            drop(env.render(n, &ctx).unwrap());
        }
    }
    let measured = (LIVE.load(Relaxed) - before) as usize;
    (env.cache_stats().approx_bytes, measured, source)
}

fn text_heavy() -> Vec<(String, String)> {
    (0..20)
        .map(|i| {
            let para = format!(
                "<p class=\"lead\">Paragraph {i} of plain text with {{{{ name }}}} here.</p>\n"
            );
            (format!("text{i}.twig"), para.repeat(400))
        })
        .collect()
}

fn expression_heavy() -> Vec<(String, String)> {
    (0..20)
        .map(|i| {
            let row = "{% if a.b[1] > 2 and c|length < 5 %}{{ (x ~ 'y')|upper|default('z') }}{% else %}{% set v = [1, 2, {k: 3}] %}{% endif %}\n";
            (format!("expr{i}.twig"), row.repeat(150))
        })
        .collect()
}

#[test]
fn estimate_tracks_the_measured_heap() {
    let mut complex = Vec::new();
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/complex-layout/templates");
    collect(&root, "", &mut complex);
    assert!(complex.len() >= 13);
    let mut all_est = 0;
    let mut all_real = 0;
    for (label, set, render) in [
        ("complex-layout (parsed)", complex, false),
        ("text-heavy (parsed)", text_heavy(), false),
        ("expression-heavy (parsed)", expression_heavy(), false),
        ("text-heavy (parsed + rendered once)", text_heavy(), true),
        (
            "expression-heavy (parsed + rendered once)",
            expression_heavy(),
            true,
        ),
    ] {
        let (est, real, src) = measure(set, render);
        let ratio = est as f64 / real as f64;
        eprintln!("{label}: source {src} B, measured {real} B, estimate {est} B, ratio {ratio:.2}");
        // Rendered rows may exceed the parsed estimate: widen the lower bound for them.
        let low = if render { 0.4 } else { 0.6 };
        assert!((low..=1.6).contains(&ratio), "{label}: ratio {ratio:.2}");
        all_est += est;
        all_real += real;
    }
    eprintln!("total: measured {all_real} B, estimate {all_est} B");
}
