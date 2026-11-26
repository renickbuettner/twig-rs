//! The `context!` macro: a render context (an [`Array`](crate::Array)) written like a literal.

/// Builds an [`Array`](crate::Array) from `key => value` pairs; `{ ... }` nests a mapping and
/// `[ ... ]` a list. Any other value is converted with `Value::from` (`&str`, `String`, integers,
/// `f64`, `bool`, `Option<T>`, `Value`, `Array`, `Vec<Value>`).
///
/// ```
/// use twig_rs::{context, Environment};
/// use twig_rs::loader::ArrayLoader;
///
/// let mut env = Environment::new();
/// env.set_loader(ArrayLoader::with_templates([(
///     "t",
///     "{{ title }}: {% for i in items %}{{ i }}{% endfor %} by {{ user.name }}",
/// )]));
/// let ctx = context! {
///     "title" => "Hi",
///     "items" => [1, 2, 3],
///     "user" => { "name" => "Ada" },
/// };
/// assert_eq!(env.render("t", ctx)?, "Hi: 123 by Ada");
/// # Ok::<(), twig_rs::Error>(())
/// ```
#[macro_export]
macro_rules! context {
    () => { $crate::Array::new() };
    (@map $a:ident;) => {};
    (@map $a:ident; $k:expr => { $($inner:tt)* } $(, $($rest:tt)*)?) => {
        $a.insert_str(&$k, $crate::Value::array($crate::context!($($inner)*)));
        $crate::context!(@map $a; $($($rest)*)?);
    };
    (@map $a:ident; $k:expr => [ $($inner:tt)* ] $(, $($rest:tt)*)?) => {
        $a.insert_str(&$k, $crate::context!(@list $($inner)*));
        $crate::context!(@map $a; $($($rest)*)?);
    };
    (@map $a:ident; $k:expr => $v:expr $(, $($rest:tt)*)?) => {
        $a.insert_str(&$k, $crate::Value::from($v));
        $crate::context!(@map $a; $($($rest)*)?);
    };
    (@list $($body:tt)*) => {{
        #[allow(unused_mut)]
        let mut items: ::std::vec::Vec<$crate::Value> = ::std::vec::Vec::new();
        $crate::context!(@items items; $($body)*);
        $crate::Value::list(items)
    }};
    (@items $v:ident;) => {};
    (@items $v:ident; { $($inner:tt)* } $(, $($rest:tt)*)?) => {
        $v.push($crate::Value::array($crate::context!($($inner)*)));
        $crate::context!(@items $v; $($($rest)*)?);
    };
    (@items $v:ident; [ $($inner:tt)* ] $(, $($rest:tt)*)?) => {
        $v.push($crate::context!(@list $($inner)*));
        $crate::context!(@items $v; $($($rest)*)?);
    };
    (@items $v:ident; $e:expr $(, $($rest:tt)*)?) => {
        $v.push($crate::Value::from($e));
        $crate::context!(@items $v; $($($rest)*)?);
    };
    ($($body:tt)+) => {{
        #[allow(unused_mut)]
        let mut array = $crate::Array::new();
        $crate::context!(@map array; $($body)+);
        array
    }};
}

#[cfg(test)]
mod tests {
    use crate::{Array, Value};

    #[test]
    fn builds_nested_mappings_and_lists() {
        let a = context! {
            "title" => "Hi",
            "n" => 3,
            "ok" => true,
            "price" => 1.5,
            "none" => Option::<i64>::None,
            "calc" => 1 + 2,
            "items" => [1, "two", [3, 4], { "k" => "v" }],
            "user" => { "name" => "Ada", "tags" => ["x", "y"], },
        };
        assert_eq!(a.len(), 8);
        assert_eq!(a.get_str("title"), Some(&Value::str("Hi")));
        assert_eq!(a.get_str("calc"), Some(&Value::from(3)));
        let Some(Value::Array(user)) = a.get_str("user") else {
            panic!("user is a mapping");
        };
        assert_eq!(user.get_str("name"), Some(&Value::str("Ada")));
        let Some(Value::Array(items)) = a.get_str("items") else {
            panic!("items is a list");
        };
        assert_eq!(items.len(), 4);
    }

    #[test]
    fn empty_and_single_entries() {
        let empty: Array = context! {};
        assert!(empty.is_empty());
        let one = context! { "a" => 1 };
        assert_eq!(one.len(), 1);
        let nested_empty = context! { "a" => {}, "b" => [] };
        assert_eq!(nested_empty.len(), 2);
    }

    #[test]
    fn keys_may_be_expressions_and_values_runtime_data() {
        let name = String::from("dyn");
        let v = vec![Value::from(1), Value::from(2)];
        let a = context! { name.clone() => v.clone(), "len" => v.len() };
        assert_eq!(a.get_str("dyn"), Some(&Value::from(v)));
        assert_eq!(a.get_str("len"), Some(&Value::from(2_usize)));
    }
}
