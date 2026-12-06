#!/usr/bin/env bash
# Runs php-render.php in php:8.5-cli against the pinned Twig submodule; PODMAN_EXTRA and PHP_FLAGS are passed through.
# Path arguments are relative to the repo root (mounted read-only at /repo).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
twig="$("$here/twig-dir.sh")"
# shellcheck disable=SC2086
exec podman run --rm ${PODMAN_EXTRA:-} -e PHP_FLAGS_INNER="${PHP_FLAGS:-}" \
  -v "$twig:/twig:ro,z" \
  -v "$root/tools/php-oracle/vendor-autoload.php:/twig/vendor-autoload.php:ro,z" \
  -v "$root:/repo:ro,z" -w /repo \
  docker.io/library/php:8.5-cli php ${PHP_FLAGS:-} /repo/bench/php-render.php "$@"
