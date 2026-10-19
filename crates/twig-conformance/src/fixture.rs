use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// One `--DATA--`/`--CONFIG--`/`--EXPECT--` group of a fixture.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Case {
    /// PHP source (`return [...]`) producing the template context.
    pub data: String,
    /// PHP source (`return [...]`) with environment options.
    pub config: String,
    pub expect: String,
}

/// A parsed `.test` fixture.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fixture {
    /// Path relative to the fixtures directory, e.g. `filters/join.test`.
    pub name: String,
    pub title: String,
    pub condition: String,
    pub deprecation: String,
    /// Template name -> source. The main template is named `index.twig`.
    pub templates: BTreeMap<String, String>,
    /// Template names in definition order (`array_keys($templateSources)`).
    pub template_order: Vec<String>,
    pub cases: Vec<Case>,
    /// `Some` for fixtures that expect an exception (`Class: message`).
    pub exception: Option<String>,
    /// `.legacy.test` fixtures use deprecated features and do not gate parity.
    pub legacy: bool,
}

/// Splits a marker line such as `--TEMPLATE(base.twig)--` into `(NAME, arg)`.
fn marker(line: &str) -> Option<(&str, Option<&str>)> {
    let inner = line.trim_end().strip_prefix("--")?.strip_suffix("--")?;
    let (name, arg) = match inner.find('(') {
        Some(i) => (&inner[..i], Some(inner[i + 1..].strip_suffix(')')?)),
        None => (inner, None),
    };
    let known = [
        "TEST",
        "CONDITION",
        "DEPRECATION",
        "TEMPLATE",
        "DATA",
        "CONFIG",
        "EXPECT",
        "EXCEPTION",
    ];
    (!name.is_empty() && known.contains(&name)).then_some((name, arg))
}

pub fn parse(name: &str, source: &str) -> Result<Fixture, String> {
    let mut fx = Fixture {
        name: name.to_owned(),
        legacy: name.contains(".legacy.test"),
        ..Fixture::default()
    };
    let mut current: Option<(&str, Option<&str>)> = None;
    let mut buf = String::new();
    let mut case = Case::default();
    let mut case_open = false;

    macro_rules! flush {
        () => {
            if let Some((sec, arg)) = current.take() {
                let body = std::mem::take(&mut buf);
                let trimmed = body.trim().to_owned();
                match sec {
                    "TEST" => fx.title = trimmed,
                    "CONDITION" => fx.condition = trimmed,
                    "DEPRECATION" => fx.deprecation = trimmed,
                    // Template bodies keep their exact bytes minus the marker's newline.
                    "TEMPLATE" => {
                        let key = arg.filter(|a| !a.is_empty()).unwrap_or("index.twig");
                        if !fx.templates.contains_key(key) {
                            fx.template_order.push(key.to_owned());
                        }
                        fx.templates.insert(key.to_owned(), body);
                    }
                    "DATA" => {
                        if case_open {
                            fx.cases.push(std::mem::take(&mut case));
                        }
                        case.data = trimmed;
                        case_open = true;
                    }
                    "CONFIG" => case.config = trimmed,
                    "EXPECT" => case.expect = body,
                    "EXCEPTION" => fx.exception = Some(trimmed),
                    _ => unreachable!(),
                }
            }
        };
    }

    for line in source.split_inclusive('\n') {
        if let Some(m) = marker(line) {
            flush!();
            current = Some(m);
        } else if current.is_some() {
            buf.push_str(line);
        }
    }
    flush!();
    if case_open {
        fx.cases.push(case);
    }

    if fx.title.is_empty() || fx.templates.is_empty() {
        return Err(format!("fixture {name} has no TEST or TEMPLATE section"));
    }
    if fx.exception.is_none() && fx.cases.is_empty() {
        return Err(format!("fixture {name} has neither EXPECT nor EXCEPTION"));
    }
    Ok(fx)
}

/// Loads every `.test` file below `dir` (sorted by relative path).
pub fn load_all(dir: &Path) -> io::Result<Vec<Fixture>> {
    let mut files = Vec::new();
    collect(dir, &mut files)?;
    files.sort();
    files
        .iter()
        .map(|p| {
            let rel = p
                .strip_prefix(dir)
                .unwrap_or(p)
                .to_string_lossy()
                .into_owned();
            let src = fs::read_to_string(p)?;
            parse(&rel, &src).map_err(io::Error::other)
        })
        .collect()
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "test") {
            out.push(path);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_simple_fixture() {
        let fx = parse(
            "a.test",
            "--TEST--\nHello\n--TEMPLATE--\n{{ a }}\n--DATA--\nreturn ['a' => 1]\n--EXPECT--\n1\n",
        )
        .unwrap();
        assert_eq!(fx.title, "Hello");
        assert_eq!(fx.templates["index.twig"], "{{ a }}\n");
        assert_eq!(fx.cases.len(), 1);
        assert_eq!(fx.cases[0].expect, "1\n");
    }

    #[test]
    fn parses_named_templates_and_exception() {
        let fx = parse(
            "b.test",
            "--TEST--\nT\n--TEMPLATE--\n{% extends 'x' %}\n--TEMPLATE(x)--\nX\n--DATA--\nreturn []\n--EXCEPTION--\nTwig\\Error\\LoaderError: boom\n",
        )
        .unwrap();
        assert_eq!(fx.templates.len(), 2);
        assert!(fx.exception.unwrap().starts_with("Twig"));
    }

    #[test]
    fn parses_multiple_cases() {
        let fx = parse(
            "c.test",
            "--TEST--\nT\n--TEMPLATE--\n{{ a }}\n--DATA--\nreturn ['a'=>1]\n--EXPECT--\n1\n--DATA--\nreturn ['a'=>2]\n--CONFIG--\nreturn []\n--EXPECT--\n2\n",
        )
        .unwrap();
        assert_eq!(fx.cases.len(), 2);
        assert_eq!(fx.cases[1].config, "return []");
    }
}
