//! `rust-bench`: renders and benchmarks the complex-layout example with twig-rs.
//! gen-fixtures [OUTDIR] (default: examples/complex-layout/data)
//! render --templates DIR --data FILE [--entry NAME]
//! map    --size N --op hit|miss|push|iterate|clone|shift-remove|build
//! bench  --templates DIR --data FILE --mode cold|warm|warm-load [--entry NAME] [--iters N] [--warmup N]
//! compare [--features compare]: compare twig-rs, minijinja, and tera workloads.
//! File reading and JSON -> `Value` conversion happen before the clock starts.

#[cfg(feature = "alloc-count")]
mod counting {
    //! Counts heap allocations (feature `alloc-count`): `--mode warm` prints allocations per render.
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicUsize, Ordering};
    pub static ALLOCS: AtomicUsize = AtomicUsize::new(0);
    pub static BYTES: AtomicUsize = AtomicUsize::new(0);
    pub struct Counting;
    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            BYTES.fetch_add(l.size(), Ordering::Relaxed);
            unsafe { System.alloc(l) }
        }
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            unsafe { System.dealloc(p, l) }
        }
        unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            BYTES.fetch_add(n, Ordering::Relaxed);
            unsafe { System.realloc(p, l, n) }
        }
    }
}
#[cfg(feature = "alloc-count")]
#[global_allocator]
static GLOBAL: counting::Counting = counting::Counting;

#[cfg(feature = "heap-track")]
#[global_allocator]
static GLOBAL_H: mem::track::Tracking = mem::track::Tracking;

#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL_MI: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[cfg(feature = "compare")]
mod compare;
mod data;
mod r#gen;
mod mapbench;
mod mem;
mod par;
#[cfg(feature = "prof")]
mod prof;
mod stats;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;
use twig_rs::env::EnvironmentOptions;
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment};

const DEFAULT_ENTRY: &str = "pages/articles.twig";

struct Args {
    templates: PathBuf,
    data: PathBuf,
    entry: String,
    mode: String,
    iters: usize,
    warmup: usize,
}

fn parse_args(raw: &[String]) -> Result<Args, String> {
    let mut m: BTreeMap<&str, &str> = BTreeMap::new();
    let mut it = raw.iter();
    while let Some(k) = it.next() {
        let key = k
            .strip_prefix("--")
            .ok_or(format!("unexpected argument {k}"))?;
        let v = it.next().ok_or(format!("missing value for {k}"))?;
        m.insert(key, v);
    }
    let get = |k: &str| m.get(k).copied();
    let num = |k: &str, d: usize| -> Result<usize, String> {
        get(k).map_or(Ok(d), |v| v.parse().map_err(|_| format!("bad --{k}")))
    };
    Ok(Args {
        templates: PathBuf::from(get("templates").ok_or("--templates required")?),
        data: PathBuf::from(get("data").ok_or("--data required")?),
        entry: get("entry").unwrap_or(DEFAULT_ENTRY).to_owned(),
        mode: get("mode").unwrap_or("warm").to_owned(),
        iters: num("iters", 30)?,
        warmup: num("warmup", 5)?,
    })
}

fn collect(dir: &Path, base: &Path, out: &mut Vec<(String, String)>) -> Result<(), String> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .collect();
    entries.sort_by_key(|e| e.path());
    for e in entries {
        let p = e.path();
        if p.is_dir() {
            collect(&p, base, out)?;
        } else if p.extension().is_some_and(|x| x == "twig") {
            let name = p
                .strip_prefix(base)
                .map_err(|e| e.to_string())?
                .to_string_lossy()
                .replace('\\', "/");
            let code = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            out.push((name, code));
        }
    }
    Ok(())
}

/// Default options, plus `TWIG_CACHE_LIMIT_BYTES=N` to bound the template cache
/// (see docs/template-cache.md).
pub fn env_options() -> EnvironmentOptions {
    let limit = std::env::var("TWIG_CACHE_LIMIT_BYTES")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .map(twig_rs::env::CacheLimit::bytes);
    EnvironmentOptions {
        template_cache_limit: limit,
        ..EnvironmentOptions::default()
    }
}

