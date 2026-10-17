#!/usr/bin/env python3
"""Regenerates conformance/golden/php-semantics.golden from the PHP oracle.

Usage: python3 tools/php-oracle/gen_php_semantics_golden.py
Cross product of the operators and a pool of PHP values; consumed by
crates/twig/tests/php_semantics_golden.rs (no PHP needed at test time).

Format:
  # key: value            header lines (php, twig, precision, serialize_precision)
  P <index> <repr>        the value pool (repr: null|true|false|i:N|f:X|s:"..."|[k=>v,...])
  C <op> <a> <b> <result> binary operator over pool indexes; result is a repr or !Class: message
  U <op> <a> <result>     unary operator
"""
import json
import os
import subprocess
import sys

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.dirname(os.path.dirname(here))

I = lambda v: ["int", str(v)]
F = lambda v: ["float", v]
S = lambda v: ["str", v]
A = lambda *items: ["arr", [[i, x] for i, x in enumerate(items)]]
M = lambda **kw: ["arr", [[k, x] for k, x in kw.items()]]

POOL = [
    ["null"], ["bool", True], ["bool", False], I(0), I(1), I(-1), I(3),
    F("0.0"), F("-0.0"), F("1.5"), F("7.5"), S(""), S("0"), S("0.0"), S("1e3"),
    S(" 1"), S("1 "), S("abc"), S("5 apples"), S("01"), A(), A(I(1)),
    A(I(1), I(2)), A(I(1), I(3)), M(a=I(1)), I(9223372036854775807),
    I(-9223372036854775808), F("1e25"), F("INF"), F("NAN"),
]

BINARY = ["==", "!=", "<", ">", "<=", ">=", "<=>", "===", "!==", "+", "-", "*", "/",
          "//", "%", "**", "~", "b-and", "b-or", "b-xor", "in", "not in",
          "starts with", "ends with"]
UNARY = [("neg", "-a"), ("pos", "+a"), ("not", "not a"), ("bool", "not (not a)"),
         ("elvis", "a ?: 'E'")]

ops = [{"name": op, "tpl": "{{ (a %s b)|repr }}" % op, "arity": 2} for op in BINARY]
ops += [{"name": n, "tpl": "{{ (%s)|repr }}" % e, "arity": 1} for n, e in UNARY]

req = json.dumps({"mode": "semantics", "pool": POOL, "ops": ops})
out = subprocess.run([os.path.join(here, "run.sh")], input=req.encode(), capture_output=True, check=True).stdout
res = json.loads(out)

lines = ["# php: %s" % res["php"], "# twig: %s" % res["twig"],
         "# precision: %s" % res["precision"], "# serialize_precision: %s" % res["serialize_precision"]]
for i, r in enumerate(res["pool"]):
    lines.append("P %d %s" % (i, r))
for op, a, b, result in res["cases"]:
    if b < 0:
        lines.append("U %s %d %s" % (op.replace(" ", "_"), a, result))
    else:
        lines.append("C %s %d %d %s" % (op.replace(" ", "_"), a, b, result))
path = os.path.join(root, "conformance/golden/php-semantics.golden")
open(path, "w").write("\n".join(lines) + "\n")
print("wrote", path, len(res["cases"]), "cases")
