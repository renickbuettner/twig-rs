//! Intra-render upper bound (emulated in the harness, no engine change).
//!
//! The two big loops of the page (article cards and the overview table) are rendered as separate
//! chunk templates. We time (a) the serial page, (b) the serial chunk work, (c) the chunk work split
//! over K rayon workers, and report the Amdahl-style estimate
//! `serial_page - serial_chunks + parallel_chunks`.

use super::{Cfg, alloc_name};
use std::time::Instant;
use twig_rs::{Array, Value};

const CARDS: &str = "{% import 'macros/cards.twig' as cards %}{% for a in chunk %}{{ cards.article_card(a, offset + loop.index0) }}{% endfor %}";
const TABLE: &str =
    "{% import 'macros/table.twig' as tbl %}{{ tbl.table(columns, chunk, 'rows') }}";

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(|a, b| a.total_cmp(b));
    v[v.len() / 2]
}

fn chunk_ctx(base: &Array, items: &[Value], offset: usize) -> Array {
    let mut c = Array::new();
    c.insert_str("chunk", Value::list(items.iter().cloned()));
    c.insert_str("offset", Value::Int(offset as i64));
    if let Some(cols) = base.get_str("columns") {
        c.insert_str("columns", cols.clone());
    }
    c
}

pub fn run(cfg: &Cfg) -> Result<String, String> {
    let mut templates = cfg.templates.clone();
    templates.push(("bench/cards.twig".into(), CARDS.into()));
    templates.push(("bench/table.twig".into(), TABLE.into()));
    let mut env = twig_rs::Environment::with_options(twig_rs::env::EnvironmentOptions::default());
    env.set_loader(twig_rs::loader::ArrayLoader::with_templates(templates));
    let mut ctx = crate::data::load(&cfg.data)?;
    let mut cols = Array::new();
    for (k, l) in [
        ("id", "ID"),
        ("title", "Title"),
        ("category", "Category"),
        ("comments", "Comments"),
    ] {
        let mut c = Array::new();
        c.insert_str("key", Value::str(k));
        c.insert_str("label", Value::str(l));
        cols.push(Value::array(c));
    }
    ctx.insert_str("columns", Value::array(cols));
    let arts: Vec<Value> = match ctx.get_str("articles") {
        Some(Value::Array(a)) => a.values().cloned().collect(),
        _ => return Err("articles missing".into()),
    };
    // Mirrors the page: cards for every non-archived article, the table for the first 1000 of them.
    let visible: Vec<Value> = arts
        .into_iter()
        .filter(|a| !matches!(a, Value::Array(x) if matches!(x.get_str("status"), Some(Value::Str(s)) if s.as_ref() == "archived")))
        .collect();
    let table_rows: Vec<Value> = visible.iter().take(1000).cloned().collect();
    let n = visible.len();
    let reps = if n > 500 { 20 } else { 200 };
    let time = |f: &mut dyn FnMut()| {
        for _ in 0..(reps / 5).max(3) {
            f();
        }
        let mut s = Vec::new();
        for _ in 0..reps {
            let t = Instant::now();
            f();
            s.push(t.elapsed().as_secs_f64() * 1e3);
        }
        median(&mut s)
    };
    env.load(&cfg.entry).map_err(|e| e.to_string())?;
    let full = time(&mut || {
        let _ = env.render(&cfg.entry, &ctx);
    });
    let serial_chunks = time(&mut || {
        let _ = env.render("bench/cards.twig", &chunk_ctx(&ctx, &visible, 0));
        let _ = env.render("bench/table.twig", &chunk_ctx(&ctx, &table_rows, 0));
    });
    let k = cfg.threads.max(1);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(k)
        .build()
        .map_err(|e| e.to_string())?;
    let size = n.div_ceil(k).max(1);
    let tsize = table_rows.len().div_ceil(k).max(1);
    // Output check: the concatenated parallel card chunks must equal the serial card render.
    let serial_cards = env
        .render("bench/cards.twig", &chunk_ctx(&ctx, &visible, 0))
        .map_err(|e| e.to_string())?;
    let mismatch = std::cell::Cell::new(false);
    let par_chunks = time(&mut || {
        use rayon::prelude::*;
        let parts: Vec<(usize, &[Value])> = visible
            .chunks(size)
            .enumerate()
            .map(|(i, c)| (i * size, c))
            .collect();
        let tparts: Vec<(usize, &[Value])> = table_rows
            .chunks(tsize)
            .enumerate()
            .map(|(i, c)| (i * tsize, c))
            .collect();
        let (cards, tables): (Vec<String>, Vec<String>) = pool.install(|| {
            rayon::join(
                || {
                    parts
                        .par_iter()
                        .map(|(off, c)| {
                            env.render("bench/cards.twig", &chunk_ctx(&ctx, c, *off))
                                .unwrap_or_default()
                        })
                        .collect()
                },
                || {
                    tparts
                        .par_iter()
                        .map(|(off, c)| {
                            env.render("bench/table.twig", &chunk_ctx(&ctx, c, *off))
                                .unwrap_or_default()
                        })
                        .collect()
                },
            )
        });
        std::hint::black_box(&tables);
        if cards.concat() != serial_cards {
            mismatch.set(true);
        }
    });
    let est = (full - serial_chunks).max(0.0) + par_chunks;
    Ok(format!(
        "{{\"mode\":\"intra\",\"alloc\":\"{}\",\"threads\":{k},\"items\":{n},\"serial_page_ms\":{full:.4},\"serial_parallelizable_ms\":{serial_chunks:.4},\"parallel_part_ms\":{par_chunks:.4},\"est_page_ms\":{est:.4},\"est_speedup\":{:.3},\"parallelizable_fraction\":{:.3},\"cards_output_identical\":{}}}",
        alloc_name(),
        full / est,
        serial_chunks / full,
        !mismatch.get()
    ))
}
