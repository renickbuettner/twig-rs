use super::super::util::{s, text};
use crate::runtime::{Natives, Params};

/// `mb_convert_case(MB_CASE_TITLE)`: each word starts upper-case, the rest lower-case.
pub(super) fn register(n: &mut Natives) {
    n.filter("title", Params::new().req("value"), |c, a| {
        let t = text(c, &a[0])?;
        let mut out = String::with_capacity(t.len());
        let mut in_word = false;
        for ch in t.chars() {
            if ch.is_alphabetic() {
                if in_word {
                    out.extend(ch.to_lowercase());
                } else {
                    out.extend(ch.to_uppercase());
                }
                in_word = true;
            } else {
                in_word = in_word && (ch == '\'' || ch == '\u{2019}' || ch.is_numeric());
                out.push(ch);
            }
        }
        Ok(s(out))
    });
}
