//! A loaded template: the parsed module and what the interpreter needs from it.

use crate::ast::Node;
use crate::deprecation::Deprecation;
use crate::source::Source;

/// A parsed, escaper-processed template.
#[derive(Debug)]
pub struct Template {
    pub(crate) name: String,
    pub(crate) source: Source,
    pub(crate) node: Node,
    pub(crate) deprecations: Vec<Deprecation>,
}

impl Template {
    pub(crate) fn new(source: Source, node: Node, deprecations: Vec<Deprecation>) -> Self {
        Template {
            name: source.name().to_owned(),
            source,
            node,
            deprecations,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn source(&self) -> &Source {
        &self.source
    }

    /// Deprecations triggered while the template was lexed, parsed and analysed.
    pub fn deprecations(&self) -> &[Deprecation] {
        &self.deprecations
    }

    pub(crate) fn body(&self) -> Option<&Node> {
        self.node.node("body")
    }

    pub(crate) fn parent_node(&self) -> Option<&Node> {
        self.node.node("parent")
    }

    /// The `BlockNode` named `name` defined by this template.
    pub(crate) fn block(&self, name: &str) -> Option<&Node> {
        let wrapper = self.node.node("blocks")?.node(name)?;
        // The module stores each block as `BodyNode[BlockNode]`.
        wrapper
            .children()
            .iter()
            .map(|(_, n)| n)
            .find(|n| n.kind() == crate::ast::NodeKind::BlockNode)
    }

    pub fn has_block_own(&self, name: &str) -> bool {
        self.block(name).is_some()
    }

    pub fn block_names(&self) -> Vec<String> {
        self.node
            .node("blocks")
            .map(|b| b.children().iter().map(|(k, _)| k.clone()).collect())
            .unwrap_or_default()
    }
}
