//! Runs a single fixture against the engine and maps the result to a [`Status`].

use crate::fixture::Fixture;
use crate::status::Status;

/// Outcome of one fixture with a human-readable reason for non-passes.
#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    pub status: Status,
    pub reason: String,
}

/// Runs `fx`. The engine is not implemented yet, so every fixture is a `fail`.
pub fn run(fx: &Fixture) -> Outcome {
    let _ = fx;
    Outcome {
        status: Status::Fail,
        reason: "engine not implemented".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unimplemented_engine_fails() {
        let fx = Fixture::default();
        assert_eq!(run(&fx).status, Status::Fail);
    }
}
