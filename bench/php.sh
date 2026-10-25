#!/usr/bin/env bash
# Runs php-render.php inside php:8.5-cli with the pinned Twig submodule. Extra podman flags via PODMAN_EXTRA,
# php ini flags via PHP_FLAGS, e.g. PHP_FLAGS="-d opcache.enable_cli=1". Remaining args go to php-render.php.
# Paths in the arguments must be relative to the repo root (it is mounted read-only at /repo).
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
