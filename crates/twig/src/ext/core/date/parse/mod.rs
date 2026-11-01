//! A documented subset of PHP's `strtotime()` grammar (timelib's parser), covering what
//! templates realistically pass to `date()`, `date_modify` and `DateTime::modify()`:
//!
//! * `@timestamp`, ISO and slash dates (`2010-10-04`, `2010/10/04`, `10/04/2010`, `04-10-2010`,
//!   `04.10.2010`, `20101004`), textual dates (`4 October 2010`, `October 4, 2010`, `Oct 2010`),
//! * times (`13:45`, `13:45:10.5`, `1pm`, `T13:45:00`) with zone suffixes (`Z`, `UTC`, `+02:00`,
//!   `+0200`, `Europe/Paris`, `EST`),
//! * keywords (`now`, `today`, `midnight`, `noon`, `tomorrow`, `yesterday`),
//! * relative parts (`+1 day`, `-2 weeks`, `3 months ago`, `next month`, `last year`,
//!   `monday`, `next friday`, `last monday`, `first day of next month`, `last day of february`).
//!
//! Everything else is reported with PHP's `Failed to parse time string` message.

mod scanner;
#[cfg(test)]
mod tests;

use super::relative::{DayOf, Relative, WeekdayRel, month_of, unit_of, weekday_of};
use super::zone::Zone;
use scanner::Scanner;

/// The pieces of a parsed time string; `None` fields are left to the base time.
#[derive(Debug, Clone, Default)]
pub struct Parsed {
    /// `@seconds.micros`: an absolute UTC instant.
    pub timestamp: Option<(i64, i64)>,
    /// The year, when the text set one.
    pub year: Option<i64>,
    /// The month, when set.
    pub month: Option<i64>,
    /// The day, when set.
    pub day: Option<i64>,
    /// `(hour, minute, second, micro)`.
    pub time: Option<(i64, i64, i64, i64)>,
    /// The time zone, when set.
    pub zone: Option<Zone>,
    /// The relative adjustments.
    pub rel: Relative,
}

impl Parsed {
    /// Whether the text set a calendar date.
    pub fn has_date(&self) -> bool {
        self.year.is_some() || self.month.is_some() || self.day.is_some()
    }
}

/// A parse failure: position, offending character and timelib's message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// The byte offset of the failure.
    pub position: usize,
    /// The offending character.
    pub ch: char,
    /// What went wrong.
    pub message: &'static str,
}

fn two_digit_year(y: i64, len: usize) -> i64 {
    match (len, y) {
        (1 | 2, 0..=69) => 2000 + y,
        (1 | 2, 70..=99) => 1900 + y,
        _ => y,
    }
}

/// Parses `input`; the empty string means `now`.
pub fn parse(input: &str) -> Result<Parsed, ParseError> {
    let mut s = Scanner {
        chars: input.chars().collect(),
        pos: 0,
    };
    let mut p = Parsed::default();
    loop {
        s.skip_space();
        let Some(c) = s.peek() else { break };
        let start = s.pos;
        match c {
            '@' => timestamp(&mut s, &mut p)?,
            '0'..='9' => numeric(&mut s, &mut p)?,
            '+' | '-' => signed(&mut s, &mut p)?,
            c if c.is_alphabetic() => word(&mut s, &mut p)?,
            _ => return s.fail(start),
        }
    }
    Ok(p)
}

fn timestamp(s: &mut Scanner, p: &mut Parsed) -> Result<(), ParseError> {
    let start = s.pos;
    s.pos += 1;
    let neg = s.eat('-');
    let Some((secs, _)) = s.digits() else {
        return s.fail(start);
    };
    let mut micro = 0;
    if s.eat('.') {
        let from = s.pos;
        let (frac, len) = s.digits().ok_or_else(|| s.error(from))?;
        micro = frac * 10_i64.pow(6u32.saturating_sub(len as u32))
            / 10_i64.pow((len as u32).saturating_sub(6));
    }
    let (secs, micro) = if neg { (-secs, -micro) } else { (secs, micro) };
    p.timestamp = Some((secs, micro));
    p.zone = Some(Zone::from_offset(0));
    Ok(())
}

