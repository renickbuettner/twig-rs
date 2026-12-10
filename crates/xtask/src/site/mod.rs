//! `cargo xtask site [--out <dir>]`: renders the GitHub Pages site with twig-rs itself.
//!
//! - `site/templates/pages/*.twig` become `<out>/<name>.html` (flat, so every link is relative).
//! - `site/examples/<tag>/` holds one runnable example per tag: `main.twig` plus any templates it
//!   extends or includes. Each example is rendered at build time, so the output shown next to the
//!   code is real. A directory with `policy.txt` (`tags: ...` and `filters: ...` lines) renders
//!   under a strict `Sandbox` with that allow-list; a refusal is shown as the output.
//! - `site/extensions/<name>/` holds the examples of the extensions page, laid out the same way.
//!   They render with every optional extension registered ([`register_extensions`]); the tag
//!   examples keep a bare environment, so `guard` still shows its fallback.
//! - `site/usecases/<name>/` holds the examples of the use-cases page. They render like the
//!   extension examples plus a `csv` escaping strategy ([`register_use_cases`]), and their output
//!   keeps its blank lines and indentation, which matter in mail text, CSV, YAML or label code.
//!   An empty `tidy` file in an example's directory tidies it like HTML instead.
//! - `site/assets/` is copied to `<out>/assets/`.

mod highlight;
mod json;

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

    let examples = render_examples(&site.join("examples"), |_| Ok(()), Output::Tidy)?;
    let extension_examples =
        render_examples(&site.join("extensions"), register_extensions, Output::Tidy)?;
    let use_case_examples = render_examples(
        &site.join("usecases"),
        register_use_cases,
        Output::AsRendered,
    )?;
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
    env.add_global("extension_examples", Value::array(extension_examples));
    env.add_global("use_case_examples", Value::array(use_case_examples));

    if out.exists() {
        fs::remove_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;

    let languages = catalogues(&site.join("content"))?;
    let stems: Vec<String> = sorted_entries(&site.join("templates/pages"))?
        .iter()
        .filter(|page| page.extension().and_then(|e| e.to_str()) == Some("twig"))
        .filter_map(|page| Some(page.file_stem()?.to_str()?.to_owned()))
        .collect();
    let mut pages = 0;
    for language in &languages {
        // English sits at the root, so its addresses stay; the others in a folder each.
        let (dir, base) = if language.code == DEFAULT_LANGUAGE {
            (out.clone(), "")
        } else {
            (out.join(&language.code), "../")
        };
        for stem in &stems {
            let others = languages.iter().map(|other| {
                let folder = if other.code == DEFAULT_LANGUAGE {
                    String::new()
                } else {
                    format!("{}/", other.code)
                };
                let mut entry = other.describe();
                entry.insert_str("href", Value::str(format!("{base}{folder}{stem}.html")));
                entry.insert_str("current", Value::from(other.code == language.code));
                Value::array(entry)
            });
            let mut context = Array::new();
            context.insert_str("page", Value::str(stem));
            context.insert_str("base", Value::str(base));
            context.insert_str("lang", Value::array(language.describe()));
            context.insert_str("languages", Value::list(others));
            context.insert_str("t", language.messages.to_value());
            let html = env
                .render(&format!("pages/{stem}.twig"), &context)
                .map_err(|e| format!("pages/{stem}.twig ({}): {e}", language.code))?;
            write(&dir.join(format!("{stem}.html")), &html)?;
            pages += 1;
        }
    }
    copy_dir(&site.join("assets"), &out.join("assets"))?;
    write(&out.join(".nojekyll"), "")?;
    let links = check_links(&out)?;
    println!(
        "site: {pages} pages in {} languages, {links} internal links -> {}",
        languages.len(),
        out.display()
    );
    Ok(())
}

/// The language whose catalogue is the reference and whose pages sit at the root.
const DEFAULT_LANGUAGE: &str = "en";

struct Language {
    /// The file name without `.json`; also the folder of the pages.
    code: String,
    messages: json::Json,
}

impl Language {
    fn meta(&self, key: &str) -> &str {
        self.messages
            .get("meta")
            .and_then(|meta| meta.get(key))
            .and_then(json::Json::text)
            .unwrap_or_default()
    }

    /// `{code, name, tag}`: the folder, the language's own name, and its BCP 47 tag.
    fn describe(&self) -> Array {
        let mut entry = Array::new();
        entry.insert_str("code", Value::str(&self.code));
        entry.insert_str("name", Value::str(self.meta("name")));
        entry.insert_str("tag", Value::str(self.meta("tag")));
        entry
    }
}

