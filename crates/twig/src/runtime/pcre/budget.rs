//! A backtracking matcher with a step budget, used for patterns that set
//! `(*LIMIT_MATCH=n)`.
//!
//! PCRE counts calls of its internal `match()` function and fails with
//! `PREG_BACKTRACK_LIMIT_ERROR` once the count passes the limit. The `regex` and
//! `fancy-regex` engines cannot be made to count, so a pattern that carries the setting is
//! parsed to `regex-syntax`'s HIR and run by this small matcher, which charges one step per
//! node visit. Step counts are comparable to PCRE's only in order of magnitude; the faithful
//! part is that a limit error exists and is reported with the same message.
//!
//! Supported: literals, classes, anchors, word boundaries, concatenation, alternation,
//! greedy and lazy repetition, capture groups (as plain groups). Anything else is
//! `NotImplemented`.

use crate::error::Error;
use regex_syntax::hir::{Class, Hir, HirKind, Look};

/// Recursion depth after which the matcher gives up as if the limit was exhausted
/// (PCRE would have run out of heap or stack at a comparable point).
const MAX_DEPTH: usize = 1_000;

/// The matcher ran out of budget.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct LimitExhausted;

/// Result of a budgeted run: `Err(Error)` for unsupported constructs, `Ok(Err(..))` for
/// the exhausted budget.
pub(super) type Outcome = Result<Result<bool, LimitExhausted>, Error>;

struct Machine<'a> {
    subject: &'a str,
    steps: usize,
    limit: usize,
    depth: usize,
}

