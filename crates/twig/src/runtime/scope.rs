//! The state of one template execution: context variables, locals and blocks.

use super::template::Template;
use crate::value::{Array, Value};
use std::collections::HashMap;
use std::sync::Arc;

/// The implementation of a block: the template defining it and the block's name there
/// (differs from the key when a `use` tag aliases the block).
#[derive(Clone, Debug)]
pub struct BlockOwner {
    /// The template of the running code.
    pub tpl: Arc<Template>,
    /// The block name inside that template.
    pub block: String,
}

/// Block name to the implementation that wins (`$blocks` in PHP).
pub type BlockTable = HashMap<String, BlockOwner>;

/// The macro namespaces bound in a scope (`$macros`): variable name to the template whose macros it exposes.
pub type Macros = HashMap<String, Arc<Template>>;

/// `$context` plus the temporary variables (`LocalVariable`) of the running template.
#[derive(Clone)]
pub struct Scope {
    /// The context variables (`$context`).
    pub ctx: Array,
    /// Temporary variables of the running template.
    pub locals: HashMap<String, Value>,
    /// The template of the running code.
    pub tpl: Arc<Template>,
    /// The winning block implementations (`$blocks`).
    pub blocks: Arc<BlockTable>,
    /// The imported macro namespaces (`$macros`).
    pub macros: Macros,
    /// Running a macro body: errors without a source belong to the calling template.
    pub in_macro: bool,
}

impl Scope {
    /// A scope with `ctx` as the variables.
    pub fn new(ctx: Array, tpl: Arc<Template>) -> Self {
        Scope {
            ctx,
            locals: HashMap::new(),
            tpl,
            blocks: Arc::new(HashMap::new()),
            macros: HashMap::new(),
            in_macro: false,
        }
    }
}
