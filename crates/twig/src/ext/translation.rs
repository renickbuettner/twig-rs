//! Translation support through the `trans` filter.

use crate::env::{Extension, Filter};
use crate::error::Error;
use crate::runtime::{Natives, Params};
use crate::sync::MaybeSendSync;
use crate::value::{Access, Array, Key, Value, php};
use std::collections::HashMap;
use std::sync::Arc;

/// Translates a message for an optional domain and locale.
pub trait Translator: MaybeSendSync {
    /// Returns the translated message with its argument substitutions applied.
    fn translate(
        &self,
        message: &str,
        arguments: &Array,
        domain: Option<&str>,
        locale: Option<&str>,
    ) -> Result<String, Error>;
}

/// A simple in-memory translator with a default `messages` domain.
#[derive(Debug, Clone, Default)]
pub struct MapTranslator {
    messages: HashMap<String, HashMap<String, String>>,
}

impl MapTranslator {
    /// Creates an empty in-memory translator.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a message to the default `messages` domain.
    pub fn with_message(self, key: impl Into<String>, template: impl Into<String>) -> Self {
        self.with_domain_message("messages", key, template)
    }

    /// Adds a message to `domain`.
    pub fn with_domain_message(
        mut self,
        domain: impl Into<String>,
        key: impl Into<String>,
        template: impl Into<String>,
    ) -> Self {
        self.messages
            .entry(domain.into())
            .or_default()
            .insert(key.into(), template.into());
        self
    }
}

impl Translator for MapTranslator {
    fn translate(
        &self,
        message: &str,
        arguments: &Array,
        domain: Option<&str>,
        _locale: Option<&str>,
    ) -> Result<String, Error> {
        let template = self
            .messages
            .get(domain.unwrap_or("messages"))
            .and_then(|messages| messages.get(message))
            .map(String::as_str)
            .unwrap_or(message);
        let access = Access::open();
        let mut translated = template.to_owned();
        for (key, value) in arguments.iter() {
            if let Key::Str(key) = key {
                let replacement = php::to_php_string(&access, value).map_err(Error::from)?;
                translated = translated.replace(key.as_ref(), &replacement);
            }
        }
        Ok(translated)
    }
}

/// Registers the `trans` filter backed by a translator.
pub struct TranslationExtension {
    translator: Arc<dyn Translator>,
}

impl TranslationExtension {
    /// Creates an extension from an owned translator.
    pub fn new(translator: impl Translator + 'static) -> Self {
        Self::from_arc(Arc::new(translator))
    }

    /// Creates an extension from a shared translator.
    pub fn from_arc(translator: Arc<dyn Translator>) -> Self {
        Self { translator }
    }
}

impl Extension for TranslationExtension {
    fn name(&self) -> &str {
        "translation"
    }

    fn filters(&self) -> Vec<Filter> {
        vec![Filter::new("trans")]
    }

    fn register_natives(&self, natives: &mut Natives) {
        let translator = Arc::clone(&self.translator);
        natives.filter(
            "trans",
            Params::new()
                .req("message")
                .opt("arguments", Value::array(Array::new()))
                .opt("domain", Value::Null)
                .opt("locale", Value::Null),
            move |call, args| {
                let message = args
                    .first()
                    .ok_or_else(|| call.error("The `trans` filter requires a message."))?;
                let access = Access::open();
                let message = php::to_php_string(&access, message).map_err(Error::from)?;
                let empty = Array::new();
                let arguments = match args.get(1) {
                    Some(Value::Null) | None => &empty,
                    Some(Value::Array(arguments)) => arguments,
                    Some(_) => {
                        return Err(call.error(
                            "The `arguments` parameter of the `trans` filter must be an array or null.",
                        ));
                    }
                };
                let domain = optional_string(&access, args.get(2))?;
                let locale = optional_string(&access, args.get(3))?;
                let translated = translator.translate(
                    &message,
                    arguments,
                    domain.as_deref(),
                    locale.as_deref(),
                )?;
                Ok(Value::from(translated))
            },
        );
    }
}

fn optional_string(access: &Access<'_>, value: Option<&Value>) -> Result<Option<String>, Error> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(value) => php::to_php_string(access, value)
            .map(Some)
            .map_err(Error::from),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Environment;

    fn render(translator: impl Translator + 'static, source: &str) -> Result<String, Error> {
        let mut environment = Environment::new();
        environment
            .add_extension(TranslationExtension::new(translator))
            .expect("extension registers");
        environment.create_template(source)?.render(Array::new())
    }

    #[test]
    fn map_translator_uses_domains_and_substitutes_values() {
        let translator = MapTranslator::new()
            .with_message("hello", "Hello %name%")
            .with_domain_message("shop", "hello", "Bonjour %name%");
        let mut arguments = Array::new();
        arguments.insert_str("%name%", Value::str("Ada"));
        assert_eq!(
            translator
                .translate("hello", &arguments, None, None)
                .unwrap(),
            "Hello Ada"
        );
        assert_eq!(
            translator
                .translate("hello", &arguments, Some("shop"), None)
                .unwrap(),
            "Bonjour Ada"
        );
        assert_eq!(
            translator
                .translate("missing", &arguments, None, None)
                .unwrap(),
            "missing"
        );
    }

    #[test]
    fn trans_filter_accepts_argument_and_omitted_lists_and_falls_back() {
        let translator = MapTranslator::new().with_message("hello", "Hello %name%");
        let output = render(
            translator,
            "{{ 'hello'|trans({'%name%': 'Ada'}) }}|{{ 'hello'|trans }}|{{ 'missing'|trans }}",
        )
        .unwrap();
        assert_eq!(output, "Hello Ada|Hello %name%|missing");
    }

    struct LocaleTranslator;

    impl Translator for LocaleTranslator {
        fn translate(
            &self,
            message: &str,
            _arguments: &Array,
            domain: Option<&str>,
            locale: Option<&str>,
        ) -> Result<String, Error> {
            Ok(format!(
                "{message}:{}:{}",
                domain.unwrap_or("-"),
                locale.unwrap_or("-")
            ))
        }
    }

    #[test]
    fn custom_translator_receives_domain_and_locale() {
        assert_eq!(
            render(LocaleTranslator, "{{ 'hello'|trans({}, 'shop', 'fr') }}").unwrap(),
            "hello:shop:fr"
        );
    }

    #[test]
    fn trans_rejects_non_array_arguments() {
        assert!(render(MapTranslator::new(), "{{ 'hello'|trans(true) }}").is_err());
    }
}