/// Reads `content/<language>.json`, English first. Every catalogue must hold exactly the
/// keys of the English one, so a page cannot fall back to another language unnoticed.
fn catalogues(dir: &Path) -> Result<Vec<Language>, String> {
    let mut languages = Vec::new();
    for file in sorted_entries(dir)? {
        if file.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let code = file
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_owned();
        let messages =
            json::Json::parse(&read(&file)?).map_err(|e| format!("{}: {e}", file.display()))?;
        languages.push(Language { code, messages });
    }
    languages.sort_by_key(|language| language.code != DEFAULT_LANGUAGE);
    let english = languages
        .first()
        .filter(|language| language.code == DEFAULT_LANGUAGE)
        .ok_or("content/en.json is missing")?;
    let mut problems = Vec::new();
    for language in &languages {
        let mut found = Vec::new();
        english
            .messages
            .shape_differences(&language.messages, "", &mut found);
        problems.extend(
            found
                .iter()
                .map(|each| format!("content/{}.json: {each}", language.code)),
        );
    }
    if problems.is_empty() {
        Ok(languages)
    } else {
        Err(problems.join("\n"))
    }
}

/// Every `href` and `src` in the output that points into the site names a file that exists.
fn check_links(out: &Path) -> Result<usize, String> {
    let mut checked = 0;
    let mut broken = Vec::new();
    let mut folders = vec![out.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for path in sorted_entries(&folder)? {
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("html") {
                continue;
            }
            let html = read(&path)?;
            for attribute in [" href=\"", " src=\""] {
                for rest in html.split(attribute).skip(1) {
                    let target = rest.split('"').next().unwrap_or_default();
                    let file = target.split('#').next().unwrap_or_default();
                    if file.is_empty() || target.contains("://") || target.starts_with("mailto:") {
                        continue;
                    }
                    checked += 1;
                    if !folder.join(file).is_file() {
                        broken.push(format!("{}: {target}", path.display()));
                    }
                }
            }
        }
    }
    if broken.is_empty() {
        Ok(checked)
    } else {
        Err(format!("broken links:\n{}", broken.join("\n")))
    }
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

/// The environment setup of a group of examples.
type Setup = fn(&mut Environment) -> Result<(), String>;

/// Every optional extension, configured as the snippets on the extensions page show it.
fn register_extensions(env: &mut Environment) -> Result<(), String> {
    use twig_rs::ext::{
        DebugExtension, HtmlExtension, MapTranslator, ObfuscateExtension, StringExtension,
        StringLoaderExtension, TranslationExtension,
    };
    let translator = MapTranslator::new()
        .with_message("cart.items", "%count% items in your cart")
        .with_message("greeting", "Hello %name%!");
    env.add_extension(StringExtension::new())?;
    env.add_extension(HtmlExtension::new())?;
    env.add_extension(TranslationExtension::new(translator))?;
    env.add_extension(ObfuscateExtension::new())?;
    env.add_extension(DebugExtension)?;
    env.add_extension(StringLoaderExtension)?;
    env.add_extension(twig_intl::IntlExtension::new().with_default_locale("de-DE"))?;
    env.add_extension(twig_rs_markdown::MarkdownExtension::new())?;
    env.add_extension(twig_encoding::EncodingExtension::new())?;
    Ok(())
}

/// The optional extensions plus the `csv` strategy the use-cases page shows: a field in double
/// quotes, inner quotes doubled (RFC 4180).
fn register_use_cases(env: &mut Environment) -> Result<(), String> {
    register_extensions(env)?;
    env.set_escaper("csv", |value, _charset| {
        Ok(format!("\"{}\"", value.replace('"', "\"\"")))
    });
    Ok(())
}

/// How the rendered output of an example is shown.
#[derive(Clone, Copy)]
enum Output {
    /// Blank lines dropped and the common indentation removed, for HTML.
    Tidy,
    /// Only leading and trailing blank lines dropped.
    AsRendered,
}

/// Renders every `<dir>/<name>/main.twig` and returns `{name: {files, output, ...}}`.
fn render_examples(dir: &Path, setup: Setup, shown: Output) -> Result<Array, String> {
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
                render_one(&example, setup).map_err(|e| format!("example {name}: {e}"))?,
                false,
            )
        };
        let shown = if example.join("tidy").exists() {
            Output::Tidy
        } else {
            shown
        };
        let output = match shown {
            Output::Tidy => tidy(&output),
            Output::AsRendered => output.trim_matches('\n').trim_end().to_owned(),
        };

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

fn render_one(dir: &Path, setup: Setup) -> Result<String, String> {
    let mut env = Environment::new();
    setup(&mut env)?;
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
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}
