//! The `Engine` class: one twig-rs `Environment` behind a JS handle.

use super::callbacks::{self, Kind};
use super::hooks;
use super::loader::JsLoader;
use super::marshal::{to_array, to_value};
use super::options::{flag, function, integer_limit, limit, optional_flag, prop, text};
use super::throw::{self, api_error, engine_error};
use crate::deps::static_dependencies;
use js_sys::{Array as JsArray, Function, Object};
use std::cell::RefCell;
use std::sync::Arc;
use twig_rs::env::{Autoescape, CacheLimit, EnvironmentOptions, Limits, StrategyCallback};
use twig_rs::loader::Loader;
use twig_rs::{Environment, Error, Source};
use wasm_bindgen::prelude::*;

/// Delegates to the loader the engine also keeps a handle on (for `addTemplates`).
struct SharedLoader(Arc<JsLoader>);

impl Loader for SharedLoader {
    fn source(&self, name: &str) -> Result<Source, Error> {
        self.0.source(name)
    }

    fn exists(&self, name: &str) -> bool {
        self.0.exists(name)
    }
    fn is_fresh(&self, name: &str, time: i64) -> Result<bool, Error> {
        self.0.is_fresh(name, time)
    }
}

#[wasm_bindgen]
pub struct Engine {
    env: RefCell<Environment>,
    loader: Arc<JsLoader>,
    on_deprecation: Option<Function>,
    /// Templates whose compile-time deprecations were already reported (PHP reports them once).
    reported: RefCell<std::collections::HashSet<String>>,
}

type JsResult<T> = Result<T, JsValue>;

/// Defaults for untrusted-template safety; `limits: { ... }` overrides each field.
fn read_limits(options: &JsValue) -> Result<Limits, String> {
    let o = prop(options, "limits");
    let d = Limits::default();
    let get = |name: &str, default: Option<f64>| limit(&o, name, default);
    Ok(Limits {
        max_nesting: get("maxNesting", Some(d.max_nesting as f64))?
            .map_or(usize::MAX, |n| n as usize),
        max_steps: get("maxSteps", Some(50_000_000.0))?.map_or(u64::MAX, |n| n as u64),
        max_regex_backtracks: integer_limit(
            &o,
            "maxRegexBacktracks",
            Some(d.max_regex_backtracks),
        )?
        .unwrap_or(usize::MAX),
        max_output_bytes: get("maxOutputBytes", Some(64.0 * 1024.0 * 1024.0))?
            .map_or(usize::MAX, |n| n as usize),
        max_range_elements: get("maxRange", Some(1_000_000.0))?.map_or(usize::MAX, |n| n as usize),
        max_value_depth: get("maxValueDepth", Some(d.max_value_depth as f64))?
            .map_or(usize::MAX, |n| n as usize),
    })
}

fn read_autoescape(v: &JsValue) -> Result<Autoescape, String> {
    if v.is_undefined() {
        return Ok(Autoescape::Strategy("html".to_owned()));
    }
    if v.as_bool() == Some(false) {
        return Ok(Autoescape::Off);
    }
    if let Some(s) = v.as_string() {
        return Ok(if s == "name" {
            Autoescape::Name
        } else {
            Autoescape::Strategy(s)
        });
    }
    if let Some(f) = v.dyn_ref::<Function>() {
        let f = f.clone();
        return Ok(Autoescape::Callback(StrategyCallback::new(move |name| {
            match f.call1(&JsValue::UNDEFINED, &JsValue::from_str(name)) {
                Ok(out) => out.as_string(),
                // StrategyCallback cannot return an error; never interpret an exception as
                // an explicit request to disable escaping.
                Err(_) => Some("html".to_owned()),
            }
        })));
    }
    Err("option \"autoescape\" must be false, \"name\", a strategy name or a function".to_owned())
}

