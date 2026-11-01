//! Statement nodes.

use super::Interp;
use crate::ast::{Attr, Node, NodeKind as K};
use crate::error::Error;
use crate::runtime::scope::Scope;
use crate::value::php;
use crate::value::{Markup, Value};

impl Interp<'_> {
    pub(crate) fn exec(&mut self, node: &Node, scope: &mut Scope) -> Result<(), Error> {
        self.tick()?;
        match node.kind() {
            K::BodyNode | K::Nodes | K::ForElseNode => {
                for (_, child) in node.children() {
                    self.exec(child, scope)?;
                }
                Ok(())
            }
            K::TextNode => {
                if let Some(Attr::Str(s)) = node.attr("data") {
                    self.echo(s);
                }
                Ok(())
            }
            K::PrintNode => {
                self.line = node.line();
                let Some(expr) = node.node("expr") else {
                    return Ok(());
                };
                let v = self.eval(expr, scope)?;
                let s = php::to_php_string(&self.access(), &v).map_err(Error::from)?;
                self.echo(&s);
                Ok(())
            }
            K::SetNode => self.exec_set(node, scope),
            K::IfNode => self.exec_if(node, scope),
            K::ForNode => self.exec_for(node, scope),
            K::WithNode => self.exec_with(node, scope),
            K::DoNode => {
                self.line = node.line();
                if let Some(e) = node.node("expr") {
                    self.eval(e, scope)?;
                }
                Ok(())
            }
            K::AutoEscapeNode => match node.node("body") {
                Some(b) => self.exec(b, scope),
                None => Ok(()),
            },
            K::SandboxNode => {
                self.line = node.line();
                let Some(body) = node.node("body") else {
                    return Ok(());
                };
                if self.is_sandboxed() {
                    return self.exec(body, scope);
                }
                self.with_sandbox(|this| this.exec(body, scope))
            }
            K::BlockReferenceNode => {
                self.line = node.line();
                let name = node.name_attr().unwrap_or_default().to_owned();
                self.display_block(&name, scope, true)
            }
            K::DeprecatedNode => self.exec_deprecated(node, scope),
            K::FlushNode
            | K::EmptyNode
            | K::TypesNode
            | K::TypeNode
            | K::ConfigNode
            | K::BlockNode
            | K::MacroNode
            | K::MacrosNode
            | K::MacroDeclarationNode
            | K::CheckSecurityNode
            | K::CheckSecurityCallNode
            | K::CheckToStringNode
            | K::ForLoopNode => Ok(()),
            K::ImportNode => self.exec_import(node, scope),
            K::IncludeNode => self.exec_include(node, scope),
            K::EmbedNode => self.exec_embed(node, scope),
            K::ModuleNode => Err(Error::not_implemented("nested module")),
            other => Err(Error::not_implemented(format!(
                "statement {}",
                other.php_name()
            ))),
        }
    }

    fn exec_if(&mut self, node: &Node, scope: &mut Scope) -> Result<(), Error> {
        self.line = node.line();
        if let Some(tests) = node.node("tests") {
            let items = tests.children();
            let mut i = 0;
            while i + 1 < items.len() {
                let cond = self.eval(&items[i].1, scope)?;
                if php::truthy(&cond) {
                    return self.exec(&items[i + 1].1, scope);
                }
                i += 2;
            }
        }
        match node.node("else") {
            Some(e) => self.exec(e, scope),
            None => Ok(()),
        }
    }

    fn assign(&mut self, target: &Node, value: Value, scope: &mut Scope) -> Result<(), Error> {
        match target.kind() {
            K::LocalVariable | K::MacroVariable => {
                let name = match target.attr("name") {
                    Some(Attr::Str(s)) => s.clone(),
                    Some(Attr::Int(i)) => i.to_string(),
                    _ => String::new(),
                };
                scope.locals.insert(name, value);
            }
            _ => {
                let name = target.name_attr().unwrap_or_default();
                scope.ctx.insert_str(name, value);
            }
        }
        Ok(())
    }

    fn exec_set(&mut self, node: &Node, scope: &mut Scope) -> Result<(), Error> {
        self.line = node.line();
        let (Some(names), Some(values)) = (node.node("names"), node.node("values")) else {
            return Ok(());
        };
        let targets: Vec<&Node> = if names.kind() == K::Nodes {
            names.children().iter().map(|(_, n)| n).collect()
        } else {
            vec![names]
        };
        let capture = node.flag("capture");
        let safe = node.flag("safe");
        if targets.len() > 1 {
            let mut vals = Vec::new();
            for (_, v) in values.children() {
                vals.push(self.eval(v, scope)?);
            }
            for (t, v) in targets.iter().zip(vals) {
                self.assign(t, v, scope)?;
            }
            return Ok(());
        }
        let Some(target) = targets.first() else {
            return Ok(());
        };
        let mut v = if capture || values.kind() != K::Nodes {
            self.eval(values, scope)?
        } else {
            match values.children().first() {
                Some((_, v)) => self.eval(v, scope)?,
                None => Value::Null,
            }
        };
        if safe && !capture {
            let s = php::to_php_string(&self.access(), &v).map_err(Error::from)?;
            v = if s.is_empty() {
                Value::str("")
            } else {
                Value::Markup(std::sync::Arc::new(Markup::new(s)))
            };
        }
        self.assign(target, v, scope)
    }

    fn exec_with(&mut self, node: &Node, scope: &mut Scope) -> Result<(), Error> {
        self.line = node.line();
        let only = node.flag("only");
        let parent = scope.ctx.clone();
        if let Some(v) = node.node("variables") {
            let val = self.eval(v, scope)?;
            let vars = match &val {
                Value::Array(a) => Some((**a).clone()),
                Value::Object(o) => self.access().iterate(&**o).map(|pairs| {
                    let mut a = crate::value::Array::new();
                    for (k, v) in pairs {
                        if let Some(k) = crate::value::Key::from_value(&k) {
                            a.insert(k, v);
                        }
                    }
                    a
                }),
                _ => None,
            };
            let Some(vars) = vars else {
                return Err(self.runtime_error(
                    scope,
                    "Variables passed to the \"with\" tag must be a mapping.",
                    v.line(),
                ));
            };
            // `$context = $vars + ($only ? [] : $context); $context += globals;`
            let mut inner = vars;
            if !only {
                for (k, val) in parent.iter() {
                    if !inner.contains_key(k) {
                        inner.insert(k.clone(), val.clone());
                    }
                }
            }
            for (k, val) in self.env.globals().iter() {
                if !inner.contains_key(k) {
                    inner.insert(k.clone(), val.clone());
                }
            }
            scope.ctx = inner;
        }
        let r = match node.node("body") {
            Some(b) => self.exec(b, scope),
            None => Ok(()),
        };
        scope.ctx = parent;
        r
    }

    fn exec_deprecated(&mut self, node: &Node, scope: &mut Scope) -> Result<(), Error> {
        self.line = node.line();
        let Some(expr) = node.node("expr") else {
            return Ok(());
        };
        let v = self.eval(expr, scope)?;
        let msg = php::to_php_string(&self.access(), &v).map_err(Error::from)?;
        let full = format!(
            "{msg} in \"{}\" at line {}.",
            scope.tpl.source.name(),
            node.line()
        );
        let mut part = |this: &mut Self, name: &str| -> Result<String, Error> {
            match node.node(name) {
                Some(n) => {
                    let v = this.eval(n, scope)?;
                    php::to_php_string(&this.access(), &v).map_err(Error::from)
                }
                None => Ok(String::new()),
            }
        };
        let pkg = part(self, "package")?;
        let ver = part(self, "version")?;
        self.deprecate(crate::deprecation::Deprecation::new(pkg, ver, full));
        Ok(())
    }
}
