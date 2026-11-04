//! `staticDependencies(name)`: the template names the parser can see literally.
//!
//! Collects the constant names of `extends`, `use`, `include`, `embed`, `import`, `from` and of
//! the `include()` / `source()` functions, including the alternatives of `['a', 'b']` and
//! `cond ? 'a' : 'b'` expressions. Dynamic names (`include var`) are invisible by nature, which is
//! why the loader contract stays synchronous and `renderAsync` retries on missing templates.

use twig_rs::ast::{Attr, Node, NodeKind};

/// The distinct literal template names referenced by `module`, (module header and embedded templates first, then the body in
/// document order).
pub fn static_dependencies(module: &Node) -> Vec<String> {
    let mut out = Vec::new();
    // An explicit stack instead of recursion: the tree is bounded by `Limits::max_nesting`, but
    // there is no reason to spend native stack on it.
    let mut stack: Vec<&Node> = vec![module];
    while let Some(node) = stack.pop() {
        visit(node, &mut out);
        // Reverse so that popping yields document order.
        for (_, child) in node.children().iter().rev() {
            stack.push(child);
        }
        for (_, attr) in node.attributes().iter().rev() {
            if let Attr::Node(embedded) = attr {
                stack.push(embedded);
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|n| seen.insert(n.clone()));
    out
}

fn visit(node: &Node, out: &mut Vec<String>) {
    match node.kind() {
        NodeKind::ModuleNode => {
            if let Some(parent) = node.node("parent") {
                literals(parent, out);
            }
            if let Some(traits) = node.node("traits") {
                for (_, t) in traits.children() {
                    if let Some(template) = t.node("template") {
                        literals(template, out);
                    }
                }
            }
        }
        // The expression of an `embed` is a placeholder; the real parent lives in the embedded module.
        NodeKind::EmbedNode => {}
        NodeKind::IncludeNode | NodeKind::ImportNode => {
            if let Some(expr) = node.node("expr") {
                literals(expr, out);
            }
        }
        NodeKind::FunctionExpression => {
            if matches!(
                node.name_attr(),
                Some("include" | "source" | "include_only")
            ) && let Some(first) = node.node("arguments").and_then(|a| a.children().first())
            {
                literals(&first.1, out);
            }
        }
        _ => {}
    }
}

/// The string constants a name expression can evaluate to.
fn literals(expr: &Node, out: &mut Vec<String>) {
    match expr.kind() {
        NodeKind::ConstantExpression => {
            if let Some(Attr::Str(s)) = expr.attr("value") {
                out.push(s.clone());
            }
        }
        // Array children alternate key, value.
        NodeKind::ArrayExpression => {
            for (i, (_, item)) in expr.children().iter().enumerate() {
                if i % 2 == 1 {
                    literals(item, out);
                }
            }
        }
        NodeKind::ConditionalTernary => {
            for side in ["left", "right"] {
                if let Some(n) = expr.node(side) {
                    literals(n, out);
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use twig_rs::{Environment, Source};

    fn deps(code: &str) -> Vec<String> {
        let env = Environment::new();
        let module = env.parse(&Source::new(code, "t")).expect("parses");
        static_dependencies(module.node())
    }

    #[test]
    fn finds_every_literal_reference_in_order() {
        let code = "{% extends 'base' %}{% use 'traits' %}{% block a %}\
            {% import 'macros' as m %}{% from 'forms' import field %}\
            {% include 'inc' %}{% embed 'card' %}{% block b %}{% endblock %}{% endembed %}\
            {{ include('fn') }}{{ source('raw') }}{% include ['x', 'y'] %}\
            {% include v ? 'p' : 'q' %}{% endblock %}";
        assert_eq!(
            deps(code),
            [
                "base", "traits", "card", "macros", "forms", "inc", "fn", "raw", "x", "y", "p", "q"
            ]
        );
    }

    #[test]
    fn ignores_dynamic_names_and_duplicates() {
        assert_eq!(
            deps("{% include v %}{% include 'a' %}{% include 'a' %}"),
            ["a"]
        );
        assert!(deps("{{ include(name) }}plain").is_empty());
    }

    #[test]
    fn plain_templates_have_none() {
        assert!(deps("hello {{ x }}").is_empty());
    }
}
