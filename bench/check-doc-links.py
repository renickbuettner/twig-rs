#!/usr/bin/env python3
"""Checks relative markdown links, mermaid fence balance and line counts of the given files (default: docs/*.md)."""
import pathlib, re, sys
root = pathlib.Path(__file__).resolve().parent.parent
files = [pathlib.Path(a) for a in sys.argv[1:]] or sorted((root / "docs").glob("*.md"))
bad = 0
for f in files:
    f = f.resolve(); text = f.read_text(); lines = text.count("\n")
    if lines >= 500: print(f"{f.name}: {lines} lines (>= 500)"); bad += 1
    if text.count("```") % 2: print(f"{f.name}: unbalanced code fences"); bad += 1
    for m in re.finditer(r"\]\(([^)\s]+)\)", text):
        t = m.group(1)
        if re.match(r"[a-z]+:", t) or t.startswith("#"): continue
        path, _, frag = t.partition("#")
        tgt = (f.parent / path).resolve()
        if not tgt.exists(): print(f"{f.name}: broken link {t}"); bad += 1
        elif frag and tgt.suffix == ".md":
            heads = {re.sub(r"[^a-z0-9_ -]", "", h.lower()).strip().replace(" ", "-") for h in re.findall(r"^#+ (.*)$", tgt.read_text(), re.M)}
            if frag not in heads: print(f"{f.name}: missing anchor {t}"); bad += 1
print("ok" if not bad else f"{bad} problem(s)")
sys.exit(1 if bad else 0)
