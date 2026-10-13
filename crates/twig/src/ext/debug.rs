//! `Twig\Extension\DebugExtension`: the `dump()` function.

use crate::env::{Extension, Function};

#[derive(Debug, Default, Clone)]
pub struct DebugExtension;

impl Extension for DebugExtension {
    fn name(&self) -> &str {
        "Twig\\Extension\\DebugExtension"
    }

    fn functions(&self) -> Vec<Function> {
        // `dump()` output is HTML-safe when PHP runs under the CLI SAPI (the oracle does).
        vec![
            Function::new("dump")
                .needs_context()
                .needs_environment()
                .variadic()
                .is_safe(&["html"]),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_dump() {
        let ext = DebugExtension;
        let functions = ext.functions();
        assert_eq!(functions.len(), 1);
        let dump = &functions[0];
        assert_eq!(dump.name(), "dump");
        assert!(dump.requires_context() && dump.requires_environment() && dump.is_variadic());
        assert_eq!(
            dump.options().is_safe.as_deref(),
            Some(&["html".to_owned()][..])
        );
        assert_eq!(ext.name(), "Twig\\Extension\\DebugExtension");
    }
}
