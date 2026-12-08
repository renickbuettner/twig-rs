#!/usr/bin/env python3
"""Hash gate driver (docs/hashing.md): base vs candidate `rust-bench`, interleaved, one pinned core.

usage: hash-gate.py --base BIN --cand BIN [--cpu N] [--rounds 5] [--examples DIR]
Thresholds are fixed in docs/hashing.md and must not be changed after seeing numbers.
"""
import argparse, json, statistics as st, subprocess, sys

OPS = ["hit", "miss", "build", "push", "iterate", "clone"]
SIZES = [4, 16, 200, 2000]
E2E = {"small": 3000, "medium": 600, "large": 80}


def run(cpu, binary, args):
    out = subprocess.run(["taskset", "-c", str(cpu), binary, *args], capture_output=True, text=True, check=True).stdout
    return json.loads(out.strip().splitlines()[-1])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--base", required=True)
    ap.add_argument("--cand", required=True)
    ap.add_argument("--cpu", default=2)
    ap.add_argument("--rounds", type=int, default=5)
    ap.add_argument("--examples", default="examples/complex-layout")
    a = ap.parse_args()
    bins = {"base": a.base, "base2": a.base, "cand": a.cand}  # base2 = A/A noise
    fail = False

    print("== micro (ns/element; verdict per cell)")
    for op in OPS:
        for size in SIZES:
            res = {k: [] for k in bins}
            for r in range(a.rounds):
                order = list(bins) if r % 2 == 0 else list(bins)[::-1]
                for k in order:
                    d = run(a.cpu, bins[k], ["map", "--size", str(size), "--op", op, "--iters", "60"])
                    res[k].append(d["median_ns"] / d["ops_per_sample"])
            m = {k: st.median(v) for k, v in res.items()}
            noise = abs(m["base2"] / m["base"] - 1)
            delta = m["cand"] / m["base"] - 1
            ok = delta <= max(0.05, noise)
            hard = delta > 0.10
            fail |= (not ok) or hard
            tag = "FAIL>10%" if hard else ("ok" if ok else "FAIL>5%")
            print(f"{op:8} {size:5} base {m['base']:9.2f} cand {m['cand']:9.2f} delta {100*delta:+6.1f}% A/A {100*noise:4.1f}%  {tag}")

    print("== end to end warm (ms; threshold +3%)")
    for size, n in E2E.items():
        res = {k: [] for k in bins}
        for r in range(a.rounds):
            order = list(bins) if r % 2 == 0 else list(bins)[::-1]
            for k in order:
                d = run(a.cpu, bins[k], ["bench", "--templates", f"{a.examples}/templates", "--data",
                                         f"{a.examples}/data/{size}.json", "--mode", "warm",
                                         "--iters", str(n), "--warmup", str(n // 10)])
                res[k].append(d["median_ns"] / 1e6)
        m = {k: st.median(v) for k, v in res.items()}
        delta = m["cand"] / m["base"] - 1
        ok = delta <= 0.03
        fail |= not ok
        print(f"{size:7} base {m['base']:.4f} cand {m['cand']:.4f} delta {100*delta:+5.1f}% A/A {100*abs(m['base2']/m['base']-1):.1f}%  {'ok' if ok else 'FAIL>3%'}")
    sys.exit(1 if fail else 0)


main()
