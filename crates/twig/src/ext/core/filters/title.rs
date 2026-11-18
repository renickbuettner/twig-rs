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
                    push_title(&mut out, ch);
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

/// Title-cases one character: the Latin digraphs have a distinct titlecase form.
fn push_title(out: &mut String, ch: char) {
    match ch {
        '\u{01C4}'..='\u{01C6}' => out.push('\u{01C5}'),
        '\u{01C7}'..='\u{01C9}' => out.push('\u{01C8}'),
        '\u{01CA}'..='\u{01CC}' => out.push('\u{01CB}'),
        '\u{01F1}'..='\u{01F3}' => out.push('\u{01F2}'),
        c => out.extend(c.to_uppercase()),
    }
}
