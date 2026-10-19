use super::convert::{convert_date, object_value};
use super::interval::IntervalValue;
use crate::runtime::{Natives, Params};
use crate::value::Value;

pub(in crate::ext::core) fn register(n: &mut Natives) {
    n.filter(
        "date",
        Params::new()
            .req("date")
            .opt("format", Value::Null)
            .opt("timezone", Value::Null),
        |c, a| {
            let cfg = c.interp.environment().core_config();
            let (date_format, interval_format) =
                (cfg.date_format.clone(), cfg.interval_format.clone());
            let format = |default: String| match &a[1] {
                Value::Null => Ok(default),
                v => super::super::util::text(c, v),
            };
            if let Value::Object(o) = &a[0]
                && let Some(i) = o.as_any().downcast_ref::<IntervalValue>()
            {
                return Ok(Value::from(i.format(&format(interval_format)?)));
            }
            let f = format(date_format)?;
            Ok(Value::from(convert_date(c, &a[0], &a[2])?.format(&f)))
        },
    );
    n.filter(
        "date_modify",
        Params::new().req("date").req("modifier"),
        |c, a| {
            let d = convert_date(c, &a[0], &Value::Bool(false))?;
            let modifier = super::super::util::text(c, &a[1])?;
            d.modified(&modifier)
                .map(object_value)
                .map_err(|m| super::convert::php_error(c, &m))
        },
    );
    n.function(
        "date",
        Params::new()
            .opt("date", Value::Null)
            .opt("timezone", Value::Null),
        |c, a| Ok(object_value(convert_date(c, &a[0], &a[1])?)),
    );
}
