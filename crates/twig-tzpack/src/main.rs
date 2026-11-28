//! `twig-tzpack <out-file>`: writes every IANA zone of `jiff-tzdb` as one binary pack.
//!
//! Layout (little endian), read lazily by `packages/twig-wasm/src/tzdata.js`:
//!
//! ```text
//! "TZP1" | u32 count | count x { u8 name_len, name (UTF-8), u32 offset, u32 len } | data
//! ```
//!
//! `offset` is relative to the start of the data blob; zones that share bytes (aliases) share
//! one blob entry.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::HashMap;
use std::process::ExitCode;

fn pack() -> Result<Vec<u8>, String> {
    let mut names: Vec<&str> = jiff_tzdb::available().collect();
    names.sort_unstable();
    let mut blob: Vec<u8> = Vec::new();
    let mut seen: HashMap<(usize, usize), u32> = HashMap::new();
    let mut entries = Vec::new();
    for name in names {
        let (_, bytes) = jiff_tzdb::get(name).ok_or_else(|| format!("zone {name} vanished"))?;
        let key = (bytes.as_ptr() as usize, bytes.len());
        let offset = match seen.get(&key) {
            Some(o) => *o,
            None => {
                let o = u32::try_from(blob.len()).map_err(|e| e.to_string())?;
                blob.extend_from_slice(bytes);
                seen.insert(key, o);
                o
            }
        };
        let len = u32::try_from(bytes.len()).map_err(|e| e.to_string())?;
        let name_len = u8::try_from(name.len()).map_err(|e| e.to_string())?;
        entries.push((name, name_len, offset, len));
    }
    let mut out = b"TZP1".to_vec();
    out.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    for (name, name_len, offset, len) in &entries {
        out.push(*name_len);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
    }
    out.extend_from_slice(&blob);
    Ok(out)
}

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: twig-tzpack <out-file>");
        return ExitCode::from(2);
    };
    match pack().and_then(|data| std::fs::write(&path, data).map_err(|e| e.to_string())) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("twig-tzpack: {e}");
            ExitCode::FAILURE
        }
    }
}
