use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;
use twig_conformance::status::{self, Status, StatusMap, Violation};
use twig_conformance::{load_all, runner};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Groups reasons so numbers and quoted names do not split identical causes.
fn group_key(reason: &str) -> String {
    let mut out = String::new();
    let mut in_quote = false;
    for c in reason.chars() {
        match c {
            '`' | '"' => {
                in_quote = !in_quote;
                out.push(c);
            }
            _ if in_quote => {}
            d if d.is_ascii_digit() => {}
            c => out.push(c),
        }
    }
    out.chars().take(110).collect()
}

fn report(results: &BTreeMap<String, runner::Outcome>) {
    let mut groups: BTreeMap<(Status, String), Vec<&str>> = BTreeMap::new();
    for (name, o) in results {
        if o.status != Status::Pass {
            groups
                .entry((o.status, group_key(&o.reason)))
                .or_default()
                .push(name);
        }
    }
    let mut rows: Vec<_> = groups.into_iter().collect();
    rows.sort_by_key(|((st, _), v)| (*st, std::cmp::Reverse(v.len())));
    for ((st, reason), names) in rows {
        let sample: Vec<&str> = names.iter().take(3).copied().collect();
        println!(
            "{:>4} {} {reason}  e.g. {}",
            names.len(),
            st.as_str(),
            sample.join(", ")
        );
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let update = args.iter().any(|a| a == "--update");
    let want_report = args.iter().any(|a| a == "--report");
    let fixtures = match load_all(&root().join("vendor/twig/tests/Fixtures")) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("cannot load fixtures (run `git submodule update --init`): {e}");
            return ExitCode::from(2);
        }
    };
    let results: BTreeMap<String, runner::Outcome> = fixtures
        .iter()
        .map(|f| (f.name.clone(), runner::run(f)))
        .collect();
    let actual: StatusMap = results.iter().map(|(n, o)| (n.clone(), o.status)).collect();
    let count = |s: Status| actual.values().filter(|v| **v == s).count();
    println!(
        "{} fixtures: {} pass, {} fail, {} skip",
        actual.len(),
        count(Status::Pass),
        count(Status::Fail),
        count(Status::Skip)
    );
    let classes = std::fs::read_to_string(root().join("conformance/php-only.toml"))
        .map_err(|e| e.to_string())
        .and_then(|t| status::parse_php_only(&t))
        .unwrap_or_else(|e| {
            eprintln!("cannot read php-only.toml: {e}");
            std::process::exit(2);
        });
    let parity = status::parity(&actual, &classes);
    println!("{}", parity.line());
    for n in &parity.stale {
        eprintln!("STALE php-only.toml entry {n}");
    }
    if want_report {
        report(&results);
    }
    for a in args.iter().filter_map(|a| a.strip_prefix("--show=")) {
        for (n, o) in results.iter().filter(|(n, _)| n.contains(a)) {
            println!("{n}: {} {}", o.status.as_str(), o.reason);
        }
    }

    let path = root().join("conformance/status.toml");
    if update {
        let expected = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| status::parse(&t).ok())
            .unwrap_or_default();
        let regressions: Vec<_> = status::check(&expected, &actual)
            .into_iter()
            .filter(|v| matches!(v, Violation::Regression(_)))
            .collect();
        for v in &regressions {
            if let Violation::Regression(n) = v {
                eprintln!("REGRESSION {n}");
            }
        }
        if !regressions.is_empty() {
            eprintln!("refusing to update status.toml with regressions");
            return ExitCode::FAILURE;
        }
        let reasons: BTreeMap<String, String> = results
            .iter()
            .map(|(n, o)| (n.clone(), o.reason.clone()))
            .collect();
        if let Err(e) = std::fs::write(&path, status::render_with_reasons(&actual, &reasons)) {
            eprintln!("cannot write status.toml: {e}");
            return ExitCode::from(2);
        }
        println!("updated {}", path.display());
        return ExitCode::SUCCESS;
    }
    let expected = match std::fs::read_to_string(&path)
        .map_err(|e| e.to_string())
        .and_then(|t| status::parse(&t))
    {
        Ok(m) => m,
        Err(e) => {
            eprintln!("cannot read status.toml: {e}");
            return ExitCode::from(2);
        }
    };
    let violations = status::check(&expected, &actual);
    for v in &violations {
        match v {
            Violation::Regression(n) => eprintln!("REGRESSION {n}"),
            Violation::Unpromoted(n) => eprintln!("UNPROMOTED {n} (run with --update)"),
            Violation::Unknown(n) => eprintln!("UNKNOWN {n} (run with --update)"),
        }
    }
    if violations.is_empty() && parity.stale.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
