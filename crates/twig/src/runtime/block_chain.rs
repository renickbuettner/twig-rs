//! `Twig\BlockChain`: blocks composed from several templates (and their parents) without
//! composing their bodies or macros.
//!
//! Deviation from PHP: the lineage is resolved on every call (PHP caches it once no parent
//! expression can move any more); results are identical.

use super::TemplateRef;
use super::interp::Interp;
use super::scope::{BlockOwner, BlockTable, Scope};
use super::template::Template;
use crate::env::Environment;
use crate::error::Error;
use crate::value::Array;
use std::sync::Arc;

/// An entry of a chain: a template name, a loaded template or another chain.
pub enum ChainEntry<'e> {
    /// A block of a template, by name.
    Name(String),
    /// A loaded template.
    Template(TemplateRef<'e>),
    /// A nested chain.
    Chain(Arc<BlockChain<'e>>),
}

enum Item<'e> {
    Template(Arc<Template>),
    Chain(Arc<BlockChain<'e>>),
}

/// Blocks of several templates in precedence order (highest first).
pub struct BlockChain<'e> {
    env: &'e Environment,
    items: Vec<Item<'e>>,
    context: Array,
}

type Ordered = Vec<(String, BlockOwner)>;

impl<'e> BlockChain<'e> {
    /// `new BlockChain($env, $templates, $context)`; `context` holds default variables for
    /// dynamic parent expressions.
    pub fn new(
        env: &'e Environment,
        entries: Vec<ChainEntry<'e>>,
        context: Array,
    ) -> Result<Self, Error> {
        let mut items = Vec::new();
        for entry in entries {
            match entry {
                ChainEntry::Chain(chain) => {
                    if !std::ptr::eq(env, chain.env) {
                        return Err(Error::runtime(
                            "A block chain cannot contain a block chain from a different Twig environment.",
                        ));
                    }
                    items.push(Item::Chain(chain));
                }
                ChainEntry::Name(name) => items.push(Item::Template(env.load_template(&name)?)),
                ChainEntry::Template(t) => {
                    if !std::ptr::eq(env, t.env) {
                        return Err(Error::runtime(
                            "A block chain cannot contain templates from different Twig environments.",
                        ));
                    }
                    items.push(Item::Template(t.tpl));
                }
            }
        }
        if items.is_empty() {
            return Err(Error::runtime(
                "A block chain requires at least one template.",
            ));
        }
        Ok(Self {
            env,
            items,
            context,
        })
    }

    fn merged(&self, context: &Array) -> Array {
        let mut ctx = context.clone();
        for (k, v) in self.context.iter() {
            if !ctx.contains_key(k) {
                ctx.insert(k.clone(), v.clone());
            }
        }
        self.env.merge_globals(&ctx)
    }

    /// The names of the blocks, in precedence order of their first definition.
    pub fn block_names(&self, context: &Array) -> Result<Vec<String>, Error> {
        let ctx = self.merged(context);
        let mut interp = Interp::new(self.env);
        Ok(self
            .resolve(&mut interp, &ctx)?
            .into_iter()
            .map(|(n, _)| n)
            .collect())
    }

    /// Whether some template in the chain defines block `name`.
    pub fn has_block(&self, name: &str, context: &Array) -> Result<bool, Error> {
        Ok(self.block_names(context)?.iter().any(|n| n == name))
    }

    /// `renderBlock()`: renders a block of the composed set.
    pub fn render_block(&self, name: &str, context: &Array) -> Result<String, Error> {
        let ctx = self.merged(context);
        let mut interp = Interp::new(self.env);
        let blocks = self.resolve(&mut interp, &ctx)?;
        let entry = self.entry_template();
        if !blocks.iter().any(|(n, _)| n == name) {
            return Err(Error::runtime(format!(
                "Block \"{name}\" on template \"{}\" does not exist.",
                entry.name()
            ))
            .in_source(&entry.source));
        }
        let table: BlockTable = blocks.into_iter().collect();
        let mut scope = Scope::new(ctx, entry);
        scope.blocks = Arc::new(table);
        let ((), text) = interp.capture(|i| i.display_block(name, &mut scope, true))?;
        Ok(text)
    }

    fn entry_template(&self) -> Arc<Template> {
        match &self.items[0] {
            Item::Template(t) => t.clone(),
            Item::Chain(c) => c.entry_template(),
        }
    }

    fn resolve(&self, interp: &mut Interp<'e>, ctx: &Array) -> Result<Ordered, Error> {
        let mut blocks: Ordered = Vec::new();
        let add = |blocks: &mut Ordered, name: String, owner: BlockOwner| {
            if !blocks.iter().any(|(n, _)| *n == name) {
                blocks.push((name, owner));
            }
        };
        for item in &self.items {
            match item {
                Item::Chain(chain) => {
                    let inner = chain.merged(ctx);
                    for (n, o) in chain.resolve(interp, &inner)? {
                        add(&mut blocks, n, o);
                    }
                }
                Item::Template(first) => {
                    let mut seen: Vec<u64> = Vec::new();
                    let mut current = Some(first.clone());
                    while let Some(tpl) = current {
                        if seen.contains(&tpl.id) {
                            return Err(Error::runtime(format!(
                                "Circular template inheritance detected while building a block chain from \"{}\".",
                                tpl.name()
                            )));
                        }
                        seen.push(tpl.id);
                        for (n, o) in interp.ordered_blocks(&tpl)? {
                            add(&mut blocks, n, o);
                        }
                        current = interp.parent_of(&tpl, ctx)?;
                    }
                }
            }
        }
        Ok(blocks)
    }
}
