"""Shared helpers for the golden generators (JSON string escaping and the value repr)."""
import json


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
            if k.lstrip("-").isdigit() and k == str(int(k)):
                return "i:%s" % k
            return "s:" + jstr(k)

        return "[" + ",".join("%s=>%s" % (key(k), repr_of(x)) for k, x in v.items()) + "]"
    raise TypeError(v)
