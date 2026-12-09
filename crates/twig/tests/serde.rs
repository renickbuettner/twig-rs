#![cfg(feature = "serde")]

use serde::ser::{SerializeMap, SerializeStruct, SerializeStructVariant, SerializeTupleVariant};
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

#[test]
fn converts_scalars_options_and_bytes() {
    assert_eq!(Value::from_serialize(&true).unwrap(), Value::Bool(true));
    assert_eq!(Value::from_serialize(&-12_i16).unwrap(), Value::Int(-12));
    assert_eq!(
        Value::from_serialize(&1.25_f32).unwrap(),
        Value::Float(1.25)
    );
    assert_eq!(Value::from_serialize(&'λ').unwrap(), Value::str("λ"));
    assert_eq!(Value::from_serialize(&"text").unwrap(), Value::str("text"));
    assert_eq!(Value::from_serialize(&None::<i32>).unwrap(), Value::Null);
    assert_eq!(Value::from_serialize(&Some(3_u8)).unwrap(), Value::Int(3));
    assert_eq!(Value::from_serialize(&()).unwrap(), Value::Null);
    assert_eq!(
        Value::from_serialize(&Bytes(&[0, 7, 255])).unwrap(),
        Value::list([Value::Int(0), Value::Int(7), Value::Int(255)])
    );
}

#[test]
fn converts_wide_integers_and_sequences() {
    assert_eq!(
        Value::from_serialize(&i128::from(i64::MAX)).unwrap(),
        Value::Int(i64::MAX)
    );
    assert_eq!(
        Value::from_serialize(&i128::MIN).unwrap(),
        Value::Float(i128::MIN as f64)
    );
    assert_eq!(
        Value::from_serialize(&u64::MAX).unwrap(),
        Value::Float(u64::MAX as f64)
    );
    assert_eq!(
        Value::from_serialize(&u128::MAX).unwrap(),
        Value::Float(u128::MAX as f64)
    );
    assert_eq!(
        Value::from_serialize(&vec![1_u8, 2, 3]).unwrap(),
        Value::list([Value::Int(1), Value::Int(2), Value::Int(3)])
    );
    assert_eq!(
        Value::from_serialize(&(1_u8, "two")).unwrap(),
        Value::list([Value::Int(1), Value::str("two")])
    );
}

#[test]
fn converts_nested_structs_and_maps() {
    let person = Person {
        name: "Ada",
        age: 37,
        address: Address {
            city: "London",
            postal_code: 12345,
        },
    };
    let context = Array::from_serialize(&person).unwrap();
    assert_eq!(context.get_str("name"), Some(&Value::str("Ada")));
    assert_eq!(context.get_str("age"), Some(&Value::Int(37)));
    let address = context
        .get_str("address")
        .and_then(Value::as_array)
        .unwrap();
    assert_eq!(address.get_str("city"), Some(&Value::str("London")));
    assert_eq!(address.get_str("postal_code"), Some(&Value::Int(12345)));

    let words = BTreeMap::from([("first", 1_i32), ("second", 2_i32)]);
    assert_eq!(
        Value::from_serialize(&words).unwrap(),
        map([
            (Key::from("first"), Value::Int(1)),
            (Key::from("second"), Value::Int(2))
        ])
    );
    let indexed = BTreeMap::from([(2_i32, "two"), (9_i32, "nine")]);
    assert_eq!(
        Value::from_serialize(&indexed).unwrap(),
        map([
            (Key::Int(2), Value::str("two")),
            (Key::Int(9), Value::str("nine"))
        ])
    );
}

#[test]
fn converts_all_enum_variant_shapes() {
    assert_eq!(
        Value::from_serialize(&Example::Unit).unwrap(),
        Value::str("Unit")
    );
    assert_eq!(
        Value::from_serialize(&Example::Newtype(4)).unwrap(),
        map([(Key::from("Newtype"), Value::Int(4))])
    );
    assert_eq!(
        Value::from_serialize(&Example::Tuple(5, true)).unwrap(),
        map([(
            Key::from("Tuple"),
            Value::list([Value::Int(5), Value::Bool(true)])
        )])
    );
    assert_eq!(
        Value::from_serialize(&Example::Struct {
            name: "x",
            count: 6
        })
        .unwrap(),
        map([(
            Key::from("Struct"),
            map([
                (Key::from("name"), Value::str("x")),
                (Key::from("count"), Value::Int(6))
            ])
        )])
    );
}

#[test]
fn array_context_errors_for_non_arrays_and_renders_serialized_struct() {
    let error = Array::from_serialize(&42_u8).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Runtime);
    assert!(
        error
            .to_string()
            .contains("Expected a map or struct for template context.")
    );

    let person = Person {
        name: "Ada",
        age: 37,
        address: Address {
            city: "London",
            postal_code: 12345,
        },
    };
    let context = Array::from_serialize(&person).unwrap();
    let mut env = Environment::new();
    env.set_loader(ArrayLoader::with_templates([(
        "person",
        "{{ name }} lives in {{ address.city }}",
    )]));
    assert_eq!(
        env.render("person", &context).unwrap(),
        "Ada lives in London"
    );
}

#[test]
fn serializes_manual_maps() {
    struct ManualMap;
    impl Serialize for ManualMap {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            let mut map = serializer.serialize_map(Some(1))?;
            map.serialize_entry("12", &"normalized")?;
            map.end()
        }
    }
    assert_eq!(
        Value::from_serialize(&ManualMap).unwrap(),
        map([(Key::Int(12), Value::str("normalized"))])
    );
}
