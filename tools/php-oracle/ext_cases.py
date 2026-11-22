"""Cases for conformance/golden/render-ext.golden (see gen_ext_golden.py).

Expected output, errors and deprecations come from the PHP oracle, never from this file.
"""

CASES = []


def c(tpl, data=None, extra=None, config=None, sandbox=None):
    CASES.append({"tpl": tpl, "data": data or {}, "extra": extra or {}, "config": config or {}, "sandbox": sandbox})


from ext_cases_macros import add as _add_macros  # noqa: E402
from ext_cases_inherit import add as _add_inherit  # noqa: E402
from ext_cases_sandbox import add as _add_sandbox  # noqa: E402
from ext_cases_tags import add as _add_tags  # noqa: E402

_add_macros(c)
_add_inherit(c)
_add_sandbox(c)
_add_tags(c)
