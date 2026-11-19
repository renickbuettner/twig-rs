//! The environment: configuration, the extension registry and the entry
//! points that turn template source into an AST.

mod callable;
mod environment;
mod extension;
mod module;
mod registry;
#[cfg(test)]
mod tests;

pub use callable::{
    Callable, CallableKind, CallableOptions, DeprecatedCallableInfo, Filter, Function,
    ParserCallable, SafeCallback, Test,
};
pub use environment::{Autoescape, Environment, EnvironmentOptions, StrategyCallback};
pub use extension::Extension;
pub use module::Module;
pub use registry::{ExtensionSet, OrderedMap, match_wildcard};
