#!/usr/bin/env python3
"""Deterministic fixture generator for the complex-layout example.

Usage: generate.py [outdir]   (default: ./data)
Writes small.json, medium.json, large.json with 20 / 200 / 2000 articles.
Uses its own LCG so the output does not depend on the Python version.
Only ints, strings, bools, nulls, lists and maps are emitted (no floats), so PHP
`json_decode` and serde_json yield identical values.
"""
import json
import os
import sys

SIZES = {"small": 20, "medium": 200, "large": 2000}
SEED = 20261209


class Rng:
    def __init__(self, seed):
        self.s = seed & 0xFFFFFFFFFFFFFFFF

    def next(self):
        self.s = (self.s * 6364136223846793005 + 1442695040888963407) & 0xFFFFFFFFFFFFFFFF
        return self.s >> 33

    def below(self, n):
        return self.next() % n

    def pick(self, items):
        return items[self.below(len(items))]


WORDS = ["alpha", "bravo", "cargo", "delta", "echo", "forge", "gamma", "harbor", "iris", "jolt",
         "kernel", "lumen", "matrix", "nova", "orbit", "pixel", "quartz", "relay", "signal", "tango"]
TITLES = ["Tom & Jerry's <Guide>", "Quarterly \"Results\"", "Ship it", "Why caching matters",
          "Rust & PHP", "Notes on <b>markup</b>", "Release plan", "O'Reilly style", "Deep dive", "Q&A"]
NAMES = ["Ada Lovelace", "Grace Hopper", "Linus T.", "Margaret H.", "Dennis R.", "Barbara L.", "Ken T.", "Anita B."]
ROLES = ["editor", "author", "admin", "reviewer"]
CATS = [("news", "News & Events"), ("guides", "Guides"), ("releases", "Releases"),
        ("opinion", "Opinion"), ("misc", "Misc")]
STATUS = ["published", "published", "published", "draft", "archived"]
TAGS = ["php", "rust", "twig", "cms", "perf", "html", "wasm", "ux"]
EXCERPTS = ["<p>A <em>short</em> teaser about {w}.</p>", "<p>Read <strong>{w}</strong> &amp; more.</p>",
            "<p>No markup here for {w}</p>", "<p><a href=\"/x/{w}\">{w}</a> is covered in depth.</p>"]


def build(n):
    r = Rng(SEED + n)
    articles = []
    for i in range(1, n + 1):
        w = r.pick(WORDS)
        tags = []
        for _ in range(r.below(5)):
            t = r.pick(TAGS)
            if t not in tags:
                tags.append(t)
        title = "%s %s #%d" % (r.pick(TITLES), w, i)
        cat = r.pick(CATS)
        art = {
            "id": i,
            "title": title,
            "slug": "%s-%d" % (w, i),
            "author": {"name": r.pick(NAMES), "role": r.pick(ROLES)},
            "category": cat[0],
            "tags": tags,
            "excerpt": r.pick(EXCERPTS).format(w=w),
            "views": r.below(500000),
            "price_cents": r.below(200000),
            "status": r.pick(STATUS),
            "featured": r.below(7) == 0,
            "comments": r.below(300),
            "summary": None if r.below(3) else "  Line one of %s\nLine <two>  " % w,
        }
        articles.append(art)
    counts = {c[0]: 0 for c in CATS}
    for a in articles:
        counts[a["category"]] += 1
    per_page = 20
    return {
        "site": {
            "name": "Twig Bench CMS",
            "tagline": "fast & safe templates",
            "lang": "en",
            "year": 2026,
            "footer_note": "<em>Built with</em> Twig",
            "languages": ["English", "German", "French"],
            "defaults": {"theme": "light", "cols": 3, "flags": ["a", "b"]},
            "menu": [
                {"label": "Home", "url": "/"},
                {"label": "Articles", "url": "/articles", "children": [
                    {"label": "News", "url": "/c/news"}, {"label": "Guides", "url": "/c/guides"}]},
                {"label": "About & Contact", "url": "/about"},
            ],
        },
        "user": {"name": "Ada <Admin>", "role": "admin", "logged_in": True},
        "page": {
            "title": "All articles & \"more\"",
            "section": "Articles",
            "number": 3,
            "pages": max(1, (n + per_page - 1) // per_page),
            "active_category": "guides",
            "hot": ["news", "releases"],
            "overrides": {"cols": 4, "extra": "yes"},
            "crumbs": [{"label": "Home", "url": "/"}, {"label": "Articles & Posts", "url": "/articles"},
                       {"label": "Page 3", "url": ""}],
        },
        "categories": [{"slug": c[0], "name": c[1], "count": counts[c[0]]} for c in CATS],
        "stats": {"total": n, "views": sum(a["views"] for a in articles),
                  "comments": sum(a["comments"] for a in articles), "note": None},
        "form": {
            "fields": [
                {"name": "name", "label": "Your name", "type": "text", "value": "O'Brien", "required": True},
                {"name": "email", "label": "E-mail", "type": "email", "value": "a@b.c", "required": True, "max": 80},
                {"name": "topic", "label": "Topic", "type": "select", "value": "b",
                 "options": [{"value": "a", "label": "Bugs"}, {"value": "b", "label": "Ideas & more"}]},
                {"name": "msg", "label": "Message", "type": "textarea", "value": "Hi <there>", "rows": 6},
            ],
            "errors": {"email": "must be a valid address"},
        },
        "articles": articles,
    }


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "data")
    os.makedirs(out, exist_ok=True)
    for name, n in SIZES.items():
        with open(os.path.join(out, name + ".json"), "w", encoding="utf-8", newline="\n") as f:
            json.dump(build(n), f, indent=1, ensure_ascii=False)
            f.write("\n")


if __name__ == "__main__":
    main()
