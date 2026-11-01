//! Runs a single fixture against the engine, comparing exactly like `IntegrationTestCase`.

mod case;
mod compare;
mod condition;
mod config;

pub use compare::matches_format;
pub use condition::condition_holds;
pub use config::options_for;

use crate::fixture::Fixture;
use crate::status::Status;

/// Outcome of one fixture with a human-readable reason for non-passes.
#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    pub status: Status,
    pub reason: String,
}

impl Outcome {
    pub(crate) fn pass() -> Self {
        Outcome {
            status: Status::Pass,
            reason: String::new(),
        }
    }

    pub(crate) fn fail(reason: impl Into<String>) -> Self {
        Outcome {
            status: Status::Fail,
            reason: reason.into(),
        }
    }

    pub(crate) fn skip(reason: impl Into<String>) -> Self {
        Outcome {
            status: Status::Skip,
            reason: reason.into(),
        }
    }
}

/// Runs every `--DATA--` case of `fx`; the first non-pass decides the outcome.
pub fn run(fx: &Fixture) -> Outcome {
    if !fx.condition.is_empty() {
        match condition_holds(&fx.condition) {
            Ok(true) => {}
            Ok(false) => return Outcome::skip(format!("condition false: {}", fx.condition)),
            Err(e) => return Outcome::skip(format!("not-yet({})", e.0)),
        }
    }
    let default_case = crate::fixture::Case::default();
    let cases: Vec<&crate::fixture::Case> = if fx.cases.is_empty() {
        vec![&default_case]
    } else {
        fx.cases.iter().collect()
    };
    for (i, c) in cases.iter().enumerate() {
        let outcome = case::run_case(fx, c, i);
        if outcome.status != Status::Pass {
            return outcome;
        }
    }
    Outcome::pass()
}
