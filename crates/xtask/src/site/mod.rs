//! `cargo xtask site [--out <dir>]`: renders the GitHub Pages site with twig-rs itself.
//!
//! - `site/templates/pages/*.twig` become `<out>/<name>.html` (flat, so every link is relative).
//! - `site/examples/<tag>/` holds one runnable example per tag: `main.twig` plus any templates it
//!   extends or includes. Each example is rendered at build time, so the output shown next to the
//!   code is real. A directory with `policy.txt` (`tags: ...` and `filters: ...` lines) renders
//!   under a strict `Sandbox` with that allow-list; a refusal is shown as the output.
//! - `site/assets/` is copied to `<out>/assets/`.

mod highlight;

use std::fs;
use std::path::{Path, PathBuf};

use twig_rs::env::{Autoescape, EnvironmentOptions};
use twig_rs::loader::FilesystemLoader;
use twig_rs::{Array, Environment, ErrorKind, Sandbox, SecurityPolicy, Value};

pub fn build(mut args: impl Iterator<Item = String>) -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|e| format!("workspace root: {e}"))?;
    let site = root.join("site");
    let mut out = site.join("dist");
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => out = PathBuf::from(args.next().ok_or("--out needs a directory")?),
            other => return Err(format!("site: unknown argument {other}")),
        }
    }
    // The output directory is emptied first: never one that holds the sources.
    let target = out.canonicalize().unwrap_or_else(|_| out.clone());
    if site.starts_with(&target) || root.starts_with(&target) || target.parent().is_none() {
        return Err(format!(
            "site: --out {} would delete sources",
            out.display()
        ));
    }

    let examples = render_examples(&site.join("examples"))?;
    // Strict: a misspelt variable or a tag without an example fails the build.
    let mut env = Environment::with_options(EnvironmentOptions {
        strict_variables: true,
        ..EnvironmentOptions::default()
    });
    let loader = FilesystemLoader::empty(None);
    loader
        .add_path(site.join("templates"), "__main__")
        .map_err(|e| e.to_string())?;
    env.set_loader(loader);
    env.add_global("site", site_globals(&root)?);
    env.add_global("examples", Value::array(examples));

    if out.exists() {
        fs::remove_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;

    let mut pages = 0;
    for page in sorted_entries(&site.join("templates/pages"))? {
        let Some(stem) = page.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if page.extension().and_then(|e| e.to_str()) != Some("twig") {
            continue;
        }
        let mut context = Array::new();
        context.insert_str("page", Value::str(stem));
        let html = env
            .render(&format!("pages/{stem}.twig"), &context)
            .map_err(|e| format!("pages/{stem}.twig: {e}"))?;
        write(&out.join(format!("{stem}.html")), &html)?;
        pages += 1;
    }
    copy_dir(&site.join("assets"), &out.join("assets"))?;
    write(&out.join(".nojekyll"), "")?;
    println!("site: {pages} pages -> {}", out.display());
    Ok(())
}

fn site_globals(root: &Path) -> Result<Value, String> {
    let manifest = read(&root.join("Cargo.toml"))?;
    let version = manifest
        .split("[workspace.package]")
        .nth(1)
        .and_then(|section| {
            section.lines().find_map(|line| {
                let value = line
                    .trim()
                    .strip_prefix("version")?
                    .trim()
                    .strip_prefix('=')?;
                Some(value.trim().trim_matches('"').to_owned())
            })
        })
        .ok_or("Cargo.toml: no [workspace.package] version")?;
    let minor = version
        .rsplit_once('.')
        .map_or(version.as_str(), |(head, _)| head)
        .to_owned();
    let mut site = Array::new();
    site.insert_str("version", Value::str(&version));
    site.insert_str("version_minor", Value::str(minor));
    site.insert_str(
        "repo",
        Value::str("https://github.com/renickbuettner/twig-rs"),
    );
    site.insert_str("twig_docs", Value::str("https://twig.symfony.com/doc/3.x"));
    Ok(Value::array(site))
}

