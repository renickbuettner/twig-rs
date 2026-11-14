//! Function metadata of `CoreExtension::getFunctions()`.

use super::function_parsers::{attribute_function, block_function, parent_function};
use crate::env::Function;

pub(super) fn functions() -> Vec<Function> {
    vec![parent_function(), block_function(), attribute_function()]
}
