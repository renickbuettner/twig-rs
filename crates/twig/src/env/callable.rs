//! Filter, function and test metadata (`TwigFilter`, `TwigFunction`, `TwigTest`).
//!
//! Only the metadata the parser and the node visitors need lives here; the
//! runtime implementation is attached in a later milestone. Names may contain
//! `*` wildcards (`*_path`), in which case the matched parts are recorded as
//! the dynamic arguments of the resolved callable.

use crate::ast::{Node, NodeKind};
use crate::deprecation::Deprecation;
use crate::error::Error;
use crate::parser::Parser;
use std::fmt;
use std::ops::Deref;
use std::sync::Arc;

/// The kind of a callable, used in deprecation messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallableKind {
    Filter,
    Function,
    Test,
}

impl CallableKind {
    pub fn as_str(self) -> &'static str {
        match self {
            CallableKind::Filter => "filter",
            CallableKind::Function => "function",
            CallableKind::Test => "test",
        }
    }
}

/// `Twig\DeprecatedCallableInfo`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeprecatedCallableInfo {
    pub package: String,
    pub version: String,
    pub alt_name: Option<String>,
    pub alt_package: Option<String>,
    pub alt_version: Option<String>,
}

impl DeprecatedCallableInfo {
    pub fn new(package: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            package: package.into(),
            version: version.into(),
            alt_name: None,
            alt_package: None,
            alt_version: None,
        }
    }

    /// The deprecation Twig triggers when the callable is used.
    pub fn deprecation(
        &self,
        kind: CallableKind,
        name: &str,
        file: Option<&str>,
        line: Option<usize>,
    ) -> Deprecation {
        let mut ty = kind.as_str().to_owned();
        if let Some(first) = ty.get_mut(0..1) {
            first.make_ascii_uppercase();
        }
        let mut message = format!("Twig {ty} \"{name}\" is deprecated");
        if let Some(alt) = self.alt_name.as_deref().filter(|a| !a.is_empty()) {
            message.push_str(&format!("; use \"{alt}\""));
            if let Some(pkg) = self.alt_package.as_deref().filter(|p| !p.is_empty()) {
                message.push_str(&format!(" from the \"{pkg}\" package"));
            }
            if let Some(v) = self.alt_version.as_deref().filter(|v| !v.is_empty()) {
                message.push_str(&format!(" (available since version {v})"));
            }
            message.push_str(" instead");
        }
        if let Some(file) = file.filter(|f| !f.is_empty()) {
            message.push_str(&format!(" in {file}"));
            if let Some(line) = line.filter(|l| *l > 0) {
                message.push_str(&format!(" at line {line}"));
            }
        }
        message.push('.');
        Deprecation::new(self.package.clone(), self.version.clone(), message)
    }
}

/// A function that parses its own arguments (`parser_callable`).
///
/// Receives the parser, the parsed arguments (a `Nodes` node, keys are
/// positions or names) and the line of the call.
pub type ParserCallable =
    Arc<dyn Fn(&mut Parser<'_>, Node, usize) -> Result<Node, Error> + Send + Sync>;

/// Computes the `is_safe` strategies from the filter/function arguments.
pub type SafeCallback = Arc<dyn Fn(&Node) -> Vec<String> + Send + Sync>;

/// The option set shared by filters, functions and tests.
#[derive(Clone, Default)]
pub struct CallableOptions {
    pub needs_environment: bool,
    pub needs_context: bool,
    pub needs_charset: bool,
    pub needs_is_sandboxed: bool,
    pub is_variadic: bool,
    pub always_allowed_in_sandbox: bool,
    pub deprecation_info: Option<DeprecatedCallableInfo>,
    /// `is_safe`: `None` when the option is not set.
    pub is_safe: Option<Vec<String>>,
    pub is_safe_callback: Option<SafeCallback>,
    pub pre_escape: Option<String>,
    pub preserves_safety: Option<Vec<String>>,
    /// `node_class`: `None` selects the default node class of the callable type.
    pub node_class: Option<NodeKind>,
    pub parser_callable: Option<ParserCallable>,
    /// Tests only: the test takes exactly one argument without parentheses.
    pub one_mandatory_argument: bool,
}

impl fmt::Debug for CallableOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CallableOptions")
            .field("needs_environment", &self.needs_environment)
            .field("needs_context", &self.needs_context)
            .field("needs_charset", &self.needs_charset)
            .field("needs_is_sandboxed", &self.needs_is_sandboxed)
            .field("is_variadic", &self.is_variadic)
            .field("always_allowed_in_sandbox", &self.always_allowed_in_sandbox)
            .field("deprecation_info", &self.deprecation_info)
            .field("is_safe", &self.is_safe)
            .field("is_safe_callback", &self.is_safe_callback.is_some())
            .field("pre_escape", &self.pre_escape)
            .field("preserves_safety", &self.preserves_safety)
            .field("node_class", &self.node_class)
            .field("parser_callable", &self.parser_callable.is_some())
            .field("one_mandatory_argument", &self.one_mandatory_argument)
            .finish()
    }
}

