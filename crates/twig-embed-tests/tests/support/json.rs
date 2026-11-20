//! A tiny JSON reader for the example data (`json_decode($s, true)` semantics), so the tests
//! need no dependency. Object key order is kept.

use twig_rs::{Array, Value};

pub fn load(path: &str) -> Array {
    let text = std::fs::read_to_string(path).expect("data file");
    let mut p = Parser {
        s: text.as_bytes(),
        i: 0,
    };
    match p.value() {
        Value::Array(a) => (*a).clone(),
        other => panic!("top-level JSON must be an object, got {other:?}"),
    }
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn ws(&mut self) {
        while self.s.get(self.i).is_some_and(u8::is_ascii_whitespace) {
            self.i += 1;
        }
    }

    fn eat(&mut self, c: u8) {
        self.ws();
        assert_eq!(self.s[self.i], c, "expected {} at {}", c as char, self.i);
        self.i += 1;
    }

    fn peek(&mut self) -> u8 {
        self.ws();
        self.s[self.i]
    }

    fn value(&mut self) -> Value {
        match self.peek() {
            b'{' => {
                self.i += 1;
                let mut arr = Array::new();
                while self.peek() != b'}' {
                    let key = self.string();
                    self.eat(b':');
                    let v = self.value();
                    arr.insert_str(&key, v);
                    if self.peek() == b',' {
                        self.i += 1;
                    }
                }
                self.i += 1;
                Value::array(arr)
            }
            b'[' => {
                self.i += 1;
                let mut items = Vec::new();
                while self.peek() != b']' {
                    items.push(self.value());
                    if self.peek() == b',' {
                        self.i += 1;
                    }
                }
                self.i += 1;
                Value::list(items)
            }
            b'"' => Value::str(&self.string()),
            _ => self.literal(),
        }
    }

    fn literal(&mut self) -> Value {
        let start = self.i;
        while self
            .s
            .get(self.i)
            .is_some_and(|c| !b",}] \n\r\t".contains(c))
        {
            self.i += 1;
        }
        let word = std::str::from_utf8(&self.s[start..self.i]).expect("utf8");
        match word {
            "null" => Value::Null,
            "true" => Value::Bool(true),
            "false" => Value::Bool(false),
            n => n
                .parse::<i64>()
                .map(Value::Int)
                .unwrap_or_else(|_| Value::Float(n.parse().expect("number"))),
        }
    }

    fn string(&mut self) -> String {
        self.eat(b'"');
        let mut out: Vec<u16> = Vec::new();
        let mut buf = String::new();
        loop {
            let c = self.s[self.i];
            self.i += 1;
            match c {
                b'"' => break,
                b'\\' => {
                    let e = self.s[self.i];
                    self.i += 1;
                    match e {
                        b'n' => buf.push('\n'),
                        b't' => buf.push('\t'),
                        b'r' => buf.push('\r'),
                        b'b' => buf.push('\u{8}'),
                        b'f' => buf.push('\u{c}'),
                        b'u' => {
                            let hex =
                                std::str::from_utf8(&self.s[self.i..self.i + 4]).expect("hex");
                            out.push(u16::from_str_radix(hex, 16).expect("hex"));
                            self.i += 4;
                            // surrogate pairs arrive as two escapes: collect, decode below
                            if self.s[self.i] != b'\\' {
                                buf.push_str(&String::from_utf16_lossy(&out));
                                out.clear();
                            }
                        }
                        other => buf.push(other as char),
                    }
                }
                _ => {
                    // copy a whole UTF-8 sequence
                    let start = self.i - 1;
                    let len = match c {
                        0..=0x7f => 1,
                        0xc0..=0xdf => 2,
                        0xe0..=0xef => 3,
                        _ => 4,
                    };
                    self.i = start + len;
                    buf.push_str(std::str::from_utf8(&self.s[start..self.i]).expect("utf8"));
                }
            }
        }
        buf
    }
}
