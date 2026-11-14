//! `Twig\Extension\SandboxExtension`: the `sandbox` tag.
//!
//! The extension is configured with a security policy. Enforcement belongs to
//! the runtime; for parsing only the tag registration matters, but the policy
//! is kept so that the configured environment mirrors the PHP one.

use crate::env::Extension;
use crate::parser::tags::{SandboxTokenParser, TokenParser};
use std::collections::HashMap;
use std::sync::Arc;

/// `Twig\Sandbox\SecurityPolicy`: the allow-lists.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SecurityPolicy {
    pub allowed_tags: Vec<String>,
    pub allowed_filters: Vec<String>,
    /// Class name to allowed methods.
    pub allowed_methods: HashMap<String, Vec<String>>,
    /// Class name to allowed properties.
    pub allowed_properties: HashMap<String, Vec<String>>,
    pub allowed_functions: Vec<String>,
}

impl SecurityPolicy {
    /// An empty policy: nothing is allowed.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_functions(mut self, functions: &[&str]) -> Self {
        self.allowed_functions = functions.iter().map(|f| (*f).to_owned()).collect();
        self
    }
}

#[derive(Debug, Default, Clone)]
pub struct SandboxExtension {
    policy: SecurityPolicy,
    sandboxed: bool,
}

impl SandboxExtension {
    pub fn new(policy: SecurityPolicy, sandboxed: bool) -> Self {
        Self { policy, sandboxed }
    }

    pub fn policy(&self) -> &SecurityPolicy {
        &self.policy
    }

    /// Whether the sandbox is globally enabled.
    pub fn is_globally_sandboxed(&self) -> bool {
        self.sandboxed
    }
}

impl Extension for SandboxExtension {
    fn name(&self) -> &str {
        "Twig\\Extension\\SandboxExtension"
    }

    fn token_parsers(&self) -> Vec<Arc<dyn TokenParser>> {
        vec![Arc::new(SandboxTokenParser)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_the_sandbox_tag_only() {
        let ext = SandboxExtension::new(SecurityPolicy::new().with_functions(&["dump"]), false);
        let parsers = ext.token_parsers();
        assert_eq!(parsers.len(), 1);
        assert_eq!(parsers[0].tag(), "sandbox");
        assert!(ext.functions().is_empty() && ext.filters().is_empty() && ext.tests().is_empty());
        assert_eq!(ext.policy().allowed_functions, ["dump"]);
        assert!(!ext.is_globally_sandboxed());
        assert_eq!(ext.name(), "Twig\\Extension\\SandboxExtension");
    }
}
