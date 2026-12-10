//! The JSON the message catalogues in `site/content/` use: objects, arrays and strings.
//! Numbers, booleans and `null` have no use there and are refused, as are duplicate keys.

use twig_rs::{Array, Value};

pub enum Json {
    Text(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}

impl Json {
    pub fn parse(source: &str) -> Result<Self, String> {
        let mut parser = Parser {
            chars: source.chars().collect(),
            at: 0,
        };
        let value = parser.value()?;
        parser.space();
        if parser.at < parser.chars.len() {
            return Err(parser.error("text after the value"));
        }
        Ok(value)
    }

    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Map(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            Json::Text(text) => Some(text),
            _ => None,
        }
    }

    pub fn to_value(&self) -> Value {
        match self {
            Json::Text(text) => Value::str(text),
            Json::List(items) => Value::list(items.iter().map(Json::to_value)),
            Json::Map(entries) => {
                let mut map = Array::new();
                for (key, value) in entries {
                    map.insert_str(key, value.to_value());
                }
                Value::array(map)
            }
        }
    }

    /// Where `other` has another shape than `self`: a missing or extra key, a list of another
    /// length, text where a map is. Paths are written like `index.hero.lead`.
    pub fn shape_differences(&self, other: &Json, path: &str, found: &mut Vec<String>) {
        let at = |key: &str| {
            if path.is_empty() {
                key.to_owned()
            } else {
                format!("{path}.{key}")
            }
        };
        match (self, other) {
            (Json::Text(_), Json::Text(text)) => {
                if text.trim().is_empty() {
                    found.push(format!("{path}: empty"));
                }
            }
            (Json::List(a), Json::List(b)) if a.len() == b.len() => {
                for (index, (x, y)) in a.iter().zip(b).enumerate() {
                    x.shape_differences(y, &at(&index.to_string()), found);
                }
            }
            (Json::Map(a), Json::Map(b)) => {
                for (key, x) in a {
                    match other.get(key) {
                        Some(y) => x.shape_differences(y, &at(key), found),
                        None => found.push(format!("{}: missing", at(key))),
                    }
                }
                for (key, _) in b {
                    if self.get(key).is_none() {
                        found.push(format!("{}: not in the English catalogue", at(key)));
                    }
                }
            }
            _ => found.push(format!("{path}: another kind of value than in English")),
        }
    }
}

struct Parser {
    chars: Vec<char>,
    at: usize,
}

impl Parser {
    fn error(&self, message: &str) -> String {
        let line = self
            .chars
            .iter()
            .take(self.at)
            .filter(|&&c| c == '\n')
            .count()
            + 1;
        format!("line {line}: {message}")
    }

    fn space(&mut self) {
        while self.chars.get(self.at).is_some_and(|c| c.is_whitespace()) {
            self.at += 1;
        }
    }

    fn expect(&mut self, wanted: char) -> Result<(), String> {
        self.space();
        if self.chars.get(self.at) == Some(&wanted) {
            self.at += 1;
            Ok(())
        } else {
            Err(self.error(&format!("expected {wanted}")))
        }
    }

    fn value(&mut self) -> Result<Json, String> {
        self.space();
        match self.chars.get(self.at) {
            Some('"') => self.string().map(Json::Text),
            Some('[') => {
                self.at += 1;
                let mut items = Vec::new();
                self.space();
                if self.chars.get(self.at) == Some(&']') {
                    self.at += 1;
                    return Ok(Json::List(items));
                }
                loop {
                    items.push(self.value()?);
                    self.space();
                    match self.chars.get(self.at) {
                        Some(',') => self.at += 1,
                        Some(']') => {
                            self.at += 1;
                            return Ok(Json::List(items));
                        }
                        _ => return Err(self.error("expected , or ]")),
                    }
                }
            }
            Some('{') => {
                self.at += 1;
                let mut entries: Vec<(String, Json)> = Vec::new();
                self.space();
                if self.chars.get(self.at) == Some(&'}') {
                    self.at += 1;
                    return Ok(Json::Map(entries));
                }
                loop {
                    self.space();
                    let key = self.string()?;
                    if entries.iter().any(|(k, _)| *k == key) {
                        return Err(self.error(&format!("key {key} twice")));
                    }
                    self.expect(':')?;
                    entries.push((key, self.value()?));
                    self.space();
                    match self.chars.get(self.at) {
                        Some(',') => self.at += 1,
                        Some('}') => {
                            self.at += 1;
                            return Ok(Json::Map(entries));
                        }
                        _ => return Err(self.error("expected , or }")),
                    }
                }
            }
            _ => Err(self.error("expected a string, an array or an object")),
        }
    }

    fn string(&mut self) -> Result<String, String> {
        if self.chars.get(self.at) != Some(&'"') {
            return Err(self.error("expected a string"));
        }
        self.at += 1;
        let mut text = String::new();
        loop {
            let Some(&ch) = self.chars.get(self.at) else {
                return Err(self.error("unterminated string"));
            };
            self.at += 1;
            match ch {
                '"' => return Ok(text),
                '\\' => {
                    let Some(&escape) = self.chars.get(self.at) else {
                        return Err(self.error("unterminated escape"));
                    };
                    self.at += 1;
                    match escape {
                        '"' | '\\' | '/' => text.push(escape),
                        'n' => text.push('\n'),
                        't' => text.push('\t'),
                        'u' => {
                            let digits: String = self.chars.iter().skip(self.at).take(4).collect();
                            self.at += 4;
                            let ch = u32::from_str_radix(&digits, 16)
                                .ok()
                                .and_then(char::from_u32)
                                .ok_or_else(|| self.error("escape \\u outside the basic plane; write the character itself"))?;
                            text.push(ch);
                        }
                        other => return Err(self.error(&format!("escape \\{other}"))),
                    }
                }
                ch if ch < ' ' => return Err(self.error("control character in a string")),
                ch => text.push(ch),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Json;

    #[test]
    fn parses_catalogue_json_and_refuses_the_rest() {
        let parsed = Json::parse(r#" { "a": "x \"y\" é", "b": ["1", {"c": ""}] } "#);
        let json = parsed.unwrap_or(Json::List(Vec::new()));
        assert_eq!(json.get("a").and_then(Json::text), Some("x \"y\" é"));
        for bad in [
            r#"{"a": 1}"#,
            r#"{"a": "x", "a": "y"}"#,
            r#"{"a": "x"} x"#,
            r#"["a",]"#,
            r#"{"a": true}"#,
        ] {
            assert!(Json::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn shape_differences_name_the_path() {
        let parse = |s| Json::parse(s).unwrap_or(Json::List(Vec::new()));
        let english = parse(r#"{"a": {"b": "x", "c": ["1", "2"]}, "d": "y"}"#);
        let other = parse(r#"{"a": {"b": " ", "c": ["1"], "e": "z"}}"#);
        let mut found = Vec::new();
        english.shape_differences(&other, "", &mut found);
        assert_eq!(
            found,
            [
                "a.b: empty",
                "a.c: another kind of value than in English",
                "a.e: not in the English catalogue",
                "d: missing"
            ]
        );
    }
}