fn fraction(s: &mut Scanner) -> i64 {
    if matches!(s.peek(), Some('.' | ',')) && s.at(1).is_some_and(|c| c.is_ascii_digit()) {
        s.pos += 1;
        if let Some((frac, len)) = s.digits() {
            return frac * 10_i64.pow(6u32.saturating_sub(len as u32))
                / 10_i64.pow((len as u32).saturating_sub(6));
        }
    }
    0
}

/// `H:MM[:SS[.frac]] [am|pm]` after the hour digits were consumed.
fn clock(s: &mut Scanner, p: &mut Parsed, hour: i64, start: usize) -> Result<(), ParseError> {
    let (mut minute, mut second, mut micro) = (0, 0, 0);
    if s.eat(':') {
        let (m, _) = s.digits().ok_or_else(|| s.error(s.pos))?;
        minute = m;
        if s.eat(':') {
            let (sec, _) = s.digits().ok_or_else(|| s.error(s.pos))?;
            second = sec;
            micro = fraction(s);
        }
    }
    let mut hour = hour;
    let save = s.pos;
    s.skip_space();
    let meridian = s.word();
    match meridian.as_str() {
        "am" | "a.m." | "pm" | "p.m." => {
            if !(1..=12).contains(&hour) {
                return s.fail(start);
            }
            hour %= 12;
            if meridian.starts_with('p') {
                hour += 12;
            }
        }
        _ => s.pos = save,
    }
    if hour > 24 || minute > 59 || second > 60 {
        return s.fail(start);
    }
    p.time = Some((hour, minute, second, micro));
    Ok(())
}

fn ordinal_suffix(s: &mut Scanner) {
    let save = s.pos;
    let w = s.word();
    if !matches!(w.as_str(), "st" | "nd" | "rd" | "th") {
        s.pos = save;
    }
}

fn numeric(s: &mut Scanner, p: &mut Parsed) -> Result<(), ParseError> {
    let start = s.pos;
    let Some((n, len)) = s.digits() else {
        return s.fail(start);
    };
    if len == 4 && (s.peek() == Some('W') || (s.peek() == Some('-') && s.at(1) == Some('W'))) {
        return iso_week(s, p, n);
    }
    match (len, s.peek()) {
        (4, Some('-' | '/')) => {
            let sep = s.peek().unwrap_or('-');
            s.pos += 1;
            let month_at = s.pos;
            let (m, mlen) = s.digits().ok_or_else(|| s.error(s.pos))?;
            if mlen == 2 && m > 12 {
                // timelib reads `YYYY-M` and then trips over the second digit.
                return s.fail(month_at + 1);
            }
            let mut d = 1;
            if s.eat(sep) {
                d = s.digits().ok_or_else(|| s.error(s.pos))?.0;
            }
            (p.year, p.month, p.day) = (Some(n), Some(m), Some(d));
            if matches!(s.peek(), Some('T' | 't')) && s.at(1).is_some_and(|c| c.is_ascii_digit()) {
                s.pos += 1;
            }
        }
        (1 | 2, Some(':')) => clock(s, p, n, start)?,
        (1 | 2, Some('/')) => {
            s.pos += 1;
            let (d, _) = s.digits().ok_or_else(|| s.error(s.pos))?;
            (p.month, p.day) = (Some(n), Some(d));
            if s.eat('/') {
                let (y, l) = s.digits().ok_or_else(|| s.error(s.pos))?;
                p.year = Some(two_digit_year(y, l));
            }
        }
        (1 | 2, Some('-' | '.')) if s.at(1).is_some_and(|c| c.is_ascii_digit()) => {
            let sep = s.peek().unwrap_or('-');
            s.pos += 1;
            let (m, _) = s.digits().ok_or_else(|| s.error(s.pos))?;
            if !s.eat(sep) {
                return s.fail(s.pos);
            }
            let (y, l) = s.digits().ok_or_else(|| s.error(s.pos))?;
            (p.day, p.month, p.year) = (Some(n), Some(m), Some(two_digit_year(y, l)));
        }
        (8, _) => {
            (p.year, p.month, p.day) = (Some(n / 10_000), Some(n / 100 % 100), Some(n % 100));
            // `20101004T101010` (XMLRPC compact): `T` and 4 or 6 digits.
            if matches!(s.peek(), Some('T' | 't')) && s.at(1).is_some_and(|c| c.is_ascii_digit()) {
                s.pos += 1;
                let (t, tlen) = s.digits().ok_or_else(|| s.error(s.pos))?;
                let t = if tlen == 4 { t * 100 } else { t };
                if !matches!(tlen, 4 | 6) {
                    return s.fail(s.pos - 1);
                }
                p.time = Some((t / 10_000, t / 100 % 100, t % 100, 0));
            }
        }
        (1 | 2, _) => {
            ordinal_suffix(s);
            let after = s.pos;
            s.skip_space();
            let w = s.word();
            if let Some(month) = month_of(&w) {
                p.day = Some(n);
                p.month = Some(month);
                s.eat('.');
                year_after(s, p);
            } else if matches!(w.as_str(), "am" | "pm" | "a.m." | "p.m.") {
                s.pos = after;
                clock(s, p, n, start)?;
            } else if let Some(unit) = unit_of(&w) {
                p.rel.add_unit(unit, n);
            } else {
                return s.fail(start);
            }
        }
        _ => return s.fail(start),
    }
    Ok(())
}

