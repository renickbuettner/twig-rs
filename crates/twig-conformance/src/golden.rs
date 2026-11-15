//! Reader for the parse golden files written by `tools/php-oracle/gen_parse_golden.py`
//! and `gen_parse_fixtures_golden.py`, plus helpers to compare dumps.
//!
//! Format, one record per case:
//!
//! ```text
//! CASE <json string>          template (cases file) or `fixture#template` key (fixtures file)
//! PROFILE <default|fixtures>
//! SOURCE <json string>        optional: the template text (fixtures file)
//! DEPRECATION <json string>   zero or more
//! ERROR <json string>         `Class: message` (instead of a dump)
//! DUMP                        followed by `| <line>` rows, closed by END
//! END
//! ```
//!
//! This file is also `include!`-ed by `crates/twig/tests/parse_golden.rs`, so it
//! only depends on `std`.

/// The PHP result of one parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The normalised AST dump.
    Dump(String),
    /// `Class: message` of the exception.
    Error(String),
}

/// One golden record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub case: String,
    pub profile: String,
    /// The template text, when the file stores it (the fixtures file does).
    pub source: Option<String>,
    pub deprecations: Vec<String>,
    pub outcome: Outcome,
}

/// Decodes a JSON string literal (as written by Python's `json.dumps`).
pub fn json_decode(s: &str) -> Result<String, String> {
    let inner = s
        .strip_prefix('"')
        .and_then(|r| r.strip_suffix('"'))
        .ok_or_else(|| format!("not a JSON string: {s}"))?;
    let mut out = String::new();
    let mut chars = inner.chars();
    let mut pending_high: Option<u32> = None;
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let e = chars.next().ok_or("dangling backslash")?;
        let ch = match e {
            '"' => '"',
            '\\' => '\\',
            '/' => '/',
            'b' => '\u{8}',
            'f' => '\u{c}',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'u' => {
                let hex: String = chars.by_ref().take(4).collect();
                let cp = u32::from_str_radix(&hex, 16).map_err(|e| e.to_string())?;
                if (0xD800..0xDC00).contains(&cp) {
                    pending_high = Some(cp);
                    continue;
                }
                let cp = match pending_high.take() {
                    Some(high) if (0xDC00..0xE000).contains(&cp) => {
                        0x10000 + ((high - 0xD800) << 10) + (cp - 0xDC00)
                    }
                    _ => cp,
                };
                char::from_u32(cp).ok_or("invalid code point")?
            }
            other => return Err(format!("bad escape \\{other}")),
        };
        out.push(ch);
    }
    Ok(out)
}

/// Parses a whole golden file.
pub fn parse_records(text: &str) -> Result<Vec<Record>, String> {
    let mut records = Vec::new();
    let mut current: Option<Record> = None;
    let mut dump: Option<String> = None;
    for (n, line) in text.split('\n').enumerate() {
        if let Some(d) = dump.as_mut() {
            if line == "END" {
                if let Some(rec) = current.as_mut() {
                    rec.outcome = Outcome::Dump(std::mem::take(d));
                }
                dump = None;
            } else if let Some(row) = line.strip_prefix("| ") {
                d.push_str(row);
                d.push('\n');
            } else {
                return Err(format!("line {}: bad dump row", n + 1));
            }
            continue;
        }
        if line.is_empty() {
            continue;
        }
        let (key, rest) = line.split_once(' ').unwrap_or((line, ""));
        match key {
            "CASE" => {
                records.extend(current.take());
                current = Some(Record {
                    case: json_decode(rest)?,
                    profile: "default".to_owned(),
                    source: None,
                    deprecations: Vec::new(),
                    outcome: Outcome::Error(String::new()),
                });
            }
            "PROFILE" | "SOURCE" | "DEPRECATION" | "ERROR" | "DUMP" => {
                let rec = current
                    .as_mut()
                    .ok_or_else(|| format!("line {}: {key} before CASE", n + 1))?;
                match key {
                    "PROFILE" => rec.profile = rest.to_owned(),
                    "SOURCE" => rec.source = Some(json_decode(rest)?),
                    "DEPRECATION" => rec.deprecations.push(json_decode(rest)?),
                    "ERROR" => rec.outcome = Outcome::Error(json_decode(rest)?),
                    _ => dump = Some(String::new()),
                }
            }
            other => return Err(format!("line {}: unknown record type {other}", n + 1)),
        }
    }
    records.extend(current.take());
    Ok(records)
}

/// A short description of where two dumps first differ (with context).
pub fn diff_dumps(expected: &str, actual: &str) -> String {
    let e: Vec<&str> = expected.lines().collect();
    let a: Vec<&str> = actual.lines().collect();
    let first = (0..e.len().max(a.len()))
        .find(|&i| e.get(i) != a.get(i))
        .unwrap_or(0);
    let lo = first.saturating_sub(2);
    let show = |lines: &[&str]| {
        (lo..(first + 3).min(lines.len().max(lo)))
            .filter_map(|i| lines.get(i).map(|l| format!("      {:>4} {l}", i + 1)))
            .collect::<Vec<_>>()
            .join("\n")
    };
    format!(
        "    first difference at dump line {}\n    expected (PHP):\n{}\n    actual (Rust):\n{}",
        first + 1,
        show(&e),
        show(&a)
    )
}

/// Differences between a golden record and the Rust result (empty when identical).
///
/// PHP deprecations raised before an exception are not observable from a Rust
/// error, so they are only compared when PHP produced a dump.
pub fn problems(rec: &Record, outcome: &Outcome, deprecations: &[String]) -> Vec<String> {
    let mut problems = Vec::new();
    match (&rec.outcome, outcome) {
        (Outcome::Dump(e), Outcome::Dump(a)) if e != a => problems.push(diff_dumps(e, a)),
        (Outcome::Error(e), Outcome::Error(a)) if e != a => {
            problems.push(format!("    expected error: {e}\n    actual error:   {a}"));
        }
        (Outcome::Dump(_), Outcome::Error(a)) => {
            problems.push(format!("    PHP parsed it, Rust failed: {a}"));
        }
        (Outcome::Error(e), Outcome::Dump(_)) => {
            problems.push(format!("    PHP failed ({e}), Rust parsed it"));
        }
        _ => {}
    }
    if matches!(rec.outcome, Outcome::Dump(_)) && rec.deprecations != deprecations {
        problems.push(format!(
            "    expected deprecations: {:?}\n    actual deprecations:   {:?}",
            rec.deprecations, deprecations
        ));
    }
    problems
}

/// Reads an allowlist: `<key><TAB><reason>` per line (`#` comments). A key starting
/// with `"` is a JSON string (a template), anything else is used verbatim.
pub fn load_known(path: &str) -> std::collections::BTreeMap<String, String> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let (key, reason) = l.split_once('\t')?;
            let key = if key.starts_with('"') {
                json_decode(key).ok()?
            } else {
                key.to_owned()
            };
            Some((key, reason.to_owned()))
        })
        .collect()
}
