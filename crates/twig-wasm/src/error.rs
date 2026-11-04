//! The plain-data form of an engine error, as handed to the JS wrapper (`TwigError`).

use twig_rs::{Error, ErrorKind};

/// What the JS side needs from a [`twig_rs::Error`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorInfo {
    /// `"syntax"`, `"runtime"`, `"loader"`, `"security"` or `"unsupported"`.
    pub kind: &'static str,
    /// The full Twig message (`... in "page.twig" at line 3.`).
    pub message: String,
    /// The message without template name and position.
    pub raw_message: String,
    pub template_name: Option<String>,
    pub line: Option<usize>,
    pub column: Option<usize>,
    /// For loader errors: the template that could not be found.
    pub missing_template: Option<String>,
}

pub fn kind_name(kind: ErrorKind) -> &'static str {
    match kind {
        ErrorKind::Syntax => "syntax",
        ErrorKind::Runtime => "runtime",
        ErrorKind::Loader => "loader",
        ErrorKind::Security => "security",
        ErrorKind::NotImplemented => "unsupported",
    }
}

impl ErrorInfo {
    pub fn from_error(e: &Error) -> Self {
        let missing_template = (e.kind() == ErrorKind::Loader)
            .then(|| missing_template(e.raw_message()))
            .flatten();
        Self {
            kind: kind_name(e.kind()),
            message: e.to_string(),
            raw_message: e.raw_message().to_owned(),
            template_name: e.template_name().map(str::to_owned),
            line: e.template_line().filter(|l| *l > 0 && *l != usize::MAX),
            column: e.template_column(),
            missing_template,
        }
    }

    /// An error that did not come from the engine (a bad option, a misuse of the API).
    pub fn api(message: impl Into<String>) -> Self {
        let message = message.into();
        Self {
            kind: "api",
            raw_message: message.clone(),
            message,
            template_name: None,
            line: None,
            column: None,
            missing_template: None,
        }
    }
}

/// The name in `Template "x" is not defined.` (the loader's wording for a missing template).
pub fn missing_template(raw: &str) -> Option<String> {
    let rest = raw.strip_prefix("Template \"")?;
    let name = rest.strip_suffix("\" is not defined.")?;
    Some(name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_kinds_and_positions() {
        let e = Error::runtime("Boom.").at_line(3).in_template("page.twig");
        let info = ErrorInfo::from_error(&e);
        assert_eq!(info.kind, "runtime");
        assert_eq!(info.line, Some(3));
        assert_eq!(info.template_name.as_deref(), Some("page.twig"));
        assert_eq!(info.raw_message, "Boom.");
        assert_eq!(info.message, "Boom in \"page.twig\" at line 3.");
        assert_eq!(info.missing_template, None);
    }

    #[test]
    fn unknown_lines_are_dropped() {
        let e = Error::syntax("x").at_line(usize::MAX);
        assert_eq!(ErrorInfo::from_error(&e).line, None);
        assert_eq!(ErrorInfo::from_error(&Error::syntax("x")).line, None);
    }

    #[test]
    fn extracts_the_missing_template_of_loader_errors() {
        let e = Error::loader("Template \"a/b.twig\" is not defined.").at_line(2);
        let info = ErrorInfo::from_error(&e);
        assert_eq!(info.kind, "loader");
        assert_eq!(info.missing_template.as_deref(), Some("a/b.twig"));
        let other = ErrorInfo::from_error(&Error::loader("Unable to read."));
        assert_eq!(other.missing_template, None);
        // Only loader errors carry it.
        let rt = Error::runtime("Template \"a\" is not defined.");
        assert_eq!(ErrorInfo::from_error(&rt).missing_template, None);
    }

    #[test]
    fn api_errors_are_flagged() {
        let info = ErrorInfo::api("bad option");
        assert_eq!((info.kind, info.message.as_str()), ("api", "bad option"));
    }

    #[test]
    fn kind_names_cover_every_kind() {
        assert_eq!(kind_name(ErrorKind::Syntax), "syntax");
        assert_eq!(kind_name(ErrorKind::Loader), "loader");
        assert_eq!(kind_name(ErrorKind::Security), "security");
        assert_eq!(kind_name(ErrorKind::NotImplemented), "unsupported");
    }
}
