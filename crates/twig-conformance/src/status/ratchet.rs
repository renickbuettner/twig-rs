use super::{Status, StatusMap};

#[derive(Debug, PartialEq, Eq)]
pub enum Violation {
    /// A fixture recorded as `pass` no longer passes.
    Regression(String),
    /// A fixture passes but is not recorded as `pass`; run with `--update`.
    Unpromoted(String),
    /// Fixture missing from the status file.
    Unknown(String),
}

/// Compares `actual` results against the committed `expected` ratchet.
pub fn check(expected: &StatusMap, actual: &StatusMap) -> Vec<Violation> {
    let mut v = Vec::new();
    for (name, now) in actual {
        match expected.get(name) {
            None => v.push(Violation::Unknown(name.clone())),
            Some(Status::Pass) if *now != Status::Pass => {
                v.push(Violation::Regression(name.clone()))
            }
            Some(was) if *was != Status::Pass && *now == Status::Pass => {
                v.push(Violation::Unpromoted(name.clone()))
            }
            _ => {}
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(items: &[(&str, Status)]) -> StatusMap {
        items.iter().map(|(k, s)| ((*k).to_owned(), *s)).collect()
    }

    #[test]
    fn detects_regression_and_promotion() {
        let exp = map(&[("a", Status::Pass), ("b", Status::Fail)]);
        let act = map(&[
            ("a", Status::Fail),
            ("b", Status::Pass),
            ("c", Status::Fail),
        ]);
        let v = check(&exp, &act);
        assert!(v.contains(&Violation::Regression("a".into())));
        assert!(v.contains(&Violation::Unpromoted("b".into())));
        assert!(v.contains(&Violation::Unknown("c".into())));
    }

    #[test]
    fn clean_when_equal() {
        let m = map(&[("a", Status::Pass), ("b", Status::Fail)]);
        assert!(check(&m, &m).is_empty());
    }
}
