//! Reading the `createTwig()` options object.

use js_sys::Reflect;
use wasm_bindgen::{JsCast, JsValue};

/// A named property of an options object (`undefined` when absent or when `obj` is not an object).
pub fn prop(obj: &JsValue, name: &str) -> JsValue {
    if !obj.is_object() {
        return JsValue::UNDEFINED;
    }
    Reflect::get(obj, &JsValue::from_str(name)).unwrap_or(JsValue::UNDEFINED)
}

pub fn flag(obj: &JsValue, name: &str) -> Option<bool> {
    prop(obj, name).as_bool()
}

pub fn text(obj: &JsValue, name: &str) -> Option<String> {
    prop(obj, name).as_string()
}

pub fn function(obj: &JsValue, name: &str) -> Option<js_sys::Function> {
    prop(obj, name).dyn_into().ok()
}

/// A string array property; entries that are not strings are an error.
pub fn strings(obj: &JsValue, name: &str) -> Result<Vec<String>, String> {
    let v = prop(obj, name);
    if v.is_undefined() || v.is_null() {
        return Ok(Vec::new());
    }
    if !js_sys::Array::is_array(&v) {
        return Err(format!("option \"{name}\" must be an array of strings"));
    }
    js_sys::Array::from(&v)
        .iter()
        .map(|s| {
            s.as_string()
                .ok_or_else(|| format!("option \"{name}\" must contain only strings"))
        })
        .collect()
}

/// A numeric limit: a number, `Infinity` or `null` (unlimited, as `None`), or absent (`default`).
pub fn limit(obj: &JsValue, name: &str, default: Option<f64>) -> Result<Option<f64>, String> {
    let v = prop(obj, name);
    if v.is_undefined() {
        return Ok(default);
    }
    if v.is_null() {
        return Ok(None);
    }
    match v.as_f64() {
        Some(n) if n.is_infinite() && n > 0.0 => Ok(None),
        Some(n) if n >= 0.0 && n.fract() == 0.0 => Ok(Some(n)),
        _ => Err(format!(
            "limit \"{name}\" must be a non-negative integer, Infinity or null"
        )),
    }
}

/// A non-negative integer limit, `null` for unlimited, or absent (`default`).
pub fn integer_limit(
    obj: &JsValue,
    name: &str,
    default: Option<usize>,
) -> Result<Option<usize>, String> {
    let v = prop(obj, name);
    if v.is_undefined() {
        return Ok(default);
    }
    if v.is_null() {
        return Ok(None);
    }
    match v.as_f64() {
        Some(n) if n.is_finite() && n >= 0.0 && n.fract() == 0.0 && n <= usize::MAX as f64 => {
            Ok(Some(n as usize))
        }
        _ => Err(format!(
            "limit \"{name}\" must be a non-negative integer or null"
        )),
    }
}

/// An optional boolean property; a supplied value of another type is an error.
pub fn optional_flag(obj: &JsValue, name: &str) -> Result<Option<bool>, String> {
    let v = prop(obj, name);
    if v.is_undefined() {
        Ok(None)
    } else {
        v.as_bool()
            .map(Some)
            .ok_or_else(|| format!("option \"{name}\" must be a boolean"))
    }
}
