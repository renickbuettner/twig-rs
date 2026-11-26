//! `rust-bench map`: micro-benchmark of `Array`'s map operations (public API only, so the same
//! source builds against any implementation of the crate under test; see docs/ordmap.md).
//!
//! map --size N --op OP [--iters N] [--warmup N]
//! OP: hit | miss | push | iterate | clone | shift-remove | build
//! One sample is `reps` rounds of the operation over N elements; the JSON record carries
//! `ops_per_sample` (= reps * N) so a consumer can compute ns per element.

use crate::stats;
use std::hint::black_box;
use std::time::Instant;
use twig_rs::{Array, Value};

/// Element operations per sample (rounds are repeated until a sample reaches about this many).
const TARGET_OPS: usize = 20_000;

fn keys(prefix: &str, n: usize) -> Vec<String> {
    (0..n).map(|i| format!("{prefix}{i}")).collect()
}

fn string_map(names: &[String]) -> Array {
    let mut a = Array::new();
    for (i, k) in names.iter().enumerate() {
        a.insert_str(k, Value::Int(i as i64));
    }
    a
}

fn arg<'a>(raw: &'a [String], name: &str) -> Option<&'a str> {
    let flag = format!("--{name}");
    raw.iter()
        .position(|a| *a == flag)
        .and_then(|i| raw.get(i + 1))
        .map(String::as_str)
}

fn num(raw: &[String], name: &str, default: usize) -> Result<usize, String> {
    arg(raw, name).map_or(Ok(default), |v| {
        v.parse().map_err(|_| format!("bad --{name}"))
    })
}

/// One round of `op` over `size` elements; returns a value the optimiser cannot drop.
type Round = Box<dyn FnMut() -> usize>;

fn make_round(op: &str, size: usize) -> Result<Round, String> {
    let hit_keys = keys("key", size);
    Ok(match op {
        "hit" => {
            let a = string_map(&hit_keys);
            Box::new(move || {
                let mut s = 0;
                for k in &hit_keys {
                    s += usize::from(a.get_str(black_box(k)).is_some());
                }
                s
            })
        }
        "miss" => {
            let a = string_map(&hit_keys);
            let miss = keys("miss", size);
            Box::new(move || {
                let mut s = 0;
                for k in &miss {
                    s += usize::from(a.get_str(black_box(k)).is_none());
                }
                s
            })
        }
        "push" => Box::new(move || {
            let mut a = Array::new();
            for i in 0..size {
                a.push(Value::Int(black_box(i as i64)));
            }
            black_box(a).len()
        }),
        "iterate" => {
            let a = string_map(&hit_keys);
            Box::new(move || {
                let mut s = 0i64;
                for (k, v) in a.iter() {
                    if let Value::Int(i) = v {
                        s = s.wrapping_add(*i);
                    }
                    s = s.wrapping_add(i64::from(matches!(k, twig_rs::Key::Int(_))));
                }
                s as usize
            })
        }
        "clone" => {
            let a = string_map(&hit_keys);
            Box::new(move || black_box(black_box(&a).clone()).len())
        }
        // Clone (included in the time, subtract the `clone` op) then remove every 4th key.
        "shift-remove" => {
            let a = string_map(&hit_keys);
            Box::new(move || {
                let mut b = black_box(&a).clone();
                let mut s = 0;
                for k in hit_keys.iter().step_by(4) {
                    s += usize::from(b.remove_str(black_box(k)).is_some());
                }
                s + b.len()
            })
        }
        // JSON-object-like construction: insert_str into a fresh Array without a capacity hint.
        "build" => Box::new(move || {
            let mut a = Array::new();
            for (i, k) in hit_keys.iter().enumerate() {
                a.insert_str(k, Value::Int(i as i64));
            }
            black_box(a).len()
        }),
        other => return Err(format!("unknown --op {other}")),
    })
}

pub fn run(raw: &[String]) -> Result<(), String> {
    let size = num(raw, "size", 16)?.max(1);
    let op = arg(raw, "op").ok_or("--op required")?;
    let iters = num(raw, "iters", 30)?;
    let warmup = num(raw, "warmup", 5)?;
    let reps = (TARGET_OPS / size).max(1);
    let mut round = make_round(op, size)?;
    let mut sink = 0usize;
    let mut samples = Vec::with_capacity(iters);
    for i in 0..warmup + iters {
        let t = Instant::now();
        for _ in 0..reps {
            sink ^= round();
        }
        let ns = t.elapsed().as_nanos() as u64;
        if i >= warmup {
            samples.push(ns);
        }
    }
    let json = stats::to_json("rust", &format!("map-{op}"), 0, &samples, sink);
    let json = json.strip_suffix('}').unwrap_or(&json);
    println!(
        "{json},\"size\":{size},\"op\":\"{op}\",\"ops_per_sample\":{}}}",
        reps * size
    );
    Ok(())
}
