//! `addFilter` / `addFunction` / `addTest`: JS callbacks in the native registry.

use std::cell::RefCell;
use std::collections::HashSet;

use super::marshal::{to_js, to_value};
use super::options::{flag, prop, strings, text};
use super::proxy::undefined;
use super::throw::callback_error;
use js_sys::{Array as JsArray, Function, Reflect};
use twig_rs::env::{Filter, Function as TwigFunction, Test};
use twig_rs::runtime::Params;
use twig_rs::{Environment, Value};
use wasm_bindgen::{JsCast, JsValue};

thread_local! {
    static PARAM_NAMES: RefCell<HashSet<&'static str>> = RefCell::new(HashSet::new());
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Filter,
    Function,
    Test,
}

/// What the options object (`{ params, isSafe, ... }`) asked for.
struct Spec {
    params: Params,
    variadic: bool,
    needs_context: bool,
    safe: Vec<String>,
    preserves: Vec<String>,
    pre_escape: Option<String>,
}

fn leak(name: String) -> &'static str {
    PARAM_NAMES.with(|names| {
        let mut names = names.borrow_mut();
        if let Some(name) = names.get(name.as_str()) {
            return *name;
        }
        let name: &'static str = Box::leak(name.into_boxed_str());
        names.insert(name);
        name
    })
}

/// `params` entries are names, or `{ name, default?, required? }`.
fn build_params(kind: Kind, opts: &JsValue) -> Result<(Params, bool), String> {
    let mut params = Params::new();
    if kind != Kind::Function {
        params = params.req("value");
    }
    let declared = prop(opts, "params");
    if declared.is_undefined() || declared.is_null() {
        return Ok((params, false));
    }
    if !JsArray::is_array(&declared) {
        return Err("option \"params\" must be an array".to_owned());
    }
    for entry in JsArray::from(&declared).iter() {
        if let Some(name) = entry.as_string() {
            params = params.opt(leak(name), undefined());
        } else if entry.is_object() {
            let name = text(&entry, "name").ok_or("a params entry needs a \"name\"")?;
            if flag(&entry, "required") == Some(true) {
                params = params.req(leak(name));
            } else {
                let default = prop(&entry, "default");
                let value = if default.is_undefined() {
                    undefined()
                } else {
                    to_value(&default)?
                };
                params = params.opt(leak(name), value);
            }
        } else {
            return Err("a params entry must be a string or an object".to_owned());
        }
    }
    Ok((params, true))
}

fn spec(kind: Kind, opts: &JsValue) -> Result<Spec, String> {
    let (mut params, declared) = build_params(kind, opts)?;
    let variadic = flag(opts, "variadic").unwrap_or(false) || !declared;
    if variadic {
        params = params.variadic();
    }
    Ok(Spec {
        params,
        variadic,
        needs_context: flag(opts, "needsContext").unwrap_or(false),
        safe: strings(opts, "isSafe")?,
        preserves: strings(opts, "preservesSafety")?,
        pre_escape: text(opts, "preEscape"),
    })
}

fn refs(v: &[String]) -> Vec<&str> {
    v.iter().map(String::as_str).collect()
}

pub fn register(
    env: &mut Environment,
    kind: Kind,
    name: &str,
    f: Function,
    opts: &JsValue,
) -> Result<(), String> {
    let spec = spec(kind, opts)?;
    let Spec {
        params,
        variadic,
        needs_context,
        safe,
        preserves,
        pre_escape,
    } = spec;
    let wildcard = name.contains('*');
    let run = move |call: &mut twig_rs::runtime::Call<'_, '_>, args: Vec<Value>| {
        let js_args = JsArray::new();
        let push = |v: &Value| -> Result<(), twig_rs::Error> {
            js_args.push(&to_js(v).map_err(twig_rs::Error::runtime)?);
            Ok(())
        };
        if needs_context {
            push(&Value::Array(call.scope.ctx.clone()))?;
        }
        if wildcard {
            for w in call.wildcards.iter() {
                js_args.push(&JsValue::from_str(w));
            }
        }
        let (fixed, rest) = match (variadic, args.split_last()) {
            (true, Some((last, fixed))) => (fixed, Some(last)),
            _ => (&args[..], None),
        };
        for a in fixed {
            push(a)?;
        }
        if let Some(Value::Array(extra)) = rest {
            for v in extra.values() {
                push(v)?;
            }
        }
        let out = Reflect::apply(&f, &JsValue::UNDEFINED, &js_args).map_err(callback_error)?;
        to_value(&out).map_err(twig_rs::Error::runtime)
    };
    match kind {
        Kind::Filter => {
            let mut meta = Filter::new(name);
            if needs_context {
                meta = meta.needs_context();
            }
            if !safe.is_empty() {
                meta = meta.is_safe(&refs(&safe));
            }
            if !preserves.is_empty() {
                meta = meta.preserves_safety(&refs(&preserves));
            }
            if let Some(p) = &pre_escape {
                meta = meta.pre_escape(p);
            }
            env.natives_mut().filter(name, params, run);
            env.add_filter(meta);
        }
        Kind::Function => {
            let mut meta = TwigFunction::new(name);
            if needs_context {
                meta = meta.needs_context();
            }
            if !safe.is_empty() {
                meta = meta.is_safe(&refs(&safe));
            }
            env.natives_mut().function(name, params, run);
            env.add_function(meta);
        }
        Kind::Test => {
            let mut meta = Test::new(name);
            if needs_context {
                meta = meta.needs_context();
            }
            env.natives_mut().test(name, params, run);
            env.add_test(meta);
        }
    }
    Ok(())
}

pub fn as_function(v: &JsValue) -> Result<Function, String> {
    v.clone()
        .dyn_into::<Function>()
        .map_err(|_| "the callback must be a function".to_owned())
}
