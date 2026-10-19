#!/usr/bin/env bash
# Usage: echo '{"templates":{"index.twig":"{{ 1+2 }}"}}' | tools/php-oracle/run.sh
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
exec podman run --rm -i \
  -v "$root/vendor/twig:/twig:ro,z" \
  -v "$here/oracle.php:/oracle.php:ro,z" \
  -v "$here/parse.php:/parse.php:ro,z" \
  -v "$here/semantics.php:/semantics.php:ro,z" \
  -v "$here/ext.php:/ext.php:ro,z" \
  -v "$here/data_export.php:/data_export.php:ro,z" \
  -v "$here/vendor-autoload.php:/twig/vendor-autoload.php:ro,z" \
  docker.io/library/php:8.5-cli php /oracle.php
