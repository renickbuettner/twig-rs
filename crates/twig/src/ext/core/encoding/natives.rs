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
            // PHP's `iconv()` returns false (rendered as nothing) for unknown charsets and for
            // characters it cannot convert; the notices it raises are not reproduced.
            let (Some(to), Some(from)) = (super::lookup(&to_label), super::lookup(&from_label))
            else {
                return Ok(Value::Bool(false));
            };
            let unicode = match &a[0] {
                Value::Object(o) => match o.as_any().downcast_ref::<crate::value::InvalidUtf8>() {
                    Some(raw) => super::decode_strict(raw.bytes(), from),
                    None => Some(text(c, &a[0])?),
                },
                other => {
                    let s = text(c, other)?;
                    if from == encoding_rs::UTF_8 {
                        Some(s)
                    } else {
                        super::decode_strict(s.as_bytes(), from)
                    }
                }
            };
            let Some(unicode) = unicode.filter(|u| super::can_encode(u, to)) else {
                return Ok(Value::Bool(false));
            };
            if to == encoding_rs::UTF_8 {
                return Ok(Value::from(unicode));
            }
            Ok(Value::from_bytes(&super::encode(&unicode, to)))
        },
    );
}
