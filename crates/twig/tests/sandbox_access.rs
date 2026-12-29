//! Regression tests verifying sandbox policy checks run before host object access
//! (properties, ArrayAccess offsets, `__toString`, and `__invoke`).

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use twig_rs::env::{Autoescape, EnvironmentOptions};
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, Error, Object, Sandbox, SecurityPolicy, Value};

fn strict() -> SecurityPolicy {
    SecurityPolicy::new().with_strict(true)
}

fn ctx(pairs: &[(&str, Value)]) -> Array {
    let mut a = Array::new();
    for (k, v) in pairs {
        a.insert(twig_rs::Key::from(*k), v.clone());
    }
    a
}

#[derive(Debug, Default)]
struct SpyCounts {
    properties: AtomicUsize,
    offsets: AtomicUsize,
    strings: AtomicUsize,
    invokes: AtomicUsize,
}

#[derive(Debug)]
struct SecuritySpy(Arc<SpyCounts>);

impl Object for SecuritySpy {
    fn type_name(&self) -> &str {
        "SecuritySpy"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn property(&self, name: &str) -> Option<Value> {
        if name == "secret" {
            self.0.properties.fetch_add(1, Ordering::SeqCst);
            Some(Value::str("secret"))
        } else {
            None
        }
    }

    fn offset(&self, key: &Value) -> Option<Option<Value>> {
        self.0.offsets.fetch_add(1, Ordering::SeqCst);
        Some(matches!(key, Value::Str(s) if &**s == "k").then(|| Value::str("secret")))
    }

    fn to_php_string(&self) -> Option<Result<String, Error>> {
        self.0.strings.fetch_add(1, Ordering::SeqCst);
        Some(Ok("<spy>".to_owned()))
    }

    fn invoke(&self, _args: &[Value]) -> Option<Result<Value, Error>> {
        self.0.invokes.fetch_add(1, Ordering::SeqCst);
        Some(Ok(Value::str("invoked")))
    }
}

fn spy_value() -> (Value, Arc<SpyCounts>) {
    let counts = Arc::new(SpyCounts::default());
    (
        Value::Object(Arc::new(SecuritySpy(Arc::clone(&counts)))),
        counts,
    )
}

fn render_sandboxed(
    template: &str,
    data: &Array,
    policy: SecurityPolicy,
    autoescape: Autoescape,
) -> Result<String, Error> {
    let mut environment = Environment::with_options(EnvironmentOptions {
        autoescape,
        ..EnvironmentOptions::default()
    });
    let loader = ArrayLoader::new();
    loader.set_template("index", template);
    environment.set_loader(loader);
    Sandbox::new(environment, policy)
        .unwrap()
        .render("index", data)
}

#[test]
fn property_getters_are_authorized_before_access_and_called_once() {
    let (object, counts) = spy_value();
    let data = ctx(&[("obj", object)]);
    assert!(render_sandboxed("{{ obj.secret }}", &data, strict(), Autoescape::Off).is_err());
    assert_eq!(counts.properties.load(Ordering::SeqCst), 0);

    let (object, counts) = spy_value();
    let data = ctx(&[("obj", object)]);
    let policy = strict().with_filters(&["column", "join"]);
    assert!(
        render_sandboxed(
            "{{ [obj]|column('secret')|join }}",
            &data,
            policy,
            Autoescape::Off,
        )
        .is_err()
    );
    assert_eq!(counts.properties.load(Ordering::SeqCst), 0);

    let (object, counts) = spy_value();
    let data = ctx(&[("obj", object)]);
    let policy = strict().with_properties("SecuritySpy", &["secret"]);
    assert_eq!(
        render_sandboxed("{{ obj.secret }}", &data, policy, Autoescape::Off).unwrap(),
        "secret"
    );
    assert_eq!(counts.properties.load(Ordering::SeqCst), 1);

    let (object, counts) = spy_value();
    let data = ctx(&[("obj", object)]);
    let policy = strict()
        .with_properties("SecuritySpy", &["secret"])
        .with_filters(&["column", "join"]);
    assert_eq!(
        render_sandboxed(
            "{{ [obj]|column('secret')|join }}",
            &data,
            policy,
            Autoescape::Off,
        )
        .unwrap(),
        "secret"
    );
    assert_eq!(counts.properties.load(Ordering::SeqCst), 1);
}

#[test]
fn denied_array_access_never_probes_an_offset() {
    let (object, counts) = spy_value();
    let data = ctx(&[("obj", object)]);
    assert!(render_sandboxed("{{ obj['k'] }}", &data, strict(), Autoescape::Off).is_err());
    assert_eq!(counts.offsets.load(Ordering::SeqCst), 0);
}

#[test]
fn string_conversion_is_authorized_before_running_once() {
    for template in ["{{ obj }}", "{{ obj|escape }}"] {
        let (object, counts) = spy_value();
        let data = ctx(&[("obj", object)]);
        let policy = strict().with_filters(&["escape"]);
        let autoescape = if template == "{{ obj }}" {
            Autoescape::Strategy("html".to_owned())
        } else {
            Autoescape::Off
        };
        assert!(render_sandboxed(template, &data, policy, autoescape.clone()).is_err());
        assert_eq!(counts.strings.load(Ordering::SeqCst), 0, "{template}");

        let (object, counts) = spy_value();
        let data = ctx(&[("obj", object)]);
        let policy = strict()
            .with_methods("SecuritySpy", &["__toString"])
            .with_filters(&["escape"]);
        let expected = "&lt;spy&gt;";
        assert_eq!(
            render_sandboxed(template, &data, policy, autoescape).unwrap(),
            expected,
            "{template}"
        );
        assert_eq!(counts.strings.load(Ordering::SeqCst), 1, "{template}");
    }
}

#[test]
fn host_invocation_checks_the_method_allowlist_before_calling() {
    let (object, counts) = spy_value();
    let Value::Object(object_ref) = &object else {
        panic!("spy value must contain an object");
    };
    let policy = strict();
    let access = twig_rs::value::Access::with_policy(&policy);
    assert!(access.invoke(&**object_ref, &[]).is_err());
    assert_eq!(counts.invokes.load(Ordering::SeqCst), 0);

    let (object, counts) = spy_value();
    let Value::Object(object_ref) = &object else {
        panic!("spy value must contain an object");
    };
    let policy = strict().with_methods("SecuritySpy", &["__invoke"]);
    let access = twig_rs::value::Access::with_policy(&policy);
    assert!(matches!(
        access.invoke(&**object_ref, &[]),
        Ok(Some(Value::Str(s))) if &*s == "invoked"
    ));
    assert_eq!(counts.invokes.load(Ordering::SeqCst), 1);
}

#[test]
fn host_invocation_via_filter_is_gated_by_sandbox_policy() {
    let (object, counts) = spy_value();
    let data = ctx(&[("obj", object)]);
    let policy = strict().with_filters(&["map", "join"]);
    assert!(render_sandboxed("{{ [1]|map(obj)|join }}", &data, policy, Autoescape::Off).is_err());
    assert_eq!(counts.invokes.load(Ordering::SeqCst), 0);

    let (object, counts) = spy_value();
    let data = ctx(&[("obj", object)]);
    let policy = strict()
        .with_filters(&["map", "join"])
        .with_methods("SecuritySpy", &["__invoke"]);
    assert_eq!(
        render_sandboxed("{{ [1]|map(obj)|join }}", &data, policy, Autoescape::Off).unwrap(),
        "invoked"
    );
    assert_eq!(counts.invokes.load(Ordering::SeqCst), 1);
}

#[test]
fn an_array_union_does_not_bypass_the_to_string_policy() {
    for template in [
        "{{ ([obj] + [])|join }}",
        "{{ ([] + [obj])|join(',') }}",
        "{% set a = {k: obj} + {} %}{{ a.k }}",
    ] {
        let (object, counts) = spy_value();
        let data = ctx(&[("obj", object)]);
        let policy = strict().with_tags(&["set"]).with_filters(&["join"]);
        let error = render_sandboxed(template, &data, policy, Autoescape::Off).unwrap_err();
        assert_eq!(
            error.php_class(),
            "Twig\\Sandbox\\SecurityNotAllowedMethodError",
            "{template}"
        );
        assert_eq!(counts.strings.load(Ordering::SeqCst), 0, "{template}");
    }
}
