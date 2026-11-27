//! Class instances and functions as lazy Twig objects.
//!
//! Nothing is copied: `{{ user.name }}` reads `Reflect.get(user, "name")` when the template asks,
//! `{{ user.greet("x") }}` calls the method, `{{ user }}` uses a user-defined `toString`,
//! `{% for x in user %}` walks `Symbol.iterator`, and `|length` reads `length`/`size`.

use super::marshal::{to_js, to_value};
use super::throw::callback_error;
use js_sys::{Array as JsArray, Function, Map, Object, Reflect, Symbol};
use std::any::Any;
use std::sync::Arc;
use twig_rs::{Error, Key, Value};
use wasm_bindgen::{JsCast, JsValue};

/// Iterating a proxy collects at most this many items (an endless generator must not hang).
const ITERATION_LIMIT: usize = 1_000_000;

/// A JS value behind a [`twig_rs::Object`].
#[derive(Debug)]
pub struct JsObject {
    value: JsValue,
    type_name: String,
}

impl JsObject {
    pub fn value(handle: JsValue) -> Value {
        let type_name = type_name_of(&handle);
        Value::Object(Arc::new(JsObject {
            value: handle,
            type_name,
        }))
    }

    pub fn handle(&self) -> &JsValue {
        &self.value
    }

    fn get(&self, name: &str) -> Option<JsValue> {
        Reflect::get(&self.value, &JsValue::from_str(name)).ok()
    }

    /// Where `name` lives on the prototype chain and what it is, without running getters.
    fn member(&self, name: &str) -> Member {
        let key = JsValue::from_str(name);
        let mut holder = self.value.clone();
        while !holder.is_null() && !holder.is_undefined() {
            if let Some(desc) = descriptor(&holder, &key) {
                return classify(&desc);
            }
            holder = Object::get_prototype_of(&holder).into();
        }
        // Proxies and exotic objects may answer without a descriptor.
        match Reflect::has(&self.value, &key) {
            Ok(true) => match self.get(name) {
                Some(v) if v.is_function() => Member::Method,
                _ => Member::Property,
            },
            _ => Member::Missing,
        }
    }

    /// The callable named `name`, exactly or (like PHP method names) ignoring case.
    fn method(&self, name: &str) -> Option<Function> {
        if self.member(name) == Member::Method {
            return self.get(name)?.dyn_into::<Function>().ok();
        }
        let real = self
            .method_names()
            .into_iter()
            .find(|n| n.eq_ignore_ascii_case(name))?;
        self.get(&real)?.dyn_into::<Function>().ok()
    }

