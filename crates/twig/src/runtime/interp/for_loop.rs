//! The `for` tag (`ForNode`).

use super::Interp;
use crate::ast::Node;
use crate::error::Error;
use crate::runtime::scope::Scope;
use crate::value::{Array, Key, Value};

impl Interp<'_> {
    /// `CoreExtension::ensureTraversable()` as key/value pairs.
    pub(crate) fn iterable_pairs(&self, v: &Value) -> Vec<(Value, Value)> {
        match v {
            Value::Array(a) => a.iter().map(|(k, v)| (k.to_value(), v.clone())).collect(),
            Value::Object(o) => self.access().iterate(&**o).unwrap_or_default(),
            _ => Vec::new(),
        }
    }

    pub(crate) fn exec_for(&mut self, node: &Node, scope: &mut Scope) -> Result<(), Error> {
        self.line = node.line();
        let (Some(key_t), Some(val_t), Some(seq_n), Some(body)) = (
            node.node("key_target"),
            node.node("value_target"),
            node.node("seq"),
            node.node("body"),
        ) else {
            return Ok(());
        };
        let key_name = key_t.name_attr().unwrap_or_default().to_owned();
        let val_name = val_t.name_attr().unwrap_or_default().to_owned();
        // `$context['_parent'] = $context;` comes first: the sequence expression sees it.
        let parent = scope.ctx.clone();
        scope
            .ctx
            .insert_str("_parent", Value::array(parent.clone()));
        let seq = self.eval(seq_n, scope)?;
        let pairs = self.iterable_pairs(&seq);
        scope.ctx.insert_str("_seq", seq.clone());
        let has_else = node.has_node("else");
        if has_else {
            scope.ctx.insert_str("_iterated", Value::Bool(false));
        }
        let length = pairs.len();
        let countable = matches!(seq, Value::Array(_))
            || matches!(&seq, Value::Object(o) if self.access().count(&**o).is_some());
        let mut result = Ok(());
        for (index0, (k, v)) in (0_i64..).zip(pairs) {
            let mut lp = Array::new();
            lp.insert_str("parent", Value::array(parent.clone()));
            lp.insert_str("index0", Value::Int(index0));
            lp.insert_str("index", Value::Int(index0 + 1));
            lp.insert_str("first", Value::Bool(index0 == 0));
            if countable {
                let len = length as i64;
                lp.insert_str("revindex0", Value::Int(len - 1 - index0));
                lp.insert_str("revindex", Value::Int(len - index0));
                lp.insert_str("length", Value::Int(len));
                lp.insert_str("last", Value::Bool(index0 == len - 1));
            }
            if let Err(e) = self.tick() {
                result = Err(e);
                break;
            }
            scope.ctx.insert_str("loop", Value::array(lp));
            scope.ctx.insert_str(&key_name, k);
            scope.ctx.insert_str(&val_name, v);
            if has_else {
                scope.ctx.insert_str("_iterated", Value::Bool(true));
            }
            if let Err(e) = self.exec(body, scope) {
                result = Err(e);
                break;
            }
        }
        let iterated = scope
            .ctx
            .get_str("_iterated")
            .is_some_and(|v| matches!(v, Value::Bool(true)));
        if result.is_ok()
            && has_else
            && !iterated
            && let Some(e) = node.node("else")
        {
            result = self.exec(e, scope);
        }
        // Restore the outer context: keep inner changes to outer variables.
        for name in ["_seq", "_parent", "_iterated", "loop"] {
            scope.ctx.remove(&Key::from_str_normalized(name));
        }
        scope.ctx.remove(&Key::from_str_normalized(&key_name));
        scope.ctx.remove(&Key::from_str_normalized(&val_name));
        let mut merged = Array::new();
        for (k, v) in scope.ctx.iter() {
            if parent.contains_key(k) {
                merged.insert(k.clone(), v.clone());
            }
        }
        for (k, v) in parent.iter() {
            if !merged.contains_key(k) {
                merged.insert(k.clone(), v.clone());
            }
        }
        scope.ctx = merged;
        result
    }
}
