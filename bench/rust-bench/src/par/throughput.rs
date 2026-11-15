//! Fixed-window throughput: N threads render the same page in a loop.

use super::{Cfg, alloc_name, hash};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Barrier};
use std::time::{Duration, Instant};
use twig_rs::{Array, Environment};

const WARM: u8 = 0;
const MEASURE: u8 = 1;
const STOP: u8 = 2;

struct Out {
    iters: u64,
    mismatches: u64,
    lat_ns: Vec<u32>,
}

fn new_env(cfg: &Cfg) -> Environment {
    let mut env = Environment::with_options(twig_rs::env::EnvironmentOptions::default());
    env.set_loader(twig_rs::loader::ArrayLoader::with_templates(
        cfg.templates.iter().cloned(),
    ));
    env
}

type Job<'a> = Box<dyn FnMut() -> Vec<u8> + 'a>;

fn worker(phase: &AtomicU8, barrier: &Barrier, golden: u64, mut job: Job<'_>) -> Out {
    let mut out = Out {
        iters: 0,
        mismatches: 0,
        lat_ns: Vec::with_capacity(1 << 20),
    };
    barrier.wait();
    loop {
        let p = phase.load(Ordering::Relaxed);
        if p == STOP {
            return out;
        }
        let t = Instant::now();
        let bytes = job();
        let ns = t.elapsed().as_nanos() as u32;
        if p == MEASURE {
            out.iters += 1;
            out.lat_ns.push(ns);
            if (out.iters % 16 == 1) && hash(&bytes) != golden {
                out.mismatches += 1;
            }
        }
    }
}

pub fn run(cfg: &Cfg) -> Result<String, String> {
    let shared_ctx: Arc<Array> = Arc::new(crate::data::load(&cfg.data)?);
    let golden_env = new_env(cfg);
    let golden = hash(
        golden_env
            .render(&cfg.entry, &shared_ctx)
            .map_err(|e| e.to_string())?
            .as_bytes(),
    );
    let shared_env = Arc::new(new_env(cfg));
    shared_env.load(&cfg.entry).map_err(|e| e.to_string())?;
    let phase = AtomicU8::new(WARM);
    let barrier = Barrier::new(cfg.threads + 1);
    let mode = cfg.mode.as_str();
    let mut window = Duration::ZERO;
    let outs: Vec<Out> = std::thread::scope(|s| -> Result<Vec<Out>, String> {
        let mut hs = Vec::new();
        for _ in 0..cfg.threads {
            let (phase, barrier, shared_env, shared_ctx) =
                (&phase, &barrier, &shared_env, &shared_ctx);
            hs.push(s.spawn(move || -> Result<Out, String> {
                let entry = cfg.entry.as_str();
                let job: Job<'_> = match mode {
                    "shared-env" => {
                        let (e, c) = (shared_env.clone(), shared_ctx.clone());
                        Box::new(move || e.render_bytes(entry, &c).unwrap_or_default())
                    }
                    "shared-env-own-ctx" => {
                        let (e, c) = (shared_env.clone(), crate::data::load(&cfg.data)?);
                        Box::new(move || e.render_bytes(entry, &c).unwrap_or_default())
                    }
                    "own-env" => {
                        let (e, c) = (new_env(cfg), crate::data::load(&cfg.data)?);
                        e.load(entry).map_err(|x| x.to_string())?;
                        Box::new(move || e.render_bytes(entry, &c).unwrap_or_default())
                    }
                    "shared-tpl" => {
                        let (e, c) = (shared_env.clone(), shared_ctx.clone());
                        Box::new(move || match e.load(entry) {
                            Ok(t) => t.render_bytes(&c).unwrap_or_default(),
                            Err(_) => Vec::new(),
                        })
                    }
                    m => return Err(format!("unknown --mode {m}")),
                };
                Ok(worker(phase, barrier, golden, job))
            }));
        }
        barrier.wait();
        std::thread::sleep(Duration::from_secs_f64(cfg.warm_secs));
        let t0 = Instant::now();
        phase.store(MEASURE, Ordering::Relaxed);
        std::thread::sleep(Duration::from_secs_f64(cfg.secs));
        phase.store(STOP, Ordering::Relaxed);
        window = t0.elapsed();
        hs.into_iter()
            .map(|h| h.join().map_err(|_| "thread panicked".to_string())?)
            .collect()
    })?;
    let iters: u64 = outs.iter().map(|o| o.iters).sum();
    let mismatches: u64 = outs.iter().map(|o| o.mismatches).sum();
    let mut lat: Vec<u32> = outs.into_iter().flat_map(|o| o.lat_ns).collect();
    lat.sort_unstable();
    let pct = |p: f64| {
        lat.get(((lat.len() as f64 * p) as usize).min(lat.len().saturating_sub(1)))
            .copied()
            .unwrap_or(0)
    };
    let (rss, hwm) = crate::mem::rss();
    Ok(format!(
        "{{\"mode\":\"{}\",\"alloc\":\"{}\",\"threads\":{},\"window_s\":{:.4},\"iters\":{iters},\"renders_per_s\":{:.1},\"p50_ns\":{},\"p99_ns\":{},\"mismatches\":{mismatches},\"rss_bytes\":{rss},\"rss_peak_bytes\":{hwm}}}",
        cfg.mode,
        alloc_name(),
        cfg.threads,
        window.as_secs_f64(),
        iters as f64 / window.as_secs_f64(),
        pct(0.5),
        pct(0.99)
    ))
}
