#!/usr/bin/env python3
"""Regenerates crates/twig/tests/golden/parse.golden from the PHP oracle (parse mode).

Usage: python3 tools/php-oracle/gen_parse_golden.py
Requires podman (see run.sh). The golden file is checked in; the Rust tests
crates/twig/tests/parse_golden.rs (profile default) and
crates/twig-conformance/tests/parse_cases_fixtures.rs (profile fixtures) compare
the Rust parser against it.

Format (one record per case):
  CASE <json template>
  PROFILE <default|fixtures>
  DEPRECATION <json message>      (zero or more)
  ERROR <json "Class: message">   (instead of DUMP)
  DUMP                            (followed by the dump, each line prefixed "| ", then END)
  END
"""
import json
import os
import subprocess
import sys

here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, here)
from parse_cases import CASES  # noqa: E402

BATCH = 250


def run(profile, codes):
    results = []
    for i in range(0, len(codes), BATCH):
        chunk = codes[i : i + BATCH]
        payload = json.dumps({"mode": "parse", "profile": profile, "cases": [{"name": "index.twig", "code": c} for c in chunk]})
        out = subprocess.run([os.path.join(here, "run.sh")], input=payload.encode(), capture_output=True, check=True).stdout
        part = json.loads(out)["results"]
        assert len(part) == len(chunk)
        results.extend(part)
    return results


by_profile = {}
for code, profile in CASES:
    by_profile.setdefault(profile, []).append(code)
res = {p: dict(zip(codes, run(p, codes))) for p, codes in by_profile.items()}

lines = []
for code, profile in CASES:
    r = res[profile][code]
    lines.append("CASE " + json.dumps(code))
    lines.append("PROFILE " + profile)
    for d in r.get("deprecations", []):
        lines.append("DEPRECATION " + json.dumps(d))
    if "error" in r:
        lines.append("ERROR " + json.dumps(r["error"]))
    else:
        lines.append("DUMP")
        for l in r["dump"].split("\n")[:-1]:
            lines.append("| " + l)
        lines.append("END")

dest = os.path.join(here, "..", "..", "crates", "twig", "tests", "golden", "parse.golden")
os.makedirs(os.path.dirname(dest), exist_ok=True)
with open(dest, "w") as f:
    f.write("\n".join(lines) + "\n")
errors = sum(1 for p in res.values() for r in p.values() if "error" in r)
print("wrote %d cases (%d errors) to %s" % (len(CASES), errors, os.path.normpath(dest)))
