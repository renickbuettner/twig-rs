#!/usr/bin/env bash
# Runs obfuscate.mjs in all four browsers without a browser on the host: Chromium, Firefox and
# WebKit in the official Playwright image (tag must match package.json), Ladybird from its own
# image through the host's node (see obfuscate.mjs).
# Usage: bench/wasm-runtimes/obfuscate-podman.sh [pages-dir]
# Without pages-dir the pages are written by `cargo run -p twig-rs --example obfuscate_pages`.
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
pages="${1:-}"
if [ -z "$pages" ]; then
  pages="$(mktemp -d)"
  trap 'rm -rf "$pages"' EXIT
  (cd "$root" && cargo run -q -p twig-rs --example obfuscate_pages -- "$pages" >/dev/null) || exit 2
fi
pages="$(cd "$pages" && pwd)"
ver="$(node -p "require('$here/package.json').dependencies['playwright-core'].replace(/[^0-9.]/g,'')")"
status=0
for browser in chromium firefox webkit; do
  podman run --rm --ipc=host -v "$root:/repo:ro,z" -v "$pages:/pages:ro,z" -w /repo/bench/wasm-runtimes \
    -e PLAYWRIGHT_BROWSERS_PATH=/ms-playwright "mcr.microsoft.com/playwright:v${ver}-noble" \
    node obfuscate.mjs "$browser" /pages || status=1
done
node "$here/obfuscate.mjs" ladybird "$pages" || status=1
exit "$status"