fn new_env(templates: &[(String, String)]) -> Environment {
    let mut env = Environment::with_options(env_options());
    env.set_loader(ArrayLoader::with_templates(templates.iter().cloned()));
    env
}

fn render_once(templates: &[(String, String)], entry: &str, ctx: &Array) -> Result<String, String> {
    let env = new_env(templates);
    env.render(entry, ctx).map_err(|e| e.to_string())
}

fn bench(args: &Args, templates: &[(String, String)], ctx: &Array) -> Result<String, String> {
    let total = args.warmup + args.iters;
    let mut samples: Vec<u64> = Vec::with_capacity(args.iters);
    let mut bytes = 0usize;
    let mut sink = 0usize; // keeps the optimiser honest
    match args.mode.as_str() {
        // Fresh Environment each iteration: parse + compile/lower + first render.
        "cold" => {
            for i in 0..total {
                let t = Instant::now();
                let out = render_once(templates, &args.entry, ctx)?;
                let ns = t.elapsed().as_nanos() as u64;
                bytes = out.len();
                sink ^= out.len();
                if i >= args.warmup {
                    samples.push(ns);
                }
            }
        }
        // Template already loaded (parsed, parents resolved): render only.
        "warm" => {
            let env = new_env(templates);
            let tpl = env.load(&args.entry).map_err(|e| e.to_string())?;
            for i in 0..total {
                #[cfg(feature = "alloc-count")]
                let before = counting::ALLOCS.load(std::sync::atomic::Ordering::Relaxed);
                #[cfg(feature = "prof")]
                if i == args.warmup {
                    prof::start();
                }
                let t = Instant::now();
                let out = tpl.render(ctx).map_err(|e| e.to_string())?;
                let ns = t.elapsed().as_nanos() as u64;
                #[cfg(feature = "alloc-count")]
                if i == total - 1 {
                    let n = counting::ALLOCS.load(std::sync::atomic::Ordering::Relaxed) - before;
                    eprintln!("allocations per render: {n}");
                }
                bytes = out.len();
                sink ^= out.len();
                if i >= args.warmup {
                    samples.push(ns);
                }
            }
        }
        // Per-request pattern with a warm environment: env.load(name) + render.
        "warm-load" => {
            let env = new_env(templates);
            env.load(&args.entry).map_err(|e| e.to_string())?;
            for i in 0..total {
                let t = Instant::now();
                let out = env.render(&args.entry, ctx).map_err(|e| e.to_string())?;
                let ns = t.elapsed().as_nanos() as u64;
                bytes = out.len();
                sink ^= out.len();
                if i >= args.warmup {
                    samples.push(ns);
                }
            }
        }
        m => return Err(format!("unknown --mode {m}")),
    }
    #[cfg(feature = "prof")]
    prof::finish();
    Ok(stats::to_json("rust", &args.mode, bytes, &samples, sink))
}

fn run() -> Result<(), String> {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let (cmd, rest) = raw
        .split_first()
        .ok_or("usage: rust-bench gen-fixtures|render|bench|par|mem|map|compare ...")?;
    if cmd == "gen-fixtures" {
        return r#gen::run(rest);
    }
    if cmd == "par" {
        return par::run(rest);
    }
    if cmd == "map" {
        return mapbench::run(rest);
    }
    if cmd == "mem" {
        return mem::run(rest);
    }
    if cmd == "compare" {
        #[cfg(feature = "compare")]
        return compare::run();
        #[cfg(not(feature = "compare"))]
        return Err("the compare subcommand requires `cargo run --manifest-path bench/rust-bench/Cargo.toml --features compare -- compare`".into());
    }
    let args = parse_args(rest)?;
    let mut templates = Vec::new();
    collect(&args.templates, &args.templates, &mut templates)?;
    let ctx = data::load(&args.data)?;
    match cmd.as_str() {
        "render" => {
            let out = render_once(&templates, &args.entry, &ctx)?;
            use std::io::Write;
            std::io::stdout()
                .write_all(out.as_bytes())
                .map_err(|e| e.to_string())
        }
        "bench" => {
            println!("{}", bench(&args, &templates, &ctx)?);
            Ok(())
        }
        c => Err(format!("unknown subcommand {c}")),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