fn build(options: &JsValue) -> Result<(Environment, Arc<JsLoader>), String> {
    let mut opts = EnvironmentOptions {
        autoescape: read_autoescape(&prop(options, "autoescape"))?,
        template_cache_limit: integer_limit(options, "templateCacheBytes", None)?
            .map(CacheLimit::bytes),
        auto_reload: optional_flag(options, "autoReload")?.unwrap_or(false),
        relative_template_names: optional_flag(options, "relativeTemplateNames")?.unwrap_or(false),
        ..EnvironmentOptions::default()
    };
    if let Some(b) = flag(options, "strictVariables") {
        opts.strict_variables = b;
    }
    if let Some(b) = flag(options, "debug") {
        opts.debug = b;
    }
    if let Some(c) = text(options, "charset") {
        opts.charset = c;
    }
    let debug = opts.debug;
    let mut env = Environment::with_options(opts);
    if debug {
        // `dump()` only exists in debug mode.
        let _ = env.add_extension(twig_rs::ext::DebugExtension);
    }
    #[cfg(feature = "encoding")]
    let _ = env.add_extension(twig_encoding::EncodingExtension::new());
    env.set_limits(read_limits(options)?);
    hooks::install(&mut env, options);
    hooks::install_tzdata(&mut env, options);
    if let Some(tz) = text(options, "timezone") {
        hooks::set_timezone(&mut env, &tz)?;
    }
    let loader = Arc::new(JsLoader::default());
    loader.set_user(&prop(options, "loader"))?;
    env.set_loader(SharedLoader(loader.clone()));
    let globals = prop(options, "globals");
    if !globals.is_undefined() && !globals.is_null() {
        for (k, v) in to_array(&globals)?.iter() {
            env.add_global(&k.to_string(), v.clone());
        }
    }
    Ok((env, loader))
}

#[wasm_bindgen]
impl Engine {
    #[wasm_bindgen(constructor)]
    pub fn new(options: JsValue) -> JsResult<Engine> {
        let (env, loader) = build(&options).map_err(api_error)?;
        Ok(Engine {
            env: RefCell::new(env),
            loader,
            on_deprecation: function(&options, "onDeprecation"),
            reported: RefCell::new(std::collections::HashSet::new()),
        })
    }

    pub fn render(&self, name: &str, context: JsValue) -> JsResult<String> {
        let ctx = to_array(&context).map_err(api_error)?;
        throw::clear_cause();
        let env = self.env.borrow();
        let template = env.load(name).map_err(|e| engine_error(&e))?;
        if self.reported.borrow_mut().insert(name.to_owned()) {
            self.report(template.load_deprecations());
        }
        let (result, deprecations) = template.render_collecting(&ctx);
        self.report(&deprecations);
        result.map_err(|e| engine_error(&e))
    }

    #[wasm_bindgen(js_name = renderBlock)]
    pub fn render_block(&self, name: &str, block: &str, context: JsValue) -> JsResult<String> {
        let ctx = to_array(&context).map_err(api_error)?;
        throw::clear_cause();
        let env = self.env.borrow();
        let template = env.load(name).map_err(|e| engine_error(&e))?;
        template
            .render_block(block, &ctx)
            .map_err(|e| engine_error(&e))
    }

    /// Compiles `name` now (surfaces syntax and loader errors) and returns the block names.
    #[wasm_bindgen(js_name = blockNames)]
    pub fn block_names(&self, name: &str) -> JsResult<JsArray> {
        throw::clear_cause();
        let env = self.env.borrow();
        let template = env.load(name).map_err(|e| engine_error(&e))?;
        Ok(template
            .block_names()
            .iter()
            .map(|n| JsValue::from_str(n))
            .collect())
    }

    #[wasm_bindgen(js_name = hasBlock)]
    pub fn has_block(&self, name: &str, block: &str) -> JsResult<bool> {
        let env = self.env.borrow();
        let template = env.load(name).map_err(|e| engine_error(&e))?;
        Ok(template.has_block(block))
    }

