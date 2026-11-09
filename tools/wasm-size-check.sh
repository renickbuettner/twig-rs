#!/usr/bin/env bash
# Fails when a built wasm artifact (packages/twig-wasm/dist/<variant>) exceeds tools/wasm-size.budget.
# Run tools/wasm-build.sh first. Prints raw and gzip -9 sizes and the distance to the plan targets.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
fail=0
declare -A target=([default]=350000 [minimal]=150000 [full]=0)
while read -r variant limit; do
  case "$variant" in ''|\#*) continue ;; esac
  f="$root/packages/twig-wasm/dist/$variant/twig_wasm_bg.wasm"
  [ -f "$f" ] || { echo "missing $f (run tools/wasm-build.sh)"; fail=1; continue; }
  raw=$(wc -c < "$f"); gz=$(gzip -9 -c "$f" | wc -c)
  status=OK
  [ "$gz" -le "$limit" ] || { status=OVER; fail=1; }
  echo "$status $variant: $raw raw, $gz gzip (ceiling $limit; plan target ${target[$variant]:-none})"
done < "$root/tools/wasm-size.budget"
exit $fail
