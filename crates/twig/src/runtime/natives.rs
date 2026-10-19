//! Runtime implementations of filters, functions and tests, and the argument
//! binding that PHP derives from reflection (`CallableArgumentsExtractor`).

use super::Interp;
use super::scope::Scope;
use crate::error::Error;
use crate::value::{Array, Key, Value};
use std::collections::HashMap;
use std::sync::Arc;

/// A declared parameter: required when `default` is `None`.
#[derive(Debug, Clone)]
pub struct Param {
    pub name: &'static str,
    pub default: Option<Value>,
}

/// The parameter list of a native callable (the first parameter of a filter is its input).
#[derive(Debug, Clone, Default)]
pub struct Params {
    pub list: Vec<Param>,
    /// A trailing array receives the arbitrary and named extra arguments.
    pub variadic: bool,
}

impl Params {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn req(mut self, name: &'static str) -> Self {
        self.list.push(Param {
            name,
            default: None,
        });
        self
    }

    pub fn opt(mut self, name: &'static str, default: impl Into<Value>) -> Self {
        self.list.push(Param {
            name,
            default: Some(default.into()),
        });
        self
    }

    pub fn variadic(mut self) -> Self {
        self.variadic = true;
        self
    }
}

/// What a native sees: the interpreter (output, environment, closures), the scope
/// (context variables) and the line of the call.
pub struct Call<'a, 'e> {
    pub interp: &'a mut Interp<'e>,
    pub scope: &'a mut Scope,
    pub line: usize,
    /// The concrete name used in the template and the `*` wildcard captures.
    pub name: String,
    pub wildcards: Vec<String>,
}

impl Call<'_, '_> {
    /// Calls an arrow function (or any closure value) with positional arguments.
    pub fn invoke(&mut self, f: &Value, args: Vec<Value>) -> Result<Value, Error> {
        self.interp.call_closure(f, args, self.line)
    }

    /// A runtime error located at the call.
    pub fn error(&self, message: impl Into<String>) -> Error {
        Error::runtime(message).at_line(self.line)
    }

    pub fn charset(&self) -> &str {
        &self.interp.env.options().charset
    }
}

pub type NativeFn =
    Arc<dyn Fn(&mut Call<'_, '_>, Vec<Value>) -> Result<Value, Error> + Send + Sync>;

/// A native callable.
#[derive(Clone)]
pub struct Native {
    pub params: Params,
    pub run: NativeFn,
}

/// The registry of native implementations, keyed by registered (dynamic) name.
#[derive(Clone, Default)]
pub struct Natives {
    pub(crate) filters: HashMap<String, Native>,
    pub(crate) functions: HashMap<String, Native>,
    pub(crate) tests: HashMap<String, Native>,
}

impl Natives {
    pub fn filter<F>(&mut self, name: &str, params: Params, f: F)
    where
        F: Fn(&mut Call<'_, '_>, Vec<Value>) -> Result<Value, Error> + Send + Sync + 'static,
    {
        self.filters.insert(
            name.to_owned(),
            Native {
                params,
                run: Arc::new(f),
            },
        );
    }

    pub fn function<F>(&mut self, name: &str, params: Params, f: F)
    where
        F: Fn(&mut Call<'_, '_>, Vec<Value>) -> Result<Value, Error> + Send + Sync + 'static,
    {
        self.functions.insert(
            name.to_owned(),
            Native {
                params,
                run: Arc::new(f),
            },
        );
    }

    pub fn test<F>(&mut self, name: &str, params: Params, f: F)
    where
        F: Fn(&mut Call<'_, '_>, Vec<Value>) -> Result<Value, Error> + Send + Sync + 'static,
    {
        self.tests.insert(
            name.to_owned(),
            Native {
                params,
                run: Arc::new(f),
            },
        );
    }

    pub fn get_filter(&self, name: &str) -> Option<&Native> {
        self.filters.get(name)
    }

    pub fn get_function(&self, name: &str) -> Option<&Native> {
        self.functions.get(name)
    }

    pub fn get_test(&self, name: &str) -> Option<&Native> {
        self.tests.get(name)
    }
}

/// An evaluated argument: positional or named.
pub enum Arg {
    Pos(Value),
    Named(String, Value),
}

fn normalize(name: &str) -> String {
    name.replace('_', "").to_ascii_lowercase()
}

/// Validates the argument names of a call before any argument is evaluated, like the
/// compile-time part of `CallableArgumentsExtractor` (`keys` are the node's child keys in order,
/// numeric keys being positional; `leading` counts implicit positional values such as a filter's input).
pub fn precheck(
    params: &Params,
    keys: &[&str],
    leading: usize,
    kind: &str,
    name: &str,
) -> Result<(), (Error, usize)> {
    let positional_key = |k: &str| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit());
    let mut positional = leading;
    let mut seen: Vec<usize> = Vec::new();
    let mut named_seen = false;
    for (idx, k) in keys.iter().enumerate() {
        if positional_key(k) {
            if named_seen {
                return Err((
                    Error::syntax(format!(
                        "Positional arguments cannot be used after named arguments for {kind} \"{name}\"."
                    )),
                    idx,
                ));
            }
            positional += 1;
            continue;
        }
        named_seen = true;
        let norm = normalize(k);
        match params.list.iter().position(|p| normalize(p.name) == norm) {
            Some(i) => {
                if i < positional || seen.contains(&i) {
                    return Err((
                        Error::syntax(format!(
                            "Argument \"{}\" is defined twice for {kind} \"{name}\".",
                            params.list[i].name
                        )),
                        idx,
                    ));
                }
                seen.push(i);
            }
            None if params.variadic => {}
            None => {
                let names: Vec<&str> = params.list.iter().map(|p| p.name).collect();
                return Err((
                    Error::syntax(format!(
                        "Unknown argument \"{k}\" for {kind} \"{name}({})\".",
                        names.join(", ")
                    )),
                    idx,
                ));
            }
        }
    }
    Ok(())
}

