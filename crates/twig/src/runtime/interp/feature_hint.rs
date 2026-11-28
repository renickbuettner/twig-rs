//! Names the Cargo feature behind a callable whose native is missing.
//!
//! The metadata of the core extension is always registered, but the natives of `date`,
//! `date_modify`, `date()` and `convert_encoding` only exist when their Cargo feature is on.

/// `(kind, name, feature, enabled)`: callables whose native is gated by a Cargo feature.
const GATED: [(&str, &str, &str, bool); 4] = [
    ("filter", "date", "date", cfg!(feature = "date")),
    ("filter", "date_modify", "date", cfg!(feature = "date")),
    ("function", "date", "date", cfg!(feature = "date")),
    (
        "filter",
        "convert_encoding",
        "encoding",
        cfg!(feature = "encoding"),
    ),
];

/// The `NotImplemented` message for a callable without a native.
pub(super) fn missing_native(kind: &str, name: &str) -> String {
    for (k, n, feature, enabled) in GATED {
        if !enabled && k == kind && n == name {
            return format!(
                "{kind} \"{name}\" requires the \"{feature}\" Cargo feature of twig-rs"
            );
        }
    }
    format!("{kind} {name}")
}

#[cfg(test)]
mod tests {
    use super::missing_native;

    #[test]
    fn ungated_callables_keep_the_plain_message() {
        assert_eq!(missing_native("filter", "nope"), "filter nope");
        assert_eq!(
            missing_native("function", "convert_encoding"),
            "function convert_encoding"
        );
    }

    #[cfg(not(feature = "date"))]
    #[test]
    fn date_callables_name_the_date_feature() {
        let want = |kind: &str, name: &str| {
            format!("{kind} \"{name}\" requires the \"date\" Cargo feature of twig-rs")
        };
        assert_eq!(missing_native("filter", "date"), want("filter", "date"));
        assert_eq!(
            missing_native("filter", "date_modify"),
            want("filter", "date_modify")
        );
        assert_eq!(missing_native("function", "date"), want("function", "date"));
    }

    #[cfg(not(feature = "encoding"))]
    #[test]
    fn convert_encoding_names_the_encoding_feature() {
        assert_eq!(
            missing_native("filter", "convert_encoding"),
            "filter \"convert_encoding\" requires the \"encoding\" Cargo feature of twig-rs"
        );
    }

    #[cfg(feature = "date")]
    #[test]
    fn enabled_features_give_no_hint() {
        assert_eq!(missing_native("filter", "date"), "filter date");
    }
}
