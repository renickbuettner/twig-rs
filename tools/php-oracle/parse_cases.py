"""Inputs for the parser differential test (see gen_parse_golden.py).

CASES is a list of (template, profile). Profile "default" = Core+Escaper extensions only;
"fixtures" = the environment of Twig's upstream integration tests.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from parse_cases_expr import EXPR  # noqa: E402
from parse_cases_misc import MISC  # noqa: E402
from parse_cases_tags import TAGS  # noqa: E402
from parse_cases_tags2 import TAGS2  # noqa: E402


def _norm(x):
    return x if isinstance(x, tuple) else (x, "default")


CASES = []
_seen = set()
for _c in TAGS + TAGS2 + EXPR + MISC:
    _c = _norm(_c)
    if _c not in _seen:
        _seen.add(_c)
        CASES.append(_c)

if __name__ == "__main__":
    print(len(CASES))
