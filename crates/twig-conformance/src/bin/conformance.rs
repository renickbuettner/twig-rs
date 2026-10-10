use std::path::PathBuf;
use std::process::ExitCode;
use twig_conformance::status::{self, Status, StatusMap, Violation};
use twig_conformance::{load_all, runner};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn main() -> ExitCode {
    let update = std::env::args().any(|a| a == "--update");
    let fixtures = match load_all(&root().join("vendor/twig/tests/Fixtures")) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("cannot load fixtures (run `git submodule update --init`): {e}");
            return ExitCode::from(2);
        }
    };
    let actual: StatusMap = fixtures
        .iter()
        .map(|f| (f.name.clone(), runner::run(f).status))
        .collect();
    let count = |s: Status| actual.values().filter(|v| **v == s).count();
    println!(
        "{} fixtures: {} pass, {} fail, {} skip",
        actual.len(),
        count(Status::Pass),
        count(Status::Fail),
        count(Status::Skip)
    );

    let path = root().join("conformance/status.toml");
    if update {
        std::fs::write(&path, status::render(&actual)).expect("write status.toml");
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
    if violations.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
