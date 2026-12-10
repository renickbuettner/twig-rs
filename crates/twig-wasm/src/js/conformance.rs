//! Runs the upstream fixtures through the wasm build (feature `conformance`, test artifact only).

use twig_conformance::fixture::parse;
use twig_conformance::runner::run;
use twig_conformance::status::Status;
use wasm_bindgen::prelude::*;

/// Hands over `conformance/golden/data/<file_name>` (wasm has no file system).
#[wasm_bindgen(js_name = preloadExport)]
pub fn preload_export(file_name: &str, text: &str) {
    twig_conformance::phpdata::export::preload(file_name, text);
}

/// Runs one fixture file; returns `status|reason` with status `pass`, `fail` or `skip`.
#[wasm_bindgen(js_name = runFixture)]
pub fn run_fixture(name: &str, source: &str) -> String {
    // The harness builds its own environments, so the compiled-in zones are this thread's
    // default; an engine registers them on its own environment instead.
    twig_rs::ext::core::date::set_tz_provider(Some(Box::new(|zone| {
        jiff_tzdb::get(zone).map(|(_, bytes)| bytes.to_vec())
    })));
    match parse(name, source) {
        Ok(fixture) => {
            let outcome = run(&fixture);
            let status = match outcome.status {
                Status::Pass => "pass",
                Status::Fail => "fail",
                Status::Skip => "skip",
            };
            format!("{status}|{}", outcome.reason)
        }
        Err(e) => format!("fail|cannot parse fixture: {e}"),
    }
}
