//! The generic AST node (`Twig\Node\Node`).

use super::kind::NodeKind;
use crate::env::{Filter, Function, Test};
use std::sync::Arc;

/// The line PHP uses (`-1`) for synthetic nodes without a source position.
pub const LINE_UNKNOWN: usize = usize::MAX;

/// A node attribute value (the PHP `mixed` of `Node::getAttribute()`).
#[derive(Debug, Clone, PartialEq)]
pub enum Attr {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    /// A node stored as an attribute (e.g. `embedded_templates`).
    Node(Box<Node>),
    /// A PHP list.
    List(Vec<Attr>),
    /// A PHP associative array, in insertion order.
    Map(Vec<(String, Attr)>),
    Filter(Arc<Filter>),
    Function(Arc<Function>),
    Test(Arc<Test>),
}

impl Attr {
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Attr::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Attr::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_int(&self) -> Option<i64> {
        match self {
            Attr::Int(i) => Some(*i),
            _ => None,
        }
    }

    pub fn as_node(&self) -> Option<&Node> {
        match self {
            Attr::Node(n) => Some(n),
            _ => None,
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Attr::Null)
    }
}

impl From<bool> for Attr {
    fn from(v: bool) -> Self {
        Attr::Bool(v)
    }
}

impl From<i64> for Attr {
    fn from(v: i64) -> Self {
        Attr::Int(v)
    }
}

impl From<&str> for Attr {
    fn from(v: &str) -> Self {
        Attr::Str(v.to_owned())
    }
}

impl From<String> for Attr {
    fn from(v: String) -> Self {
        Attr::Str(v)
    }
}

/// A node of the template tree.
///
/// Children are named (`"body"`, `"expr"`, ...) or numbered (`"0"`, `"1"`, ...)
/// exactly as in PHP, and keep their insertion order.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    kind: NodeKind,
    nodes: Vec<(String, Node)>,
    attributes: Vec<(String, Attr)>,
    line: usize,
    tag: Option<String>,
    documentation: Option<String>,
}

impl Default for Node {
    /// An `EmptyNode` on line 0.
    fn default() -> Self {
        Node::new(NodeKind::EmptyNode, Vec::new(), Vec::new(), 0)
    }
}

impl Node {
    pub fn new(
        kind: NodeKind,
        nodes: Vec<(String, Node)>,
        attributes: Vec<(String, Attr)>,
        line: usize,
    ) -> Self {
        Node {
            kind,
            nodes,
            attributes,
            line,
            tag: None,
            documentation: None,
        }
    }

    /// A node whose children are numbered `0..n`.
    pub fn with_list(kind: NodeKind, children: Vec<Node>, line: usize) -> Self {
        let nodes = children
            .into_iter()
            .enumerate()
            .map(|(i, n)| (i.to_string(), n))
            .collect();
        Node::new(kind, nodes, Vec::new(), line)
    }

    pub fn kind(&self) -> NodeKind {
        self.kind
    }

    /// `Node::getTemplateLine()`.
    pub fn line(&self) -> usize {
        self.line
    }

    pub fn set_line(&mut self, line: usize) {
        self.line = line;
    }

    /// `Node::getNodeTag()`: the tag that produced the node, if any.
    pub fn tag(&self) -> Option<&str> {
        self.tag.as_deref()
    }

    pub fn set_tag(&mut self, tag: impl Into<String>) {
        self.tag = Some(tag.into());
    }

    pub fn documentation(&self) -> Option<&str> {
        self.documentation.as_deref()
    }

    pub fn set_documentation(&mut self, documentation: Option<String>) {
        self.documentation = documentation;
    }

    // ---- children ----

    pub fn has_node(&self, name: &str) -> bool {
        self.nodes.iter().any(|(k, _)| k == name)
    }

    pub fn node(&self, name: &str) -> Option<&Node> {
        self.nodes.iter().find(|(k, _)| k == name).map(|(_, n)| n)
    }

    pub fn node_mut(&mut self, name: &str) -> Option<&mut Node> {
        self.nodes
            .iter_mut()
            .find(|(k, _)| k == name)
            .map(|(_, n)| n)
    }

    /// `Node::setNode()`: replaces the child in place or appends it.
    pub fn set_node(&mut self, name: impl Into<String>, node: Node) {
        let name = name.into();
        match self.nodes.iter_mut().find(|(k, _)| *k == name) {
            Some(slot) => slot.1 = node,
            None => self.nodes.push((name, node)),
        }
    }

    pub fn remove_node(&mut self, name: &str) -> Option<Node> {
        let at = self.nodes.iter().position(|(k, _)| k == name)?;
        Some(self.nodes.remove(at).1)
    }

    /// Appends a child under the next free numeric key (PHP `$nodes[] = ...`).
    pub fn push_node(&mut self, node: Node) {
        let next = self
            .nodes
            .iter()
            .filter_map(|(k, _)| k.parse::<usize>().ok())
            .max()
            .map_or(0, |m| m + 1);
        self.nodes.push((next.to_string(), node));
    }

    /// `count($node)`.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn children(&self) -> &[(String, Node)] {
        &self.nodes
    }

    pub fn children_mut(&mut self) -> &mut Vec<(String, Node)> {
        &mut self.nodes
    }

    pub fn into_children(self) -> Vec<(String, Node)> {
        self.nodes
    }

    // ---- attributes ----

    pub fn has_attr(&self, name: &str) -> bool {
        self.attributes.iter().any(|(k, _)| k == name)
    }

    pub fn attr(&self, name: &str) -> Option<&Attr> {
        self.attributes
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v)
    }

    pub fn attr_mut(&mut self, name: &str) -> Option<&mut Attr> {
        self.attributes
            .iter_mut()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v)
    }

    pub fn set_attr(&mut self, name: impl Into<String>, value: impl Into<Attr>) {
        let name = name.into();
        let value = value.into();
        match self.attributes.iter_mut().find(|(k, _)| *k == name) {
            Some(slot) => slot.1 = value,
            None => self.attributes.push((name, value)),
        }
    }

    pub fn remove_attr(&mut self, name: &str) -> Option<Attr> {
        let at = self.attributes.iter().position(|(k, _)| k == name)?;
        Some(self.attributes.remove(at).1)
    }

    pub fn attributes(&self) -> &[(String, Attr)] {
        &self.attributes
    }

    /// The `name` attribute as a string (variables, blocks, macros, ...).
    pub fn name_attr(&self) -> Option<&str> {
        self.attr("name").and_then(Attr::as_str)
    }

    /// A boolean attribute, `false` when missing.
    pub fn flag(&self, name: &str) -> bool {
        self.attr(name).and_then(Attr::as_bool).unwrap_or(false)
    }

    /// Internal parser-only state is stored in attributes starting with `_`;
    /// they do not exist in PHP as attributes and are hidden from dumps.
    pub fn is_internal_attr(name: &str) -> bool {
        name.starts_with('_')
    }
}
