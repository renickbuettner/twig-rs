#!/usr/bin/env python3
"""Regenerates conformance/golden/render-m5.golden (escaper, date, charset and misc filters).

Same format as render.golden plus `S <name> <repr>` lines for environment setup the oracle
applies before rendering (see the "setup" handling in oracle.php). Consumed by
crates/twig/tests/render_golden_m5.rs.
"""
import os

from render_cases_m5 import CASES
from render_cases_sweeps import CASES as SWEEPS
from render_golden_lib import generate, root

generate(CASES + SWEEPS, os.path.join(root, "conformance/golden/render-m5.golden"))
