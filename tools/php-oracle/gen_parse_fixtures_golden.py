#!/usr/bin/env python3
"""Regenerates conformance/golden/parse-fixtures.golden: PHP parse results (profile "fixtures")
for every template of every upstream fixture (vendor/twig/tests/Fixtures/**/*.test).
SOURCE lines hold the template exactly as PHP's IntegrationTestCase extracts it.

Usage: python3 tools/php-oracle/gen_parse_fixtures_golden.py   (needs podman)
Format: see crates/twig-conformance/src/golden.rs; the CASE key is `<fixture>#<template name>`.
"""
import json
import os
import subprocess

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", ".."))

# The oracle extracts the templates itself, exactly like IntegrationTestCase::assembleTests().
payload = json.dumps({"mode": "parse", "profile": "fixtures", "fixtures_dir": "/twig/tests/Fixtures"})
out = subprocess.run([os.path.join(here, "run.sh")], input=payload.encode(), capture_output=True, check=True).stdout
cases = json.loads(out)["results"]
results = cases

lines = []
errors = 0
for c, r in zip(cases, results):
    lines.append("CASE " + json.dumps(c["key"]))
    lines.append("PROFILE fixtures")
    lines.append("SOURCE " + json.dumps(c["code"]))
    for d in r.get("deprecations", []):
        lines.append("DEPRECATION " + json.dumps(d))
    if "error" in r:
        errors += 1
        lines.append("ERROR " + json.dumps(r["error"]))
    else:
        lines.append("DUMP")
        for l in r["dump"].split("\n")[:-1]:
            lines.append("| " + l)
        lines.append("END")

dest = os.path.join(root, "conformance", "golden", "parse-fixtures.golden")
os.makedirs(os.path.dirname(dest), exist_ok=True)
with open(dest, "w") as f:
    f.write("\n".join(lines) + "\n")
print("wrote %d templates (%d errors) to %s" % (len(cases), errors, dest))
