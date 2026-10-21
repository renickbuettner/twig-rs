use super::super::util::text;
use crate::runtime::{Natives, Params};
use crate::value::Value;

pub(in crate::ext::core) fn register(n: &mut Natives) {
    n.filter(
        "convert_encoding",
        Params::new().req("string").req("to").req("from"),
        |c, a| {
            let to_label = text(c, &a[1])?;
            let from_label = text(c, &a[2])?;
            let to = super::lookup(&to_label).ok_or_else(|| {
                c.error(format!(
                    "mb_convert_encoding(): Argument #2 ($to_encoding) must be a valid encoding, \"{to_label}\" given"
                ))
            })?;
            let from = super::lookup(&from_label).ok_or_else(|| {
                c.error(format!(
                    "mb_convert_encoding(): Argument #3 ($from_encoding) contains invalid encoding \"{from_label}\""
                ))
            })?;
            let unicode = match &a[0] {
                Value::Object(o) => match o.as_any().downcast_ref::<crate::value::InvalidUtf8>() {
                    Some(raw) => super::decode(raw.bytes(), from),
                    None => text(c, &a[0])?,
                },
                other => {
                    let s = text(c, other)?;
                    if from == encoding_rs::UTF_8 {
                        s
                    } else {
                        super::decode(s.as_bytes(), from)
                    }
                }
            };
            if to == encoding_rs::UTF_8 {
                return Ok(Value::from(unicode));
            }
            Ok(Value::from_bytes(&super::encode(&unicode, to)))
        },
    );
}