impl PartialEq for CallableOptions {
    fn eq(&self, o: &Self) -> bool {
        self.needs_environment == o.needs_environment
            && self.needs_context == o.needs_context
            && self.needs_charset == o.needs_charset
            && self.needs_is_sandboxed == o.needs_is_sandboxed
            && self.is_variadic == o.is_variadic
            && self.always_allowed_in_sandbox == o.always_allowed_in_sandbox
            && self.deprecation_info == o.deprecation_info
            && self.is_safe == o.is_safe
            && self.is_safe_callback.is_some() == o.is_safe_callback.is_some()
            && self.pre_escape == o.pre_escape
            && self.preserves_safety == o.preserves_safety
            && self.node_class == o.node_class
            && self.parser_callable.is_some() == o.parser_callable.is_some()
            && self.one_mandatory_argument == o.one_mandatory_argument
    }
}

/// What `AbstractTwigCallable` holds, shared by the three callable types.
#[derive(Debug, Clone, PartialEq)]
pub struct Callable {
    kind: CallableKind,
    name: String,
    dynamic_name: String,
    arguments: Vec<String>,
    options: CallableOptions,
}

impl Callable {
    fn new(kind: CallableKind, name: &str, options: CallableOptions) -> Self {
        Callable {
            kind,
            name: name.to_owned(),
            dynamic_name: name.to_owned(),
            arguments: Vec::new(),
            options,
        }
    }

    pub fn kind(&self) -> CallableKind {
        self.kind
    }

    /// The name used in the template (the concrete name for wildcard matches).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The registered name (with the `*` wildcards).
    pub fn dynamic_name(&self) -> &str {
        &self.dynamic_name
    }

    /// The parts matched by the `*` wildcards.
    pub fn arguments(&self) -> &[String] {
        &self.arguments
    }

    pub fn options(&self) -> &CallableOptions {
        &self.options
    }

    pub fn requires_environment(&self) -> bool {
        self.options.needs_environment
    }

    pub fn requires_context(&self) -> bool {
        self.options.needs_context
    }

    pub fn requires_charset(&self) -> bool {
        self.options.needs_charset
    }

    pub fn requires_is_sandboxed(&self) -> bool {
        self.options.needs_is_sandboxed
    }

    pub fn is_variadic(&self) -> bool {
        self.options.is_variadic
    }

    pub fn is_always_allowed_in_sandbox(&self) -> bool {
        self.options.always_allowed_in_sandbox
    }

    pub fn is_deprecated(&self) -> bool {
        self.options.deprecation_info.is_some()
    }

    /// The deprecation to report when the callable is used, if it is deprecated.
    pub fn deprecation(&self, file: Option<&str>, line: Option<usize>) -> Option<Deprecation> {
        self.options
            .deprecation_info
            .as_ref()
            .map(|info| info.deprecation(self.kind, &self.name, file, line))
    }

    /// `withDynamicArguments()`: a copy bound to a concrete name.
    pub fn with_dynamic_arguments(&self, name: &str, arguments: Vec<String>) -> Self {
        let mut copy = self.clone();
        copy.name = name.to_owned();
        copy.arguments = arguments;
        copy
    }

    /// `getMinimalNumberOfRequiredArguments()`.
    pub fn minimal_number_of_required_arguments(&self) -> usize {
        let o = &self.options;
        usize::from(o.needs_charset)
            + usize::from(o.needs_environment)
            + usize::from(o.needs_context)
            + usize::from(o.needs_is_sandboxed)
            + self.arguments.len()
            + usize::from(self.kind != CallableKind::Function)
    }
}

