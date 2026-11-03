//! The host objects of `expressions/set.test`: a `stdClass` with public properties, a class
//! with only a `getName()` method, and a generator-backed `IteratorAggregate` whose public
//! `yielded` counter shows how far the engine advanced it.

use std::any::Any;
use std::sync::atomic::{AtomicI64, Ordering};
use twig_rs::{Error, Object, Value};

/// `(object) ['name' => ..., 'email' => ...]`.
#[derive(Debug)]
pub struct StdObject(pub Vec<(&'static str, &'static str)>);

impl Object for StdObject {
    fn type_name(&self) -> &str {
        "stdClass"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn property(&self, name: &str) -> Option<Value> {
        self.0
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| Value::str(*v))
    }
}

/// `new class { public function getName() { return 'Fabien'; } }`.
#[derive(Debug)]
pub struct GetNameObject;

impl Object for GetNameObject {
    fn type_name(&self) -> &str {
        "class@anonymous"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn has_method(&self, name: &str) -> bool {
        name.eq_ignore_ascii_case("getName")
    }
    fn call_method(&self, name: &str, _: &[Value]) -> Option<Result<Value, Error>> {
        name.eq_ignore_ascii_case("getName")
            .then(|| Ok(Value::str("Fabien")))
    }
}

/// `getIterator()` is `foreach (...) { ++$this->yielded; yield $key => $value; }`.
#[derive(Debug, Default)]
pub struct CountingGenerator {
    yielded: AtomicI64,
}

const ITEMS: [(i64, &str); 3] = [(5, "Fabien"), (8, "Potencier"), (13, "Ignored")];

impl Object for CountingGenerator {
    fn type_name(&self) -> &str {
        "class@anonymous"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn parent_types(&self) -> Vec<String> {
        vec!["IteratorAggregate".into(), "Traversable".into()]
    }
    fn property(&self, name: &str) -> Option<Value> {
        (name == "yielded").then(|| Value::Int(self.yielded.load(Ordering::SeqCst)))
    }
    fn iterate(&self) -> Option<Vec<(Value, Value)>> {
        self.iterate_lazy().map(Iterator::collect)
    }
    fn iterate_lazy(&self) -> Option<Box<dyn Iterator<Item = (Value, Value)> + '_>> {
        Some(Box::new(ITEMS.iter().map(|(k, v)| {
            self.yielded.fetch_add(1, Ordering::SeqCst);
            (Value::Int(*k), Value::str(*v))
        })))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generator_counts_only_what_is_pulled() {
        let g = CountingGenerator::default();
        let first: Vec<_> = g
            .iterate_lazy()
            .map(|i| i.take(2).collect())
            .unwrap_or_default();
        assert_eq!(first.len(), 2);
        assert_eq!(g.property("yielded"), Some(Value::Int(2)));
        assert_eq!(g.iterate().map(|v| v.len()), Some(3));
        assert_eq!(g.property("yielded"), Some(Value::Int(5)));
        assert!(g.property("nope").is_none());
        assert_eq!(g.type_name(), "class@anonymous");
        assert_eq!(g.parent_types().len(), 2);
        assert!(g.as_any().is::<CountingGenerator>());
        assert!(StdObject(vec![]).as_any().is::<StdObject>());
        assert!(GetNameObject.as_any().is::<GetNameObject>());
    }

    #[test]
    fn std_object_and_get_name_object() {
        let o = StdObject(vec![("name", "x")]);
        assert_eq!(o.property("name"), Some(Value::str("x")));
        assert!(o.property("y").is_none());
        assert_eq!(o.type_name(), "stdClass");
        let g = GetNameObject;
        assert!(g.has_method("GETNAME") && !g.has_method("x"));
        assert!(matches!(g.call_method("getName", &[]), Some(Ok(_))));
        assert!(g.call_method("x", &[]).is_none());
        assert_eq!(g.type_name(), "class@anonymous");
    }
}
