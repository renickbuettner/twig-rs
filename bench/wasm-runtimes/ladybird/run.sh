#!/usr/bin/env bash
# Runs the twig-wasm benchmark in Ladybird inside a container (nothing installed on the host).
# Usage: run.sh timing <secs>  |  run.sh mem <size> <iters>
# Build the image first: podman build -t localhost/twig-bench-ladybird -f bench/wasm-runtimes/ladybird/Containerfile bench/wasm-runtimes/ladybird
# CPUs: CPUS (default 0,2,4,6); rootless podman cannot use --cpuset-cpus, so the podman process is pinned with taskset.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../../.." && pwd)"
exec taskset -c "${CPUS:-0,2,4,6}" podman run --rm -v "$root:/repo:ro,z" localhost/twig-bench-ladybird \
  python3 /repo/bench/wasm-runtimes/ladybird/run.py "$@"
