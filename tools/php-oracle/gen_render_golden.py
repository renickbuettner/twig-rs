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
import json
import os
import subprocess

from render_cases import CASES

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.dirname(os.path.dirname(here))


def jstr(s):
    return json.dumps(s, ensure_ascii=False)


def repr_of(v):
    if v is None:
        return "null"
    if v is True:
        return "true"
    if v is False:
        return "false"
    if isinstance(v, int):
        return "i:%d" % v
    if isinstance(v, float):
        return "f:%r" % v
    if isinstance(v, str):
        return "s:" + jstr(v)
    if isinstance(v, list):
        return "[" + ",".join("i:%d=>%s" % (i, repr_of(x)) for i, x in enumerate(v)) + "]"
    if isinstance(v, dict):
        def key(k):
            # PHP turns canonical integer strings into integer keys.
            if k.lstrip("-").isdigit() and k == str(int(k)):
                return "i:%s" % k
            return "s:" + jstr(k)

        return "[" + ",".join("%s=>%s" % (key(k), repr_of(x)) for k, x in v.items()) + "]"
    raise TypeError(v)


def oracle_cases():
    out = []
    for case in CASES:
        templates = {"index.twig": case["tpl"]}
        templates.update(case["extra"])
        out.append({"templates": templates, "template": "index.twig", "data": case["data"], "config": case["config"]})
    return out


req = json.dumps({"mode": "render", "cases": oracle_cases()}, ensure_ascii=False)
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
    lines.append("D " + repr_of(case["data"] if case["data"] else {}))
    if "output" in r:
        lines.append("O " + jstr(r["output"]))
    else:
        lines.append("E " + jstr(r["error"]))
path = os.path.join(root, "conformance/golden/render.golden")
open(path, "w", encoding="utf-8").write("\n".join(lines) + "\n")
print("wrote", path, len(CASES), "cases,", sum(1 for r in res["results"] if "error" in r), "errors")
