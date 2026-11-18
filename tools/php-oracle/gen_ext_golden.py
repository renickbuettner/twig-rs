#!/usr/bin/env python3
"""Regenerates conformance/golden/render-ext.golden (macros, embed, sandbox, deprecations).

Usage: python3 tools/php-oracle/gen_ext_golden.py
Consumed by crates/twig/tests/render_ext_golden.rs. Same line format as render.golden plus
  S <repr>   sandbox configuration (tags, filters, methods, properties, functions, tests, strict, global)
  P <json>   one deprecation message (all deprecations of compile and render, in order)
"""
import json
import os
import subprocess

from ext_cases import CASES
from golden_util import jstr, repr_of

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.dirname(os.path.dirname(here))

cases = []
for case in CASES:
    templates = {"index.twig": case["tpl"]}
    templates.update(case["extra"])
    entry = {"templates": templates, "template": "index.twig", "data": case["data"], "config": case["config"]}
    if case["sandbox"] is not None:
        entry["sandbox"] = case["sandbox"]
    cases.append(entry)

req = json.dumps({"mode": "ext", "cases": cases}, ensure_ascii=False)
raw = subprocess.run([os.path.join(here, "run.sh")], input=req.encode(), capture_output=True, check=True).stdout
res = json.loads(raw)
assert len(res["results"]) == len(CASES)

lines = ["# php: %s" % res["php"], "# twig: %s" % res["twig"]]
for n, (case, r) in enumerate(zip(CASES, res["results"])):
    lines.append("C %d" % n)
    lines.append("T " + jstr(case["tpl"]))
    for name, src in case["extra"].items():
        lines.append("X %s %s" % (name, jstr(src)))
    for k, v in case["config"].items():
        lines.append("F %s %s" % (k, repr_of(v)))
    if case["sandbox"] is not None:
        lines.append("S " + repr_of(case["sandbox"]))
    lines.append("D " + repr_of(case["data"] if case["data"] else {}))
    if "output" in r:
        lines.append("O " + jstr(r["output"]))
    else:
        lines.append("E " + jstr(r["error"]))
    for d in r["deprecations"]:
        lines.append("P " + jstr(d))
path = os.path.join(root, "conformance/golden/render-ext.golden")
open(path, "w", encoding="utf-8").write("\n".join(lines) + "\n")
print("wrote", path, len(CASES), "cases,", sum(1 for r in res["results"] if "error" in r), "errors")
