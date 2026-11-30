//! `rust-bench mem`: memory footprint of the engine (see docs/memory.md).
//!
//! mem --templates DIR --data FILE [--entry NAME] [--iters N]
//! Prints one JSON object with process RSS/peak RSS from /proc and, when built with
//! `--features heap-track`, exact heap bytes (live, per-render transient peak, bytes allocated per render).

#[cfg(feature = "heap-track")]
pub mod track {
    //! Global allocator wrapper that counts live bytes, the peak since the last reset and total bytes allocated.
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    pub static LIVE: AtomicUsize = AtomicUsize::new(0);
    pub static PEAK: AtomicUsize = AtomicUsize::new(0);
    pub static TOTAL: AtomicUsize = AtomicUsize::new(0);
    pub struct Tracking;
    fn grow(n: usize) {
        TOTAL.fetch_add(n, Relaxed);
        let live = LIVE.fetch_add(n, Relaxed) + n;
        PEAK.fetch_max(live, Relaxed);
    }
    unsafe impl GlobalAlloc for Tracking {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            grow(l.size());
            unsafe { System.alloc(l) }
        }
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            LIVE.fetch_sub(l.size(), Relaxed);
            unsafe { System.dealloc(p, l) }
        }
        unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
            if n >= l.size() {
                grow(n - l.size());
            } else {
                LIVE.fetch_sub(l.size() - n, Relaxed);
            }
            unsafe { System.realloc(p, l, n) }
        }
    }
    pub fn live() -> usize {
        LIVE.load(Relaxed)
    }
    pub fn reset_peak() {
        PEAK.store(LIVE.load(Relaxed), Relaxed);
    }
    pub fn peak() -> usize {
        PEAK.load(Relaxed)
    }
    pub fn total() -> usize {
        TOTAL.load(Relaxed)
    }
}

/// (VmRSS, VmHWM) in bytes from /proc/self/status (Linux).
pub fn rss() -> (u64, u64) {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let get = |key: &str| {
        s.lines()
            .find(|l| l.starts_with(key))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|v| v.parse::<u64>().ok())
            .map_or(0, |kb| kb * 1024)
    };
    (get("VmRSS:"), get("VmHWM:"))
}

#[cfg(feature = "heap-track")]
fn heap() -> (usize, usize, usize) {
    (track::live(), track::peak(), track::total())
}
#[cfg(not(feature = "heap-track"))]
fn heap() -> (usize, usize, usize) {
    (0, 0, 0)
}

pub fn run(raw: &[String]) -> Result<(), String> {
    let mut m = std::collections::BTreeMap::new();
    let mut it = raw.iter();
    while let Some(k) = it.next() {
        m.insert(
            k.trim_start_matches("--"),
            it.next().ok_or("missing value")?.as_str(),
        );
    }
    let tdir = std::path::PathBuf::from(m.get("templates").ok_or("--templates required")?);
    let entry = m
        .get("entry")
        .copied()
        .unwrap_or(crate::DEFAULT_ENTRY)
        .to_owned();
    let iters: usize = m
        .get("iters")
        .map_or(Ok(200), |v| v.parse().map_err(|_| "bad --iters"))?;
    let mut templates = Vec::new();
    crate::collect(&tdir, &tdir, &mut templates)?;
    let tpl_bytes: usize = templates.iter().map(|(_, c)| c.len()).sum();

    let (rss0, _) = rss();
    let (h0, ..) = heap();
    let ctx = crate::data::load(std::path::Path::new(
        m.get("data").ok_or("--data required")?,
    ))?;
    let (rss_data, _) = rss();
    let (h_data, ..) = heap();
    let env = crate::new_env(&templates);
    let (h_env0, ..) = heap();
    env.load(&entry).map_err(|e| e.to_string())?;
    let (rss_env, _) = rss();
    let (h_env, ..) = heap();
    #[cfg(feature = "heap-track")]
    track::reset_peak();
    let (_, _, t0) = heap();
    let out = env.render(&entry, &ctx).map_err(|e| e.to_string())?;
    let (h_first, p_first, t1) = heap();
    let (rss_first, _) = rss();
    drop(out);
    let (h_after_drop, ..) = heap();
    for _ in 0..iters {
        let _ = env.render(&entry, &ctx).map_err(|e| e.to_string())?;
    }
    let (h_end, ..) = heap();
    let (rss_end, hwm) = rss();
    let d = |a: usize, b: usize| a as i64 - b as i64;
    println!(
        "{{\"alloc\":\"{}\",\"heap_tracked\":{},\"template_source_bytes\":{tpl_bytes},\"templates\":{},\"iters\":{iters},\
\"rss_start\":{rss0},\"rss_after_data\":{rss_data},\"rss_after_env\":{rss_env},\"rss_after_first_render\":{rss_first},\"rss_end\":{rss_end},\"rss_peak\":{hwm},\
\"heap_data\":{},\"heap_env_empty\":{},\"heap_templates_loaded\":{},\"heap_render_transient_peak\":{},\"heap_allocated_per_render\":{},\"heap_retained_after_render\":{},\"heap_growth_over_iters\":{}}}",
        crate::par::alloc_name(),
        cfg!(feature = "heap-track"),
        templates.len(),
        d(h_data, h0),
        d(h_env0, h_data),
        d(h_env, h_env0),
        d(p_first, h_env),
        t1 - t0,
        d(h_first, h_env),
        d(h_end, h_after_drop),
    );
    Ok(())
}
