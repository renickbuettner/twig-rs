#!/usr/bin/env bash
# Builds the oracle image once and pipes stdin through it.
#   ./oracle.sh < requests.tsv > answers.txt
#   ./oracle.sh versions
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
engine="${CONTAINER_ENGINE:-podman}"
image="${SLUG_ORACLE_IMAGE:-localhost/twig-slug-oracle:latest}"
if ! "$engine" image exists "$image" 2>/dev/null; then
    "$engine" build -q -t "$image" -f "$here/Containerfile" "$here" >&2
fi
exec "$engine" run --rm -i --network none "$image" "$@"
