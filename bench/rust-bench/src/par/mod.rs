//! `rust-bench par`: multi-threaded throughput experiments (see docs/parallelism.md).
//!
//! par --templates DIR --data FILE --mode MODE --threads N [--entry NAME] [--secs S] [--warm-secs S]
//!     MODE: shared-env | shared-env-own-ctx | own-env | shared-tpl | intra
//! Prints one JSON object. Pin CPUs externally (`taskset -c ...`); `--threads` is the thread count.

mod intra;
mod preload;
mod throughput;

use std::collections::BTreeMap;
use std::path::PathBuf;

pub struct Cfg {
    pub templates: Vec<(String, String)>,
    pub data: PathBuf,
    pub entry: String,
    pub mode: String,
    pub threads: usize,
    pub secs: f64,
    pub warm_secs: f64,
}

pub fn run(raw: &[String]) -> Result<(), String> {
    let mut m: BTreeMap<&str, &str> = BTreeMap::new();
    let mut it = raw.iter();
    while let Some(k) = it.next() {
        let key = k
            .strip_prefix("--")
            .ok_or(format!("unexpected argument {k}"))?;
        m.insert(key, it.next().ok_or(format!("missing value for {k}"))?);
    }
    let get = |k: &str| m.get(k).copied();
    let num = |k: &str, d: f64| {
        get(k).map_or(Ok(d), |v| {
            v.parse::<f64>().map_err(|_| format!("bad --{k}"))
        })
    };
    let tdir = PathBuf::from(get("templates").ok_or("--templates required")?);
    let mut templates = Vec::new();
    crate::collect(&tdir, &tdir, &mut templates)?;
    let cfg = Cfg {
        templates,
        data: PathBuf::from(get("data").ok_or("--data required")?),
        entry: get("entry").unwrap_or(crate::DEFAULT_ENTRY).to_owned(),
        mode: get("mode").unwrap_or("shared-env").to_owned(),
        threads: num("threads", 1.0)? as usize,
        secs: num("secs", 4.0)?,
        warm_secs: num("warm-secs", 1.0)?,
    };
    let json = match cfg.mode.as_str() {
        "intra" => intra::run(&cfg)?,
        "preload" => preload::run(&cfg)?,
        _ => throughput::run(&cfg)?,
    };
    println!("{json}");
    Ok(())
}

pub fn alloc_name() -> &'static str {
    if cfg!(feature = "mimalloc") {
        "mimalloc"
    } else {
        "system"
    }
}

pub fn hash(bytes: &[u8]) -> u64 {
    // FNV-1a: cheap and good enough to compare outputs.
    let mut h = 0xcbf29ce484222325u64;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}
