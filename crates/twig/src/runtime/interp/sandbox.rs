//! Sandbox enforcement hooks of the interpreter.

use super::Interp;
use crate::error::Error;
use crate::runtime::template::Template;
use std::sync::Arc;

impl Interp<'_> {
    /// `Template::ensureSecurityChecked()`.
    pub(crate) fn ensure_security_checked(&mut self, _tpl: &Arc<Template>) -> Result<(), Error> {
        Ok(())
    }
}
