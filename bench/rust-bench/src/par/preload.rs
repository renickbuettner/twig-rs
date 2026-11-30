//! Cold path: parse/compile every template of the example serially vs in parallel.

use super::{Cfg, alloc_name};
use std::time::Instant;

fn fresh(cfg: &Cfg) -> twig_rs::Environment {
    let mut env = twig_rs::Environment::with_options(twig_rs::env::EnvironmentOptions::default());
    env.set_loader(twig_rs::loader::ArrayLoader::with_templates(
        cfg.templates.iter().cloned(),
    ));
    env
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(|a, b| a.total_cmp(b));
    v[v.len() / 2]
}

pub fn run(cfg: &Cfg) -> Result<String, String> {
    use rayon::prelude::*;
    let names: Vec<String> = cfg.templates.iter().map(|t| t.0.clone()).collect();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(cfg.threads.max(1))
        .build()
        .map_err(|e| e.to_string())?;
    let reps = 300;
    let (mut ser, mut par) = (Vec::new(), Vec::new());
    for i in 0..reps + 20 {
        let env = fresh(cfg);
        let t = Instant::now();
        for n in &names {
            env.load(n).map_err(|e| e.to_string())?;
        }
        let a = t.elapsed().as_secs_f64() * 1e3;
        let env = fresh(cfg);
        let t = Instant::now();
        pool.install(|| names.par_iter().for_each(|n| drop(env.load(n))));
        let b = t.elapsed().as_secs_f64() * 1e3;
        if i >= 20 {
            ser.push(a);
            par.push(b);
        }
    }
    let (s, p) = (median(&mut ser), median(&mut par));
    Ok(format!(
        "{{\"mode\":\"preload\",\"alloc\":\"{}\",\"threads\":{},\"templates\":{},\"serial_ms\":{s:.4},\"parallel_ms\":{p:.4},\"speedup\":{:.3}}}",
        alloc_name(),
        cfg.threads,
        names.len(),
        s / p
    ))
}
