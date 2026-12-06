#!/usr/bin/env bash
# Runs the twig-wasm benchmark in Ladybird inside a container. Usage: run.sh timing <secs> | run.sh mem <size> <iters>
# Build the image first (see Containerfile). CPUS (default 0,2,4,6) pins podman via taskset; rootless podman has no --cpuset-cpus.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../../.." && pwd)"
exec taskset -c "${CPUS:-0,2,4,6}" podman run --rm -v "$root:/repo:ro,z" localhost/twig-bench-ladybird \
  python3 /repo/bench/wasm-runtimes/ladybird/run.py "$@"