macro_rules! callable_type {
    ($(#[$doc:meta])* $name:ident, $kind:expr) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq)]
        pub struct $name(Callable);

        impl $name {
            pub fn new(name: &str) -> Self {
                Self(Callable::new($kind, name, CallableOptions::default()))
            }

            pub fn with_options(name: &str, options: CallableOptions) -> Self {
                Self(Callable::new($kind, name, options))
            }

            /// A copy bound to a concrete name (see [`Callable::with_dynamic_arguments`]).
            pub fn with_dynamic_arguments(&self, name: &str, arguments: Vec<String>) -> Self {
                Self(self.0.with_dynamic_arguments(name, arguments))
            }

            fn options_mut(&mut self) -> &mut CallableOptions {
                &mut self.0.options
            }

            pub fn needs_environment(mut self) -> Self {
                self.options_mut().needs_environment = true;
                self
            }

            pub fn needs_context(mut self) -> Self {
                self.options_mut().needs_context = true;
                self
            }

            pub fn needs_charset(mut self) -> Self {
                self.options_mut().needs_charset = true;
                self
            }

            pub fn needs_is_sandboxed(mut self) -> Self {
                self.options_mut().needs_is_sandboxed = true;
                self
            }

            pub fn variadic(mut self) -> Self {
                self.options_mut().is_variadic = true;
                self
            }

            pub fn always_allowed_in_sandbox(mut self) -> Self {
                self.options_mut().always_allowed_in_sandbox = true;
                self
            }

            pub fn deprecated(mut self, info: DeprecatedCallableInfo) -> Self {
                self.options_mut().deprecation_info = Some(info);
                self
            }

            pub fn node_class(mut self, kind: NodeKind) -> Self {
                self.options_mut().node_class = Some(kind);
                self
            }
        }

        impl Deref for $name {
            type Target = Callable;

            fn deref(&self) -> &Callable {
                &self.0
            }
        }
    };
}

callable_type!(
    /// `Twig\TwigFilter`.
    Filter,
    CallableKind::Filter
);
callable_type!(
    /// `Twig\TwigFunction`.
    Function,
    CallableKind::Function
);
callable_type!(
    /// `Twig\TwigTest`.
    Test,
    CallableKind::Test
);

impl Filter {
    pub fn is_safe(mut self, strategies: &[&str]) -> Self {
        self.options_mut().is_safe = Some(strategies.iter().map(|s| (*s).to_owned()).collect());
        self
    }

    pub fn is_safe_callback(mut self, callback: SafeCallback) -> Self {
        self.options_mut().is_safe_callback = Some(callback);
        self
    }

    pub fn pre_escape(mut self, strategy: &str) -> Self {
        self.options_mut().pre_escape = Some(strategy.to_owned());
        self
    }

    pub fn preserves_safety(mut self, strategies: &[&str]) -> Self {
        self.options_mut().preserves_safety =
            Some(strategies.iter().map(|s| (*s).to_owned()).collect());
        self
    }

    /// `getNodeClass()`: the node built for a call of this filter.
    pub fn node_kind(&self) -> NodeKind {
        self.options()
            .node_class
            .unwrap_or(NodeKind::FilterExpression)
    }

    /// `getPreEscape()`.
    pub fn pre_escape_strategy(&self) -> Option<&str> {
        self.options().pre_escape.as_deref()
    }

    /// `getSafe()`: the strategies the filter result is safe for.
    pub fn safe_strategies(&self, args: &Node) -> Vec<String> {
        let o = self.options();
        if let Some(safe) = &o.is_safe {
            return safe.clone();
        }
        match &o.is_safe_callback {
            Some(callback) => callback(args),
            None => Vec::new(),
        }
    }

    /// `getPreservesSafety()`.
    pub fn preserved_safety(&self) -> &[String] {
        self.options().preserves_safety.as_deref().unwrap_or(&[])
    }
}

impl Function {
    pub fn is_safe(mut self, strategies: &[&str]) -> Self {
        self.options_mut().is_safe = Some(strategies.iter().map(|s| (*s).to_owned()).collect());
        self
    }

    pub fn is_safe_callback(mut self, callback: SafeCallback) -> Self {
        self.options_mut().is_safe_callback = Some(callback);
        self
    }

    pub fn parser_callable(mut self, callable: ParserCallable) -> Self {
        self.options_mut().parser_callable = Some(callable);
        self
    }

    /// `getNodeClass()`: the node built for a call of this function.
    pub fn node_kind(&self) -> NodeKind {
        self.options()
            .node_class
            .unwrap_or(NodeKind::FunctionExpression)
    }

    pub fn safe_strategies(&self, args: &Node) -> Vec<String> {
        let o = self.options();
        if let Some(safe) = &o.is_safe {
            return safe.clone();
        }
        match &o.is_safe_callback {
            Some(callback) => callback(args),
            None => Vec::new(),
        }
    }
}

impl Test {
    pub fn one_mandatory_argument(mut self) -> Self {
        self.options_mut().one_mandatory_argument = true;
        self
    }

    /// `hasOneMandatoryArgument()`.
    pub fn has_one_mandatory_argument(&self) -> bool {
        self.options().one_mandatory_argument
    }

    /// `getNodeClass()`: the node built for a use of this test.
    pub fn node_kind(&self) -> NodeKind {
        self.options()
            .node_class
            .unwrap_or(NodeKind::TestExpression)
    }
}
