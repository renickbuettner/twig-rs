#![cfg(feature = "serde")]

use serde::ser::{
    SerializeMap, SerializeSeq, SerializeStruct, SerializeStructVariant, SerializeTupleVariant,
};
use serde::{Serialize, Serializer};
use std::collections::BTreeMap;
use twig_rs::loader::ArrayLoader;
use twig_rs::{Array, Environment, ErrorKind, Key, Value};

struct Bytes<'a>(&'a [u8]);

impl Serialize for Bytes<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_bytes(self.0)
    }
}

struct Address {
    city: &'static str,
    postal_code: u32,
}

impl Serialize for Address {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("Address", 2)?;
        state.serialize_field("city", self.city)?;
        state.serialize_field("postal_code", &self.postal_code)?;
        state.end()
    }
}

struct Person {
    name: &'static str,
    age: u32,
    address: Address,
}

impl Serialize for Person {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("Person", 3)?;
        state.serialize_field("name", self.name)?;
        state.serialize_field("age", &self.age)?;
        state.serialize_field("address", &self.address)?;
        state.end()
    }
}

enum Example {
    Unit,
    Newtype(i32),
    Tuple(i32, bool),
    Struct { name: &'static str, count: u32 },
}

impl Serialize for Example {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Unit => serializer.serialize_unit_variant("Example", 0, "Unit"),
            Self::Newtype(value) => {
                serializer.serialize_newtype_variant("Example", 1, "Newtype", value)
            }
            Self::Tuple(first, second) => {
                let mut state = serializer.serialize_tuple_variant("Example", 2, "Tuple", 2)?;
                state.serialize_field(first)?;
                state.serialize_field(second)?;
                state.end()
            }
            Self::Struct { name, count } => {
                let mut state = serializer.serialize_struct_variant("Example", 3, "Struct", 2)?;
                state.serialize_field("name", name)?;
                state.serialize_field("count", count)?;
                state.end()
            }
        }
    }
}

fn map(entries: impl IntoIterator<Item = (Key, Value)>) -> Value {
    let mut result = Array::new();
    for (key, value) in entries {
        result.insert(key, value);
    }
    Value::array(result)
}

fn ser<T: Serialize + ?Sized>(value: &T) -> Value {
    Value::from_serialize(value).unwrap()
}

fn error<T: Serialize + ?Sized>(value: &T) -> String {
    Value::from_serialize(value).unwrap_err().to_string()
}

/// `depth` nested one-element sequences around a unit.
struct Deep(usize);

impl Serialize for Deep {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.0 == 0 {
            return serializer.serialize_unit();
        }
        let mut sequence = serializer.serialize_seq(Some(1))?;
        sequence.serialize_element(&Deep(self.0 - 1))?;
        sequence.end()
    }
}

/// A map with one entry, written through the low-level map protocol.
struct Entry<K, V>(K, V);

impl<K: Serialize, V: Serialize> Serialize for Entry<K, V> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(1))?;
        map.serialize_entry(&self.0, &self.1)?;
        map.end()
    }
}

fn ada() -> Person {
    Person {
        name: "Ada",
        age: 37,
        address: Address {
            city: "London",
            postal_code: 12345,
        },
    }
}

