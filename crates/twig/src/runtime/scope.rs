//! The state of one template execution: context variables, locals and blocks.

use super::template::Template;
use crate::value::{Array, Value};
use std::collections::HashMap;
use std::sync::Arc;

/// Block name to the template whose block implementation wins (`$blocks` in PHP).
pub type BlockTable = HashMap<String, Arc<Template>>;

/// `$context` plus the temporary variables (`LocalVariable`) of the running template.
#[derive(Clone)]
pub struct Scope {
    pub ctx: Array,
    pub locals: HashMap<String, Value>,
    pub tpl: Arc<Template>,
    pub blocks: Arc<BlockTable>,
}

impl Scope {
    pub fn new(ctx: Array, tpl: Arc<Template>) -> Self {
        Scope {
            ctx,
            locals: HashMap::new(),
            tpl,
            blocks: Arc::new(HashMap::new()),
        }
    }
}
