//! The typed-JSON fallback for `--DATA--` sections that need PHP code (see
//! `conformance/golden/data/README.md`): the PHP oracle evaluated the code and exported the
//! result; this module rebuilds the context and the environment setup from it.

use serde_json::Value as Json;
use std::path::PathBuf;
use std::sync::Arc;
use twig_rs::ext::core::date::{DateTimeValue, IntervalValue, Zone, ZoneValue};
use twig_rs::{Array, Environment, Key, Markup, Value};

/// One recorded call on a `$twig->getExtension(...)` object.
#[derive(Debug, Clone)]
pub struct ExtensionCall {
    pub extension: String,
    pub method: String,
    pub args: Vec<Value>,
}

/// What evaluating a DATA section produced.
pub struct Export {
    pub value: Value,
    pub default_timezone: String,
    pub calls: Vec<ExtensionCall>,
}

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/golden/data")
}

thread_local! {
    /// Export files handed over by the host (`preload`): wasm has no file system.
    static PRELOADED: std::cell::RefCell<std::collections::HashMap<String, String>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

/// Registers the content of `conformance/golden/data/<file_name>` for [`load`], taking
/// precedence over the file system.
pub fn preload(file_name: &str, text: &str) {
    PRELOADED.with(|p| p.borrow_mut().insert(file_name.to_owned(), text.to_owned()));
}

fn read(file_name: &str) -> Option<String> {
    if let Some(text) = PRELOADED.with(|p| p.borrow().get(file_name).cloned()) {
        return Some(text);
    }
    std::fs::read_to_string(dir().join(file_name)).ok()
}

/// The export of case `index` of `fixture`, when one was generated for exactly this `code`.
pub fn load(fixture: &str, index: usize, code: &str) -> Option<Result<Export, String>> {
    let text = read(&format!("{}.{index}.json", fixture.replace('/', "__")))?;
    let json: Json = serde_json::from_str(&text).ok()?;
    if json.get("code").and_then(Json::as_str)? != code.trim() {
        return None;
    }
    Some(decode_export(&json))
}

fn decode_export(json: &Json) -> Result<Export, String> {
    let value = decode(json.get("value").ok_or("missing value")?)?;
    let default_timezone = json
        .get("default_timezone")
        .and_then(Json::as_str)
        .unwrap_or("UTC")
        .to_owned();
    let mut calls = Vec::new();
    for c in json
        .get("calls")
        .and_then(Json::as_array)
        .into_iter()
        .flatten()
    {
        let text = |k: &str| {
            c.get(k)
                .and_then(Json::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        let args = c
            .get("args")
            .and_then(Json::as_array)
            .into_iter()
            .flatten()
            .map(decode)
            .collect::<Result<Vec<_>, _>>()?;
        calls.push(ExtensionCall {
            extension: text("extension"),
            method: text("method"),
            args,
        });
    }
    Ok(Export {
        value,
        default_timezone,
        calls,
    })
}

fn int(j: &Json, key: &str) -> i64 {
    j.get(key).and_then(Json::as_i64).unwrap_or(0)
}

fn string(j: &Json, key: &str) -> String {
    j.get(key)
        .and_then(Json::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn decode_key(j: &Json) -> Result<Key, String> {
    match j {
        Json::Number(n) => n.as_i64().map(Key::Int).ok_or_else(|| "bad key".to_owned()),
        Json::String(s) => Ok(Key::Str(Arc::from(s.as_str()))),
        _ => Err("bad key".to_owned()),
    }
}

pub(super) fn decode_pairs(j: &Json) -> Result<Vec<(Value, Value)>, String> {
    let mut out = Vec::new();
    for pair in j.as_array().into_iter().flatten() {
        let (Some(k), Some(v)) = (pair.get(0), pair.get(1)) else {
            return Err("bad pair".into());
        };
        let key = match k {
            Json::Number(n) => Value::Int(n.as_i64().unwrap_or(0)),
            other => decode(other)?,
        };
        out.push((key, decode(v)?));
    }
    Ok(out)
}

/// Decodes one exported value.
pub fn decode(j: &Json) -> Result<Value, String> {
    Ok(match j {
        Json::Null => Value::Null,
        Json::Bool(b) => Value::Bool(*b),
        Json::Number(n) => Value::Int(n.as_i64().ok_or("integer out of range")?),
        Json::String(s) => Value::str(s),
        Json::Array(_) => return Err("unexpected bare array".into()),
        Json::Object(map) => {
            if let Some(f) = map.get("$float").and_then(Json::as_str) {
                Value::Float(match f {
                    "INF" => f64::INFINITY,
                    "-INF" => f64::NEG_INFINITY,
                    "NAN" => f64::NAN,
                    other => other.parse().map_err(|_| format!("bad float {other}"))?,
                })
            } else if let Some(items) = map.get("$array") {
                let mut a = Array::new();
                for pair in items.as_array().into_iter().flatten() {
                    let (Some(k), Some(v)) = (pair.get(0), pair.get(1)) else {
                        return Err("bad array pair".into());
                    };
                    a.insert(decode_key(k)?, decode(v)?);
                }
                Value::array(a)
            } else if let Some(b) = map.get("$bytes").and_then(Json::as_str) {
                Value::from_bytes(&base64_decode(b)?)
            } else if let Some(class) = map.get("$object").and_then(Json::as_str) {
                decode_object(class, j)?
            } else {
                return Err("unknown JSON shape".into());
            }
        }
    })
}

fn decode_object(class: &str, j: &Json) -> Result<Value, String> {
    Ok(match class {
        "DateTime" | "DateTimeImmutable" => {
            let zone = Zone::parse(&string(j, "timezone"))?;
            Value::Object(Arc::new(DateTimeValue::new(
                int(j, "timestamp"),
                int(j, "micro"),
                zone,
                class == "DateTimeImmutable",
            )))
        }
        "DateTimeZone" => Value::Object(Arc::new(ZoneValue::new(Zone::parse(&string(j, "name"))?))),
        "DateInterval" => Value::Object(Arc::new(IntervalValue {
            years: int(j, "y"),
            months: int(j, "m"),
            days: int(j, "d"),
            hours: int(j, "h"),
            minutes: int(j, "i"),
            seconds: int(j, "s"),
            micro: int(j, "micro"),
            invert: int(j, "invert") != 0,
            total_days: j.get("days").and_then(Json::as_i64),
        })),
        "Twig\\Markup" => {
            let strategies: Vec<String> = j
                .get("strategies")
                .and_then(Json::as_array)
                .into_iter()
                .flatten()
                .filter_map(|s| s.as_str().map(str::to_owned))
                .collect();
            let refs: Vec<&str> = strategies.iter().map(String::as_str).collect();
            Value::Markup(Arc::new(Markup::safe_for(string(j, "content"), &refs)))
        }
        _ => Value::Object(Arc::new(super::objects::Snapshot::from_json(class, j)?)),
    })
}

/// Standard base64 (PHP's `base64_encode`).
fn base64_decode(s: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let (mut acc, mut bits) = (0u32, 0);
    for c in s.bytes().filter(|c| *c != b'=') {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return Err("bad base64".into()),
        };
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Ok(out)
}

/// Applies the recorded environment setup.
pub fn apply_setup(env: &mut Environment, export: &Export) -> Result<(), String> {
    env.set_default_timezone(&export.default_timezone)?;
    for call in &export.calls {
        let text = |i: usize| call.args.get(i).and_then(Value::as_str).map(str::to_owned);
        match call.method.as_str() {
            "setDateFormat" => env.set_date_format(text(0).as_deref(), text(1).as_deref()),
            "setTimezone" => env.set_timezone(&text(0).ok_or("setTimezone needs a name")?)?,
            "setNumberFormat" => {
                let decimals = match call.args.first() {
                    Some(Value::Int(i)) => *i,
                    _ => 0,
                };
                env.set_number_format(
                    decimals,
                    &text(1).unwrap_or_default(),
                    &text(2).unwrap_or_default(),
                );
            }
            other => return Err(format!("unsupported extension call {other}")),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json(s: &str) -> Json {
        serde_json::from_str(s).expect("json")
    }

    #[test]
    fn scalars_floats_bytes_and_arrays() {
        assert_eq!(decode(&json("5")).ok(), Some(Value::Int(5)));
        assert_eq!(decode(&json("\"x\"")).ok(), Some(Value::str("x")));
        assert_eq!(decode(&json("null")).ok(), Some(Value::Null));
        assert_eq!(decode(&json("true")).ok(), Some(Value::Bool(true)));
        assert_eq!(
            decode(&json("{\"$float\":\"1.5\"}")).ok(),
            Some(Value::Float(1.5))
        );
        assert_eq!(
            decode(&json("{\"$float\":\"-INF\"}")).ok(),
            Some(Value::Float(f64::NEG_INFINITY))
        );
        assert!(matches!(decode(&json("{\"$float\":\"NAN\"}")), Ok(Value::Float(f)) if f.is_nan()));
        assert_eq!(
            decode(&json("{\"$float\":\"INF\"}")).ok(),
            Some(Value::Float(f64::INFINITY))
        );
        assert!(decode(&json("{\"$float\":\"x\"}")).is_err());
        assert!(
            decode(&json("{\"$bytes\":\"wyg=\"}"))
                .map(|v| v.is_invalid_utf8())
                .unwrap_or(false)
        );
        assert!(decode(&json("{\"$bytes\":\"!\"}")).is_err());
        let a = decode(&json("{\"$array\":[[\"k\",1],[0,2]]}")).expect("array");
        assert_eq!(a.as_array().map(|a| a.len()), Some(2));
        assert!(decode(&json("[1]")).is_err());
        assert!(decode(&json("{\"x\":1}")).is_err());
        assert!(decode(&json("1.5")).is_err());
        assert!(decode(&json("{\"$array\":[[true,1]]}")).is_err());
        assert!(decode(&json("{\"$array\":[[1]]}")).is_err());
    }

    #[test]
    fn date_objects_and_markup() {
        let d = decode(&json(
            "{\"$object\":\"DateTime\",\"timestamp\":1286199900,\"micro\":0,\"timezone\":\"UTC\"}",
        ))
        .expect("date");
        let Value::Object(o) = &d else {
            panic!("object")
        };
        assert_eq!(o.type_name(), "DateTime");
        assert_eq!(decode(&json("{\"$object\":\"DateTimeImmutable\",\"timestamp\":0,\"micro\":0,\"timezone\":\"+01:00\"}")).map(|v| v.type_name()).ok().as_deref(), Some("DateTimeImmutable"));
        assert!(
            decode(&json(
                "{\"$object\":\"DateTime\",\"timestamp\":0,\"micro\":0,\"timezone\":\"Nope/Zone\"}"
            ))
            .is_err()
        );
        assert_eq!(
            decode(&json(
                "{\"$object\":\"DateTimeZone\",\"name\":\"Europe/Paris\"}"
            ))
            .map(|v| v.type_name())
            .ok()
            .as_deref(),
            Some("DateTimeZone")
        );
        assert_eq!(decode(&json("{\"$object\":\"DateInterval\",\"y\":0,\"m\":0,\"d\":2,\"h\":0,\"i\":0,\"s\":0,\"micro\":0,\"invert\":0,\"days\":false}")).map(|v| v.type_name()).ok().as_deref(), Some("DateInterval"));
        let m = decode(&json(
            "{\"$object\":\"Twig\\\\Markup\",\"content\":\"<b>\",\"strategies\":[\"html\"]}",
        ))
        .expect("markup");
        assert!(matches!(&m, Value::Markup(m) if m.is_safe_for("html") && !m.is_safe_for("js")));
    }

    #[test]
    fn preloaded_files_take_precedence_over_the_file_system() {
        let body = "{\"code\":\"return []\",\"value\":{\"$array\":[]},\"default_timezone\":\"Asia/Tokyo\"}";
        preload("nofs__x.test.0.json", body);
        let export = load("nofs/x.test", 0, "return []").and_then(Result::ok);
        assert_eq!(
            export.map(|e| e.default_timezone).as_deref(),
            Some("Asia/Tokyo")
        );
        assert!(load("nofs/x.test", 0, "return [1]").is_none());
        assert!(load("nofs/missing.test", 0, "return []").is_none());
    }

    #[test]
    fn pairs_and_setup() {
        assert_eq!(
            decode_pairs(&json("[[0,\"a\"],[\"k\",\"b\"]]")).map(|p| p.len()),
            Ok(2)
        );
        assert!(decode_pairs(&json("[[0]]")).is_err());
        let export = decode_export(&json("{\"value\":null,\"default_timezone\":\"Europe/Paris\",\"calls\":[{\"extension\":\"E\",\"method\":\"setDateFormat\",\"args\":[\"Y\",\"%d\"]},{\"extension\":\"E\",\"method\":\"setTimezone\",\"args\":[\"UTC\"]},{\"extension\":\"E\",\"method\":\"setNumberFormat\",\"args\":[2,\"!\",\"=\"]}]}")).expect("export");
        let mut env = Environment::new();
        assert!(apply_setup(&mut env, &export).is_ok());
        assert_eq!(env.core_config().date_format, "Y");
        assert_eq!(env.core_config().timezone.as_deref(), Some("UTC"));
        assert_eq!(env.core_config().default_timezone, "Europe/Paris");
        assert_eq!(env.number_format_defaults().0, 2);
        let bad = decode_export(&json(
            "{\"value\":null,\"calls\":[{\"extension\":\"E\",\"method\":\"other\",\"args\":[]}]}",
        ))
        .expect("export");
        assert!(apply_setup(&mut env, &bad).is_err());
        assert!(decode_export(&json("{}")).is_err());
        assert!(load("no/such.test", 0, "").is_none());
    }
}
