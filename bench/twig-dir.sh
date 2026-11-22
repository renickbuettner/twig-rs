#!/usr/bin/env bash
# Prints the directory holding the pinned Twig checkout (the submodule, or the main checkout's copy when run
# from an uninitialised git worktree). Overridable with TWIG_SRC.
root="$(cd "$(dirname "$0")/.." && pwd)"
twig="${TWIG_SRC:-$root/vendor/twig}"
if [ ! -f "$twig/src/Environment.php" ]; then
  main="$(dirname "$(cd "$root" && git rev-parse --path-format=absolute --git-common-dir)")"
  twig="$main/vendor/twig"
fi
echo "$twig"
