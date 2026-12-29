//! Host objects: attribute access, `ArrayAccess`, `Countable`, iteration and `__toString`
//! through the `Object` trait, with the exact error messages of `CoreExtension::getAttribute()`.

use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use twig_rs::env::EnvironmentOptions;
use twig_rs::loader::ArrayLoader;
use twig_rs::value::Access;
use twig_rs::value::Policy;
use twig_rs::{Array, Environment, Error, Object, Value};

#[derive(Debug)]
struct Person;

impl Object for Person {
    fn type_name(&self) -> &str {
        "App\\Person"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn property(&self, name: &str) -> Option<Value> {
        (name == "name").then(|| Value::str("Ann"))
    }
    fn has_method(&self, name: &str) -> bool {
        matches!(
            name.to_ascii_lowercase().as_str(),
            "getage" | "isactive" | "hasroles" | "add" | "boom" | "nothing"
        )
    }
    fn call_method(&self, name: &str, args: &[Value]) -> Option<Result<Value, Error>> {
        Some(match name.to_ascii_lowercase().as_str() {
            "getage" => Ok(Value::Int(30)),
            "isactive" => Ok(Value::Bool(true)),
            "hasroles" => Ok(Value::Bool(false)),
            "add" => Ok(Value::Int(
                args.iter()
                    .map(|a| if let Value::Int(i) = a { *i } else { 0 })
                    .sum(),
            )),
            "nothing" => Ok(Value::Null),
            "boom" => Err(Error::runtime("boom")),
            _ => return None,
        })
    }
}

/// Counts reads of the property `v`, calls of `getW()` and calls of `count()`.
#[derive(Debug, Default)]
struct Reads {
    property: AtomicUsize,
    getter: AtomicUsize,
    count: AtomicUsize,
}

#[derive(Debug)]
struct Counted(Arc<Reads>);

impl Object for Counted {
    fn type_name(&self) -> &str {
        "App\\Counted"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn has_property(&self, name: &str) -> bool {
        name == "v"
    }
    fn property(&self, name: &str) -> Option<Value> {
        (name == "v").then(|| {
            self.0.property.fetch_add(1, Ordering::SeqCst);
            Value::str("v")
        })
    }
    fn has_method(&self, name: &str) -> bool {
        name.eq_ignore_ascii_case("getW")
    }
    fn call_method(&self, name: &str, _: &[Value]) -> Option<Result<Value, Error>> {
        name.eq_ignore_ascii_case("getW").then(|| {
            self.0.getter.fetch_add(1, Ordering::SeqCst);
            Ok(Value::str("w"))
        })
    }
    fn iterate(&self) -> Option<Vec<(Value, Value)>> {
        Some(vec![(Value::Int(0), Value::Int(1))])
    }
    fn count(&self) -> Option<usize> {
        self.0.count.fetch_add(1, Ordering::SeqCst);
        Some(1)
    }
}

#[test]
fn coalesce_reads_once_and_defined_only_probes() {
    for (template, expected, property, getter) in [
        ("{{ o.v ?? 'd' }}", "v", 1, 0),
        ("{{ o.w ?? 'd' }}", "w", 0, 1),
        (
            "{{ o.v is defined ? 'y' : 'n' }}{{ o.w is defined ? 'y' : 'n' }}",
            "yy",
            0,
            0,
        ),
        ("{{ o.nope ?? 'd' }}", "d", 0, 0),
    ] {
        let reads = Arc::new(Reads::default());
        assert_eq!(render_counted(template, &reads), expected, "{template}");
        assert_eq!(
            reads.property.load(Ordering::SeqCst),
            property,
            "{template}"
        );
        assert_eq!(reads.getter.load(Ordering::SeqCst), getter, "{template}");
    }
}

#[test]
fn a_loop_counts_the_sequence_only_for_the_loop_variable() {
    for (template, counts) in [
        ("{% for i in o %}{{ i }}{% endfor %}", 0),
        ("{% for i in o %}{{ loop.length }}{% endfor %}", 1),
    ] {
        let reads = Arc::new(Reads::default());
        assert_eq!(render_counted(template, &reads), "1", "{template}");
        assert_eq!(reads.count.load(Ordering::SeqCst), counts, "{template}");
    }
}

fn render_counted(template: &str, reads: &Arc<Reads>) -> String {
    let mut env = Environment::new();
    let loader = ArrayLoader::new();
    loader.set_template("index", template);
    env.set_loader(loader);
    let mut data = Array::new();
    data.insert_str("o", Value::Object(Arc::new(Counted(reads.clone()))));
    env.render("index", &data).unwrap()
}

#[derive(Debug)]
struct Bag(Array);

impl Object for Bag {
    fn type_name(&self) -> &str {
        "App\\Bag"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn offset(&self, key: &Value) -> Option<Option<Value>> {
        Some(twig_rs::Key::from_value(key).and_then(|k| self.0.get(&k).cloned()))
    }
    fn iterate(&self) -> Option<Vec<(Value, Value)>> {
        Some(
            self.0
                .iter()
                .map(|(k, v)| (k.to_value(), v.clone()))
                .collect(),
        )
    }
    fn count(&self) -> Option<usize> {
        Some(self.0.len())
    }
}

#[derive(Debug)]
struct Label(&'static str);

impl Object for Label {
    fn type_name(&self) -> &str {
        "App\\Label"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn to_php_string(&self) -> Option<Result<String, Error>> {
        Some(Ok(self.0.to_owned()))
    }
}

fn run(src: &str, strict: bool) -> String {
    let mut env = Environment::with_options(EnvironmentOptions {
        strict_variables: strict,
        ..EnvironmentOptions::default()
    });
    let l = ArrayLoader::new();
    l.set_template("t", src);
    env.set_loader(l);
    let mut bag = Array::new();
    bag.insert_str("k", Value::str("v"));
    bag.push(Value::Int(7));
    let mut ctx = Array::new();
    ctx.insert_str("p", Value::Object(Arc::new(Person)));
    ctx.insert_str("bag", Value::Object(Arc::new(Bag(bag))));
    ctx.insert_str("empty_bag", Value::Object(Arc::new(Bag(Array::new()))));
    ctx.insert_str("label", Value::Object(Arc::new(Label("L<b>"))));
    match env.render("t", &ctx) {
        Ok(s) => s,
        Err(e) => format!("ERR {e}"),
    }
}

fn ok(src: &str) -> String {
    run(src, true)
}

#[test]
fn properties_and_methods() {
    assert_eq!(
        ok(
            "{{ p.name }}|{{ p.age }}|{{ p.active }}|{{ p.roles }}|{{ p.add(1, 2) }}|{{ p.getAge() }}|{{ p.nothing }}"
        ),
        "Ann|30|1||3|30|"
    );
    assert_eq!(
        ok(
            "{{ p.name is defined ? 'y' : 'n' }}|{{ p.zip is defined ? 'y' : 'n' }}|{{ p.age is defined ? 'y' : 'n' }}"
        ),
        "y|n|y"
    );
    assert_eq!(
        ok("{{ attribute(p, 'age') }}|{{ attribute(p, 'add', [2, 3]) }}"),
        "30|5"
    );
    assert_eq!(
        ok("{{ p.zip ?? 'none' }}|{{ p.zip|default('d') }}"),
        "none|d"
    );
    assert_eq!(run("{{ p.zip }}|{{ p.nothing }}", false), "|");
}

#[test]
fn errors_name_the_class() {
    assert!(ok("{{ p.zip }}").starts_with(
        "ERR Neither the property \"zip\" nor one of the methods \"zip()\", \"getzip()\", \"iszip()\", \"haszip()\" or \"__call()\" exist and have public access in class \"App\\Person\" in \"t\" at line 1"
    ));
    assert!(ok("{{ p.boom }}").starts_with("ERR boom"));
    assert!(ok("{{ p['name'] }}").contains("Impossible to access a key \"name\" on an object of class \"App\\Person\" that does not implement ArrayAccess interface"));
    assert!(ok("{{ bag.nope }}").starts_with("ERR Neither the property \"nope\""));
    assert!(
        ok("{{ bag['zz'] }}")
            .contains("Key \"zz\" does not exist in ArrayAccess-able object of class \"App\\Bag\"")
    );
}

#[test]
fn array_access_countable_and_iteration() {
    assert_eq!(
        ok("{{ bag['k'] }}|{{ bag[0] }}|{{ bag|length }}|{{ empty_bag|length }}"),
        "v|7|2|0"
    );
    assert_eq!(
        ok("{% for k, v in bag %}{{ k }}={{ v }};{% endfor %}"),
        "k=v;0=7;"
    );
    assert_eq!(
        ok(
            "{{ bag is iterable ? 'i' : 'n' }}|{{ bag is empty ? 'e' : 'n' }}|{{ empty_bag is empty ? 'e' : 'n' }}|{{ bag is mapping ? 'm' : 'n' }}"
        ),
        "i|n|e|m"
    );
    assert_eq!(
        ok(
            "{{ bag|keys|join(',') }}|{{ bag|join(',') }}|{{ bag|merge({z: 1})|length }}|{{ bag|first }}|{{ bag|last }}"
        ),
        "k,0|v,7|3|v|7"
    );
    assert_eq!(
        ok(
            "{{ bag|reverse|join(',') }}|{{ bag|slice(1)|join(',') }}|{{ bag|sort|length }}|{{ bag|map(v => v ~ '!')|join(',') }}"
        ),
        "7,v|7|2|v!,7!"
    );
    assert_eq!(
        ok(
            "{{ bag is sequence ? 's' : 'n' }}|{{ (bag has some v => v == 7) ? 'y' : 'n' }}|{{ bag|filter(v => v == 7)|length }}|{{ bag|batch(1)|length }}"
        ),
        "n|y|1|2"
    );
    assert_eq!(
        ok("{{ ['a', 'b']|map(v => bag[0]) |join }}|{{ bag|column('k')|length }}"),
        "77|0"
    );
}

#[test]
fn to_string_and_escaping() {
    assert_eq!(
        ok(
            "{{ label }}|{{ label|raw }}|{{ label|upper }}|{{ label|length }}|{{ label ~ '!' }}|{{ 'L<b>' == label ? 'eq' : 'ne' }}"
        ),
        "L&lt;b&gt;|L<b>|L&lt;B&gt;|4|L&lt;b&gt;!|eq"
    );
    assert!(ok("{{ p }}").contains("Object of class App\\Person could not be converted to string"));
    assert_eq!(
        ok("{{ label|default('x') }}|{{ label is empty ? 'e' : 'n' }}|{{ label|e }}"),
        "L&lt;b&gt;|n|L&lt;b&gt;"
    );
}

#[test]
fn type_names() {
    assert!(
        ok("{{ p.name.x }}")
            .contains("Impossible to access an attribute (\"x\") on a string variable (\"Ann\")")
    );
    assert!(ok("{{ p.add.x }}").starts_with("ERR"));
    assert!(ok("{{ 1.5.x }}").contains("on a float variable (\"1.5\")"));
    assert!(ok("{{ true.x }}").contains("on a bool variable (\"1\")"));
}

struct Deny;

impl Policy for Deny {
    fn check_method_allowed(&self, _o: &dyn Object, m: &str) -> Result<(), Error> {
        if m.eq_ignore_ascii_case("getage") || m == "boom" {
            Err(Error::security(format!(
                "Calling \"{m}\" method is not allowed."
            )))
        } else {
            Ok(())
        }
    }
    fn check_property_allowed(&self, _o: &dyn Object, p: &str) -> Result<(), Error> {
        Err(Error::security(format!(
            "Reading \"{p}\" property is not allowed."
        )))
    }
    fn check_to_string_allowed(&self, _o: &dyn Object) -> Result<(), Error> {
        Err(Error::security("__toString is not allowed."))
    }
}

#[test]
fn access_consults_the_policy() {
    let open = Access::open();
    let p = Person;
    assert!(!open.is_sandboxed());
    assert_eq!(
        open.property(&p, "name").ok().flatten(),
        Some(Value::str("Ann"))
    );
    assert_eq!(open.property(&p, "nope").ok().flatten(), None);
    assert!(open.has_method(&p, "GETAGE"));
    assert_eq!(
        open.call_method(&p, "getAge", &[]).ok().flatten(),
        Some(Value::Int(30))
    );
    assert_eq!(open.call_method(&p, "missing", &[]).ok().flatten(), None);
    assert!(open.call_method(&p, "boom", &[]).is_err());
    assert!(open.object_to_string(&p).is_err());
    assert_eq!(
        open.object_to_string(&Label("x")).ok().as_deref(),
        Some("x")
    );
    assert_eq!(open.count(&Bag(Array::new())), Some(0));
    assert_eq!(open.count(&p), None);
    assert_eq!(open.iterate(&p), None);
    assert!(open.offset(&p, &Value::Int(0)).is_none());

    let deny = Deny;
    let sandboxed = Access::with_policy(&deny);
    assert!(sandboxed.is_sandboxed());
    assert!(sandboxed.property(&p, "name").is_err());
    assert!(sandboxed.property(&p, "absent").is_err());
    assert!(sandboxed.call_method(&p, "getAge", &[]).is_err());
    assert!(sandboxed.call_method(&p, "isActive", &[]).is_ok());
    assert!(sandboxed.object_to_string(&Label("x")).is_err());
}

#[test]
fn object_defaults() {
    #[derive(Debug)]
    struct Bare;
    impl Object for Bare {
        fn type_name(&self) -> &str {
            "Bare"
        }
        fn as_any(&self) -> &dyn Any {
            self
        }
    }
    let b = Bare;
    assert!(!b.has_property("x") && b.property("x").is_none());
    assert!(
        b.offset(&Value::Null).is_none() && !b.has_method("m") && b.call_method("m", &[]).is_none()
    );
    assert!(b.to_php_string().is_none() && b.iterate().is_none() && b.count().is_none());
    assert!(b.as_any().downcast_ref::<Bare>().is_some());
}
