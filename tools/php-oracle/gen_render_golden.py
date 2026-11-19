#!/usr/bin/env python3
"""Regenerates conformance/golden/render.golden from the PHP oracle.

Usage: python3 tools/php-oracle/gen_render_golden.py
Consumed by crates/twig/tests/render_golden.rs (no PHP needed at test time).

Format (one case per block, fields are single lines; strings are JSON-escaped):
  # key: value     header
  C <n>            case number
  T <json>         index.twig source
  X <name> <json>  extra template
  F <name> <repr>  config flag (strict_variables / autoescape) as repr
  D <repr>         context data (value repr, see crates/twig/tests/support)
  O <json>         expected output          (or)
  E <json>         expected "Class: message"
"""
import os

from render_cases import CASES
from render_golden_lib import generate, root

generate(CASES, os.path.join(root, "conformance/golden/render.golden"))
