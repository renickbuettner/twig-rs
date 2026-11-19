//! The character scanner behind the time-string parser.

use super::ParseError;

pub(super) struct Scanner {
    pub(super) chars: Vec<char>,
    pub(super) pos: usize,
}

impl Scanner {
    pub(super) fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    pub(super) fn at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.pos + offset).copied()
    }

    pub(super) fn skip_space(&mut self) {
        while self.peek().is_some_and(|c| c.is_whitespace() || c == ',') {
            self.pos += 1;
        }
    }

    pub(super) fn digits(&mut self) -> Option<(i64, usize)> {
        let start = self.pos;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.pos += 1;
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        text.parse().ok().map(|n| (n, self.pos - start))
    }

    pub(super) fn word(&mut self) -> String {
        let start = self.pos;
        while self.peek().is_some_and(|c| {
            c.is_alphabetic()
                || c == '/'
                || c == '_'
                || (c == '-' && self.pos > start && self.at(1).is_some_and(|n| n.is_alphabetic()))
                || c == 'µ'
        }) {
            self.pos += 1;
        }
        self.chars[start..self.pos]
            .iter()
            .collect::<String>()
            .to_lowercase()
    }

    pub(super) fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    pub(super) fn error(&self, at: usize) -> ParseError {
        let ch = self.chars.get(at).copied().unwrap_or('\0');
        ParseError {
            position: at,
            ch,
            message: if ch.is_alphabetic() {
                "The timezone could not be found in the database"
            } else {
                "Unexpected character"
            },
        }
    }

    pub(super) fn fail<T>(&self, at: usize) -> Result<T, ParseError> {
        Err(self.error(at))
    }
}
