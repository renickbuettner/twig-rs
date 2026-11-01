//! The ordered array shared by sequences and mappings (PHP `array`).

use super::{Key, Value};
use indexmap::IndexMap;

/// An insertion-ordered map with PHP key normalisation and a next-index counter.
#[derive(Debug, Clone, Default)]
pub struct Array {
    map: IndexMap<Key, Value>,
    next_index: i64,
    /// Nesting of arrays below this one (0 for an array without array elements).
    depth: u32,
}

impl Array {
    /// An empty array.
    pub fn new() -> Self {
        Self::default()
    }

    /// A list with keys `0..n`.
    pub fn from_list(items: impl IntoIterator<Item = Value>) -> Self {
        let mut a = Array::new();
        for v in items {
            a.push(v);
        }
        a
    }

    /// The number of elements.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Whether the array has no elements.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// The value at `key`.
    pub fn get(&self, key: &Key) -> Option<&Value> {
        self.map.get(key)
    }

    /// Looks up a string key with PHP normalisation.
    pub fn get_str(&self, key: &str) -> Option<&Value> {
        self.map.get(&Key::from_str_normalized(key))
    }

    /// Whether `key` exists (also when the value is `null`).
    pub fn contains_key(&self, key: &Key) -> bool {
        self.map.contains_key(key)
    }

    /// Sets `key`; an existing key keeps its position.
    pub fn insert(&mut self, key: Key, value: Value) {
        if let Key::Int(i) = key
            && i >= self.next_index
        {
            self.next_index = i.saturating_add(1);
        }
        if let Value::Array(inner) = &value {
            self.depth = self.depth.max(inner.depth.saturating_add(1));
        }
        self.map.insert(key, value);
    }

    /// How deeply arrays are nested inside this one. It only grows (removals keep it), which is
    /// all the nesting limit needs.
    pub fn depth(&self) -> usize {
        self.depth as usize
    }

    /// `$array[] = $value`.
    pub fn push(&mut self, value: Value) {
        self.insert(Key::Int(self.next_index), value);
    }

    /// Sets a string key, normalising numeric strings to integers like PHP.
    pub fn insert_str(&mut self, key: &str, value: Value) {
        self.insert(Key::from_str_normalized(key), value);
    }

    /// `unset($array[$key])`; the next-index counter is kept, as in PHP.
    pub fn remove(&mut self, key: &Key) -> Option<Value> {
        self.map.shift_remove(key)
    }

    /// Iterates in insertion order.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (&Key, &Value)> {
        self.map.iter()
    }

    /// The keys in order.
    pub fn keys(&self) -> impl Iterator<Item = &Key> {
        self.map.keys()
    }

    /// The values in order.
    pub fn values(&self) -> impl Iterator<Item = &Value> {
        self.map.values()
    }

    /// The `i`-th entry in insertion order.
    pub fn get_index(&self, i: usize) -> Option<(&Key, &Value)> {
        self.map.get_index(i)
    }

    /// `array_is_list()`: keys are `0..n` in order.
    pub fn is_list(&self) -> bool {
        self.map
            .keys()
            .enumerate()
            .all(|(i, k)| matches!(k, Key::Int(n) if *n == i as i64))
    }

    /// Replaces the contents with the re-indexed values (`array_values`).
    pub fn into_values(self) -> Array {
        Array::from_list(self.map.into_values())
    }

    /// The entries, consuming the array.
    pub fn into_pairs(self) -> Vec<(Key, Value)> {
        self.map.into_iter().collect()
    }

    /// The first entry.
    pub fn first(&self) -> Option<(&Key, &Value)> {
        self.map.first()
    }

    /// The last entry.
    pub fn last(&self) -> Option<(&Key, &Value)> {
        self.map.last()
    }
}

impl FromIterator<(Key, Value)> for Array {
    fn from_iter<T: IntoIterator<Item = (Key, Value)>>(iter: T) -> Self {
        let mut a = Array::new();
        for (k, v) in iter {
            a.insert(k, v);
        }
        a
    }
}

impl FromIterator<Value> for Array {
    fn from_iter<T: IntoIterator<Item = Value>>(iter: T) -> Self {
        Array::from_list(iter)
    }
}

impl PartialEq for Array {
    /// Structural equality with PHP `===` array semantics: same pairs in the same order.
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len()
            && self
                .iter()
                .zip(other.iter())
                .all(|((ka, va), (kb, vb))| ka == kb && va == vb)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_uses_next_index() {
        let mut a = Array::new();
        a.push(Value::Int(1));
        a.insert(Key::Int(5), Value::Int(2));
        a.push(Value::Int(3));
        assert_eq!(a.get(&Key::Int(6)), Some(&Value::Int(3)));
        assert!(!a.is_list());
        a.remove(&Key::Int(6));
        a.push(Value::Int(4));
        assert_eq!(a.get(&Key::Int(7)), Some(&Value::Int(4)));
    }

    #[test]
    fn depth_tracks_nested_arrays() {
        let mut a = Array::new();
        assert_eq!(a.depth(), 0);
        a.push(Value::Int(1));
        assert_eq!(a.depth(), 0);
        let mut b = Array::new();
        b.push(Value::array(a));
        assert_eq!(b.depth(), 1);
        let mut c = Array::new();
        c.insert_str("k", Value::array(b));
        assert_eq!(c.depth(), 2);
    }

    #[test]
    fn string_keys_are_normalised() {
        let mut a = Array::new();
        a.insert_str("1", Value::Int(1));
        a.insert_str("x", Value::Int(2));
        assert_eq!(a.get(&Key::Int(1)), Some(&Value::Int(1)));
        assert_eq!(a.get_str("x"), Some(&Value::Int(2)));
        assert_eq!(a.len(), 2);
        assert!(a.contains_key(&Key::from("x")));
    }

    #[test]
    fn list_detection_and_helpers() {
        let a = Array::from_list([Value::Int(1), Value::Int(2)]);
        assert!(a.is_list());
        assert!(Array::new().is_list());
        assert_eq!(a.first().map(|(k, _)| k.clone()), Some(Key::Int(0)));
        assert_eq!(a.last().map(|(k, _)| k.clone()), Some(Key::Int(1)));
        assert_eq!(a.get_index(1).map(|(_, v)| v.clone()), Some(Value::Int(2)));
        let mut m = Array::new();
        m.insert_str("a", Value::Int(1));
        m.insert_str("b", Value::Int(2));
        assert!(!m.is_list());
        assert!(m.clone().into_values().is_list());
        assert_eq!(m.keys().count(), 2);
        assert_eq!(m.values().count(), 2);
        assert_eq!(m.clone().into_pairs().len(), 2);
        assert_eq!(a, Array::from_iter([Value::Int(1), Value::Int(2)]));
        assert_ne!(a, m);
        let c: Array = [(Key::from("k"), Value::Null)].into_iter().collect();
        assert_eq!(c.len(), 1);
        assert!(!c.is_empty());
    }
}