#[test]
fn converts_scalars_and_collections() {
    let ints = |values: &[i64]| Value::list(values.iter().copied().map(Value::Int));
    let key = |name: &str| Key::from(name);
    let cases = [
        (ser(&true), Value::Bool(true)),
        (ser(&-8_i8), Value::Int(-8)),
        (ser(&-12_i16), Value::Int(-12)),
        (ser(&-32_i32), Value::Int(-32)),
        (ser(&8_u8), Value::Int(8)),
        (ser(&16_u16), Value::Int(16)),
        (ser(&32_u32), Value::Int(32)),
        (ser(&64_u64), Value::Int(64)),
        (ser(&-128_i128), Value::Int(-128)),
        (ser(&128_u128), Value::Int(128)),
        (ser(&1.25_f32), Value::Float(1.25)),
        (ser(&2.5_f64), Value::Float(2.5)),
        (ser(&'λ'), Value::str("λ")),
        (ser("text"), Value::str("text")),
        (ser(&None::<i32>), Value::Null),
        (ser(&Some(3_u8)), Value::Int(3)),
        (ser(&()), Value::Null),
        (ser(&Bytes(&[0, 7, 255])), ints(&[0, 7, 255])),
        (ser(&vec![1_u8, 2, 3]), ints(&[1, 2, 3])),
        (
            ser(&(1_u8, "two")),
            Value::list([Value::Int(1), Value::str("two")]),
        ),
        // Integers stay exact up to `i64::MAX` and overflow to floats beyond, like PHP.
        (ser(&i64::MAX), Value::Int(i64::MAX)),
        (
            ser(&(i64::MAX as u64 + 1)),
            Value::Float(9223372036854775808.0),
        ),
        (ser(&i128::MIN), Value::Float(i128::MIN as f64)),
        (ser(&u128::MAX), Value::Float(u128::MAX as f64)),
        // Maps keep insertion order; numeric string keys are normalised like PHP array keys.
        (
            ser(&BTreeMap::from([("first", 1_i32), ("second", 2_i32)])),
            map([
                (key("first"), Value::Int(1)),
                (key("second"), Value::Int(2)),
            ]),
        ),
        (
            ser(&BTreeMap::from([(2_i32, "two"), (9_i32, "nine")])),
            map([
                (Key::Int(2), Value::str("two")),
                (Key::Int(9), Value::str("nine")),
            ]),
        ),
        (
            ser(&Entry("12", "normalized")),
            map([(Key::Int(12), Value::str("normalized"))]),
        ),
        // The four enum variant shapes.
        (ser(&Example::Unit), Value::str("Unit")),
        (
            ser(&Example::Newtype(4)),
            map([(key("Newtype"), Value::Int(4))]),
        ),
        (
            ser(&Example::Tuple(5, true)),
            map([(
                key("Tuple"),
                Value::list([Value::Int(5), Value::Bool(true)]),
            )]),
        ),
        (
            ser(&Example::Struct {
                name: "x",
                count: 6,
            }),
            map([(
                key("Struct"),
                map([
                    (key("name"), Value::str("x")),
                    (key("count"), Value::Int(6)),
                ]),
            )]),
        ),
        (
            ser(&ada()),
            map([
                (key("name"), Value::str("Ada")),
                (key("age"), Value::Int(37)),
                (
                    key("address"),
                    map([
                        (key("city"), Value::str("London")),
                        (key("postal_code"), Value::Int(12345)),
                    ]),
                ),
            ]),
        ),
        // Items of a list reuse the interned field keys of the first one.
        (
            ser(&[ada().address, ada().address]),
            Value::list([(); 2].map(|()| {
                map([
                    (key("city"), Value::str("London")),
                    (key("postal_code"), Value::Int(12345)),
                ])
            })),
        ),
    ];
    for (index, (actual, expected)) in cases.into_iter().enumerate() {
        assert_eq!(actual, expected, "case {index}");
    }
}

#[test]
fn serialized_struct_renders_as_template_context() {
    let context = Array::from_serialize(&ada()).unwrap();
    let mut env = Environment::new();
    env.set_loader(ArrayLoader::with_templates([(
        "person",
        "{{ name }} ({{ age }}) lives in {{ address.city }}",
    )]));
    assert_eq!(
        env.render("person", &context).unwrap(),
        "Ada (37) lives in London"
    );
}

#[test]
fn rejects_excessive_depth_bad_keys_and_scalar_contexts() {
    assert!(Value::from_serialize(&Deep(128)).is_ok());
    for depth in [129, 100_000] {
        assert!(error(&Deep(depth)).contains("nesting depth (128)"));
    }
    assert!(error(&Entry(true, 1)).contains("Map keys must be strings or integers."));

    let scalar_root = Array::from_serialize(&42_u8).unwrap_err();
    assert_eq!(scalar_root.kind(), ErrorKind::Runtime);
    assert!(
        scalar_root
            .to_string()
            .contains("Expected a map or struct for template context.")
    );
}
