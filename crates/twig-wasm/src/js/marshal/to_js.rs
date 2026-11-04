//! [`Value`] to JS.

use super::super::proxy::JsObject;
use super::{MAX_DEPTH, MAX_SAFE};
use js_sys::{Array as JsArray, Function, Object, Reflect};
use std::cell::RefCell;
use twig_rs::Value;
use wasm_bindgen::prelude::*;

thread_local! {
    static MARKUP: RefCell<Option<Function>> = const { RefCell::new(None) };
}

pub fn set_markup_factory(f: Function) {
    MARKUP.with(|m| *m.borrow_mut() = Some(f));
}

pub fn to_js(v: &Value) -> Result<JsValue, String> {
    convert(v, 0)
}

fn int(i: i64) -> JsValue {
    if i.unsigned_abs() <= MAX_SAFE as u64 {
        JsValue::from_f64(i as f64)
    } else {
        js_sys::BigInt::from(i).into()
    }
}

fn convert(v: &Value, depth: usize) -> Result<JsValue, String> {
    if depth > MAX_DEPTH {
        return Err(format!(
            "a value is nested more than {MAX_DEPTH} levels deep"
        ));
    }
    Ok(match v {
        Value::Null => JsValue::NULL,
        Value::Bool(b) => JsValue::from_bool(*b),
        Value::Int(i) => int(*i),
        Value::Float(f) => JsValue::from_f64(*f),
        Value::Str(s) => JsValue::from_str(s),
        Value::Markup(m) => markup(m),
        Value::Array(a) => {
            if a.is_list() {
                let out = JsArray::new_with_length(a.len() as u32);
                for (i, item) in a.values().enumerate() {
                    out.set(i as u32, convert(item, depth + 1)?);
                }
                out.into()
            } else {
                let out = Object::new();
                for (k, item) in a.iter() {
                    let key = JsValue::from_str(&k.to_string());
                    Reflect::set(&out, &key, &convert(item, depth + 1)?)
                        .map_err(|_| "cannot set a property".to_owned())?;
                }
                out.into()
            }
        }
        Value::Object(o) => object(o.as_ref())?,
    })
}

fn markup(m: &twig_rs::Markup) -> JsValue {
    let factory = MARKUP.with(|f| f.borrow().clone());
    let Some(factory) = factory else {
        return JsValue::from_str(m.content());
    };
    let strategies: JsArray = m
        .strategies()
        .iter()
        .map(|s| JsValue::from_str(s))
        .collect();
    factory
        .call2(
            &JsValue::UNDEFINED,
            &JsValue::from_str(m.content()),
            &strategies,
        )
        .unwrap_or_else(|_| JsValue::from_str(m.content()))
}

fn object(o: &dyn twig_rs::Object) -> Result<JsValue, String> {
    if let Some(p) = o.as_any().downcast_ref::<JsObject>() {
        return Ok(p.handle().clone());
    }
    if o.as_any().is::<super::super::proxy::Undefined>() {
        return Ok(JsValue::UNDEFINED);
    }
    #[cfg(feature = "date")]
    if let Some(d) = o
        .as_any()
        .downcast_ref::<twig_rs::ext::core::date::DateTimeValue>()
    {
        let ms = d.timestamp() as f64 * 1000.0 + (d.micro() as f64 / 1000.0).floor();
        return Ok(js_sys::Date::new(&JsValue::from_f64(ms)).into());
    }
    if o.type_name() == "Closure" {
        let f = Function::new_no_args(
            "throw new Error('A Twig arrow function cannot be called from JavaScript')",
        );
        return Ok(f.into());
    }
    if let Some(Ok(s)) = o.to_php_string() {
        return Ok(JsValue::from_str(&s));
    }
    let stub = Object::new();
    Reflect::set(&stub, &"@type".into(), &JsValue::from_str(o.type_name()))
        .map_err(|_| "cannot describe an object".to_owned())?;
    Ok(stub.into())
}
