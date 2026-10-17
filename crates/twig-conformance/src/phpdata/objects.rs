//! Host objects that stand in for the PHP classes fixtures instantiate.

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
