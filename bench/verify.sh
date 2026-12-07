#!/usr/bin/env bash
# Renders examples/complex-layout with PHP Twig 3.31.1 (podman, php:8.5-cli) and with twig-rs and asserts
# byte-identical output for every data size. Nothing is normalised: the comparison is `cmp`.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
ex="examples/complex-layout"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT

# Build the Rust fixture generator before comparing regenerated fixtures.
(cd "$here/rust-bench" && cargo build --release --quiet)
rb="$here/rust-bench/target/release/rust-bench"
"$rb" gen-fixtures "$out/data"
for f in small medium large; do cmp -s "$out/data/$f.json" "$root/$ex/data/$f.json" || { echo "fixture $f.json differs from gen-fixtures output"; exit 1; }; done
echo "OK    fixtures reproducible"

fail=0
for size in ${SIZES:-small medium large}; do
  (cd "$root" && "$here/php.sh" render "$ex/templates" "$ex/data/$size.json") > "$out/$size.php.html"
  "$rb" render --templates "$root/$ex/templates" --data "$root/$ex/data/$size.json" > "$out/$size.rs.html"
  if cmp -s "$out/$size.php.html" "$out/$size.rs.html"; then
    echo "OK    $size ($(wc -c < "$out/$size.php.html") bytes identical)"
  else
    echo "DIFF  $size"; diff "$out/$size.php.html" "$out/$size.rs.html" | head -20 || true
    fail=1
  fi
done
exit $fail
