//! Sample statistics and the per-run JSON record.

fn percentile(sorted: &[u64], p: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    // nearest-rank
    let rank = ((p / 100.0) * sorted.len() as f64).ceil().max(1.0) as usize;
    sorted[rank.min(sorted.len()) - 1]
}

pub fn to_json(runtime: &str, mode: &str, bytes: usize, samples: &[u64], sink: usize) -> String {
    let mut s = samples.to_vec();
    s.sort_unstable();
    let min = s.first().copied().unwrap_or(0);
    let median = percentile(&s, 50.0);
    let p95 = percentile(&s, 95.0);
    let mean = if s.is_empty() {
        0
    } else {
        s.iter().sum::<u64>() / s.len() as u64
    };
    let list: Vec<String> = samples.iter().map(u64::to_string).collect();
    format!(
        "{{\"runtime\":\"{runtime}\",\"mode\":\"{mode}\",\"output_bytes\":{bytes},\"n\":{},\"min_ns\":{min},\"median_ns\":{median},\"p95_ns\":{p95},\"mean_ns\":{mean},\"sink\":{sink},\"samples_ns\":[{}]}}",
        samples.len(),
        list.join(",")
    )
}