type Cont<'k> = &'k mut dyn FnMut(&mut Machine<'_>, usize) -> Result<bool, MatchStop>;

enum MatchStop {
    Limit,
    Unsupported(String),
}

/// Whether `source` matches anywhere in `subject` within `limit` steps.
pub(super) fn is_match(source: &str, subject: &str, limit: usize) -> Outcome {
    let hir = regex_syntax::parse(source)
        .map_err(|e| Error::not_implemented(format!("budgeted matching of this pattern: {e}")))?;
    let mut m = Machine {
        subject,
        steps: 0,
        limit,
        depth: 0,
    };
    let starts = subject
        .char_indices()
        .map(|(i, _)| i)
        .chain(std::iter::once(subject.len()));
    for start in starts {
        match m.node(&hir, start, &mut |_, _| Ok(true)) {
            Ok(true) => return Ok(Ok(true)),
            Ok(false) => {}
            Err(MatchStop::Limit) => return Ok(Err(LimitExhausted)),
            Err(MatchStop::Unsupported(what)) => return Err(Error::not_implemented(what)),
        }
    }
    Ok(Ok(false))
}

impl Machine<'_> {
    fn charge(&mut self) -> Result<(), MatchStop> {
        self.steps += 1;
        if self.steps > self.limit || self.depth > MAX_DEPTH {
            return Err(MatchStop::Limit);
        }
        Ok(())
    }

    fn node(&mut self, hir: &Hir, pos: usize, k: Cont<'_>) -> Result<bool, MatchStop> {
        self.charge()?;
        self.depth += 1;
        let r = self.node_inner(hir, pos, k);
        self.depth -= 1;
        r
    }

    fn node_inner(&mut self, hir: &Hir, pos: usize, k: Cont<'_>) -> Result<bool, MatchStop> {
        match hir.kind() {
            HirKind::Empty => k(self, pos),
            HirKind::Literal(lit) => {
                let bytes = self.subject.as_bytes();
                if bytes[pos..].starts_with(&lit.0) {
                    k(self, pos + lit.0.len())
                } else {
                    Ok(false)
                }
            }
            HirKind::Class(Class::Unicode(set)) => match self.subject[pos..].chars().next() {
                Some(c) if set.iter().any(|r| r.start() <= c && c <= r.end()) => {
                    k(self, pos + c.len_utf8())
                }
                _ => Ok(false),
            },
            HirKind::Class(Class::Bytes(set)) => match self.subject.as_bytes().get(pos) {
                Some(b) if set.iter().any(|r| r.start() <= *b && *b <= r.end()) => k(self, pos + 1),
                _ => Ok(false),
            },
            HirKind::Look(look) => {
                if self.look(*look, pos)? {
                    k(self, pos)
                } else {
                    Ok(false)
                }
            }
            HirKind::Capture(c) => self.node(&c.sub, pos, k),
            HirKind::Concat(parts) => self.concat(parts, pos, k),
            HirKind::Alternation(alts) => {
                for alt in alts {
                    if self.node(alt, pos, k)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            HirKind::Repetition(rep) => {
                let max = rep.max.map_or(usize::MAX, |m| m as usize);
                self.repeat(&rep.sub, rep.min as usize, max, rep.greedy, 0, pos, k)
            }
        }
    }

    fn concat(&mut self, parts: &[Hir], pos: usize, k: Cont<'_>) -> Result<bool, MatchStop> {
        let Some((first, rest)) = parts.split_first() else {
            return k(self, pos);
        };
        self.node(first, pos, &mut |m, p| m.concat(rest, p, &mut *k))
    }

    #[allow(clippy::too_many_arguments)]
    fn repeat(
        &mut self,
        sub: &Hir,
        min: usize,
        max: usize,
        greedy: bool,
        count: usize,
        pos: usize,
        k: Cont<'_>,
    ) -> Result<bool, MatchStop> {
        self.charge()?;
        self.depth += 1;
        let r = self.repeat_inner(sub, min, max, greedy, count, pos, k);
        self.depth -= 1;
        r
    }

    #[allow(clippy::too_many_arguments)]
    fn repeat_inner(
        &mut self,
        sub: &Hir,
        min: usize,
        max: usize,
        greedy: bool,
        count: usize,
        pos: usize,
        k: Cont<'_>,
    ) -> Result<bool, MatchStop> {
        let more = |m: &mut Machine<'_>, k: Cont<'_>| -> Result<bool, MatchStop> {
            if count >= max {
                return Ok(false);
            }
            m.node(sub, pos, &mut |m, p| {
                // An empty iteration cannot make progress; stop looping on it.
                if p == pos && count >= min {
                    return Ok(false);
                }
                m.repeat(sub, min, max, greedy, count + 1, p, &mut *k)
            })
        };
        if count < min {
            return more(self, k);
        }
        if greedy {
            Ok(more(self, &mut *k)? || k(self, pos)?)
        } else {
            Ok(k(self, pos)? || more(self, k)?)
        }
    }

    fn look(&self, look: Look, pos: usize) -> Result<bool, MatchStop> {
        let s = self.subject;
        let before = s[..pos].chars().next_back();
        let after = s[pos..].chars().next();
        let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
        let ascii_word = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        Ok(match look {
            Look::Start => pos == 0,
            Look::End => pos == s.len(),
            Look::StartLF => pos == 0 || before == Some('\n'),
            Look::EndLF => pos == s.len() || after == Some('\n'),
            Look::WordAscii => ascii_word(before) != ascii_word(after),
            Look::WordAsciiNegate => ascii_word(before) == ascii_word(after),
            Look::WordUnicode => word(before) != word(after),
            Look::WordUnicodeNegate => word(before) == word(after),
            other => {
                return Err(MatchStop::Unsupported(format!(
                    "budgeted matching of assertion {other:?}"
                )));
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(p: &str, s: &str, limit: usize) -> Result<bool, LimitExhausted> {
        is_match(p, s, limit).unwrap_or(Ok(false))
    }

    #[test]
    fn matches_like_a_regex_engine_with_a_big_budget() {
        let big = 1_000_000;
        assert_eq!(run("^(a+)+$", "aaa", big), Ok(true));
        assert_eq!(run("^(a+)+$", "aaX", big), Ok(false));
        assert_eq!(run("a|bc", "xbcx", big), Ok(true));
        assert_eq!(run("a{2,3}?b", "aaab", big), Ok(true));
        assert_eq!(run("a*?b", "aab", big), Ok(true));
        assert_eq!(run("(?:)", "", big), Ok(true));
        assert_eq!(run("(a*)*b", "aab", big), Ok(true));
        assert_eq!(run("[é-ü]x", "éx", big), Ok(true));
        assert_eq!(run("(?-u)[a-c]", "b", big), Ok(true));
        assert_eq!(run("(?m)^b$", "a\nb", big), Ok(true));
        assert_eq!(run(r"\bfoo\b", "a foo b", big), Ok(true));
        assert_eq!(run(r"\Bo", "foo", big), Ok(true));
        assert_eq!(run(r"(?-u:\b)a", "a", big), Ok(true));
        assert_eq!(run(r"(?-u:\B)a", "ba", big), Ok(true));
        assert_eq!(run("(?i)É", "é", big), Ok(true));
        assert_eq!(run("a{3}", "aa", big), Ok(false));
    }

    #[test]
    fn tiny_budgets_run_out() {
        assert_eq!(run("^(a+)+$", "aX", 1), Err(LimitExhausted));
        assert_eq!(
            run("^(a+)+$", &format!("{}X", "a".repeat(30)), 5_000),
            Err(LimitExhausted)
        );
    }

    #[test]
    fn long_subjects_hit_the_depth_guard() {
        let s = "a".repeat(10_000);
        assert_eq!(run("^a+$", &s, usize::MAX), Err(LimitExhausted));
    }

    #[test]
    fn unsupported_constructs_are_reported() {
        let parse = is_match("(", "a", 10).err();
        assert!(parse.is_some_and(|e| e.raw_message().contains("budgeted")));
        let crlf = is_match("(?mR)^a", "a", 10).err();
        assert!(crlf.is_some_and(|e| e.raw_message().contains("assertion")));
    }
}