    #[wasm_bindgen(js_name = staticDependencies)]
    pub fn static_dependencies(&self, name: &str) -> JsResult<JsArray> {
        let env = self.env.borrow();
        let code = env.template_source(name).map_err(|e| engine_error(&e))?;
        let module = env
            .parse(&Source::new(code, name))
            .map_err(|e| engine_error(&e))?;
        Ok(static_dependencies(module.node())
            .iter()
            .map(|n| JsValue::from_str(n))
            .collect())
    }

    #[wasm_bindgen(js_name = addTemplates)]
    pub fn add_templates(&self, templates: JsValue) -> JsResult<()> {
        if !templates.is_object() {
            return Err(api_error(
                "addTemplates expects an object of name to source",
            ));
        }
        let mut additions = Vec::new();
        for entry in Object::entries(templates.unchecked_ref::<Object>()).iter() {
            let pair = JsArray::from(&entry);
            let (Some(name), Some(code)) = (pair.get(0).as_string(), pair.get(1).as_string())
            else {
                return Err(api_error("every template source must be a string"));
            };
            additions.push((name, code));
        }
        for (name, code) in additions {
            self.loader.add(&name, &code);
        }
        self.env.borrow().clear_cache();
        Ok(())
    }

    #[wasm_bindgen(js_name = clearCache)]
    pub fn clear_cache(&self) {
        self.env.borrow().clear_cache();
        self.reported.borrow_mut().clear();
    }

    #[wasm_bindgen(js_name = setLoader)]
    pub fn set_loader(&self, loader: JsValue) -> JsResult<()> {
        self.loader.set_user(&loader).map_err(api_error)?;
        self.env.borrow().clear_cache();
        Ok(())
    }

    #[wasm_bindgen(js_name = addGlobal)]
    pub fn add_global(&self, name: &str, value: JsValue) -> JsResult<()> {
        let v = to_value(&value).map_err(api_error)?;
        self.modify()?.add_global(name, v);
        Ok(())
    }

    #[wasm_bindgen(js_name = addFilter)]
    pub fn add_filter(&self, name: &str, f: JsValue, options: JsValue) -> JsResult<()> {
        self.add_callable(Kind::Filter, name, &f, &options)
    }

    #[wasm_bindgen(js_name = addFunction)]
    pub fn add_function(&self, name: &str, f: JsValue, options: JsValue) -> JsResult<()> {
        self.add_callable(Kind::Function, name, &f, &options)
    }

    #[wasm_bindgen(js_name = addTest)]
    pub fn add_test(&self, name: &str, f: JsValue, options: JsValue) -> JsResult<()> {
        self.add_callable(Kind::Test, name, &f, &options)
    }

    /// Replaces the timezone (`"UTC"`, an IANA name or `"local"`).
    #[wasm_bindgen(js_name = setTimezone)]
    pub fn set_timezone(&self, name: &str) -> JsResult<()> {
        hooks::set_timezone(&mut *self.modify()?, name).map_err(api_error)
    }
}

impl Engine {
    /// Mutable access, refused while a render is running (a callback calling `addFilter`).
    /// Compiled templates are dropped: they may have resolved the callables being replaced.
    fn modify(&self) -> JsResult<std::cell::RefMut<'_, Environment>> {
        let env = self.env.try_borrow_mut().map_err(|_| {
            api_error("the environment cannot be modified while a template is rendering")
        })?;
        env.clear_cache();
        self.reported.borrow_mut().clear();
        Ok(env)
    }

    fn add_callable(&self, kind: Kind, name: &str, f: &JsValue, options: &JsValue) -> JsResult<()> {
        let f = callbacks::as_function(f).map_err(api_error)?;
        callbacks::register(&mut *self.modify()?, kind, name, f, options).map_err(api_error)
    }

    /// Hands deprecation notices to `onDeprecation`.
    fn report(&self, deprecations: &[twig_rs::Deprecation]) {
        let Some(f) = &self.on_deprecation else {
            return;
        };
        for d in deprecations {
            let _ = f.call1(&JsValue::UNDEFINED, &JsValue::from_str(&d.to_string()));
        }
    }
}
