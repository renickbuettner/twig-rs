use serde_json::{Value, json};
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

const SEED: u64 = 20_261_209;
const SIZES: [(&str, usize); 3] = [("small", 20), ("medium", 200), ("large", 2_000)];
const WORDS: [&str; 20] = [
    "alpha", "bravo", "cargo", "delta", "echo", "forge", "gamma", "harbor", "iris", "jolt",
    "kernel", "lumen", "matrix", "nova", "orbit", "pixel", "quartz", "relay", "signal", "tango",
];
const TITLES: [&str; 10] = [
    "Tom & Jerry's <Guide>",
    "Quarterly \"Results\"",
    "Ship it",
    "Why caching matters",
    "Rust & PHP",
    "Notes on <b>markup</b>",
    "Release plan",
    "O'Reilly style",
    "Deep dive",
    "Q&A",
];
const NAMES: [&str; 8] = [
    "Ada Lovelace",
    "Grace Hopper",
    "Linus T.",
    "Margaret H.",
    "Dennis R.",
    "Barbara L.",
    "Ken T.",
    "Anita B.",
];
const ROLES: [&str; 4] = ["editor", "author", "admin", "reviewer"];
const CATEGORIES: [(&str, &str); 5] = [
    ("news", "News & Events"),
    ("guides", "Guides"),
    ("releases", "Releases"),
    ("opinion", "Opinion"),
    ("misc", "Misc"),
];
const STATUS: [&str; 5] = ["published", "published", "published", "draft", "archived"];
const TAGS: [&str; 8] = ["php", "rust", "twig", "cms", "perf", "html", "wasm", "ux"];
const EXCERPTS: [&str; 4] = [
    "<p>A <em>short</em> teaser about {w}.</p>",
    "<p>Read <strong>{w}</strong> &amp; more.</p>",
    "<p>No markup here for {w}</p>",
    "<p><a href=\"/x/{w}\">{w}</a> is covered in depth.</p>",
];

struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next(&mut self) -> u64 {
        self.state = self
            .state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.state >> 33
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }
}

fn build(n: usize) -> Value {
    let mut rng = Rng::new(SEED + n as u64);
    let mut articles = Vec::with_capacity(n);
    let mut counts = [0usize; CATEGORIES.len()];
    let mut total_views = 0usize;
    let mut total_comments = 0usize;

    for i in 1..=n {
        let word = rng.pick(&WORDS);
        let mut tags = Vec::new();
        for _ in 0..rng.below(5) {
            let tag = rng.pick(&TAGS);
            if !tags.contains(&tag) {
                tags.push(tag);
            }
        }
        let title = format!("{} {} #{i}", rng.pick(&TITLES), word);
        let category_index = rng.below(CATEGORIES.len());
        let category = CATEGORIES[category_index];
        let author_name = rng.pick(&NAMES);
        let author_role = rng.pick(&ROLES);
        counts[category_index] += 1;
        let excerpt = rng.pick(&EXCERPTS).replace("{w}", word);
        let views = rng.below(500_000);
        let price_cents = rng.below(200_000);
        let status = rng.pick(&STATUS);
        let featured = rng.below(7) == 0;
        let comments = rng.below(300);
        let summary = if rng.below(3) != 0 {
            Value::Null
        } else {
            json!(format!("  Line one of {word}\nLine <two>  "))
        };
        total_views += views;
        total_comments += comments;

        articles.push(json!({
            "id": i,
            "title": title,
            "slug": format!("{word}-{i}"),
            "author": {"name": author_name, "role": author_role},
            "category": category.0,
            "tags": tags,
            "excerpt": excerpt,
            "views": views,
            "price_cents": price_cents,
            "status": status,
            "featured": featured,
            "comments": comments,
            "summary": summary,
        }));
    }

    json!({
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
                    {"label": "News", "url": "/c/news"},
                    {"label": "Guides", "url": "/c/guides"}
                ]},
                {"label": "About & Contact", "url": "/about"}
            ]
        },
        "user": {"name": "Ada <Admin>", "role": "admin", "logged_in": true},
        "page": {
            "title": "All articles & \"more\"",
            "section": "Articles",
            "number": 3,
            "pages": std::cmp::max(1, n.div_ceil(20)),
            "active_category": "guides",
            "hot": ["news", "releases"],
            "overrides": {"cols": 4, "extra": "yes"},
            "crumbs": [
                {"label": "Home", "url": "/"},
                {"label": "Articles & Posts", "url": "/articles"},
                {"label": "Page 3", "url": ""}
            ]
        },
        "categories": CATEGORIES.iter().enumerate().map(|(i, (slug, name))| {
            json!({"slug": slug, "name": name, "count": counts[i]})
        }).collect::<Vec<_>>(),
        "stats": {
            "total": n,
            "views": total_views,
            "comments": total_comments,
            "note": null
        },
        "form": {
            "fields": [
                {"name": "name", "label": "Your name", "type": "text", "value": "O'Brien", "required": true},
                {"name": "email", "label": "E-mail", "type": "email", "value": "a@b.c", "required": true, "max": 80},
                {"name": "topic", "label": "Topic", "type": "select", "value": "b",
                    "options": [
                        {"value": "a", "label": "Bugs"},
                        {"value": "b", "label": "Ideas & more"}
                    ]
                },
                {"name": "msg", "label": "Message", "type": "textarea", "value": "Hi <there>", "rows": 6}
            ],
            "errors": {"email": "must be a valid address"}
        },
        "articles": articles
    })
}

fn write_json(path: &Path, value: &Value) -> Result<(), String> {
    let pretty = serde_json::to_vec_pretty(value).map_err(|error| error.to_string())?;
    let file = File::create(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut output = BufWriter::new(file);
    for line in pretty.split(|byte| *byte == b'\n') {
        let indent = line.iter().take_while(|byte| **byte == b' ').count();
        for _ in 0..indent / 2 {
            output
                .write_all(b" ")
                .map_err(|error| format!("{}: {error}", path.display()))?;
        }
        output
            .write_all(&line[indent..])
            .and_then(|()| output.write_all(b"\n"))
            .map_err(|error| format!("{}: {error}", path.display()))?;
    }
    output
        .flush()
        .map_err(|error| format!("{}: {error}", path.display()))
}

pub fn run(args: &[String]) -> Result<(), String> {
    if args.len() > 1 {
        return Err("usage: rust-bench gen-fixtures [OUTDIR]".to_owned());
    }
    let outdir = args
        .first()
        .map_or_else(|| "examples/complex-layout/data", String::as_str);
    fs::create_dir_all(outdir).map_err(|error| format!("{outdir}: {error}"))?;
    for (name, count) in SIZES {
        let path = Path::new(outdir).join(format!("{name}.json"));
        write_json(&path, &build(count))?;
    }
    Ok(())
}
