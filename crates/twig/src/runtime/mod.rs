//! The tree-walking interpreter.

mod api;
mod closure;
mod escape_pass;
mod interp;
mod natives;
mod pcre;
mod scope;
mod template;

pub use api::{RenderOutput, TemplateRef};
pub use closure::Closure;
pub use interp::Interp;
pub use natives::{Arg, Call, Native, NativeFn, Natives, Param, Params, bind, precheck};
pub use scope::{BlockOwner, BlockTable, Scope};
pub use template::Template;
