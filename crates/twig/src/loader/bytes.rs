use super::Loader;
use crate::charset;
use crate::error::Error;
use crate::source::Source;
use std::collections::HashMap;
use std::sync::RwLock;

/// Raw template bytes plus an optional per-template charset override.
type Entry = (Vec<u8>, Option<String>);

/// Templates held as bytes in some charset (GB18030, GBK, Big5, ISO-8859-1, ...), decoded to
/// UTF-8 when they are loaded.
pub struct BytesLoader {
    default_charset: String,
    templates: RwLock<HashMap<String, Entry>>,
}

impl BytesLoader {
    /// `default_charset` applies to templates registered without their own charset.
    pub fn new(default_charset: impl Into<String>) -> Self {
        Self {
            default_charset: default_charset.into(),
            templates: RwLock::new(HashMap::new()),
        }
    }

    /// Registers `name`; `charset` overrides the loader default for this template only.
    pub fn set_template(
        &self,
        name: impl Into<String>,
        bytes: impl Into<Vec<u8>>,
        charset: Option<&str>,
    ) {
        if let Ok(mut t) = self.templates.write() {
            t.insert(name.into(), (bytes.into(), charset.map(str::to_owned)));
        }
    }

    fn lookup(&self, name: &str) -> Option<(Vec<u8>, Option<String>)> {
        self.templates
            .read()
            .ok()
            .and_then(|t| t.get(name).cloned())
    }
}

impl Loader for BytesLoader {
    fn source(&self, name: &str) -> Result<Source, Error> {
        let Some((bytes, own)) = self.lookup(name) else {
            return Err(Error::loader(format!(
                "Template \"{name}\" is not defined."
            )));
        };
        let charset = own.as_deref().unwrap_or(&self.default_charset);
        Ok(Source::new(
            charset::decode_source(&bytes, charset, name)?,
            name,
        ))
    }

    fn exists(&self, name: &str) -> bool {
        self.lookup(name).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_per_template_charsets() {
        let l = BytesLoader::new("GBK");
        l.set_template("gbk", b"{{ '\xD6\xD0\xCE\xC4' }}".to_vec(), None);
        l.set_template("big5", b"\xA4\xA4".to_vec(), Some("Big5"));
        l.set_template("bad", b"\xFF".to_vec(), Some("UTF-8"));
        assert_eq!(
            l.source("gbk").map(|s| s.code().to_owned()).ok().as_deref(),
            Some("{{ '中文' }}")
        );
        assert_eq!(
            l.source("big5")
                .map(|s| s.code().to_owned())
                .ok()
                .as_deref(),
            Some("中")
        );
        assert!(l.source("bad").is_err() && l.source("nope").is_err());
        assert!(l.exists("gbk") && !l.exists("nope"));
    }
}
