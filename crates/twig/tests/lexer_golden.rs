//! Differential test: the Rust lexer against token streams recorded from
//! Twig's PHP `Lexer` (regenerate with `tools/php-oracle/gen_lexer_golden.py`).

use std::collections::BTreeMap;
use twig_rs::lexer::DEFAULT_OPERATOR_TOKENS;
use twig_rs::token::php_float_to_string;
use twig_rs::{Lexer, LexerOptions, OperatorSet, Source, TokenValue};

#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Num(i64),
    Str(String),
    Arr(Vec<Json>),
    Obj(BTreeMap<String, Json>),
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn ws(&mut self) {
        while self.s.get(self.i).is_some_and(|b| b.is_ascii_whitespace()) {
            self.i += 1;
        }
    }

    fn value(&mut self) -> Json {
        self.ws();
        match self.s[self.i] {
            b'"' => Json::Str(self.string()),
            b'[' => {
                self.i += 1;
                let mut items = Vec::new();
                loop {
                    self.ws();
                    if self.s[self.i] == b']' {
                        self.i += 1;
                        return Json::Arr(items);
                    }
                    items.push(self.value());
                    self.ws();
                    if self.s[self.i] == b',' {
                        self.i += 1;
                    }
                }
            }
            b'{' => {
                self.i += 1;
                let mut map = BTreeMap::new();
                loop {
                    self.ws();
                    if self.s[self.i] == b'}' {
                        self.i += 1;
                        return Json::Obj(map);
                    }
                    let key = self.string();
                    self.ws();
                    self.i += 1; // ':'
                    map.insert(key, self.value());
                    self.ws();
                    if self.s[self.i] == b',' {
                        self.i += 1;
                    }
                }
            }
            b'n' => {
                self.i += 4;
                Json::Null
            }
            _ => {
                let start = self.i;
                while self
                    .s
                    .get(self.i)
                    .is_some_and(|b| b.is_ascii_digit() || *b == b'-')
                {
                    self.i += 1;
                }
                Json::Num(
                    std::str::from_utf8(&self.s[start..self.i])
                        .unwrap()
                        .parse()
                        .unwrap(),
                )
            }
        }
    }

    fn hex4(&mut self) -> u32 {
        let v = u32::from_str_radix(
            std::str::from_utf8(&self.s[self.i..self.i + 4]).unwrap(),
            16,
        )
        .unwrap();
        self.i += 4;
        v
    }

    fn string(&mut self) -> String {
        self.i += 1;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let b = self.s[self.i];
            self.i += 1;
            match b {
                b'"' => return String::from_utf8(out).unwrap(),
                b'\\' => {
                    let e = self.s[self.i];
                    self.i += 1;
                    let c = match e {
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'b' => '\x08',
                        b'f' => '\x0c',
                        b'u' => {
                            let mut cp = self.hex4();
                            if (0xd800..0xdc00).contains(&cp) {
                                self.i += 2; // \u
                                cp = 0x10000 + ((cp - 0xd800) << 10) + (self.hex4() - 0xdc00);
                            }
                            char::from_u32(cp).unwrap()
                        }
                        other => other as char, // \" \\ \/
                    };
                    let mut buf = [0u8; 4];
                    out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
                }
                _ => out.push(b),
            }
        }
    }
}

fn json(text: &str) -> Json {
    Parser {
        s: text.as_bytes(),
        i: 0,
    }
    .value()
}

/// Splits `rest` into whitespace-separated JSON values / bare words.
fn split_args(rest: &str) -> Vec<&str> {
    let b = rest.as_bytes();
    let mut args = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b' ' {
            i += 1;
            continue;
        }
        let start = i;
        if b[i] == b'"' || (b[i..].starts_with(b"float:\"")) {
            while b[i] != b'"' {
                i += 1;
            }
            i += 1;
            while b[i] != b'"' || b[i - 1] == b'\\' && !is_escaped_quote_end(&b[start..i]) {
                i += 1;
            }
            i += 1;
        } else {
            while i < b.len() && b[i] != b' ' {
                i += 1;
            }
        }
        args.push(&rest[start..i]);
    }
    args
}

/// True when the backslashes before the final byte cancel each other (the quote is not escaped).
fn is_escaped_quote_end(prefix: &[u8]) -> bool {
    prefix.iter().rev().take_while(|&&b| b == b'\\').count() % 2 == 0
}

fn str_of(j: &Json) -> String {
    match j {
        Json::Str(s) => s.clone(),
        other => panic!("not a string: {other:?}"),
    }
}

fn build_lexer(options: Option<&Json>, operators: Option<&Json>) -> Lexer {
    let mut o = LexerOptions::default();
    if let Some(Json::Obj(map)) = options {
        for (k, v) in map {
            let pair = |v: &Json| match v {
                Json::Arr(a) => (str_of(&a[0]), str_of(&a[1])),
                _ => panic!("pair expected"),
            };
            match k.as_str() {
                "tag_comment" => o.tag_comment = pair(v),
                "tag_block" => o.tag_block = pair(v),
                "tag_variable" => o.tag_variable = pair(v),
                "interpolation" => o.interpolation = pair(v),
                "whitespace_trim" => o.whitespace_trim = str_of(v),
                "whitespace_line_trim" => o.whitespace_line_trim = str_of(v),
                "whitespace_line_chars" => o.whitespace_line_chars = str_of(v),
                other => panic!("unknown option {other}"),
            }
        }
    }
    let mut tokens: Vec<String> = DEFAULT_OPERATOR_TOKENS
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    if let Some(Json::Arr(extra)) = operators {
        tokens.extend(extra.iter().map(str_of));
    }
    Lexer::with_operators(o, OperatorSet::new(tokens))
}

