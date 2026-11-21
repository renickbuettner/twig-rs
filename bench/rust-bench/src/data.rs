//! JSON file -> twig `Array`, mirroring PHP `json_decode($s, true)`.

use serde_json::Value as J;
use std::path::Path;
use twig_rs::{Array, Value};

fn conv(j: &J) -> Value {
    match j {
        J::Null => Value::Null,
        J::Bool(b) => Value::Bool(*b),
        J::Number(n) => n
            .as_i64()
            .map_or_else(|| Value::Float(n.as_f64().unwrap_or(0.0)), Value::Int),
        J::String(s) => Value::str(s),
        J::Array(a) => Value::list(a.iter().map(conv)),
        J::Object(o) => {
            let mut arr = Array::new();
            for (k, v) in o {
                arr.insert_str(k, conv(v));
            }
            Value::array(arr)
        }
    }
}

pub fn load(path: &Path) -> Result<Array, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let j: J = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let J::Object(o) = &j else {
        return Err("top-level JSON must be an object".into());
    };
    let mut ctx = Array::new();
    for (k, v) in o {
        ctx.insert_str(k, conv(v));
    }
    Ok(ctx)
}
