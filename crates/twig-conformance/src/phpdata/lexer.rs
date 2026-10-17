//! Tokens of the PHP-literal subset.

use super::Unsupported;

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Str(String),
    Int(i64),
    Float(f64),
    Ident(String),
    LBracket,
    RBracket,
    LParen,
    RParen,
    Comma,
    Arrow,
    Semi,
    Dot,
    Minus,
    Eof,
}

pub struct Lexer<'a> {
    chars: Vec<char>,
    pos: usize,
    _src: &'a str,
}

type Result<T> = std::result::Result<T, Unsupported>;

fn err<T>(m: impl Into<String>) -> Result<T> {
    Err(Unsupported(m.into()))
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self {
        Lexer {
            chars: src.chars().collect(),
            pos: 0,
            _src: src,
        }
    }

    pub fn peek(&mut self) -> Result<Tok> {
        let save = self.pos;
        let t = self.next();
        self.pos = save;
        t
    }

    fn skip_trivia(&mut self) {
        loop {
            match (self.chars.get(self.pos), self.chars.get(self.pos + 1)) {
                (Some(c), _) if c.is_whitespace() => self.pos += 1,
                (Some('/'), Some('/')) | (Some('#'), _) => {
                    while self.chars.get(self.pos).is_some_and(|c| *c != '\n') {
                        self.pos += 1;
                    }
                }
                (Some('/'), Some('*')) => {
                    self.pos += 2;
                    while self.pos < self.chars.len()
                        && !(self.chars[self.pos] == '*'
                            && self.chars.get(self.pos + 1) == Some(&'/'))
                    {
                        self.pos += 1;
                    }
                    self.pos = (self.pos + 2).min(self.chars.len());
                }
                _ => return,
            }
        }
    }

    pub fn next(&mut self) -> Result<Tok> {
        self.skip_trivia();
        let Some(&c) = self.chars.get(self.pos) else {
            return Ok(Tok::Eof);
        };
        self.pos += 1;
        match c {
            '[' => Ok(Tok::LBracket),
            ']' => Ok(Tok::RBracket),
            '(' => Ok(Tok::LParen),
            ')' => Ok(Tok::RParen),
            ',' => Ok(Tok::Comma),
            ';' => Ok(Tok::Semi),
            '.' => Ok(Tok::Dot),
            '-' => Ok(Tok::Minus),
            '=' if self.chars.get(self.pos) == Some(&'>') => {
                self.pos += 1;
                Ok(Tok::Arrow)
            }
            '\'' => self.single_quoted(),
            '"' => self.double_quoted(),
            c if c.is_ascii_digit() => Ok(self.number(c)),
            c if c.is_alphabetic() || c == '_' || c == '\\' => Ok(self.ident(c)),
            other => err(format!("character {other:?}")),
        }
    }

    fn ident(&mut self, first: char) -> Tok {
        let mut s = String::from(first);
        while let Some(&c) = self.chars.get(self.pos) {
            if c.is_alphanumeric() || c == '_' || c == '\\' {
                s.push(c);
                self.pos += 1;
            } else {
                break;
            }
        }
        Tok::Ident(s)
    }

    fn number(&mut self, first: char) -> Tok {
        let mut s = String::from(first);
        let mut float = false;
        while let Some(&c) = self.chars.get(self.pos) {
            let next_is_digit = self
                .chars
                .get(self.pos + 1)
                .is_some_and(char::is_ascii_digit);
            if c.is_ascii_digit() || c == '_' {
                s.push(c);
            } else if (c == '.' && next_is_digit) || (matches!(c, 'e' | 'E') && float) {
                float = true;
                s.push(c);
            } else {
                break;
            }
            self.pos += 1;
        }
        let s = s.replace('_', "");
        if float {
            Tok::Float(s.parse().unwrap_or(0.0))
        } else {
            s.parse()
                .map_or_else(|_| Tok::Float(s.parse().unwrap_or(0.0)), Tok::Int)
        }
    }

    fn single_quoted(&mut self) -> Result<Tok> {
        let mut s = String::new();
        loop {
            let Some(&c) = self.chars.get(self.pos) else {
                return err("unterminated string");
            };
            self.pos += 1;
            match c {
                '\'' => return Ok(Tok::Str(s)),
                '\\' if matches!(self.chars.get(self.pos), Some('\'' | '\\')) => {
                    s.push(self.chars[self.pos]);
                    self.pos += 1;
                }
                c => s.push(c),
            }
        }
    }

    fn double_quoted(&mut self) -> Result<Tok> {
        let mut bytes: Vec<u8> = Vec::new();
        loop {
            let Some(&c) = self.chars.get(self.pos) else {
                return err("unterminated string");
            };
            self.pos += 1;
            match c {
                '"' => break,
                '$' => return err("string interpolation"),
                '\\' => self.escape(&mut bytes)?,
                c => {
                    let mut buf = [0u8; 4];
                    bytes.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
                }
            }
        }
        match String::from_utf8(bytes) {
            Ok(s) => Ok(Tok::Str(s)),
            Err(_) => err("string with invalid UTF-8 bytes"),
        }
    }

    fn escape(&mut self, out: &mut Vec<u8>) -> Result<()> {
        let Some(&e) = self.chars.get(self.pos) else {
            return err("dangling escape");
        };
        self.pos += 1;
        match e {
            'n' => out.push(b'\n'),
            't' => out.push(b'\t'),
            'r' => out.push(b'\r'),
            'e' => out.push(0x1b),
            'v' => out.push(0x0b),
            'f' => out.push(0x0c),
            '\\' | '"' | '$' => out.push(e as u8),
            'x' => {
                let hex: String = self.chars[self.pos..]
                    .iter()
                    .take(2)
                    .take_while(|c| c.is_ascii_hexdigit())
                    .collect();
                self.pos += hex.len();
                out.push(u8::from_str_radix(&hex, 16).unwrap_or(0));
            }
            'u' if self.chars.get(self.pos) == Some(&'{') => {
                let end = self.chars[self.pos..]
                    .iter()
                    .position(|c| *c == '}')
                    .unwrap_or(0);
                let hex: String = self.chars[self.pos + 1..self.pos + end].iter().collect();
                self.pos += end + 1;
                let ch = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32);
                let Some(ch) = ch else {
                    return err("bad unicode escape");
                };
                let mut buf = [0u8; 4];
                out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
            }
            d if ('0'..='7').contains(&d) => {
                let mut oct = String::from(d);
                while oct.len() < 3
                    && self
                        .chars
                        .get(self.pos)
                        .is_some_and(|c| ('0'..='7').contains(c))
                {
                    oct.push(self.chars[self.pos]);
                    self.pos += 1;
                }
                out.push(u8::from_str_radix(&oct, 8).unwrap_or(0));
            }
            other => {
                out.push(b'\\');
                let mut buf = [0u8; 4];
                out.extend_from_slice(other.encode_utf8(&mut buf).as_bytes());
            }
        }
        Ok(())
    }
}
