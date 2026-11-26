//! JS exceptions in, plain error objects out.

use crate::error::ErrorInfo;
use js_sys::Reflect;
use std::cell::RefCell;
use twig_rs::Error;
use wasm_bindgen::prelude::*;

thread_local! {
    /// The JS value most recently thrown by a callback, so `TwigError.cause` can carry it.
    static CAUSE: RefCell<Option<(String, JsValue)>> = const { RefCell::new(None) };
}

/// The `message` of a thrown value, or its string form.
pub fn message_of(e: &JsValue) -> String {
    Reflect::get(e, &JsValue::from_str("message"))
        .ok()
        .and_then(|m| m.as_string())
        .or_else(|| e.as_string())
        .or_else(|| js_sys::JSON::stringify(e).ok().and_then(|s| s.as_string()))
        .unwrap_or_else(|| "unknown JavaScript exception".to_owned())
}

/// Turns an exception thrown by a user callback into a Twig `RuntimeError`
/// (`An exception has been thrown during the rendering of a template ("...")`) and remembers it.
pub fn callback_error(e: JsValue) -> Error {
    let message = message_of(&e);
    CAUSE.with(|c| *c.borrow_mut() = Some((message.clone(), e)));
    Error::runtime(format!(
        "An exception has been thrown during the rendering of a template (\"{message}\")."
    ))
}

pub fn clear_cause() {
    CAUSE.with(|c| *c.borrow_mut() = None);
}

/// The remembered exception, when it is the one `error` was built from.
fn cause_for(error_message: &str) -> Option<JsValue> {
    CAUSE.with(|c| {
        let c = c.borrow();
        let (message, value) = c.as_ref()?;
        error_message
            .contains(message.as_str())
            .then(|| value.clone())
    })
}

fn set(obj: &js_sys::Object, key: &str, value: JsValue) {
    // Setting a plain data property on a fresh object cannot fail.
    let _ = Reflect::set(obj, &JsValue::from_str(key), &value);
}

fn opt_str(s: &Option<String>) -> JsValue {
    s.as_deref().map_or(JsValue::UNDEFINED, JsValue::from_str)
}

fn opt_num(n: Option<usize>) -> JsValue {
    n.map_or(JsValue::UNDEFINED, |n| JsValue::from_f64(n as f64))
}

/// The plain object the wrapper turns into a `TwigError`.
pub fn to_js(info: &ErrorInfo, cause: Option<JsValue>) -> JsValue {
    let o = js_sys::Object::new();
    set(&o, "twigError", JsValue::TRUE);
    set(&o, "kind", JsValue::from_str(info.kind));
    set(&o, "message", JsValue::from_str(&info.message));
    set(&o, "rawMessage", JsValue::from_str(&info.raw_message));
    set(&o, "templateName", opt_str(&info.template_name));
    set(&o, "line", opt_num(info.line));
    set(&o, "column", opt_num(info.column));
    set(&o, "missingTemplate", opt_str(&info.missing_template));
    if let Some(cause) = cause {
        set(&o, "cause", cause);
    }
    o.into()
}

/// An engine error as a thrown value.
pub fn engine_error(e: &Error) -> JsValue {
    let cause = cause_for(&e.to_string());
    to_js(&ErrorInfo::from_error(e), cause)
}

/// A misuse of the API (bad option, wrong argument type).
pub fn api_error(message: impl Into<String>) -> JsValue {
    to_js(&ErrorInfo::api(message), None)
}