    /// Names of the function-valued members along the prototype chain (excluding `Object`).
    fn method_names(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut holder = self.value.clone();
        while !holder.is_null() && !holder.is_undefined() {
            if constructor_name(&holder).as_deref() == Some("Object") && is_root(&holder) {
                break;
            }
            for key in
                Object::get_own_property_names(&holder.clone().unchecked_into::<Object>()).iter()
            {
                let Some(k) = key.as_string() else { continue };
                if let Some(desc) = descriptor(&holder, &key)
                    && classify(&desc) == Member::Method
                {
                    out.push(k);
                }
            }
            holder = Object::get_prototype_of(&holder).into();
        }
        out
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Member {
    Missing,
    Property,
    Method,
}

fn descriptor(holder: &JsValue, key: &JsValue) -> Option<JsValue> {
    let obj = holder.dyn_ref::<Object>()?;
    let desc = Object::get_own_property_descriptor(obj, key);
    (!desc.is_undefined()).then_some(desc)
}

fn classify(desc: &JsValue) -> Member {
    let has_accessor = Reflect::has(desc, &JsValue::from_str("get")).unwrap_or(false)
        || Reflect::has(desc, &JsValue::from_str("set")).unwrap_or(false);
    if has_accessor {
        return Member::Property;
    }
    match Reflect::get(desc, &JsValue::from_str("value")) {
        Ok(v) if v.is_function() => Member::Method,
        _ => Member::Property,
    }
}

/// `Object.prototype` (of any realm): a prototype without a prototype.
fn is_root(v: &JsValue) -> bool {
    Object::get_prototype_of(v).is_null()
}

fn type_name_of(v: &JsValue) -> String {
    if v.is_function() {
        return "Closure".to_owned();
    }
    constructor_name(v).unwrap_or_else(|| "Object".to_owned())
}

fn constructor_name(v: &JsValue) -> Option<String> {
    let ctor = Reflect::get(v, &JsValue::from_str("constructor")).ok()?;
    Reflect::get(&ctor, &JsValue::from_str("name"))
        .ok()?
        .as_string()
        .filter(|n| !n.is_empty())
}

fn convert_args(args: &[Value]) -> Result<JsArray, Error> {
    let out = JsArray::new();
    for a in args {
        out.push(&to_js(a).map_err(Error::runtime)?);
    }
    Ok(out)
}

fn finish(result: Result<JsValue, JsValue>) -> Result<Value, Error> {
    let v = result.map_err(callback_error)?;
    to_value(&v).map_err(Error::runtime)
}

impl twig_rs::Object for JsObject {
    fn type_name(&self) -> &str {
        &self.type_name
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn property(&self, name: &str) -> Option<Value> {
        if self.member(name) != Member::Property {
            return None;
        }
        let v = self.get(name)?;
        if v.is_undefined() {
            return None;
        }
        to_value(&v).ok()
    }

    fn has_property(&self, name: &str) -> bool {
        self.member(name) == Member::Property
    }

    fn has_method(&self, name: &str) -> bool {
        self.method(name).is_some()
    }

    fn call_method(&self, name: &str, args: &[Value]) -> Option<Result<Value, Error>> {
        let f = self.method(name)?;
        Some(convert_args(args).and_then(|a| finish(Reflect::apply(&f, &self.value, &a))))
    }

    fn invoke(&self, args: &[Value]) -> Option<Result<Value, Error>> {
        let f = self.value.dyn_ref::<Function>()?;
        Some(convert_args(args).and_then(|a| finish(Reflect::apply(f, &JsValue::UNDEFINED, &a))))
    }

    fn offset(&self, key: &Value) -> Option<Option<Value>> {
        if let Some(map) = self.value.dyn_ref::<Map>() {
            let k = to_js(key).ok()?;
            return Some(
                map.has(&k)
                    .then(|| map.get(&k))
                    .and_then(|v| to_value(&v).ok()),
            );
        }
        // Array-likes (typed arrays, `arguments`, indexable classes) answer integer offsets.
        let Key::Int(_) = Key::from_value(key)? else {
            return None;
        };
        let length = self.get("length")?.as_f64()?;
        let k = to_js(key).ok()?;
        let index = k.as_f64()?;
        if index < 0.0 || index >= length {
            return Some(None);
        }
        Some(
            Reflect::get(&self.value, &k)
                .ok()
                .and_then(|v| to_value(&v).ok()),
        )
    }

    fn to_php_string(&self) -> Option<Result<String, Error>> {
        let f = self.method("toString")?;
        // `Object.prototype.toString` is "[object Object]", not a conversion the author wrote.
        let default = Reflect::get(
            &Object::get_prototype_of(&Object::new()),
            &JsValue::from_str("toString"),
        )
        .ok()?;
        if JsValue::from(f.clone()) == default {
            return None;
        }
        Some(
            Reflect::apply(&f, &self.value, &JsArray::new())
                .map_err(callback_error)
                .map(|v| v.as_string().unwrap_or_default()),
        )
    }

    fn iterate(&self) -> Option<Vec<(Value, Value)>> {
        let iter_fn = self.get_symbol_iterator()?;
        let iterator = Reflect::apply(&iter_fn, &self.value, &JsArray::new()).ok()?;
        let next = Reflect::get(&iterator, &JsValue::from_str("next"))
            .ok()?
            .dyn_into::<Function>()
            .ok()?;
        let is_map = self.value.is_instance_of::<Map>();
        let mut out = Vec::new();
        while out.len() < ITERATION_LIMIT {
            let step = Reflect::apply(&next, &iterator, &JsArray::new()).ok()?;
            if Reflect::get(&step, &JsValue::from_str("done"))
                .ok()
                .and_then(|d| d.as_bool())
                .unwrap_or(true)
            {
                break;
            }
            let item = Reflect::get(&step, &JsValue::from_str("value")).ok()?;
            if is_map {
                let pair = JsArray::from(&item);
                out.push((to_value(&pair.get(0)).ok()?, to_value(&pair.get(1)).ok()?));
            } else {
                out.push((Value::Int(out.len() as i64), to_value(&item).ok()?));
            }
        }
        Some(out)
    }

    fn count(&self) -> Option<usize> {
        let n = ["length", "size"]
            .iter()
            .filter_map(|k| self.get(k))
            .find_map(|v| v.as_f64())?;
        (n >= 0.0 && n.fract() == 0.0).then_some(n as usize)
    }

    fn parent_types(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut proto = Object::get_prototype_of(&self.value);
        // The first prototype is the object's own class: skip it, list its ancestors.
        proto = Object::get_prototype_of(&proto);
        while !proto.is_null() && !proto.is_undefined() {
            if let Some(name) = constructor_name(&proto)
                && name != "Object"
            {
                out.push(name);
            }
            proto = Object::get_prototype_of(&proto);
        }
        out
    }
}

impl JsObject {
    fn get_symbol_iterator(&self) -> Option<Function> {
        Reflect::get(&self.value, &Symbol::iterator())
            .ok()?
            .dyn_into::<Function>()
            .ok()
    }
}

/// The value of a declared-but-unsupplied optional parameter: reaches JS as `undefined`, so
/// JavaScript default parameters (`(v, cur = "EUR") => ...`) apply.
#[derive(Debug)]
pub struct Undefined;

impl twig_rs::Object for Undefined {
    fn type_name(&self) -> &str {
        "undefined"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub fn undefined() -> Value {
    Value::Object(Arc::new(Undefined))
}
