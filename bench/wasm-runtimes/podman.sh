#!/usr/bin/env bash
# Runs browsers.mjs in the official Playwright image, so no browser is installed on the host.
# Usage: bench/wasm-runtimes/podman.sh [chromium|firefox|webkit|all] [secs] [mem <size> <iters>]
# CPUS (default 0,2,4,6) pins podman via taskset; rootless podman has no --cpuset-cpus. Image tag must match package.json.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
ver="$(node -p "require('$here/package.json').dependencies['playwright-core'].replace(/[^0-9.]/g,'')")"
exec taskset -c "${CPUS:-0,2,4,6}" podman run --rm --ipc=host -v "$root:/repo:ro,z" -w /repo/bench/wasm-runtimes \
  -e PLAYWRIGHT_BROWSERS_PATH=/ms-playwright "mcr.microsoft.com/playwright:v${ver}-noble" node browsers.mjs "$@"
