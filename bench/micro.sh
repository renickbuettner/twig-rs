#!/usr/bin/env bash
# Shared-environment contention micro benchmark: loop / macro / include templates over the medium
# article list, 8 P-core threads, shared env vs shared env + own context vs env per thread.
# Usage: bench/micro.sh BIN_A [BIN_B]   (rust-bench binaries, e.g. baseline and a branch build)
# Interleaves the binaries, REPEATS (default 3) runs each, prints median renders/s as JSON lines.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"; root="$here/.."
cpus="${CPUS:-0,2,4,6,8,10,12,14}"; n=$(awk -F, '{print NF}' <<<"$cpus"); reps="${REPEATS:-3}"
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
python3 -c "import json;d=json.load(open('$root/examples/complex-layout/data/medium.json'));json.dump({'articles':d['articles']},open('$tmp/d.json','w'))"
for e in loop macro inc; do for m in shared-env shared-env-own-ctx own-env; do for r in $(seq "$reps"); do for bin in "$@"; do
  v=$(taskset -c "$cpus" "$bin" par --templates "$here/micro" --data "$tmp/d.json" --entry "$e.twig" --mode "$m" --threads "$n" --secs 2.5 --warm-secs 0.5 | python3 -c 'import json,sys;print(json.load(sys.stdin)["renders_per_s"])')
  echo "$bin $e $m $v"
done; done; done; done | python3 -c '
import sys,collections,statistics as st,json
g=collections.defaultdict(list)
for l in sys.stdin:
    b,e,m,v=l.split(); g[(b,e,m)].append(float(v))
for (b,e,m),v in g.items(): print(json.dumps({"bin":b.split("/")[-5] if "worktrees" in b else "main","template":e,"mode":m,"median":round(st.median(v)),"runs":[round(x) for x in v]}))'