/// An optional four-digit year after `4 October` / `October 4,`.
/// `YYYY-Www[-D]` and `YYYYWww[D]` (ISO-8601 week dates), after the four year digits.
fn iso_week(s: &mut Scanner, p: &mut Parsed, year: i64) -> Result<(), ParseError> {
    s.eat('-');
    s.pos += 1; // the `W`
    let at = s.pos;
    let (week, wlen) = s.digits().ok_or_else(|| s.error(at))?;
    let (week, mut day) = if wlen == 3 {
        (week / 10, week % 10)
    } else {
        (week, 1)
    };
    if wlen != 2 && wlen != 3 {
        return s.fail(at);
    }
    if wlen == 2 && s.peek() == Some('-') && s.at(1).is_some_and(|c| c.is_ascii_digit()) {
        s.pos += 1;
        day = s.digits().ok_or_else(|| s.error(s.pos))?.0;
    }
    // Monday of ISO week 1 is the Monday on or before 4 January.
    let jan4 = super::civil::days_from_civil(year, 1, 4);
    let monday1 = jan4 - (super::civil::weekday(jan4) + 6) % 7;
    let (y, m, d) = super::civil::civil_from_days(monday1 + (week - 1) * 7 + (day - 1));
    (p.year, p.month, p.day) = (Some(y), Some(m), Some(d));
    Ok(())
}

fn year_after(s: &mut Scanner, p: &mut Parsed) {
    let save = s.pos;
    s.skip_space();
    if s.peek().is_some_and(|c| c.is_ascii_digit()) {
        let at = s.pos;
        if let Some((y, 4)) = s.digits()
            && s.peek() != Some(':')
        {
            p.year = Some(y);
            return;
        }
        s.pos = at;
    }
    s.pos = save;
}

fn signed(s: &mut Scanner, p: &mut Parsed) -> Result<(), ParseError> {
    let start = s.pos;
    let mut sign = 1;
    while matches!(s.peek(), Some('+' | '-')) {
        if s.peek() == Some('-') {
            sign = -sign;
        }
        s.pos += 1;
    }
    let digits_at = s.pos;
    let Some((n, len)) = s.digits() else {
        return s.fail(start);
    };
    let after = s.pos;
    s.skip_space();
    let w = s.word();
    if let Some(unit) = unit_of(&w) {
        p.rel.add_unit(unit, sign * n);
        return Ok(());
    }
    // Not a relative amount: a zone offset such as `+02:00` or `+0200`.
    s.pos = after;
    if p.zone.is_some() {
        return s.fail(start);
    }
    let text: String = s.chars[start..digits_at].iter().collect();
    let sign_char = if text.ends_with('-') { '-' } else { '+' };
    let mut tail = String::new();
    s.pos = digits_at;
    while s.peek().is_some_and(|c| c.is_ascii_digit() || c == ':') {
        tail.push(s.chars[s.pos]);
        s.pos += 1;
    }
    let _ = len;
    match Zone::parse(&format!("{sign_char}{tail}")) {
        Ok(z) => {
            p.zone = Some(z);
            Ok(())
        }
        Err(_) => s.fail(start),
    }
}

