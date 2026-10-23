//! The `Twig\Sandbox\SecurityNotAllowed*Error` family.

use super::{Error, ErrorKind};

/// Which `SecurityError` subclass an [`Error`] of kind [`ErrorKind::Security`] is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecurityDetail {
    Tag(String),
    Filter(String),
    Function(String),
    Test(String),
    Method { class: String, method: String },
    Property { class: String, property: String },
}

impl SecurityDetail {
    /// The PHP class name of the exception.
    pub fn php_class(&self) -> &'static str {
        match self {
            SecurityDetail::Tag(_) => "Twig\\Sandbox\\SecurityNotAllowedTagError",
            SecurityDetail::Filter(_) => "Twig\\Sandbox\\SecurityNotAllowedFilterError",
            SecurityDetail::Function(_) => "Twig\\Sandbox\\SecurityNotAllowedFunctionError",
            SecurityDetail::Test(_) => "Twig\\Sandbox\\SecurityNotAllowedTestError",
            SecurityDetail::Method { .. } => "Twig\\Sandbox\\SecurityNotAllowedMethodError",
            SecurityDetail::Property { .. } => "Twig\\Sandbox\\SecurityNotAllowedPropertyError",
        }
    }
}

impl Error {
    /// A sandbox violation of the given kind with its PHP message.
    pub fn not_allowed(detail: SecurityDetail) -> Self {
        let message = match &detail {
            SecurityDetail::Tag(t) => format!("Tag \"{t}\" is not allowed."),
            SecurityDetail::Filter(f) => format!("Filter \"{f}\" is not allowed."),
            SecurityDetail::Function(f) => format!("Function \"{f}\" is not allowed."),
            SecurityDetail::Test(t) => format!("Test \"{t}\" is not allowed."),
            SecurityDetail::Method { class, method } => {
                format!("Calling \"{method}\" method on a \"{class}\" object is not allowed.")
            }
            SecurityDetail::Property { class, property } => {
                format!("Calling \"{property}\" property on a \"{class}\" object is not allowed.")
            }
        };
        let mut e = Error::new(ErrorKind::Security, message);
        e.security = Some(Box::new(detail));
        e
    }

    /// A `\BadMethodCallException` thrown by a host `__call()`; attribute access on such an
    /// object returns `null` unless strict variables are on.
    pub fn bad_method_call(message: impl Into<String>) -> Self {
        let mut e = Error::runtime(message);
        e.bad_method_call = true;
        e
    }

    pub fn is_bad_method_call(&self) -> bool {
        self.bad_method_call
    }

    /// The subclass of a security error.
    pub fn security_detail(&self) -> Option<&SecurityDetail> {
        self.security.as_deref()
    }

    /// The PHP exception class of this error, including the `SecurityNotAllowed*Error` subclasses.
    pub fn php_class(&self) -> &'static str {
        match &self.security {
            Some(d) => d.php_class(),
            None => self.kind.php_class(),
        }
    }
}
