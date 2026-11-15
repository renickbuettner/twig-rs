#!/usr/bin/env python3
"""Aggregates results/parallel*.jsonl into results/parallel.json (medians over repeats)."""
import collections, json, statistics as st, pathlib

here = pathlib.Path(__file__).parent / "results"
tp = collections.defaultdict(list)
intra, preload = {}, {}
for line in (here / "parallel.jsonl").read_text().splitlines():
    d = json.loads(line)
    r = d["r"]
    if r["mode"] == "intra":
        intra[(d["size"], r["threads"])] = r
    elif r["mode"] == "preload":
        preload[r["threads"]] = r
    else:
        tp[(d["size"], r["mode"], r["alloc"], r["threads"])].append(r)
throughput = []
for (size, mode, alloc, n), rs in sorted(tp.items()):
    throughput.append({
        "size": size, "mode": mode, "alloc": alloc, "threads": n, "repeats": len(rs),
        "renders_per_s": round(st.median(x["renders_per_s"] for x in rs), 1),
        "min": round(min(x["renders_per_s"] for x in rs), 1),
        "max": round(max(x["renders_per_s"] for x in rs), 1),
        "p50_ms": round(st.median(x["p50_ns"] for x in rs) / 1e6, 3),
        "p99_ms": round(st.median(x["p99_ns"] for x in rs) / 1e6, 3),
        "mismatches": sum(x["mismatches"] for x in rs),
    })
wasm = collections.defaultdict(list)
wp = here / "parallel-wasm.jsonl"
if wp.exists():
    for line in wp.read_text().splitlines():
        r = json.loads(line)["r"]
        wasm[(r["size"], r["workers"])].append(r)
wasm_rows = [{
    "size": s, "workers": n, "renders_per_s": round(st.median(x["renders_per_s"] for x in rs), 1),
    "p99_ms": round(st.median(x["p99_ms"] for x in rs), 2),
    "startup_ms": round(st.median(x["startup_ms"] for x in rs)),
    "rss_mb": max(x["rss_mb"] for x in rs), "mismatches": sum(x["mismatches"] for x in rs),
} for (s, n), rs in sorted(wasm.items())]
php = [json.loads(l) for l in (here / "parallel-php.jsonl").read_text().splitlines()] if (here / "parallel-php.jsonl").exists() else []
php_rows = [{"procs": p, "renders_per_s": round(st.median(x["renders_per_s"] for x in php if x["procs"] == p), 1)} for p in sorted({x["procs"] for x in php})]
out = {
    "machine": "Intel i7-14700 (8 P-cores x2 SMT = cpus 0-15, 12 E-cores = cpus 16-27), Linux, pinned with taskset",
    "throughput": throughput,
    "intra_emulated": [{"size": s, **{k: v for k, v in r.items() if k != "mode"}} for (s, _), r in sorted(intra.items())],
    "preload": [v for _, v in sorted(preload.items())],
    "wasm_workers": wasm_rows,
    "php_processes_medium_opcache": php_rows,
}
(here / "parallel.json").write_text(json.dumps(out, indent=1) + "\n")
print("wrote", here / "parallel.json", len(throughput), "throughput rows")
