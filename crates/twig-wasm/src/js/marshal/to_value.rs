//! JS to [`Value`].

use super::super::proxy::JsObject;
use super::{MAX_DEPTH, MAX_SAFE};
use js_sys::{Array as JsArray, Date, Map, Object, Reflect};
use std::sync::Arc;
use twig_rs::{Array, Markup, Value};
use wasm_bindgen::{JsCast, JsValue};

/// The render context: a plain object or a `Map` (or nothing).
pub fn to_array(v: &JsValue) -> Result<Array, String> {
    if v.is_undefined() || v.is_null() {
        return Ok(Array::new());
    }
    match to_value(v)? {
        Value::Array(a) => Ok((*a).clone()),
        _ => Err("the context must be a plain object or a Map".to_owned()),
    }
}

pub fn to_value(v: &JsValue) -> Result<Value, String> {
    convert(v, 0)
}

/// An integer-valued number within +-2^53 is an `Int`, everything else a `Float`.
pub fn number(n: f64) -> Value {
    if n.fract() == 0.0 && n.abs() <= MAX_SAFE {
        Value::Int(n as i64)
    } else {
        Value::Float(n)
    }
}

fn convert(v: &JsValue, depth: usize) -> Result<Value, String> {
    if depth > MAX_DEPTH {
        return Err(format!(
            "a value is nested more than {MAX_DEPTH} levels deep (or contains a cycle)"
        ));
    }
    if v.is_null() || v.is_undefined() {
        return Ok(Value::Null);
    }
    if let Some(b) = v.as_bool() {
        return Ok(Value::Bool(b));
    }
    if let Some(n) = v.as_f64() {
        return Ok(number(n));
    }
    if let Some(s) = v.as_string() {
        return Ok(Value::from(s));
    }
    if v.is_bigint() {
        return bigint(v);
    }
    if v.is_symbol() {
        return Err("a Symbol cannot be used as a template value".to_owned());
    }
    if v.is_function() {
        return Ok(JsObject::value(v.clone()));
    }
    if JsArray::is_array(v) {
        return list(v, depth);
    }
    if v.is_instance_of::<Date>() {
        return date(v);
    }
    if v.is_instance_of::<Map>() {
        return map(v, depth);
    }
    if is_plain(v) {
        return record(v, depth);
    }
    if let Some(m) = markup(v) {
        return Ok(m);
    }
    Ok(JsObject::value(v.clone()))
}

fn bigint(v: &JsValue) -> Result<Value, String> {
    i64::try_from(v.clone())
        .map(Value::Int)
        .map_err(|_| "a bigint outside the 64-bit integer range cannot be used".to_owned())
}

fn date(v: &JsValue) -> Result<Value, String> {
    let ms = Date::from(v.clone()).get_time();
    if ms.is_nan() {
        return Err("an invalid Date cannot be used as a template value".to_owned());
    }
    #[cfg(feature = "date")]
    {
        use twig_rs::ext::core::date::{DateTimeValue, Zone};
        let secs = (ms / 1000.0).floor();
        let micros = ((ms - secs * 1000.0) * 1000.0).round();
        Ok(Value::Object(Arc::new(DateTimeValue::new(
            secs as i64,
            micros as i64,
            Zone::utc(),
            true,
        ))))
    }
    #[cfg(not(feature = "date"))]
    {
        let iso = Date::from(v.clone()).to_iso_string();
        Ok(Value::from(String::from(iso)))
    }
}

/// An object whose prototype is `null` or a root prototype (`Object.prototype` of any realm).
fn is_plain(v: &JsValue) -> bool {
    let Some(obj) = v.dyn_ref::<Object>() else {
        return false;
    };
    let proto = Object::get_prototype_of(obj);
    proto.is_null() || Object::get_prototype_of(&proto).is_null()
}

fn markup(v: &JsValue) -> Option<Value> {
    let content = Reflect::get(v, &JsValue::from_str("__twigMarkup"))
        .ok()?
        .as_string()?;
    let strategies: Vec<String> = Reflect::get(v, &JsValue::from_str("strategies"))
        .ok()
        .filter(JsArray::is_array)
        .map(|a| {
            JsArray::from(&a)
                .iter()
                .filter_map(|s| s.as_string())
                .collect()
        })
        .unwrap_or_default();
    let m = if strategies.is_empty() {
        Markup::new(content)
    } else {
        let refs: Vec<&str> = strategies.iter().map(String::as_str).collect();
        Markup::safe_for(content, &refs)
    };
    Some(Value::Markup(Arc::new(m)))
}

fn list(v: &JsValue, depth: usize) -> Result<Value, String> {
    let arr = JsArray::from(v);
    let mut out = Array::new();
    for item in arr.iter() {
        out.push(convert(&item, depth + 1)?);
    }
    Ok(Value::array(out))
}

fn map(v: &JsValue, depth: usize) -> Result<Value, String> {
    let mut out = Array::new();
    for entry in JsArray::from(v).iter() {
        let pair = JsArray::from(&entry);
        let key = convert(&pair.get(0), depth + 1)?;
        let Some(key) = twig_rs::Key::from_value(&key) else {
            return Err("a Map key must be a string, number, boolean or null".to_owned());
        };
        out.insert(key, convert(&pair.get(1), depth + 1)?);
    }
    Ok(Value::array(out))
}

fn record(v: &JsValue, depth: usize) -> Result<Value, String> {
    let mut out = Array::new();
    for entry in Object::entries(v.unchecked_ref::<Object>()).iter() {
        let pair = JsArray::from(&entry);
        let Some(key) = pair.get(0).as_string() else {
            continue;
        };
        out.insert_str(&key, convert(&pair.get(1), depth + 1)?);
    }
    Ok(Value::array(out))
}
