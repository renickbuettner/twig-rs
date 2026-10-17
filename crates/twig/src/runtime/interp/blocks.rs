//! Template inheritance: blocks, `parent()` and `extends`.

use super::Interp;
use crate::ast::Node;
use crate::error::{Error, ErrorKind};
use crate::runtime::scope::{BlockTable, Scope};
use crate::runtime::template::Template;
use crate::value::{Value, php};
use std::sync::Arc;

impl Interp<'_> {
    /// Loads a template, attributing loader errors to the template and line of the caller.
    pub(crate) fn load_for(
        &mut self,
        name: &str,
        scope: &Scope,
        line: usize,
    ) -> Result<Arc<Template>, Error> {
        self.env.load_template(name).map_err(|mut e| {
            if matches!(e.kind(), ErrorKind::Loader) && e.template_name().is_none() {
                e.set_source(Some(&scope.tpl.source));
                e.set_template_line(Some(line));
            }
            e
        })
    }

    /// Evaluates the `extends` expression into a template.
    pub(crate) fn resolve_parent(
        &mut self,
        expr: &Node,
        scope: &mut Scope,
    ) -> Result<Arc<Template>, Error> {
        self.line = expr.line();
        let v = self.eval(expr, scope)?;
        let name = match &v {
            Value::Array(a) => {
                // `extends ['a', 'b']`: the first template that exists.
                let mut found = None;
                for item in a.values() {
                    let n = php::to_php_string(&self.access(), item).map_err(Error::from)?;
                    if self.env.template_exists(&n) {
                        found = Some(n);
                        break;
                    }
                }
                match found {
                    Some(n) => n,
                    None => {
                        let names: Vec<String> = a
                            .values()
                            .map(|v| php::to_php_string(&self.access(), v).unwrap_or_default())
                            .collect();
                        return Err(self.runtime_error(
                            scope,
                            format!(
                                "Unable to find one of the following templates: \"{}\".",
                                names.join("\", \"")
                            ),
                            expr.line(),
                        ));
                    }
                }
            }
            other => php::to_php_string(&self.access(), other).map_err(Error::from)?,
        };
        self.load_for(&name, scope, expr.line())
    }

    /// `Template::yieldBlock()`.
    fn yield_block(
        &mut self,
        tpl: &Arc<Template>,
        name: &str,
        scope: &mut Scope,
        blocks: &Arc<BlockTable>,
        use_blocks: bool,
        line: usize,
    ) -> Result<(), Error> {
        let owner = if use_blocks && blocks.contains_key(name) {
            blocks.get(name).cloned()
        } else if tpl.has_block_own(name) {
            Some(tpl.clone())
        } else {
            None
        };
        if let Some(owner) = owner {
            let Some(block) = owner.block(name) else {
                return Ok(());
            };
            let body = block.node("body").cloned();
            let mut inner = Scope::new(scope.ctx.clone(), owner.clone());
            inner.locals = scope.locals.clone();
            inner.blocks = blocks.clone();
            let r = match body {
                Some(b) => self.exec(&b, &mut inner),
                None => Ok(()),
            };
            return r.map_err(|e| self.locate(e, &inner, self.line));
        }
        if let Some(parent_expr) = tpl.parent_node() {
            let mut pscope = Scope::new(scope.ctx.clone(), tpl.clone());
            let parent = self.resolve_parent(parent_expr, &mut pscope)?;
            let mut merged: BlockTable = BlockTable::new();
            for n in tpl.block_names() {
                merged.insert(n, tpl.clone());
            }
            for (k, v) in blocks.iter() {
                merged.insert(k.clone(), v.clone());
            }
            return self.yield_block(&parent, name, scope, &Arc::new(merged), false, line);
        }
        if use_blocks {
            Err(self.runtime_error(
                scope,
                format!(
                    "Block \"{name}\" on template \"{}\" does not exist.",
                    tpl.name()
                ),
                line,
            ))
        } else {
            Err(self.runtime_error(
                scope,
                format!(
                    "Block \"{name}\" should not call parent() in \"{}\" as the block does not exist in the parent template \"{}\".",
                    scope.tpl.name(),
                    tpl.name()
                ),
                line,
            ))
        }
    }

    /// `{% block name %}` and `block('name')` in the current template.
    pub(crate) fn display_block(
        &mut self,
        name: &str,
        scope: &mut Scope,
        use_blocks: bool,
    ) -> Result<(), Error> {
        let tpl = scope.tpl.clone();
        let blocks = scope.blocks.clone();
        let line = self.line;
        self.yield_block(&tpl, name, scope, &blocks, use_blocks, line)
    }

    /// `parent()`: the block of the parent template.
    pub(crate) fn display_parent_block(
        &mut self,
        name: &str,
        scope: &mut Scope,
    ) -> Result<Value, Error> {
        let tpl = scope.tpl.clone();
        let blocks = scope.blocks.clone();
        let line = self.line;
        let Some(parent_expr) = tpl.parent_node() else {
            return Err(self.runtime_error(
                scope,
                format!("The template has no parent and no traits defining the \"{name}\" block."),
                line,
            ));
        };
        let mut pscope = Scope::new(scope.ctx.clone(), tpl.clone());
        let parent = self.resolve_parent(parent_expr, &mut pscope)?;
        let ((), text) =
            self.capture(|this| this.yield_block(&parent, name, scope, &blocks, false, line))?;
        Ok(Value::from(text))
    }

    pub(crate) fn has_block(
        &mut self,
        name: &str,
        node: &Node,
        scope: &mut Scope,
    ) -> Result<bool, Error> {
        if let Some(t) = node.node("template") {
            let tv = self.eval(t, scope)?;
            let tn = php::to_php_string(&self.access(), &tv).map_err(Error::from)?;
            let tpl = self.load_for(&tn, scope, node.line())?;
            return Ok(self.template_has_block(&tpl, name));
        }
        if scope.blocks.contains_key(name) {
            return Ok(true);
        }
        let tpl = scope.tpl.clone();
        Ok(self.template_has_block(&tpl, name))
    }

    fn template_has_block(&mut self, tpl: &Arc<Template>, name: &str) -> bool {
        let mut cur = tpl.clone();
        loop {
            if cur.has_block_own(name) {
                return true;
            }
            let Some(pe) = cur.parent_node().cloned() else {
                return false;
            };
            let mut sc = Scope::new(crate::value::Array::new(), cur.clone());
            match self.resolve_parent(&pe, &mut sc) {
                Ok(p) => cur = p,
                Err(_) => return false,
            }
        }
    }

    /// `block('name')` and `block('name', template)`.
    pub(crate) fn eval_block_reference(
        &mut self,
        node: &Node,
        scope: &mut Scope,
    ) -> Result<Value, Error> {
        self.line = node.line();
        let Some(n) = node.node("name") else {
            return Ok(Value::Null);
        };
        let nv = self.eval(n, scope)?;
        let name = php::to_php_string(&self.access(), &nv).map_err(Error::from)?;
        if let Some(t) = node.node("template") {
            let tv = self.eval(t, scope)?;
            let tn = php::to_php_string(&self.access(), &tv).map_err(Error::from)?;
            let tpl = self.load_for(&tn, scope, node.line())?;
            let line = node.line();
            let blocks = Arc::new(BlockTable::new());
            let ((), text) =
                self.capture(|this| this.yield_block(&tpl, &name, scope, &blocks, false, line))?;
            return Ok(Value::from(text));
        }
        let ((), text) = self.capture(|this| this.display_block(&name, scope, true))?;
        Ok(Value::from(text))
    }
}
