//! `conformance/php-only.toml`: why each skipped fixture is skipped, and the parity figure
//! `pass / (total - excluded)`.

use super::{Status, StatusMap};
use std::collections::BTreeMap;

/// Why a fixture is excluded from the parity denominator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Needs a PHP runtime facility with no Rust equivalent.
    PhpOnly,
    /// The fixture's own `--CONDITION--` is false on the pinned oracle.
    ConditionFalse,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub kind: Kind,
    pub reason: String,
}

pub type Classification = BTreeMap<String, Entry>;

/// Parses the file: `["fixture"]` headers followed by `kind = "..."` and `reason = "..."`.
pub fn parse(text: &str) -> Result<Classification, String> {
    let mut out = Classification::new();
    let mut current: Option<(String, Option<Kind>, Option<String>)> = None;
    let mut finish = |cur: Option<(String, Option<Kind>, Option<String>)>| -> Result<(), String> {
        if let Some((name, kind, reason)) = cur {
            let kind = kind.ok_or(format!("php-only.toml: `{name}` has no valid kind"))?;
            let reason = reason
                .filter(|r| !r.is_empty())
                .ok_or(format!("php-only.toml: `{name}` has no reason"))?;
            out.insert(name, Entry { kind, reason });
        }
        Ok(())
    };
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix("[\"").and_then(|l| l.strip_suffix("\"]")) {
            finish(current.take())?;
            current = Some((name.to_owned(), None, None));
            continue;
        }
        let bad = || format!("php-only.toml line {}: invalid entry", i + 1);
        let (key, value) = line.split_once(" = ").ok_or_else(bad)?;
        let value = value
            .trim()
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .ok_or_else(bad)?;
        let (_, kind, reason) = current.as_mut().ok_or_else(bad)?;
        match key.trim() {
            "kind" => {
                *kind = match value {
                    "php-only" => Some(Kind::PhpOnly),
                    "condition-false" => Some(Kind::ConditionFalse),
                    _ => return Err(bad()),
                }
            }
            "reason" => *reason = Some(value.to_owned()),
            _ => return Err(bad()),
        }
    }
    finish(current)?;
    Ok(out)
}

/// The counted outcome of a run.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Parity {
    pub total: usize,
    pub pass: usize,
    pub php_only: usize,
    pub condition_false: usize,
    /// Skips (or failures) that are not classified: real gaps.
    pub open: usize,
    /// Classified entries whose fixture does not skip (stale), or is unknown.
    pub stale: Vec<String>,
}

impl Parity {
    /// `pass / (total - excluded)` in percent.
    pub fn percent(&self) -> f64 {
        let counted = self.total - self.php_only - self.condition_false;
        if counted == 0 {
            return 100.0;
        }
        self.pass as f64 * 100.0 / counted as f64
    }

    pub fn line(&self) -> String {
        format!(
            "parity {}/{} = {:.1}% (excluded: {} php-only, {} condition-false; open gaps: {})",
            self.pass,
            self.total - self.php_only - self.condition_false,
            self.percent(),
            self.php_only,
            self.condition_false,
            self.open
        )
    }
}

pub fn parity(actual: &StatusMap, classes: &Classification) -> Parity {
    let mut p = Parity {
        total: actual.len(),
        ..Parity::default()
    };
    for (name, st) in actual {
        match (st, classes.get(name)) {
            (Status::Pass, None) => p.pass += 1,
            (Status::Skip, Some(e)) if e.kind == Kind::PhpOnly => p.php_only += 1,
            (Status::Skip, Some(_)) => p.condition_false += 1,
            (_, Some(_)) => p.stale.push(name.clone()),
            (_, None) => p.open += 1,
        }
    }
    p.stale
        .extend(classes.keys().filter(|k| !actual.contains_key(*k)).cloned());
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "# c\n[\"a.test\"]\nkind = \"php-only\"\nreason = \"spl\"\n\n[\"b.test\"]\nkind = \"condition-false\"\nreason = \"v\"\n";

    #[test]
    fn parses_and_counts() {
        let c = parse(TEXT).unwrap_or_default();
        assert_eq!(c.len(), 2);
        let actual: StatusMap = [
            ("a.test", Status::Skip),
            ("b.test", Status::Skip),
            ("c.test", Status::Pass),
            ("d.test", Status::Skip),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v))
        .collect();
        let p = parity(&actual, &c);
        assert_eq!(
            (p.total, p.pass, p.php_only, p.condition_false, p.open),
            (4, 1, 1, 1, 1)
        );
        assert!(p.stale.is_empty());
        assert!((p.percent() - 50.0).abs() < 1e-9);
        assert!(
            p.line()
                .contains("excluded: 1 php-only, 1 condition-false; open gaps: 1")
        );
    }

    #[test]
    fn stale_entries_are_reported() {
        let c = parse(TEXT).unwrap_or_default();
        let actual: StatusMap = [("a.test", Status::Pass)]
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect();
        let p = parity(&actual, &c);
        assert_eq!(p.stale, ["a.test", "b.test"]);
        assert!((Parity::default().percent() - 100.0).abs() < 1e-9);
    }

    #[test]
    fn rejects_malformed_files() {
        for bad in [
            "[\"a\"]\nkind = \"php-only\"\n",
            "[\"a\"]\nreason = \"x\"\n",
            "[\"a\"]\nkind = \"weird\"\nreason = \"x\"\n",
            "kind = \"php-only\"\n",
            "[\"a\"]\nnope\n",
            "[\"a\"]\nkind = php-only\n",
            "[\"a\"]\nother = \"x\"\n",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