#[derive(Default)]
struct Case {
    code: String,
    options: Option<Json>,
    operators: Option<Json>,
    deprecations: Vec<String>,
    tokens: Vec<(String, usize, usize, String, Option<String>)>,
    error: Option<(String, String, usize, Option<usize>)>,
}

fn load() -> Vec<Case> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/lexer.golden");
    let text = std::fs::read_to_string(path).unwrap();
    let mut cases: Vec<Case> = Vec::new();
    for line in text.lines() {
        let (tag, rest) = line.split_once(' ').unwrap();
        match tag {
            "CASE" => cases.push(Case {
                code: str_of(&json(rest)),
                ..Case::default()
            }),
            "OPTIONS" => cases.last_mut().unwrap().options = Some(json(rest)),
            "OPERATORS" => cases.last_mut().unwrap().operators = Some(json(rest)),
            "DEPRECATION" => cases
                .last_mut()
                .unwrap()
                .deprecations
                .push(str_of(&json(rest))),
            "TOKEN" => {
                let a = split_args(rest);
                let doc = match json(a[4]) {
                    Json::Null => None,
                    other => Some(str_of(&other)),
                };
                let value = if let Some(i) = a[3].strip_prefix("int:") {
                    format!("int:{i}")
                } else if let Some(f) = a[3].strip_prefix("float:") {
                    format!("float:{}", str_of(&json(f)))
                } else {
                    format!("str:{}", str_of(&json(a[3])))
                };
                cases.last_mut().unwrap().tokens.push((
                    a[0].to_owned(),
                    a[1].parse().unwrap(),
                    a[2].parse().unwrap(),
                    value,
                    doc,
                ));
            }
            "ERROR" => {
                let a = split_args(rest);
                let column = if a[3] == "null" {
                    None
                } else {
                    Some(a[3].parse().unwrap())
                };
                cases.last_mut().unwrap().error = Some((
                    str_of(&json(a[0])),
                    str_of(&json(a[1])),
                    a[2].parse().unwrap(),
                    column,
                ));
            }
            other => panic!("unknown golden tag {other}"),
        }
    }
    cases
}

fn describe(value: &TokenValue) -> String {
    match value {
        TokenValue::Str(s) => format!("str:{s}"),
        TokenValue::Int(i) => format!("int:{i}"),
        TokenValue::Float(f) => format!("float:{}", php_float_to_string(*f)),
    }
}

#[test]
fn rust_lexer_matches_php_lexer() {
    let cases = load();
    assert!(cases.len() > 300, "golden file looks truncated");
    let mut failures = Vec::new();
    for case in &cases {
        let lexer = build_lexer(case.options.as_ref(), case.operators.as_ref());
        let source = Source::new(case.code.clone(), "index.twig");
        let result = lexer.tokenize(&source);
        let outcome = match (&result, &case.error) {
            (Err(e), Some((msg, raw, line, column))) => {
                (e.to_string() == *msg && e.raw_message() == raw && e.template_line() == Some(*line).filter(|l| *l as isize != -1) && e.template_column() == *column)
                    .then_some(()).ok_or_else(|| format!("error mismatch: rust {:?} (line {:?}, col {:?}) vs php {msg:?} (line {line}, col {column:?})", e.to_string(), e.template_line(), e.template_column()))
            }
            (Ok(_), Some((msg, ..))) => Err(format!("rust lexed fine, PHP failed with {msg:?}")),
            (Err(e), None) => Err(format!("rust failed ({e}), PHP lexed fine")),
            (Ok(stream), None) => {
                let rust: Vec<_> = stream
                    .tokens()
                    .iter()
                    .map(|t| (t.token_type().short_name().to_owned(), t.line(), t.column().unwrap_or(0), describe(t.value()), t.documentation().map(str::to_owned)))
                    .collect();
                let deprecations: Vec<String> = stream.deprecations().iter().map(ToString::to_string).collect();
                if rust != case.tokens {
                    let at = rust.iter().zip(&case.tokens).position(|(a, b)| a != b).unwrap_or(rust.len().min(case.tokens.len()));
                    Err(format!("token mismatch at #{at}: rust {:?} vs php {:?} (lens {} / {})", rust.get(at), case.tokens.get(at), rust.len(), case.tokens.len()))
                } else if deprecations != case.deprecations {
                    Err(format!("deprecations differ: {deprecations:?} vs {:?}", case.deprecations))
                } else {
                    Ok(())
                }
            }
        };
        if let Err(why) = outcome {
            failures.push(format!(
                "{:?}: {why}",
                case.code.chars().take(80).collect::<String>()
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} cases differ:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}
