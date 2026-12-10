//! The synchronous loader bridge: `{ getSource(name), exists?(name) }` plus templates added from JS.

use super::throw::callback_error;
use js_sys::{Function, Reflect};
use std::cell::RefCell;
use std::collections::HashMap;
use twig_rs::loader::Loader;
use twig_rs::{Error, Source};
use wasm_bindgen::{JsCast, JsValue};

/// Templates added with `addTemplates` win over the user loader.
#[derive(Default)]
pub struct JsLoader {
    added: RefCell<HashMap<String, String>>,
    user: RefCell<Option<UserLoader>>,
}

struct UserLoader {
    this: JsValue,
    get_source: Function,
    exists: Option<Function>,
    is_fresh: Option<Function>,
}

impl JsLoader {
    pub fn add(&self, name: &str, code: &str) {
        self.added
            .borrow_mut()
            .insert(name.to_owned(), code.to_owned());
    }

    /// Installs the user loader object; `getSource` is required, `exists` optional.
    pub fn set_user(&self, loader: &JsValue) -> Result<(), String> {
        if loader.is_undefined() || loader.is_null() {
            *self.user.borrow_mut() = None;
            return Ok(());
        }
        let get_source = Reflect::get(loader, &JsValue::from_str("getSource"))
            .ok()
            .and_then(|f| f.dyn_into::<Function>().ok())
            .ok_or("the loader needs a getSource(name) function")?;
        let exists = Reflect::get(loader, &JsValue::from_str("exists"))
            .ok()
            .and_then(|f| f.dyn_into::<Function>().ok());
        let is_fresh = Reflect::get(loader, &JsValue::from_str("isFresh"))
            .ok()
            .and_then(|f| f.dyn_into::<Function>().ok());
        *self.user.borrow_mut() = Some(UserLoader {
            this: loader.clone(),
            get_source,
            is_fresh,
            exists,
        });
        Ok(())
    }

    fn fetch(&self, name: &str) -> Result<Option<String>, Error> {
        let user = self.user.borrow();
        let Some(user) = user.as_ref() else {
            return Ok(None);
        };
        let out = user
            .get_source
            .call1(&user.this, &JsValue::from_str(name))
            .map_err(|e| {
                let message = super::throw::message_of(&e);
                // Remembers the exception so `TwigError.cause` can carry it.
                let _ = callback_error(e);
                Error::loader(format!("Unable to load template \"{name}\": {message}."))
            })?;
        if out.is_null() || out.is_undefined() {
            return Ok(None);
        }
        out.as_string().map(Some).ok_or_else(|| {
            Error::loader(format!(
                "The loader's getSource(\"{name}\") must return a string, null or undefined."
            ))
        })
    }
}

impl Loader for JsLoader {
    fn source(&self, name: &str) -> Result<Source, Error> {
        if let Some(code) = self.added.borrow().get(name) {
            return Ok(Source::new(code.clone(), name));
        }
        match self.fetch(name)? {
            Some(code) => Ok(Source::new(code, name)),
            None => Err(Error::loader(format!(
                "Template \"{name}\" is not defined."
            ))),
        }
    }

    fn exists(&self, name: &str) -> bool {
        if self.added.borrow().contains_key(name) {
            return true;
        }
        let user = self.user.borrow();
        if let Some(UserLoader {
            this,
            exists: Some(f),
            ..
        }) = user.as_ref()
        {
            return f
                .call1(this, &JsValue::from_str(name))
                .map(|v| v.is_truthy())
                .unwrap_or(false);
        }
        drop(user);
        matches!(self.fetch(name), Ok(Some(_)))
    }
    fn is_fresh(&self, name: &str, time: i64) -> Result<bool, Error> {
        if self.added.borrow().contains_key(name) {
            return Ok(true);
        }
        let user = self.user.borrow();
        if let Some(UserLoader {
            this,
            is_fresh: Some(f),
            ..
        }) = user.as_ref()
        {
            let result = f
                .call2(
                    this,
                    &JsValue::from_str(name),
                    &JsValue::from_f64(time as f64),
                )
                .map_err(|e| {
                    let message = super::throw::message_of(&e);
                    let _ = callback_error(e);
                    Error::loader(format!(
                        "Unable to check freshness of template \"{name}\": {message}."
                    ))
                })?;
            return result.as_bool().ok_or_else(|| {
                Error::loader(format!(
                    "The loader's isFresh(\"{name}\", time) must return a boolean."
                ))
            });
        }
        drop(user);
        self.source(name).map(|_| true)
    }
}
