#!/usr/bin/env python3
"""Exports the --DATA-- of upstream fixtures that need PHP code as typed JSON.

Usage: python3 tools/php-oracle/gen_data_export.py
Writes conformance/golden/data/<fixture path with / as __>.<case index>.json, read by the
conformance runner when its PHP-literal parser cannot evaluate a DATA section (see
conformance/golden/data/README.md). Needs podman; the checked-in files are all `cargo test` needs.
"""
import json
import os
import re
import subprocess
import sys

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.dirname(os.path.dirname(here))
fixtures = os.path.join(root, "vendor/twig/tests/Fixtures")
out_dir = os.path.join(root, "conformance/golden/data")

# DATA that the literal parser in crates/twig-conformance/src/phpdata cannot evaluate.
NEEDS_PHP = re.compile(
    r"\$|new class|\bclass \w+|mktime|date_default_timezone_set|__DIR__|opendir|\(object\)|\\x[0-9A-Fa-f]{2}"
    r"|new (?!\\?(?:Twig\\Markup|ArrayObject|ArrayIterator|stdClass)\b)"
)
# Classes defined by IntegrationTest.php (host shims in Rust, not exportable here).
SHIMMED = re.compile(r"Twig\\Tests\\|SimpleXMLElement")


def data_sections(text):
    parts = re.split(r"^--(\w+)--\n", text, flags=re.M)
    sections = list(zip(parts[1::2], parts[2::2]))
    return [body for name, body in sections if name == "DATA"]


def export(code):
    p = subprocess.run([os.path.join(here, "run.sh")], input=json.dumps({"mode": "data", "code": code}).encode(), capture_output=True)
    if p.returncode != 0:
        return {"unsupported": "PHP failed: " + p.stdout.decode(errors="replace")[-200:] + p.stderr.decode(errors="replace")[-200:]}
    return json.loads(p.stdout)


def main():
    os.makedirs(out_dir, exist_ok=True)
    kept, skipped = 0, []
    for base, _, files in os.walk(fixtures):
        for f in sorted(files):
            if not f.endswith(".test"):
                continue
            path = os.path.join(base, f)
            rel = os.path.relpath(path, fixtures)
            text = open(path, encoding="utf-8").read()
            for i, code in enumerate(data_sections(text)):
                if not NEEDS_PHP.search(code) or SHIMMED.search(code):
                    continue
                res = export(code)
                target = os.path.join(out_dir, "%s.%d.json" % (rel.replace("/", "__"), i))
                if "unsupported" in res:
                    skipped.append((rel, i, res["unsupported"]))
                    if os.path.exists(target):
                        os.remove(target)
                    continue
                res["code"] = code.strip()
                with open(target, "w", encoding="utf-8") as fh:
                    json.dump(res, fh, ensure_ascii=False, indent=1, sort_keys=True)
                    fh.write("\n")
                kept += 1
    print("exported", kept, "data sections")
    for rel, i, why in skipped:
        print("  not exportable: %s #%d: %s" % (rel, i, why), file=sys.stderr)


main()
