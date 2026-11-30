#!/usr/bin/env bash
# Multi-thread throughput matrix for twig-rs (see docs/parallelism.md). Runs strictly serially.
# Usage: bench/parallel.sh [out.jsonl]     Tunables: SECS=4 WARM=1 REPEATS=3 SIZES="small medium large"
# CPU sets assume the Intel i7-14700 layout (cpus 0-15 = 8 P-cores x 2 SMT, 16-27 = E-cores);
# override with SETS="1:0 2:0,2 ..." (format threads:cpulist) on other machines.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
ex="$root/examples/complex-layout"
out="${1:-$here/results/parallel.jsonl}"
secs="${SECS:-4}"; warm="${WARM:-1}"; reps="${REPEATS:-3}"
sizes="${SIZES:-small medium large}"
sets="${SETS:-1:0 2:0,2 4:0,2,4,6 8:0,2,4,6,8,10,12,14 16:0-15 28:0-27}"
(cd "$here/rust-bench" && cargo build --release --quiet && cargo build --release --quiet --features mimalloc --target-dir target-mi)
sys="$here/rust-bench/target/release/rust-bench"
mi="$here/rust-bench/target-mi/release/rust-bench"
: > "$out"
emit() { # size alloc mode threads cpus rep json
  printf '{"size":"%s","cpus":"%s","rep":%s,"load":"%s","r":%s}\n' "$1" "$5" "$6" "$(cut -d' ' -f1 /proc/loadavg)" "$7" >> "$out"; }
run1() { # bin size mode spec rep
  local bin="$1" size="$2" mode="$3" spec="$4" rep="$5" n="${4%%:*}" cpus="${4#*:}"
  emit "$size" x "$mode" "$n" "$cpus" "$rep" "$(taskset -c "$cpus" "$bin" par --templates "$ex/templates" --data "$ex/data/$size.json" --mode "$mode" --threads "$n" --secs "$secs" --warm-secs "$warm")"
}
ceiling() { # size spec rep : N independent single-thread processes, one per cpu, simultaneously
  local size="$1" spec="$2" rep="$3" n="${2%%:*}" cpus="${2#*:}" tmp; tmp="$(mktemp -d)"
  local list; list="$(python3 -c "
import sys
r=[]
for p in sys.argv[1].split(','):
    a,_,b=p.partition('-'); r+= list(range(int(a),int(b)+1)) if b else [int(a)]
print(' '.join(map(str,r)))" "$cpus")"
  local i=0
  for c in $list; do
    taskset -c "$c" "$sys" par --templates "$ex/templates" --data "$ex/data/$size.json" --mode own-env --threads 1 --secs "$secs" --warm-secs "$warm" > "$tmp/$i.json" &
    i=$((i+1))
  done
  wait
  local rate; rate="$(python3 -c "
import json,glob
rs=[json.load(open(f)) for f in glob.glob('$tmp/*.json')]
print(json.dumps({'mode':'ceiling-procs','alloc':'system','threads':len(rs),'renders_per_s':sum(r['renders_per_s'] for r in rs),'p50_ns':sorted(r['p50_ns'] for r in rs)[len(rs)//2],'p99_ns':max(r['p99_ns'] for r in rs),'mismatches':sum(r['mismatches'] for r in rs)}))")"
  emit "$size" x ceiling "$n" "$cpus" "$rep" "$rate"; rm -rf "$tmp"
}
for rep in $(seq 1 "$reps"); do
  for spec in $sets; do
    for size in $sizes; do
      run1 "$sys" "$size" shared-env "$spec" "$rep"
      ceiling "$size" "$spec" "$rep"
    done
    run1 "$sys" medium shared-env-own-ctx "$spec" "$rep"
    run1 "$sys" medium own-env "$spec" "$rep"
    run1 "$sys" medium shared-tpl "$spec" "$rep"
    for size in small medium; do
      run1 "$mi" "$size" shared-env "$spec" "$rep"
      run1 "$mi" "$size" own-env "$spec" "$rep"
    done
    echo "rep $rep set ${spec%%:*} done" >&2
  done
done
# intra-render upper bound (emulated), serial after the throughput runs
for spec in $sets; do
  n="${spec%%:*}"; cpus="${spec#*:}"
  for size in medium large; do
    emit "$size" x intra "$n" "$cpus" 1 "$(taskset -c "$cpus" "$sys" par --templates "$ex/templates" --data "$ex/data/$size.json" --mode intra --threads "$n")"
  done
done
echo done >&2
