//! The single chokepoint for host-object access (plan risk 12).
//!
//! `to_string`, attribute reads and method calls on [`Object`]s are only reachable
//! through [`Access`], which consults the sandbox [`Policy`] first.

use super::php::PhpError;
use super::{Object, Value};
use crate::error::Error;
use crate::sync::MaybeSendSync;

/// The security policy consulted before touching a host object.
pub trait Policy: MaybeSendSync {
    fn check_method_allowed(&self, _object: &dyn Object, _method: &str) -> Result<(), Error> {
        Ok(())
    }

    fn check_property_allowed(&self, _object: &dyn Object, _property: &str) -> Result<(), Error> {
        Ok(())
    }

    /// Called before `__toString` runs on an object.
    fn check_to_string_allowed(&self, _object: &dyn Object) -> Result<(), Error> {
        Ok(())
    }
}

/// Mediates every operation that may reach host code.
#[derive(Clone, Copy, Default)]
pub struct Access<'a> {
    policy: Option<&'a dyn Policy>,
}

impl<'a> Access<'a> {
    /// No sandbox: everything is allowed.
    pub fn open() -> Access<'static> {
        Access { policy: None }
    }

    pub fn with_policy(policy: &'a dyn Policy) -> Self {
        Access {
            policy: Some(policy),
        }
    }

    pub fn is_sandboxed(&self) -> bool {
        self.policy.is_some()
    }

    /// `__toString`, subject to the policy.
    pub fn object_to_string(&self, o: &dyn Object) -> Result<String, PhpError> {
        if let Some(p) = self.policy {
            p.check_to_string_allowed(o)?;
        }
        match o.to_php_string() {
            Some(r) => Ok(r?),
            None => Err(PhpError::exception(
                "Error",
                format!(
                    "Object of class {} could not be converted to string",
                    o.type_name()
                ),
            )),
        }
    }

    /// `checkPropertyAllowed()`: a no-op without a policy.
    pub fn check_property_allowed(&self, o: &dyn Object, name: &str) -> Result<(), Error> {
        match self.policy {
            Some(p) => p.check_property_allowed(o, name),
            None => Ok(()),
        }
    }

    /// `checkMethodAllowed()`: a no-op without a policy.
    pub fn check_method_allowed(&self, o: &dyn Object, name: &str) -> Result<(), Error> {
        match self.policy {
            Some(p) => p.check_method_allowed(o, name),
            None => Ok(()),
        }
    }

    pub fn property(&self, o: &dyn Object, name: &str) -> Result<Option<Value>, Error> {
        if !o.has_property(name) {
            return Ok(None);
        }
        if let Some(p) = self.policy {
            p.check_property_allowed(o, name)?;
        }
        Ok(o.property(name))
    }

    pub fn has_method(&self, o: &dyn Object, name: &str) -> bool {
        o.has_method(name)
    }

    pub fn call_method(
        &self,
        o: &dyn Object,
        name: &str,
        args: &[Value],
    ) -> Result<Option<Value>, Error> {
        if !o.has_method(name) && !o.has_call_magic() {
            return Ok(None);
        }
        if let Some(p) = self.policy {
            p.check_method_allowed(o, name)?;
        }
        o.call_method(name, args).transpose()
    }

    pub fn offset(&self, o: &dyn Object, key: &Value) -> Option<Option<Value>> {
        o.offset(key)
    }

    pub fn iterate(&self, o: &dyn Object) -> Option<Vec<(Value, Value)>> {
        o.iterate()
    }

    pub fn count(&self, o: &dyn Object) -> Option<usize> {
        o.count()
    }
}
