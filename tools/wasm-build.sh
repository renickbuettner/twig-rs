#!/usr/bin/env bash
# Builds the wasm artifacts of the npm package `twig-wasm`.
#
#   tools/wasm-build.sh [variant...]
#     default      `date` with host-supplied timezone data (dist/tzdata.bin), UTF-8 only
#     minimal      no `date`, no charset tables
#     full         `date` with the tz database compiled in, plus the charset tables (encoding_rs)
#     conformance  `full` plus `run_fixture` for the upstream fixtures (test only)
#     tzdata       not a wasm build: writes packages/twig-wasm/dist/tzdata.bin (twig-tzpack)
#
# Output: packages/twig-wasm/dist/<variant>/{twig_wasm.js,twig_wasm.d.ts,twig_wasm_bg.wasm}
# (`dist/` for the default variant's JS glue lives next to the minimal and conformance directories).
# Requires: rustup target wasm32-unknown-unknown, wasm-bindgen-cli 0.2.130, wasm-opt (binaryen).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
variants=("$@")
[ ${#variants[@]} -gt 0 ] || variants=(default minimal full tzdata)

for tool in wasm-bindgen; do
  command -v "$tool" >/dev/null || { echo "missing $tool (cargo install wasm-bindgen-cli --version 0.2.130)"; exit 1; }
done

for v in "${variants[@]}"; do
  if [ "$v" = tzdata ]; then
    echo "== tzdata pack"
    mkdir -p packages/twig-wasm/dist
    cargo run -q -p twig-tzpack -- packages/twig-wasm/dist/tzdata.bin
    echo "   tzdata: $(wc -c < packages/twig-wasm/dist/tzdata.bin) bytes raw, $(gzip -9 -c packages/twig-wasm/dist/tzdata.bin | wc -c) bytes gzip -9"
    continue
  fi
  case "$v" in
    default)     feats=(--features default) ;;
    full)        feats=(--no-default-features --features full) ;;
    minimal)     feats=(--no-default-features --features minimal) ;;
    conformance) feats=(--features conformance) ;;
    date)        feats=(--no-default-features --features minimal,date) ;;       # measurement only
    tzdb)        feats=(--no-default-features --features minimal,tzdb) ;;       # measurement only
    encoding)    feats=(--no-default-features --features minimal,encoding) ;;   # measurement only
    *) echo "unknown variant $v"; exit 1 ;;
  esac
  echo "== build $v"
  cargo build -p twig-wasm --profile wasm --target wasm32-unknown-unknown "${feats[@]}" --quiet
  out="packages/twig-wasm/dist/$v"
  rm -rf "$out"
  mkdir -p "$out"
  wasm-bindgen --target web --typescript --out-dir "$out" --out-name twig_wasm \
    target/wasm32-unknown-unknown/wasm/twig_wasm.wasm
  if command -v wasm-opt >/dev/null; then
    wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
      --enable-mutable-globals --enable-reference-types --strip-debug --strip-producers \
      "$out/twig_wasm_bg.wasm" -o "$out/twig_wasm_bg.wasm.opt"
    mv "$out/twig_wasm_bg.wasm.opt" "$out/twig_wasm_bg.wasm"
  else
    echo "warning: wasm-opt not found, artifact not optimised"
  fi
  raw=$(wc -c < "$out/twig_wasm_bg.wasm")
  gz=$(gzip -9 -c "$out/twig_wasm_bg.wasm" | wc -c)
  echo "   $v: $raw bytes raw, $gz bytes gzip -9"
done
