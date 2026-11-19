//! Host objects that stand in for the PHP classes fixtures instantiate.

use serde_json::Value as Json;
use std::any::Any;
use twig_rs::{Array, Key, Object, Value};

/// `ArrayObject`, `ArrayIterator` and `stdClass` stand-ins.
#[derive(Debug)]
pub struct PhpObject {
    class: String,
    items: Array,
    collection: bool,
}

impl PhpObject {
    /// An `ArrayAccess` + `Countable` + `Traversable` collection.
    pub fn collection(class: &str, items: Array) -> Self {
        PhpObject {
            class: class.to_owned(),
            items,
            collection: true,
        }
    }

    /// An object with no members.
    pub fn plain(class: &str) -> Self {
        PhpObject {
            class: class.to_owned(),
            items: Array::new(),
            collection: false,
        }
    }
}

impl Object for PhpObject {
    fn type_name(&self) -> &str {
        &self.class
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn offset(&self, key: &Value) -> Option<Option<Value>> {
        if !self.collection {
            return None;
        }
        Some(Key::from_value(key).and_then(|k| self.items.get(&k).cloned()))
    }

    fn iterate(&self) -> Option<Vec<(Value, Value)>> {
        self.collection.then(|| {
            self.items
                .iter()
                .map(|(k, v)| (k.to_value(), v.clone()))
                .collect()
        })
    }

    fn count(&self) -> Option<usize> {
        self.collection.then(|| self.items.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collection_behaves_like_array_object() {
        let o = PhpObject::collection("ArrayObject", Array::from_list([Value::Int(7)]));
        assert_eq!(o.count(), Some(1));
        assert_eq!(o.offset(&Value::Int(0)), Some(Some(Value::Int(7))));
        assert_eq!(o.offset(&Value::Int(1)), Some(None));
        assert_eq!(o.iterate().map(|v| v.len()), Some(1));
        let plain = PhpObject::plain("stdClass");
        assert!(plain.offset(&Value::Int(0)).is_none() && plain.count().is_none());
        assert_eq!(plain.type_name(), "stdClass");
    }
}

/// A structural snapshot of a PHP object exported by the oracle: public properties, iteration,
/// count, string value and the results of zero-argument getters.
#[derive(Debug)]
pub struct Snapshot {
    class: String,
    parents: Vec<String>,
    props: Vec<(String, Value)>,
    items: Option<Vec<(Value, Value)>>,
    count: Option<usize>,
    string: Option<String>,
    getters: Vec<(String, Value)>,
}

impl Snapshot {
    pub fn from_json(class: &str, j: &Json) -> Result<Self, String> {
        let map = |key: &str| -> Result<Vec<(String, Value)>, String> {
            j.get(key)
                .and_then(Json::as_object)
                .into_iter()
                .flatten()
                .map(|(k, v)| Ok((k.clone(), super::export::decode(v)?)))
                .collect()
        };
        Ok(Snapshot {
            class: class.to_owned(),
            parents: j
                .get("parents")
                .and_then(Json::as_array)
                .into_iter()
                .flatten()
                .filter_map(|p| p.as_str().map(str::to_owned))
                .collect(),
            props: map("props")?,
            items: match j.get("items") {
                Some(items) => Some(super::export::decode_pairs(items)?),
                None => None,
            },
            count: j.get("count").and_then(Json::as_u64).map(|c| c as usize),
            string: j.get("string").and_then(Json::as_str).map(str::to_owned),
            getters: map("getters")?,
        })
    }

    fn array_access(&self) -> bool {
        self.parents.iter().any(|p| p == "ArrayAccess")
    }
}

impl Object for Snapshot {
    fn type_name(&self) -> &str {
        &self.class
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn parent_types(&self) -> Vec<String> {
        self.parents.clone()
    }

    fn property(&self, name: &str) -> Option<Value> {
        self.props
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
    }

    fn has_method(&self, name: &str) -> bool {
        self.getters
            .iter()
            .any(|(k, _)| k.eq_ignore_ascii_case(name))
    }

    fn call_method(&self, name: &str, _args: &[Value]) -> Option<Result<Value, twig_rs::Error>> {
        self.getters
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| Ok(v.clone()))
    }

    fn offset(&self, key: &Value) -> Option<Option<Value>> {
        if !self.array_access() {
            return None;
        }
        let items = self.items.as_ref()?;
        Some(
            items
                .iter()
                .find(|(k, _)| twig_rs::value::php::strict_eq(k, key))
                .map(|(_, v)| v.clone()),
        )
    }

    fn to_php_string(&self) -> Option<Result<String, twig_rs::Error>> {
        self.string.clone().map(Ok)
    }

    fn iterate(&self) -> Option<Vec<(Value, Value)>> {
        self.items.clone()
    }

    fn count(&self) -> Option<usize> {
        self.count
    }
}

#[cfg(test)]
mod snapshot_tests {
    use super::*;

    #[test]
    fn exposes_everything_the_oracle_recorded() {
        let j: Json = serde_json::from_str(r#"{"$object":"Foo","parents":["ArrayAccess","Countable"],
            "props":{"name":"attr"},"items":[["a",1]],"count":3,"string":"str","getters":{"getX":"gx"}}"#).expect("json");
        let s = Snapshot::from_json("Foo", &j).expect("snapshot");
        assert_eq!(s.type_name(), "Foo");
        assert_eq!(s.parent_types(), ["ArrayAccess", "Countable"]);
        assert_eq!(s.property("name"), Some(Value::str("attr")));
        assert_eq!(s.property("other"), None);
        assert!(s.has_method("getx") && !s.has_method("getY"));
        assert_eq!(
            s.call_method("getX", &[]).and_then(Result::ok),
            Some(Value::str("gx"))
        );
        assert!(s.call_method("getY", &[]).is_none());
        assert_eq!(s.offset(&Value::str("a")), Some(Some(Value::Int(1))));
        assert_eq!(s.offset(&Value::str("b")), Some(None));
        assert_eq!(
            s.to_php_string().and_then(Result::ok).as_deref(),
            Some("str")
        );
        assert_eq!(s.iterate().map(|v| v.len()), Some(1));
        assert_eq!(s.count(), Some(3));
        let bare: Json = serde_json::from_str(r#"{"$object":"Bar"}"#).expect("json");
        let b = Snapshot::from_json("Bar", &bare).expect("snapshot");
        assert!(b.offset(&Value::Int(0)).is_none() && b.iterate().is_none() && b.count().is_none());
        assert!(b.to_php_string().is_none());
        let bad: Json = serde_json::from_str(r#"{"props":{"x":[1]}}"#).expect("json");
        assert!(Snapshot::from_json("Bad", &bad).is_err());
    }
}
