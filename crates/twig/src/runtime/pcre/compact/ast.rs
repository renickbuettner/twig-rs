//! Syntax tree of a PCRE pattern.

/// Zero-width assertions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Assertion {
    /// `^` with `m`: start of text or after `\n`.
    LineStart,
    /// `$` with `m`: end of text or before `\n`.
    LineEnd,
    /// `^` and `\A`.
    TextStart,
    /// `$` and `\z`.
    TextEnd,
    /// `\Z`: end of text, or before a final `\n`.
    TextEndNl,
    WordBoundary,
    NotWordBoundary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RepKind {
    Greedy,
    Lazy,
    Possessive,
}

/// Character properties usable in classes (`\d`, `\p{L}`, ...).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Digit,
    Word,
    Space,
    HSpace,
    VSpace,
    Letter,
    Upper,
    Lower,
    Number,
    Han,
}

#[derive(Clone, Debug)]
pub(super) enum Item {
    Range(char, char),
    /// A property, negated for `\D`, `\P{..}`, ...
    Kind(Kind, bool),
    /// A POSIX class such as `[:alpha:]`, possibly negated.
    Ranges(&'static [(char, char)], bool),
}

#[derive(Clone, Debug)]
pub(super) struct Class {
    pub items: Vec<Item>,
    pub negated: bool,
    pub icase: bool,
}

#[derive(Clone, Debug)]
pub(super) enum Node {
    Empty,
    /// A literal; the flag is case-insensitivity.
    Char(char, bool),
    /// `.`; the flag is dot-all.
    Any(bool),
    Class(Class),
    Assert(Assertion),
    Cat(Vec<Node>),
    Alt(Vec<Node>),
    /// A group; `Some(n)` for capture group `n`.
    Group(Box<Node>, Option<usize>),
    Repeat {
        node: Box<Node>,
        min: u32,
        max: Option<u32>,
        kind: RepKind,
    },
    Look {
        node: Box<Node>,
        behind: bool,
        negate: bool,
    },
    Atomic(Box<Node>),
    /// A backreference; the flag is case-insensitivity.
    Backref(usize, bool),
    Fail,
}

impl Node {
    /// The fewest characters the node can match.
    pub(super) fn min_len(&self) -> usize {
        match self {
            Node::Char(..) | Node::Any(_) | Node::Class(_) | Node::Fail => 1,
            Node::Empty | Node::Assert(_) | Node::Look { .. } | Node::Backref(..) => 0,
            Node::Cat(v) => v.iter().map(Node::min_len).sum(),
            Node::Alt(v) => v.iter().map(Node::min_len).min().unwrap_or(0),
            Node::Group(n, _) | Node::Atomic(n) => n.min_len(),
            Node::Repeat { node, min, .. } => node.min_len().saturating_mul(*min as usize),
        }
    }

    /// The exact length in characters, when it is the same for every match.
    pub(super) fn fixed_len(&self) -> Option<usize> {
        match self {
            Node::Char(..) | Node::Any(_) | Node::Class(_) => Some(1),
            Node::Empty | Node::Assert(_) | Node::Look { .. } => Some(0),
            Node::Fail => Some(0),
            Node::Backref(..) => None,
            Node::Cat(v) => v.iter().try_fold(0usize, |n, x| Some(n + x.fixed_len()?)),
            Node::Alt(v) => {
                let first = v.first()?.fixed_len()?;
                v.iter()
                    .all(|x| x.fixed_len() == Some(first))
                    .then_some(first)
            }
            Node::Group(n, _) | Node::Atomic(n) => n.fixed_len(),
            Node::Repeat { node, min, max, .. } => {
                (Some(*min) == *max).then(|| node.fixed_len().map(|l| l * *min as usize))?
            }
        }
    }
}
