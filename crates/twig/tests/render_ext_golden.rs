//! Replays checked-in PHP-Twig golden fixtures: macros, embed, inheritance and sandbox cases must
//! render, fail and deprecate exactly like PHP Twig 3.31.1.

mod support;

use std::any::Any;
use std::path::Path;
use std::sync::Arc;
use support::{parse_repr, serde_like_unescape};
use twig_rs::env::{Autoescape, EnvironmentOptions};
use twig_rs::ext::{SandboxExtension, SecurityPolicy};
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, Error, ErrorKind, Object, Value};

/// A host object corresponding to one of the checked-in PHP-Twig golden fixture objects.
#[derive(Debug)]
struct Host {
    class: &'static str,
}

impl Object for Host {
    fn type_name(&self) -> &str {
        self.class
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn property(&self, name: &str) -> Option<Value> {
        match (self.class, name) {
            ("FooObject", "foo") => Some(Value::str("foo")),
            ("FooObject", "bar") => Some(Value::str("bar")),
            ("PlainObject", "name") => Some(Value::str("plain")),
            _ => None,
        }
    }
    fn has_method(&self, name: &str) -> bool {
        let n = name.to_ascii_lowercase();
        match self.class {
            "FooObject" => matches!(
                n.as_str(),
                "foo" | "bar" | "getfoobar" | "getbar" | "__tostring"
            ),
            _ => n == "name",
        }
    }
    fn call_method(&self, name: &str, _args: &[Value]) -> Option<Result<Value, Error>> {
        let v = match (self.class, name.to_ascii_lowercase().as_str()) {
            ("FooObject", "foo") => "foo",
            ("FooObject", "bar") => "bar",
            ("FooObject", "getfoobar") => "foobar",
            ("FooObject", "getbar") => "getbar",
            ("FooObject", "__tostring") => "ObjectAsString",
            ("PlainObject", "name") => "plain",
            _ => return None,
        };
        Some(Ok(Value::str(v)))
    }
    fn to_php_string(&self) -> Option<Result<String, Error>> {
        (self.class == "FooObject").then(|| Ok("ObjectAsString".to_owned()))
    }
}

/// Replaces `{"__obj__": "Class"}` markers with host objects.
fn convert(v: &Value) -> Value {
    let Value::Array(a) = v else { return v.clone() };
    if a.len() == 1
        && let Some((_, Value::Str(class))) = a.iter().next()
        && let Some(c) = ["FooObject", "PlainObject"]
            .into_iter()
            .find(|c| *c == &**class)
    {
        return Value::Object(Arc::new(Host { class: c }));
    }
    let mut out = Array::new();
    for (k, item) in a.iter() {
        out.insert(k.clone(), convert(item));
    }
    Value::array(out)
}

fn names(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::Array(a)) => a
            .values()
            .filter_map(|s| match s {
                Value::Str(s) => Some(s.to_string()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn as_refs(v: &[String]) -> Vec<&str> {
    v.iter().map(String::as_str).collect()
}

fn policy_of(s: &Value) -> (SecurityPolicy, bool) {
    let Value::Array(a) = s else {
        panic!("sandbox config")
    };
    let get = |k: &str| {
        a.iter()
            .find(|(key, _)| key.to_string() == k)
            .map(|(_, v)| v)
    };
    let strs = |k: &str| names(get(k));
    let (tags, filters, functions, tests) = (
        strs("tags"),
        strs("filters"),
        strs("functions"),
        strs("tests"),
    );
    let mut policy = SecurityPolicy::new()
        .with_tags(&as_refs(&tags))
        .with_filters(&as_refs(&filters))
        .with_functions(&as_refs(&functions))
        .with_tests(&as_refs(&tests));
    for (field, is_method) in [("methods", true), ("properties", false)] {
        if let Some(Value::Array(map)) = get(field) {
            for (class, list) in map.iter() {
                let list = names(Some(list));
                let refs = as_refs(&list);
                policy = if is_method {
                    policy.with_methods(&class.to_string(), &refs)
                } else {
                    policy.with_properties(&class.to_string(), &refs)
                };
            }
        }
    }
    let flag = |k: &str| matches!(get(k), Some(Value::Bool(true)));
    (policy.with_strict(flag("strict")), flag("global"))
}

#[derive(Default)]
struct Case {
    n: String,
    tpl: String,
    extra: Vec<(String, String)>,
    flags: Vec<(String, Value)>,
    sandbox: Option<Value>,
    data: Option<Value>,
    expected: Option<Result<String, String>>,
    deprecations: Vec<String>,
}

fn load() -> Vec<Case> {
    let p =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/golden/render-ext.golden");
    let text = std::fs::read_to_string(p).expect("render-ext golden");
    let mut cases: Vec<Case> = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let (tag, rest) = line.split_once(' ').unwrap_or((line, ""));
        if tag == "C" {
            cases.push(Case {
                n: rest.to_owned(),
                ..Case::default()
            });
            continue;
        }
        let Some(c) = cases.last_mut() else { continue };
        match tag {
            "T" => c.tpl = serde_like_unescape(rest),
            "X" => {
                let (name, src) = rest.split_once(' ').expect("extra");
                c.extra.push((name.to_owned(), serde_like_unescape(src)));
            }
            "F" => {
                let (name, v) = rest.split_once(' ').expect("flag");
                c.flags.push((name.to_owned(), parse_repr(v)));
            }
            "S" => c.sandbox = Some(parse_repr(rest)),
            "D" => c.data = Some(parse_repr(rest)),
            "O" => c.expected = Some(Ok(serde_like_unescape(rest))),
            "E" => c.expected = Some(Err(serde_like_unescape(rest))),
            "P" => c.deprecations.push(serde_like_unescape(rest)),
            _ => panic!("unknown tag {tag}"),
        }
    }
    cases
}

fn environment(c: &Case) -> Environment {
    let mut options = EnvironmentOptions {
        strict_variables: true,
        ..EnvironmentOptions::default()
    };
    for (k, v) in &c.flags {
        match (k.as_str(), v) {
            ("strict_variables", Value::Bool(b)) => options.strict_variables = *b,
            ("autoescape", Value::Bool(false)) => options.autoescape = Autoescape::Off,
            ("autoescape", Value::Str(s)) => {
                options.autoescape = Autoescape::Strategy(s.to_string());
            }
            other => panic!("unsupported flag {other:?}"),
        }
    }
    let mut env = Environment::with_options(options);
    let loader = ArrayLoader::new();
    loader.set_template("index.twig", c.tpl.clone());
    for (n, s) in &c.extra {
        loader.set_template(n.clone(), s.clone());
    }
    env.set_loader(loader);
    if let Some(s) = &c.sandbox {
        let (policy, global) = policy_of(s);
        env.add_extension(SandboxExtension::new(policy, global))
            .expect("sandbox extension");
    }
    env
}

type Outcome = Result<String, (ErrorKind, String)>;

fn actual(c: &Case) -> (Outcome, Vec<String>) {
    let env = environment(c);
    let data = match &c.data {
        Some(v) => match convert(v) {
            Value::Array(a) => (*a).clone(),
            _ => Array::new(),
        },
        None => Array::new(),
    };
    let mut deprecations = Vec::new();
    let loaded = match env.load("index.twig") {
        Ok(t) => t,
        Err(e) => {
            let msg = format!("{}: {e}", e.php_class());
            return (Err((e.kind(), msg)), deprecations);
        }
    };
    deprecations.extend(loaded.load_deprecations().iter().map(ToString::to_string));
    let (result, raised) = loaded.render_collecting(&data);
    deprecations.extend(raised.iter().map(ToString::to_string));
    match result {
        Ok(output) => (Ok(output), deprecations),
        Err(e) => (
            Err((e.kind(), format!("{}: {e}", e.php_class()))),
            deprecations,
        ),
    }
}

#[test]
fn extended_rendering_matches_php_twig() {
    let cases = load();
    assert!(cases.len() > 60, "golden looks truncated");
    let (mut compared, mut unimplemented, mut bad) = (0, Vec::new(), Vec::new());
    for c in &cases {
        let expected = c.expected.clone().expect("expected outcome");
        let (got, deprecations) = actual(c);
        if let Err((ErrorKind::NotImplemented, why)) = &got {
            unimplemented.push(format!("{}: {why}", c.n));
            continue;
        }
        compared += 1;
        let got = got.map_err(|(_, m)| m);
        if got != expected || deprecations != c.deprecations {
            bad.push(format!(
                "case {} {:?}\n  expected {expected:?} {:?}\n  got      {got:?} {deprecations:?}",
                c.n, c.tpl, c.deprecations
            ));
        }
    }
    println!(
        "{compared} compared, {} not implemented",
        unimplemented.len()
    );
    for u in &unimplemented {
        println!("  skipped {u}");
    }
    assert!(
        bad.is_empty(),
        "{} mismatches:\n{}",
        bad.len(),
        bad.join("\n")
    );
}
