#!/usr/bin/env bash
# Reproducible benchmark: PHP Twig 3.31.1 (podman php:8.5-cli) vs twig-rs on examples/complex-layout.
# Usage: bench/run.sh [out.json]            (default: bench/results/latest.json)
# Tunables (env): SIZES="small medium large"  COLD_N=30  COLD_WARMUP=3  SKIP_VERIFY=1
#                 WARM_N_small=500 WARM_N_medium=200 WARM_N_large=50 (warmup = 10% of N, min 5)
# See docs/benchmarks.md for methodology and the JSON schema.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
ex="examples/complex-layout"
out="${1:-$here/results/latest.json}"
sizes="${SIZES:-small medium large}"
cold_n="${COLD_N:-30}"
cold_w="${COLD_WARMUP:-3}"
raw="$(mktemp -d)"
trap 'rm -rf "$raw"' EXIT

[ -z "${SKIP_VERIFY:-}" ] && "$here/verify.sh"
(cd "$here/rust-bench" && cargo build --release --quiet)
rb="$here/rust-bench/target/release/rust-bench"

warm_n() { local v="WARM_N_$1"; local d=50; case "$1" in small) d=500;; medium) d=200;; esac; echo "${!v:-$d}"; }
warm_w() { local n="$1"; local w=$((n / 10)); [ "$w" -lt 5 ] && w=5; echo "$w"; }

# PHP variants: name|php ini flags
variants=(
  "php-plain|"
  "php-opcache|-d opcache.enable_cli=1"
  "php-opcache-jit|-d opcache.enable_cli=1 -d opcache.jit=tracing -d opcache.jit_buffer_size=64M"
)

for size in $sizes; do
  data="$ex/data/$size.json"
  wn="$(warm_n "$size")"; ww="$(warm_w "$wn")"
  echo "== $size: cold N=$cold_n, warm N=$wn" >&2
  # --- Rust (in-process timing; `cold` = fresh Environment per iteration)
  "$rb" bench --templates "$root/$ex/templates" --data "$root/$data" --mode cold --iters "$cold_n" --warmup "$cold_w" > "$raw/rust.none.cold.$size.json"
  "$rb" bench --templates "$root/$ex/templates" --data "$root/$data" --mode warm --iters "$wn" --warmup "$ww" > "$raw/rust.none.warm.$size.json"
  "$rb" bench --templates "$root/$ex/templates" --data "$root/$data" --mode warm-load --iters "$wn" --warmup "$ww" > "$raw/rust.none.warm-load.$size.json"
  # --- PHP
  for v in "${variants[@]}"; do
    name="${v%%|*}"; flags="${v#*|}"
    for cache in none tmpfs; do
      extra=""; [ "$cache" = tmpfs ] && extra="-e TWIG_CACHE_DIR=/twigcache --tmpfs /twigcache"
      for mode in cold warm; do
        n="$wn"; w="$ww"; [ "$mode" = cold ] && { n="$cold_n"; w="$cold_w"; }
        echo "   $name cache=$cache $mode" >&2
        (cd "$root" && PHP_FLAGS="$flags" PODMAN_EXTRA="$extra" "$here/php.sh" bench "$ex/templates" "$data" "$mode" "$n" "$w") \
          > "$raw/$name.$cache.$mode.$size.json"
      done
      # warm-load (env->render per iteration) only needs one cache setting
      if [ "$cache" = tmpfs ]; then
        (cd "$root" && PHP_FLAGS="$flags" PODMAN_EXTRA="$extra" "$here/php.sh" bench "$ex/templates" "$data" warm-load "$wn" "$ww") \
          > "$raw/$name.$cache.warm-load.$size.json"
      fi
    done
  done
done

python3 "$here/aggregate.py" "$raw" "$out"
echo "wrote $out" >&2
