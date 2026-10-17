//! Filter, function and test calls.

use super::Interp;
use crate::ast::{Attr, Node, NodeKind as K};
use crate::error::Error;
use crate::runtime::natives::{Arg, Call, Native, bind};
use crate::runtime::scope::Scope;
use crate::value::Value;

fn is_positional(key: &str) -> bool {
    !key.is_empty() && key.bytes().all(|b| b.is_ascii_digit())
}

impl Interp<'_> {
    /// Evaluates the `arguments` node into positional and named arguments.
    pub(crate) fn eval_args(
        &mut self,
        args: Option<&Node>,
        scope: &mut Scope,
    ) -> Result<Vec<Arg>, Error> {
        let mut out = Vec::new();
        let Some(args) = args else { return Ok(out) };
        for (key, n) in args.children() {
            if n.kind() == K::SpreadUnary {
                let inner = match n.node("node") {
                    Some(i) => self.eval(i, scope)?,
                    None => Value::Null,
                };
                match inner {
                    Value::Array(a) => {
                        for (k, v) in a.iter() {
                            match k {
                                crate::value::Key::Int(_) => out.push(Arg::Pos(v.clone())),
                                crate::value::Key::Str(s) => {
                                    out.push(Arg::Named(s.to_string(), v.clone()))
                                }
                            }
                        }
                    }
                    _ => {
                        return Err(self.runtime_error(
                            scope,
                            "Only arrays and Traversables can be unpacked",
                            n.line(),
                        ));
                    }
                }
                continue;
            }
            let v = self.eval(n, scope)?;
            if is_positional(key) {
                out.push(Arg::Pos(v));
            } else {
                out.push(Arg::Named(key.clone(), v));
            }
        }
        Ok(out)
    }

    #[allow(clippy::too_many_arguments)]
    fn run_native(
        &mut self,
        native: &Native,
        leading: Option<Value>,
        args: Vec<Arg>,
        kind: &str,
        name: &str,
        wildcards: Vec<String>,
        node: &Node,
        scope: &mut Scope,
    ) -> Result<Value, Error> {
        let bound = bind(&native.params, leading, args, kind, name)
            .map_err(|e| e.at_line(node.line()).in_source(&scope.tpl.source))?;
        self.line = node.line();
        let run = native.run.clone();
        let mut call = Call {
            interp: self,
            scope,
            line: node.line(),
            name: name.to_owned(),
            wildcards,
        };
        let line = node.line();
        let r = run(&mut call, bound);
        r.map_err(|e| self.locate(e, scope, line))
    }

    pub(crate) fn eval_filter(&mut self, node: &Node, scope: &mut Scope) -> Result<Value, Error> {
        let Some(Attr::Filter(filter)) = node.attr("twig_callable") else {
            return Err(Error::not_implemented("filter without callable"));
        };
        let filter = filter.clone();
        let input = match node.node("node") {
            Some(n) => self.eval(n, scope)?,
            None => Value::Null,
        };
        let args = self.eval_args(node.node("arguments"), scope)?;
        let Some(native) = self
            .env
            .natives()
            .get_filter(filter.dynamic_name())
            .cloned()
        else {
            return Err(Error::not_implemented(format!(
                "filter {}",
                filter.dynamic_name()
            )));
        };
        self.run_native(
            &native,
            Some(input),
            args,
            "filter",
            filter.name(),
            filter.arguments().to_vec(),
            node,
            scope,
        )
    }

    pub(crate) fn eval_function(&mut self, node: &Node, scope: &mut Scope) -> Result<Value, Error> {
        let Some(Attr::Function(function)) = node.attr("twig_callable") else {
            return Err(Error::not_implemented("function without callable"));
        };
        let function = function.clone();
        let args = self.eval_args(node.node("arguments"), scope)?;
        let Some(native) = self
            .env
            .natives()
            .get_function(function.dynamic_name())
            .cloned()
        else {
            return Err(Error::not_implemented(format!(
                "function {}",
                function.dynamic_name()
            )));
        };
        self.run_native(
            &native,
            None,
            args,
            "function",
            function.name(),
            function.arguments().to_vec(),
            node,
            scope,
        )
    }

    pub(crate) fn call_test_node(
        &mut self,
        node: &Node,
        input: Value,
        scope: &mut Scope,
    ) -> Result<Value, Error> {
        let Some(Attr::Test(test)) = node.attr("twig_callable") else {
            return Err(Error::not_implemented("test without callable"));
        };
        let test = test.clone();
        let args = self.eval_args(node.node("arguments"), scope)?;
        let Some(native) = self.env.natives().get_test(test.dynamic_name()).cloned() else {
            return Err(Error::not_implemented(format!(
                "test {}",
                test.dynamic_name()
            )));
        };
        self.run_native(
            &native,
            Some(input),
            args,
            "test",
            test.name(),
            test.arguments().to_vec(),
            node,
            scope,
        )
    }
}
