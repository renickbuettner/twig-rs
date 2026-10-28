"""Shared helpers of the render golden generators (see gen_render_golden.py)."""
import json
import os
import subprocess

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


def oracle_cases(cases):
    out = []
    for case in cases:
        templates = {"index.twig": case["tpl"]}
        templates.update(case["extra"])
        entry = {"templates": templates, "template": "index.twig", "data": case["data"], "config": case["config"]}
        for k in ("setup",):
            if case.get(k):
                entry[k] = case[k]
        out.append(entry)
    return out



NOISE = ("\nWarning: ", "\nNotice: ", "\nDeprecated: ", "\nFatal error: ")


def generate(cases, path):
    req = json.dumps({"mode": "render", "cases": oracle_cases(cases)}, ensure_ascii=False)
    raw = subprocess.run([os.path.join(here, "run.sh")], input=req.encode(), capture_output=True, check=True).stdout
    res = json.loads(raw)
    assert len(res["results"]) == len(cases)
    # PHP diagnostics embed host paths and line numbers; such cases cannot be replayed.
    kept = [(c, r) for c, r in zip(cases, res["results"]) if not any(n in r.get("output", "") for n in NOISE)]
    print("dropped", len(cases) - len(kept), "cases whose output carries PHP diagnostics")
    cases = [c for c, _ in kept]
    res["results"] = [r for _, r in kept]

    lines = ["# php: %s" % res["php"], "# twig: %s" % res["twig"]]
    for n, (case, r) in enumerate(zip(cases, res["results"])):
        lines.append("C %d" % n)
        lines.append("T " + jstr(case["tpl"]))
        for name, src in case["extra"].items():
            lines.append("X %s %s" % (name, jstr(src)))
        for k, v in case["config"].items():
            lines.append("F %s %s" % (k, repr_of(v)))
        for k, v in (case.get("setup") or {}).items():
            lines.append("S %s %s" % (k, repr_of(v)))
        lines.append("D " + repr_of(case["data"] if case["data"] else {}))
        if "output" in r:
            lines.append("O " + jstr(r["output"]))
        else:
            lines.append("E " + jstr(r["error"]))
    open(path, "w", encoding="utf-8").write("\n".join(lines) + "\n")
    print("wrote", path, len(cases), "cases,", sum(1 for r in res["results"] if "error" in r), "errors")
