use crate::codec::{can_encode, decode_strict, encode_text, lookup_encoding};
use twig_rs::runtime::{Call, Natives, Params};
use twig_rs::value::php;
use twig_rs::{Error, InvalidUtf8, Value};

pub(crate) fn register(natives: &mut Natives) {
    natives.filter(
        "convert_encoding",
        Params::new().req("string").req("to").req("from"),
        |call, args| {
            let to_label = text(call, &args[1])?;
            let from_label = text(call, &args[2])?;
            // PHP's `iconv()` returns false for unknown labels and unrepresentable characters.
            let (Some(to), Some(from)) = (lookup_encoding(&to_label), lookup_encoding(&from_label))
            else {
                return Ok(Value::Bool(false));
            };
            let unicode = match &args[0] {
                Value::Object(object) => match object.as_any().downcast_ref::<InvalidUtf8>() {
                    Some(raw) => decode_strict(raw.bytes(), from),
                    None => Some(text(call, &args[0])?),
                },
                other => {
                    let value = text(call, other)?;
                    if from == encoding_rs::UTF_8 {
                        Some(value)
                    } else {
                        decode_strict(value.as_bytes(), from)
                    }
                }
            };
            let Some(unicode) = unicode.filter(|value| can_encode(value, to)) else {
                return Ok(Value::Bool(false));
            };
            if to == encoding_rs::UTF_8 {
                return Ok(Value::from(unicode));
            }
            Ok(Value::from_bytes(&encode_text(
                &unicode,
                to,
                twig_rs::charset::Unmappable::QuestionMark,
            )))
        },
    );
}

fn text(call: &Call<'_, '_>, value: &Value) -> Result<String, Error> {
    php::to_php_string(&call.interp.environment_access(), value).map_err(Error::from)
}