fn word(s: &mut Scanner, p: &mut Parsed) -> Result<(), ParseError> {
    let start = s.pos;
    let w = s.word();
    match w.as_str() {
        "now" => {}
        "t" if s.peek().is_some_and(|c| c.is_ascii_digit()) => {}
        "today" | "midnight" => p.time = Some((0, 0, 0, 0)),
        "noon" => p.time = Some((12, 0, 0, 0)),
        "tomorrow" | "yesterday" => {
            p.time = Some((0, 0, 0, 0));
            p.rel.day += if w == "tomorrow" { 1 } else { -1 };
        }
        "ago" => p.rel.negate(),
        "next" | "last" | "previous" | "this" => return relative_text(s, p, &w, start),
        "first" if lookahead(s, &["day", "of"]) => p.rel.day_of = Some(DayOf::First),
        "first" | "second" | "third" | "fourth" | "fifth" if nth_weekday_of(s, p, &w) => {}
        _ => {
            if let Some(month) = month_of(&w) {
                p.month = Some(month);
                s.eat('.');
                let save = s.pos;
                s.skip_space();
                if s.peek().is_some_and(|c| c.is_ascii_digit()) {
                    let at = s.pos;
                    match s.digits() {
                        Some((d, 1 | 2)) if s.peek() != Some(':') => {
                            p.day = Some(d);
                            ordinal_suffix(s);
                            s.skip_space();
                            year_after(s, p);
                            return Ok(());
                        }
                        Some((y, 4)) => {
                            p.year = Some(y);
                            p.day = Some(1);
                            return Ok(());
                        }
                        _ => s.pos = at,
                    }
                }
                s.pos = save;
            } else if let Some(wd) = weekday_of(&w) {
                p.rel.weekday = Some(WeekdayRel {
                    weekday: wd,
                    behavior: 1,
                });
                p.time = Some((0, 0, 0, 0));
            } else if p.zone.is_none() {
                s.pos = start;
                let name = s.word();
                s.pos = start + name.chars().count();
                let original: String = s.chars[start..s.pos].iter().collect();
                return match Zone::parse(&original) {
                    Ok(z) => {
                        p.zone = Some(z);
                        Ok(())
                    }
                    Err(_) => s.fail(start),
                };
            } else {
                return s.fail(start);
            }
        }
    }
    Ok(())
}

/// Consumes the given words (case-insensitive) if they follow.
fn lookahead(s: &mut Scanner, words: &[&str]) -> bool {
    let save = s.pos;
    for expected in words {
        s.skip_space();
        if s.word() != *expected {
            s.pos = save;
            return false;
        }
    }
    true
}

fn relative_text(
    s: &mut Scanner,
    p: &mut Parsed,
    text: &str,
    start: usize,
) -> Result<(), ParseError> {
    if text == "last" && lookahead(s, &["day", "of"]) {
        p.rel.day_of = Some(DayOf::Last);
        return Ok(());
    }
    if text == "last" && nth_weekday_of(s, p, "last") {
        return Ok(());
    }
    let (amount, behavior) = match text {
        "next" => (1, 0),
        "this" => (0, 1),
        _ => (-1, 0),
    };
    s.skip_space();
    let at = s.pos;
    let w = s.word();
    if let Some(wd) = weekday_of(&w) {
        p.rel.day += (if amount > 0 { amount - 1 } else { amount }) * 7;
        p.rel.weekday = Some(WeekdayRel {
            weekday: wd,
            behavior,
        });
        p.time = Some((0, 0, 0, 0));
        return Ok(());
    }
    match unit_of(&w) {
        Some(unit) => {
            p.rel.add_unit(unit, amount);
            if unit == super::relative::Unit::Week {
                p.rel.week_relative = true;
            }
            Ok(())
        }
        None => {
            let _ = at;
            s.fail(start)
        }
    }
}

/// `first|second|...|last <weekday> of`: consumes the weekday and `of` when they follow.
fn nth_weekday_of(s: &mut Scanner, p: &mut Parsed, ordinal: &str) -> bool {
    let save = s.pos;
    s.skip_space();
    let Some(weekday) = weekday_of(&s.word()) else {
        s.pos = save;
        return false;
    };
    if !lookahead(s, &["of"]) {
        s.pos = save;
        return false;
    }
    let nth = match ordinal {
        "first" => 1,
        "second" => 2,
        "third" => 3,
        "fourth" => 4,
        "fifth" => 5,
        _ => -1,
    };
    p.rel.nth_weekday = Some((nth, weekday));
    p.time = Some((0, 0, 0, 0));
    true
}
