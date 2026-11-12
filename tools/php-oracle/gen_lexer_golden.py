#!/usr/bin/env python3
"""Regenerates crates/twig/tests/golden/lexer.golden from the PHP oracle.

Usage: python3 tools/php-oracle/gen_lexer_golden.py
Requires podman (see run.sh). The golden file is checked in; the Rust test
crates/twig/tests/lexer_golden.rs compares the Rust lexer against it.

Format (one case per block, JSON string literals):
  CASE <json code>
  OPTIONS <json object>          (optional)
  DEPRECATION <json message>     (before the tokens)
  TOKEN <TYPE> <line> <column> <json value|int:N|float:"S"> <json doc|null>
  ERROR <json message> <json raw message> <line> <column|null>
"""
import json
import os
import subprocess
import sys

here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, here)
from lexer_cases import CASES  # noqa: E402

cases = []
for code, opts in CASES:
    entry = {"code": code}
    options = {k: v for k, v in opts.items() if k != "operators"}
    if options:
        entry["options"] = options
    if "operators" in opts:
        entry["operators"] = opts["operators"]
    cases.append(entry)

# PHP's json decoder needs valid UTF-8: the corpus only contains valid text.
payload = json.dumps({"mode": "lex", "cases": cases})
out = subprocess.run([os.path.join(here, "run.sh")], input=payload.encode(), capture_output=True, check=True).stdout
results = json.loads(out)["results"]
assert len(results) == len(cases)

lines = []
for case, res in zip(cases, results):
    lines.append("CASE " + json.dumps(case["code"]))
    if "options" in case:
        lines.append("OPTIONS " + json.dumps(case["options"]))
    if "operators" in case:
        lines.append("OPERATORS " + json.dumps(case["operators"]))
    if "error" in res:
        lines.append("ERROR %s %s %s %s" % (json.dumps(res["error"]), json.dumps(res["raw"]), res["line"], "null" if res["column"] is None else res["column"]))
        continue
    for d in res.get("deprecations", []):
        lines.append("DEPRECATION " + json.dumps(d))
    for t in res["tokens"]:
        v = t["value"]
        if isinstance(v, dict):
            v = ("int:%d" % v["int"]) if "int" in v else ("float:" + json.dumps(v["float"]))
        else:
            v = json.dumps(v)
        lines.append("TOKEN %s %d %d %s %s" % (t["type"], t["line"], t["column"], v, json.dumps(t["doc"])))

dest = os.path.join(here, "..", "..", "crates", "twig", "tests", "golden", "lexer.golden")
os.makedirs(os.path.dirname(dest), exist_ok=True)
with open(dest, "w") as f:
    f.write("\n".join(lines) + "\n")
print("wrote %d cases to %s" % (len(cases), os.path.normpath(dest)))
