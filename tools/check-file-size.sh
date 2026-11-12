#!/usr/bin/env bash
# Fails if any Rust source file exceeds 500 lines.
set -euo pipefail
bad=$(find crates -name '*.rs' -not -path '*/target/*' -print0 | xargs -0 wc -l | awk '$2!="total" && $1>500 {print $2" ("$1" lines)"}')
if [ -n "$bad" ]; then echo "Files over 500 lines:"; echo "$bad"; exit 1; fi
