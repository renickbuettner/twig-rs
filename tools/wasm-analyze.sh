#!/usr/bin/env bash
# Size breakdown of a wasm variant by crate (twiggy on a symbol-carrying build).
#   tools/wasm-analyze.sh [variant]      default | minimal | full
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
v="${1:-default}"
case "$v" in
  default) feats=(--features default) ;;
  minimal) feats=(--no-default-features --features minimal) ;;
  full) feats=(--no-default-features --features full) ;;
  date) feats=(--no-default-features --features minimal,date) ;;
  encoding) feats=(--no-default-features --features minimal,encoding) ;;
  *) echo "unknown variant $v"; exit 1 ;;
esac
tdir="${TWIG_ANALYSIS_DIR:-$root/target/wasm-analysis}"
CARGO_PROFILE_WASM_STRIP=none CARGO_PROFILE_WASM_DEBUG=1 CARGO_TARGET_DIR="$tdir" \
  cargo build -p twig-wasm --profile wasm --target wasm32-unknown-unknown "${feats[@]}" --quiet
wasm="$tdir/wasm32-unknown-unknown/wasm/twig_wasm.wasm"
tmp="$(mktemp)"
# Drop debug info, keep the names section, optimise like the release artifact.
wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
  --enable-mutable-globals --enable-reference-types --strip-debug --debuginfo "$wasm" -o "$tmp" 2>/dev/null \
  || wasm-opt -Oz --all-features --strip-debug --debuginfo "$wasm" -o "$tmp"
twiggy top -n 100000 -f csv "$tmp" 2>/dev/null > "$tmp.csv"
python3 -I -c '
import csv, re, sys, collections
agg = collections.Counter()
rows = list(csv.reader(sys.stdin))[1:]
total = 0
for name, size, *_ in rows:
    size = int(size)
    if name.startswith("custom section") or "subsection" in name:
        continue
    total += size
    if name.startswith("data segment"):
        key = "data segments"
    else:
        m = re.match(r"^<?([a-z_0-9]+)\[", name) or re.search(r"([a-z_0-9]+)\[[0-9a-f]{8,}\]::", name)
        key = m.group(1) if m else "other"
    agg[key] += size
print(f"{total} bytes (code+data, shallow) by crate:")
for k, n in agg.most_common(18):
    print(f"{n:>9}  {k}")
mods = collections.Counter()
for name, size, *_ in rows:
    m = re.search(r"twig_rs\[[0-9a-f]+\]::((?:[a-z_0-9]+::){1,3})", name)
    if m:
        mods["::".join(m.group(1).strip(":").split("::")[:3])] += int(size)
print("twig_rs by module (top 25):")
for k, n in mods.most_common(25):
    print(f"{n:>9}  {k}")
' < "$tmp.csv"
rm -f "$tmp" "$tmp.csv"