/// Renders every `examples/<name>/main.twig` and returns `{name: {files, output, ...}}`.
fn render_examples(dir: &Path) -> Result<Array, String> {
    let mut all = Array::new();
    for example in sorted_entries(dir)? {
        if !example.is_dir() {
            continue;
        }
        let name = example
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_owned();
        let mut sources = Vec::new();
        for file in sorted_entries(&example)? {
            let file_name = file
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();
            if file_name.ends_with(".twig") {
                sources.push((file_name.to_owned(), read(&file)?));
            }
        }
        // main.twig first, the templates it pulls in after it.
        sources.sort_by_key(|(file, _)| (file != "main.twig", file.clone()));
        let policy = example.join("policy.txt");
        let (output, refused) = if policy.exists() {
            match render_sandboxed(&example, &read(&policy)?)
                .map_err(|e| format!("example {name}: {e}"))?
            {
                Ok(output) => (output, false),
                Err(refusal) => (refusal, true),
            }
        } else {
            (
                render_one(&example).map_err(|e| format!("example {name}: {e}"))?,
                false,
            )
        };
        let output = tidy(&output);

        let files = sources.iter().map(|(file, source)| {
            let mut entry = Array::new();
            entry.insert_str("name", Value::str(file));
            entry.insert_str("html", Value::str(highlight::twig(source.trim_end())));
            Value::array(entry)
        });
        let mut entry = Array::new();
        entry.insert_str("files", Value::list(files));
        entry.insert_str("output_html", Value::str(highlight::html(&output)));
        entry.insert_str("refused", Value::from(refused));
        all.insert_str(&name, Value::array(entry));
    }
    Ok(all)
}

fn render_one(dir: &Path) -> Result<String, String> {
    let mut env = Environment::new();
    let loader = FilesystemLoader::empty(None);
    loader
        .add_path(dir, "__main__")
        .map_err(|e| e.to_string())?;
    env.set_loader(loader);
    env.render("main.twig", Array::new())
        .map_err(|e| e.to_string())
}

/// Renders `main.twig` under a strict sandbox; `Ok(Err(message))` is the policy's refusal.
fn render_sandboxed(dir: &Path, policy: &str) -> Result<Result<String, String>, String> {
    let list = |key: &str| -> Vec<String> {
        policy
            .lines()
            .find_map(|line| line.strip_prefix(key)?.strip_prefix(':'))
            .map(|items| items.split_whitespace().map(str::to_owned).collect())
            .unwrap_or_default()
    };
    let (tags, filters) = (list("tags"), list("filters"));
    // Automatic escaping would add the `escape` filter, which the policy would have to allow.
    let mut env = Environment::with_options(EnvironmentOptions {
        autoescape: Autoescape::Off,
        ..EnvironmentOptions::default()
    });
    let loader = FilesystemLoader::empty(None);
    loader
        .add_path(dir, "__main__")
        .map_err(|e| e.to_string())?;
    env.set_loader(loader);
    let policy = SecurityPolicy::new()
        .with_strict(true)
        .with_tags(&str_refs(&tags))
        .with_filters(&str_refs(&filters));
    let sandbox = Sandbox::new(env, policy)?;
    // Only the policy's refusal is something to show; any other error is a broken example.
    match sandbox.render("main.twig", &Array::new()) {
        Ok(output) => Ok(Ok(output)),
        Err(e) if e.kind() == ErrorKind::Security => Ok(Err(e.to_string())),
        Err(e) => Err(e.to_string()),
    }
}

fn str_refs(items: &[String]) -> Vec<&str> {
    items.iter().map(String::as_str).collect()
}

/// Drops blank lines and trailing whitespace so rendered output reads like the source.
fn tidy(output: &str) -> String {
    let lines: Vec<&str> = output
        .lines()
        .map(str::trim_end)
        .filter(|line| !line.is_empty())
        .collect();
    let indent = lines
        .iter()
        .map(|l| l.len() - l.trim_start().len())
        .min()
        .unwrap_or(0);
    lines
        .iter()
        .map(|l| &l[indent.min(l.len())..])
        .collect::<Vec<_>>()
        .join("\n")
}

fn sorted_entries(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .map(|e| e.map(|e| e.path()))
        .collect::<Result<_, _>>()
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    entries.sort();
    Ok(entries)
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    for entry in sorted_entries(from)? {
        let target = to.join(entry.file_name().unwrap_or_default());
        if entry.is_dir() {
            copy_dir(&entry, &target)?;
        } else {
            fs::copy(&entry, &target).map_err(|e| format!("{}: {e}", entry.display()))?;
        }
    }
    Ok(())
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}