/// Binds evaluated arguments to the declared parameters like
/// `CallableArgumentsExtractor::extractArguments()`. `kind` is `filter`, `function` or `test`.
pub fn bind(
    params: &Params,
    leading: Option<Value>,
    args: Vec<Arg>,
    kind: &str,
    name: &str,
) -> Result<Vec<Value>, Error> {
    let mut positional: Vec<Value> = leading.into_iter().collect();
    let mut named: Vec<(String, Value)> = Vec::new();
    for a in args {
        match a {
            Arg::Pos(v) => {
                if !named.is_empty() {
                    return Err(Error::syntax(format!(
                        "Positional arguments cannot be used after named arguments for {kind} \"{name}\"."
                    )));
                }
                positional.push(v);
            }
            Arg::Named(n, v) => named.push((n, v)),
        }
    }
    let n_params = params.list.len();
    let mut out: Vec<Option<Value>> = vec![None; n_params];
    let mut extra: Vec<Value> = Vec::new();
    for (i, v) in positional.into_iter().enumerate() {
        if i < n_params {
            out[i] = Some(v);
        } else {
            extra.push(v);
        }
    }
    let mut extra_named: Vec<(String, Value)> = Vec::new();
    for (n, v) in named {
        let norm = normalize(&n);
        match params.list.iter().position(|p| normalize(p.name) == norm) {
            Some(i) => {
                if out[i].is_some() {
                    return Err(Error::syntax(format!(
                        "Argument \"{}\" is defined twice for {kind} \"{name}\".",
                        params.list[i].name
                    )));
                }
                out[i] = Some(v);
            }
            None if params.variadic => extra_named.push((n, v)),
            None => {
                let names: Vec<&str> = params.list.iter().map(|p| p.name).collect();
                return Err(Error::syntax(format!(
                    "Unknown argument \"{n}\" for {kind} \"{name}({})\".",
                    names.join(", ")
                )));
            }
        }
    }
    let mut result = Vec::with_capacity(n_params + 1);
    for (i, slot) in out.into_iter().enumerate() {
        match slot {
            Some(v) => result.push(v),
            None => match &params.list[i].default {
                Some(d) => result.push(d.clone()),
                None => {
                    return Err(Error::syntax(format!(
                        "Value for argument \"{}\" is required for {kind} \"{name}\".",
                        params.list[i].name
                    )));
                }
            },
        }
    }
    if params.variadic {
        let mut arr = Array::from_list(extra);
        for (n, v) in extra_named {
            arr.insert(Key::from_str_normalized(&n), v);
        }
        result.push(Value::array(arr));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> Params {
        Params::new().req("value").opt("by", 2)
    }

    #[test]
    fn binds_positional_defaults_and_named() {
        let r = bind(&params(), Some(Value::Int(1)), vec![], "filter", "f");
        assert_eq!(r.unwrap_or_default(), vec![Value::Int(1), Value::Int(2)]);
        let r = bind(
            &params(),
            Some(Value::Int(1)),
            vec![Arg::Named("by".into(), Value::Int(5))],
            "filter",
            "f",
        );
        assert_eq!(r.unwrap_or_default(), vec![Value::Int(1), Value::Int(5)]);
        let r = bind(
            &params(),
            Some(Value::Int(1)),
            vec![Arg::Pos(Value::Int(9)), Arg::Pos(Value::Int(8))],
            "filter",
            "f",
        );
        assert_eq!(r.unwrap_or_default().len(), 2);
    }

    #[test]
    fn reports_errors() {
        let e = |r: Result<Vec<Value>, Error>| r.err().map(|e| e.raw_message().to_owned());
        assert_eq!(
            e(bind(&params(), None, vec![], "filter", "f")).as_deref(),
            Some("Value for argument \"value\" is required for filter \"f\".")
        );
        assert_eq!(
            e(bind(
                &params(),
                Some(Value::Null),
                vec![Arg::Named("x".into(), Value::Null)],
                "filter",
                "f"
            ))
            .as_deref(),
            Some("Unknown argument \"x\" for filter \"f(value, by)\".")
        );
        assert_eq!(
            e(bind(
                &params(),
                Some(Value::Null),
                vec![Arg::Pos(Value::Null), Arg::Named("by".into(), Value::Null)],
                "filter",
                "f"
            ))
            .as_deref(),
            Some("Argument \"by\" is defined twice for filter \"f\".")
        );
        assert_eq!(
            e(bind(
                &params(),
                Some(Value::Null),
                vec![Arg::Named("by".into(), Value::Null), Arg::Pos(Value::Null)],
                "filter",
                "f"
            ))
            .as_deref(),
            Some("Positional arguments cannot be used after named arguments for filter \"f\".")
        );
    }

    #[test]
    fn variadic_collects_extras() {
        let p = Params::new().req("v").variadic();
        let r = bind(
            &p,
            Some(Value::Null),
            vec![
                Arg::Pos(Value::Int(1)),
                Arg::Named("k".into(), Value::Int(2)),
            ],
            "function",
            "f",
        )
        .unwrap_or_default();
        assert_eq!(r.len(), 2);
        assert_eq!(r[1].as_array().map(|a| a.len()), Some(2));
    }
}
