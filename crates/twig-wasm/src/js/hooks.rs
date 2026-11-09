//! Clock, random source and timezone wired to the JS runtime.

use super::options::{function, prop};
use js_sys::{Date, Function, Math};
use twig_rs::Environment;
use wasm_bindgen::{JsCast, JsValue};

/// Installs `now` (ms since the epoch, or a `Date`) and `random` (`[0, 1)`) hooks; the defaults are
/// `Date.now()` and `Math.random()`. Hooks make renders deterministic in tests.
pub fn install(env: &mut Environment, options: &JsValue) {
    match function(options, "now") {
        Some(f) => env.set_clock(move || clock_from(&f)),
        None => env.set_clock(|| split_ms(Date::now())),
    }
    match function(options, "random") {
        Some(f) => env.set_rng(move || word_from(&f)),
        None => env.set_rng(|| word(Math::random())),
    }
}

/// Registers the `tzdata` option (a function from a zone name to TZif bytes or `null`) as the
/// timezone provider; builds with `tzdb` have the database compiled in and never ask it.
#[cfg(feature = "date")]
pub fn install_tzdata(options: &JsValue) {
    let Some(f) = function(options, "tzdata") else {
        return;
    };
    twig_rs::ext::core::date::set_tz_provider(Some(Box::new(move |name| {
        let v = f
            .call1(&JsValue::UNDEFINED, &JsValue::from_str(name))
            .ok()?;
        if v.is_null() || v.is_undefined() {
            return None;
        }
        Some(js_sys::Uint8Array::new(&v).to_vec())
    })));
}

#[cfg(not(feature = "date"))]
pub fn install_tzdata(_options: &JsValue) {}

fn split_ms(ms: f64) -> (i64, i64) {
    let secs = (ms / 1000.0).floor();
    (secs as i64, ((ms - secs * 1000.0) * 1000.0) as i64)
}

fn clock_from(f: &Function) -> (i64, i64) {
    let v = f.call0(&JsValue::UNDEFINED).unwrap_or(JsValue::UNDEFINED);
    let ms = v
        .as_f64()
        .or_else(|| v.dyn_ref::<Date>().map(Date::get_time))
        .unwrap_or_else(Date::now);
    split_ms(ms)
}

fn word(unit: f64) -> u32 {
    (unit.clamp(0.0, 0.999_999_999_999) * 4_294_967_296.0) as u32
}

fn word_from(f: &Function) -> u32 {
    let v = f.call0(&JsValue::UNDEFINED).ok().and_then(|v| v.as_f64());
    word(v.unwrap_or_else(Math::random))
}

/// The IANA name of the runtime's timezone (`Intl`), `UTC` when unknown.
pub fn local_timezone() -> String {
    let format = js_sys::Intl::DateTimeFormat::new(&js_sys::Array::new(), &js_sys::Object::new());
    let options = format.resolved_options();
    prop(&options, "timeZone")
        .as_string()
        .unwrap_or_else(|| "UTC".to_owned())
}

/// Applies the `timezone` option: an IANA name, `"local"` for the runtime's zone.
pub fn set_timezone(env: &mut Environment, name: &str) -> Result<(), String> {
    let zone = if name == "local" {
        local_timezone()
    } else {
        name.to_owned()
    };
    env.set_timezone(&zone)?;
    env.set_default_timezone(&zone)
}
