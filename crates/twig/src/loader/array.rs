use super::Loader;
use crate::error::Error;
use crate::source::Source;
use std::collections::HashMap;
use std::sync::RwLock;

/// `Twig\Loader\ArrayLoader`: templates held in memory.
#[derive(Default)]
pub struct ArrayLoader {
    templates: RwLock<HashMap<String, String>>,
}

impl ArrayLoader {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_templates<K: Into<String>, V: Into<String>>(
        templates: impl IntoIterator<Item = (K, V)>,
    ) -> Self {
        let loader = Self::new();
        for (name, code) in templates {
            loader.set_template(name, code);
        }
        loader
    }

    pub fn set_template(&self, name: impl Into<String>, code: impl Into<String>) {
        if let Ok(mut t) = self.templates.write() {
            t.insert(name.into(), code.into());
        }
    }
}

impl Loader for ArrayLoader {
    fn source(&self, name: &str) -> Result<Source, Error> {
        let code = self
            .templates
            .read()
            .ok()
            .and_then(|t| t.get(name).cloned());
        match code {
            Some(code) => Ok(Source::new(code, name)),
            None => Err(Error::loader(format!(
                "Template \"{name}\" is not defined."
            ))),
        }
    }

    fn exists(&self, name: &str) -> bool {
        self.templates.read().is_ok_and(|t| t.contains_key(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_and_reports_missing() {
        let l = ArrayLoader::with_templates([("a", "A")]);
        assert_eq!(
            l.source("a").map(|s| s.code().to_owned()).ok().as_deref(),
            Some("A")
        );
        assert!(l.exists("a") && !l.exists("b"));
        let e = l.source("b").err().map(|e| e.to_string());
        assert_eq!(e.as_deref(), Some("Template \"b\" is not defined."));
        l.set_template("b", "B");
        assert!(l.exists("b"));
    }
}
