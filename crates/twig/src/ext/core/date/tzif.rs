//! Minimal RFC 8536 TZif and POSIX-TZ reader used by the date extension.

use super::civil::{Local, civil_from_days, days_from_civil, days_in_month, is_leap, weekday};
use super::zone::OffsetInfo;

#[derive(Debug, Clone)]
pub(super) struct LocalType {
    pub(super) utoff: i32,
    pub(super) is_dst: bool,
    pub(super) abbr: String,
}
#[derive(Debug, Clone)]
struct Rule {
    date: RuleDate,
    seconds: i32,
}
#[derive(Debug, Clone)]
enum RuleDate {
    Month { month: i64, week: i64, weekday: i64 },
    JulianNoLeap(i64),
    DayOfYear(i64),
}
#[derive(Debug, Clone)]
struct PosixTz {
    standard: (String, i32),
    daylight: Option<(String, i32)>,
    rules: Option<(Rule, Rule)>,
}
#[derive(Debug, Clone)]
pub(super) struct Tzif {
    transitions: Vec<i64>,
    transition_types: Vec<u8>,
    types: Vec<LocalType>,
    pre_transition_type: usize,
    posix: Option<PosixTz>,
}
#[derive(Clone, Copy)]
struct Counts {
    isut: usize,
    isstd: usize,
    leap: usize,
    time: usize,
    kind: usize,
    chars: usize,
}

#[rustfmt::skip]
impl Tzif {
    pub(super) fn parse(bytes: &[u8]) -> Result<Tzif, String> {
        let (version, counts) = header(bytes, 0)?;
        let (first, end) = parse_block(bytes, 44, counts, 4)?;
        if version == 0 { return Ok(first); }
        let (wide_version, wide_counts) = header(bytes, end)?;
        if wide_version != version { return Err("inconsistent TZif versions".to_owned()); }
        let (mut tz, end) = parse_block(bytes, end + 44, wide_counts, 8)?;
        let footer = bytes.get(end..).ok_or_else(|| "truncated TZif footer".to_owned())?;
        if footer.len() < 2 || footer.first() != Some(&b'\n') || footer.last() != Some(&b'\n') {
            return Err("invalid TZif footer".to_owned());
        }
        let footer = std::str::from_utf8(&footer[1..footer.len() - 1])
            .map_err(|_| "invalid TZif footer encoding".to_owned())?;
        tz.posix = if footer.is_empty() { None } else { Some(parse_posix(footer)?) };
        Ok(tz)
    }

    pub(super) fn utc() -> Tzif {
        Tzif { transitions: Vec::new(), transition_types: Vec::new(),
            types: vec![LocalType { utoff: 0, is_dst: false, abbr: "UTC".to_owned() }],
            pre_transition_type: 0, posix: None }
    }

    pub(super) fn offset_info(&self, ts: i64) -> OffsetInfo {
        if let Some(posix) = &self.posix
            && (self.transitions.is_empty() || self.transitions.last().is_some_and(|last| ts >= *last))
        {
            let (abbr, offset, dst) = posix.info_at(ts);
            return OffsetInfo { offset: i64::from(offset), dst, abbreviation: abbr };
        }
        let i = self.transitions.partition_point(|t| *t <= ts);
        let ty = if i == 0 { self.pre_transition_type } else { usize::from(self.transition_types[i - 1]) };
        let ty = &self.types[ty];
        OffsetInfo { offset: i64::from(ty.utoff), dst: ty.is_dst, abbreviation: ty.abbr.clone() }
    }

    pub(super) fn local_to_timestamp(&self, local: &Local) -> i64 {
        let wall = local.as_utc_seconds();
        let mut offsets: Vec<i64> = self.types.iter().map(|ty| i64::from(ty.utoff)).collect();
        if let Some(posix) = &self.posix {
            offsets.push(i64::from(posix.standard.1));
            if let Some((_, offset)) = &posix.daylight { offsets.push(i64::from(*offset)); }
        }
        let mut first = None;
        for offset in &offsets {
            let candidate = wall.saturating_sub(*offset);
            if self.offset_info(candidate).offset == *offset {
                first = Some(first.map_or(candidate, |old: i64| old.min(candidate)));
            }
        }
        if let Some(ts) = first { return ts; }
        for offset in &offsets {
            let i = self.transitions.partition_point(|t| *t < wall.saturating_sub(*offset));
            for i in [i.checked_sub(1), (i < self.transitions.len()).then_some(i)].into_iter().flatten() {
                if let Some(ts) = self.transition_gap(wall, i) { return ts; }
            }
        }
        if let Some(posix) = &self.posix {
            let (year, _, _) = civil_from_days(wall.div_euclid(86_400));
            for y in [year.saturating_sub(1), year, year.saturating_add(1)] {
                if let Some(events) = posix.transitions_in(y) {
                    for (at, old, new, _) in events {
                        if let Some(ts) = gap_timestamp(wall, at, old, new)
                            && self.transitions.last().is_none_or(|last| ts >= *last)
                        { return ts; }
                    }
                }
            }
        }
        wall.saturating_sub(self.offset_info(wall).offset)
    }

    fn transition_gap(&self, wall: i64, i: usize) -> Option<i64> {
        let at = *self.transitions.get(i)?;
        let old_i = if i == 0 { self.pre_transition_type } else { usize::from(*self.transition_types.get(i - 1)?) };
        let new_i = usize::from(*self.transition_types.get(i)?);
        gap_timestamp(wall, at, i64::from(self.types.get(old_i)?.utoff), i64::from(self.types.get(new_i)?.utoff))
    }
}

fn gap_timestamp(wall: i64, at: i64, old: i64, new: i64) -> Option<i64> {
    (new > old && wall >= at.saturating_add(old) && wall < at.saturating_add(new))
        .then(|| wall.saturating_sub(old))
}

#[rustfmt::skip]
fn header(bytes: &[u8], at: usize) -> Result<(u8, Counts), String> {
    let h = bytes.get(at..at.checked_add(44).ok_or_else(|| "invalid TZif header".to_owned())?)
        .ok_or_else(|| "truncated TZif header".to_owned())?;
    if h.get(..4) != Some(b"TZif") { return Err("invalid TZif magic".to_owned()); }
    let version = h[4];
    if !matches!(version, 0 | b'2' | b'3') { return Err("unsupported TZif version".to_owned()); }
    let count = |i: usize| -> Result<usize, String> {
        let raw: [u8; 4] = h.get(i..i + 4).ok_or_else(|| "truncated TZif counts".to_owned())?
            .try_into().map_err(|_| "invalid TZif count".to_owned())?;
        usize::try_from(u32::from_be_bytes(raw)).map_err(|_| "invalid TZif count".to_owned())
    };
    let c = Counts { isut: count(20)?, isstd: count(24)?, leap: count(28)?, time: count(32)?, kind: count(36)?, chars: count(40)? };
    if c.kind == 0 || c.kind > 256 || c.chars == 0 || (c.isstd != 0 && c.isstd != c.kind)
        || (c.isut != 0 && c.isut != c.kind) { return Err("invalid TZif counts".to_owned()); }
    Ok((version, c))
}

#[rustfmt::skip]
fn parse_block(bytes: &[u8], start: usize, c: Counts, width: usize) -> Result<(Tzif, usize), String> {
    let len = c.time.checked_mul(width).and_then(|n| n.checked_add(c.time))
        .and_then(|n| n.checked_add(c.kind.checked_mul(6)?)).and_then(|n| n.checked_add(c.chars))
        .and_then(|n| n.checked_add(c.leap.checked_mul(width + 4)?))
        .and_then(|n| n.checked_add(c.isstd)).and_then(|n| n.checked_add(c.isut))
        .ok_or_else(|| "oversized TZif block".to_owned())?;
    let end = start.checked_add(len).ok_or_else(|| "oversized TZif block".to_owned())?;
    if bytes.get(start..end).is_none() { return Err("truncated TZif data block".to_owned()); }
    let mut at = start;
    let mut transitions = Vec::with_capacity(c.time);
    for _ in 0..c.time {
        let raw = take(bytes, &mut at, width)?;
        transitions.push(if width == 4 {
            i64::from(i32::from_be_bytes(raw.try_into().map_err(|_| "invalid transition".to_owned())?))
        } else { i64::from_be_bytes(raw.try_into().map_err(|_| "invalid transition".to_owned())?) });
    }
    if transitions.windows(2).any(|p| p[0] >= p[1]) { return Err("unordered TZif transitions".to_owned()); }
    let transition_types = take(bytes, &mut at, c.time)?.to_vec();
    if transition_types.iter().any(|i| usize::from(*i) >= c.kind) { return Err("invalid TZif transition type".to_owned()); }
    let mut raw_types = Vec::with_capacity(c.kind);
    for _ in 0..c.kind {
        let raw = take(bytes, &mut at, 6)?;
        let offset = i32::from_be_bytes(raw[..4].try_into().map_err(|_| "invalid local type".to_owned())?);
        let dst = raw[4];
        let abbr = usize::from(raw[5]);
        if dst > 1 || abbr >= c.chars { return Err("invalid TZif local type".to_owned()); }
        raw_types.push((offset, dst == 1, abbr));
    }
    let chars = take(bytes, &mut at, c.chars)?;
    let mut types = Vec::with_capacity(c.kind);
    for (utoff, is_dst, index) in raw_types {
        let suffix = chars.get(index..).ok_or_else(|| "invalid TZif abbreviation index".to_owned())?;
        let size = suffix.iter().position(|b| *b == 0).ok_or_else(|| "unterminated TZif abbreviation".to_owned())?;
        let abbr = std::str::from_utf8(&suffix[..size]).map_err(|_| "invalid TZif abbreviation".to_owned())?;
        types.push(LocalType { utoff, is_dst, abbr: abbr.to_owned() });
    }
    take(bytes, &mut at, c.leap.checked_mul(width + 4).ok_or_else(|| "oversized TZif leap table".to_owned())?)?;
    let std = take(bytes, &mut at, c.isstd)?;
    let utc = take(bytes, &mut at, c.isut)?;
    if std.iter().chain(utc).any(|flag| *flag > 1) { return Err("invalid TZif indicator".to_owned()); }
    let pre_transition_type = types.iter().position(|ty| !ty.is_dst).unwrap_or(0);
    Ok((Tzif { transitions, transition_types, types, pre_transition_type, posix: None }, end))
}

fn take<'a>(bytes: &'a [u8], at: &mut usize, len: usize) -> Result<&'a [u8], String> {
    let end = at
        .checked_add(len)
        .ok_or_else(|| "oversized TZif field".to_owned())?;
    let slice = bytes
        .get(*at..end)
        .ok_or_else(|| "truncated TZif data block".to_owned())?;
    *at = end;
    Ok(slice)
}

#[rustfmt::skip]
fn parse_posix(input: &str) -> Result<PosixTz, String> {
    let mut p = PosixParser { bytes: input.as_bytes(), at: 0 };
    let standard = p.abbreviation()?;
    let standard_offset = p.offset(true)?;
    if p.at == p.bytes.len() {
        return Ok(PosixTz { standard: (standard, standard_offset), daylight: None, rules: None });
    }
    let daylight = p.abbreviation()?;
    let daylight_offset = if p.peek().is_some_and(|b| b.is_ascii_digit() || b == b'+' || b == b'-') {
        p.offset(true)?
    } else { standard_offset.saturating_add(3600) };
    let rules = if p.take(b',') {
        let start = p.rule()?;
        p.expect(b',')?;
        Some((start, p.rule()?))
    } else { None };
    if p.at != p.bytes.len() { return Err("invalid POSIX TZ string".to_owned()); }
    Ok(PosixTz { standard: (standard, standard_offset), daylight: Some((daylight, daylight_offset)), rules })
}

struct PosixParser<'a> {
    bytes: &'a [u8],
    at: usize,
}

#[rustfmt::skip]
impl PosixParser<'_> {
    fn peek(&self) -> Option<u8> { self.bytes.get(self.at).copied() }
    fn take(&mut self, b: u8) -> bool {
        if self.peek() == Some(b) { self.at += 1; true } else { false }
    }
    fn expect(&mut self, b: u8) -> Result<(), String> {
        self.take(b).then_some(()).ok_or_else(|| "invalid POSIX TZ rule".to_owned())
    }
    fn digits(&mut self) -> Result<i64, String> {
        let start = self.at;
        while self.peek().is_some_and(|b| b.is_ascii_digit()) { self.at += 1; }
        if self.at == start { return Err("expected POSIX TZ number".to_owned()); }
        std::str::from_utf8(&self.bytes[start..self.at]).map_err(|_| "invalid POSIX TZ number".to_owned())?
            .parse().map_err(|_| "invalid POSIX TZ number".to_owned())
    }
    fn abbreviation(&mut self) -> Result<String, String> {
        let bytes = if self.take(b'<') {
            let start = self.at;
            while self.peek().is_some_and(|b| b != b'>') { self.at += 1; }
            if self.at == start { return Err("empty POSIX TZ abbreviation".to_owned()); }
            let bytes = &self.bytes[start..self.at];
            self.expect(b'>')?;
            bytes
        } else {
            let start = self.at;
            while self.peek().is_some_and(|b| b.is_ascii_alphabetic()) { self.at += 1; }
            let bytes = &self.bytes[start..self.at];
            if bytes.len() < 3 { return Err("invalid POSIX TZ abbreviation".to_owned()); }
            bytes
        };
        if bytes.iter().any(|b| !(b.is_ascii_alphanumeric() || matches!(*b, b'+' | b'-'))) {
            return Err("invalid POSIX TZ abbreviation".to_owned());
        }
        std::str::from_utf8(bytes).map(str::to_owned).map_err(|_| "invalid POSIX TZ abbreviation".to_owned())
    }
    fn offset(&mut self, invert: bool) -> Result<i32, String> {
        let sign = match self.peek() {
            Some(b'-') => { self.at += 1; -1i64 }
            Some(b'+') => { self.at += 1; 1 }
            _ => 1,
        };
        let h = self.digits()?;
        let m = if self.take(b':') { self.digits()? } else { 0 };
        let s = if self.take(b':') { self.digits()? } else { 0 };
        if h > (if invert { 24 } else { 167 }) || m > 59 || s > 59 {
            return Err("invalid POSIX TZ offset".to_owned());
        }
        i32::try_from(sign * (h * 3600 + m * 60 + s) * if invert { -1 } else { 1 })
            .map_err(|_| "invalid POSIX TZ offset".to_owned())
    }
    fn rule(&mut self) -> Result<Rule, String> {
        let date = if self.take(b'M') {
            let month = self.digits()?; self.expect(b'.')?;
            let week = self.digits()?; self.expect(b'.')?;
            let weekday = self.digits()?;
            if !(1..=12).contains(&month) || !(1..=5).contains(&week) || weekday > 6 {
                return Err("invalid POSIX month rule".to_owned());
            }
            RuleDate::Month { month, week, weekday }
        } else if self.take(b'J') {
            let day = self.digits()?;
            if !(1..=365).contains(&day) { return Err("invalid POSIX Julian rule".to_owned()); }
            RuleDate::JulianNoLeap(day)
        } else {
            let day = self.digits()?;
            if day > 365 { return Err("invalid POSIX day-of-year rule".to_owned()); }
            RuleDate::DayOfYear(day)
        };
        let seconds = if self.take(b'/') { self.offset(false)? } else { 7200 };
        Ok(Rule { date, seconds })
    }
}

#[rustfmt::skip]
impl PosixTz {
    fn rule_local(rule: &Rule, year: i64) -> i64 {
        let day = match rule.date {
            RuleDate::Month { month, week, weekday: wanted } => {
                let first = days_from_civil(year, month, 1);
                let mut day = 1 + (wanted - weekday(first)).rem_euclid(7) + (week - 1) * 7;
                if day > days_in_month(year, month) { day -= 7; }
                days_from_civil(year, month, day)
            }
            RuleDate::JulianNoLeap(day) => days_from_civil(year, 1, 1) + day - 1 + i64::from(is_leap(year) && day >= 60),
            RuleDate::DayOfYear(day) => days_from_civil(year, 1, 1) + day,
        };
        day.saturating_mul(86_400).saturating_add(i64::from(rule.seconds))
    }
    fn transitions_in(&self, year: i64) -> Option<[(i64, i64, i64, bool); 2]> {
        let (daylight, (start, end)) = (self.daylight.as_ref()?, self.rules.as_ref()?);
        Some([
            (Self::rule_local(start, year).saturating_sub(i64::from(self.standard.1)), i64::from(self.standard.1), i64::from(daylight.1), true),
            (Self::rule_local(end, year).saturating_sub(i64::from(daylight.1)), i64::from(daylight.1), i64::from(self.standard.1), false),
        ])
    }
    fn info_at(&self, ts: i64) -> (String, i32, bool) {
        let Some((name, offset)) = &self.daylight else { return (self.standard.0.clone(), self.standard.1, false); };
        if self.rules.is_none() { return (self.standard.0.clone(), self.standard.1, false); }
        let (year, _, _) = civil_from_days(ts.div_euclid(86_400));
        let mut latest: Option<(i64, bool)> = None;
        for y in [year.saturating_sub(1), year, year.saturating_add(1)] {
            if let Some(events) = self.transitions_in(y) {
                for (at, _, _, dst) in events {
                    if at <= ts && latest.is_none_or(|(old, _)| at > old) { latest = Some((at, dst)); }
                }
            }
        }
        if latest.is_some_and(|(_, dst)| dst) { (name.clone(), *offset, true) }
        else { (self.standard.0.clone(), self.standard.1, false) }
    }
}

#[rustfmt::skip]
#[cfg(test)]
mod tests {
    use super::*;

    fn header(version: u8, kinds: u32, chars: u32) -> Vec<u8> {
        let mut out = b"TZif".to_vec(); out.push(version); out.extend([0; 15]);
        for n in [0u32, 0, 0, 0, kinds, chars] { out.extend(n.to_be_bytes()); }
        out
    }
    fn block(types: &[(i32, u8, u8)], chars: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        for (offset, dst, abbr) in types {
            out.extend(offset.to_be_bytes());
            out.extend([*dst, *abbr]);
        }
        out.extend(chars); out
    }
    fn fixed_tzif() -> Vec<u8> {
        let mut out = header(0, 1, 4); out.extend(block(&[(3600, 0, 0)], b"FIX\0")); out
    }
    fn transition_tzif() -> Vec<u8> {
        let mut out = b"TZif".to_vec();
        out.push(0);
        out.extend([0; 15]);
        for n in [0u32, 0, 0, 1, 2, 8] { out.extend(n.to_be_bytes()); }
        out.extend(100i32.to_be_bytes());
        out.push(1);
        out.extend(block(&[(0, 0, 0), (3600, 1, 4)], b"STD\0DST\0"));
        out
    }
    fn posix_tzif(rule: &str) -> Vec<u8> {
        let mut out = header(b'2', 1, 4); out.extend(block(&[(0, 0, 0)], b"UTC\0"));
        out.extend(header(b'2', 2, 9)); out.extend(block(&[(3600, 0, 0), (7200, 1, 4)], b"CET\0CEST\0"));
        out.push(b'\n'); out.extend(rule.as_bytes()); out.push(b'\n'); out
    }
    fn sec(y: i64, m: i64, d: i64, h: i64, min: i64) -> i64 {
        Local::new(y, m, d, h, min, 0, 0).as_utc_seconds()
    }

    #[test]
    fn utc_and_fixed_offset_tzif() {
        let utc = Tzif::utc();
        assert_eq!((utc.offset_info(0).offset, utc.offset_info(0).abbreviation.as_str()), (0, "UTC"));
        let fixed = Tzif::parse(&fixed_tzif()).expect("fixed TZif");
        assert_eq!((fixed.offset_info(0).offset, fixed.offset_info(0).abbreviation.as_str()), (3600, "FIX"));
    }
    #[test]
    fn transition_table_selects_types_and_resolves_gaps() {
        let tz = Tzif::parse(&transition_tzif()).expect("transition TZif");
        assert_eq!(tz.offset_info(99).offset, 0);
        assert_eq!(tz.offset_info(100).offset, 3600);
        let gap = Local::from_utc_seconds(200, 0);
        assert_eq!(tz.local_to_timestamp(&gap), 200);
    }
    #[test]
    fn posix_cet_rules_and_local_fold_gap() {
        let tz = Tzif::parse(&posix_tzif("CET-1CEST,M3.5.0,M10.5.0/3")).expect("POSIX TZif");
        assert_eq!((tz.offset_info(sec(2024, 3, 31, 0, 59)).offset, tz.offset_info(sec(2024, 3, 31, 1, 0)).offset), (3600, 7200));
        assert_eq!((tz.offset_info(sec(2024, 10, 27, 0, 59)).offset, tz.offset_info(sec(2024, 10, 27, 1, 0)).offset), (7200, 3600));
        let fold = Local::new(2024, 10, 27, 2, 30, 0, 0);
        assert_eq!(tz.local_to_timestamp(&fold), sec(2024, 10, 27, 0, 30));
        let gap = Local::new(2024, 3, 31, 2, 30, 0, 0);
        assert_eq!(tz.local_to_timestamp(&gap), sec(2024, 3, 31, 1, 30));
    }
    #[test]
    fn posix_us_transitions_and_signed_times() {
        let tz = Tzif::parse(&posix_tzif("EST5EDT,M3.2.0,M11.1.0")).expect("POSIX TZif");
        assert_eq!((tz.offset_info(sec(2024, 3, 10, 6, 59)).offset, tz.offset_info(sec(2024, 3, 10, 7, 0)).offset), (-18000, -14400));
        assert_eq!((tz.offset_info(sec(2024, 11, 3, 5, 59)).offset, tz.offset_info(sec(2024, 11, 3, 6, 0)).offset), (-14400, -18000));
        let tz = Tzif::parse(&posix_tzif("<+03>-3<+04>,J60/-1,300/26")).expect("quoted POSIX TZif");
        assert_eq!(tz.offset_info(sec(2024, 1, 1, 0, 0)).offset, 10800);
        assert!(parse_posix("AAA25BBB,M1.1.0,M2.1.0").is_err());
        assert!(parse_posix("<A B>0").is_err());
    }
    #[test]
    fn rejects_invalid_tzif_and_posix_data() {
        assert!(Tzif::parse(b"not tzif").is_err());
        assert!(Tzif::parse(&fixed_tzif()[..20]).is_err());
        assert!(Tzif::parse(&posix_tzif("bad")).is_err());
        let mut invalid = fixed_tzif(); invalid[0] = b'X'; assert!(Tzif::parse(&invalid).is_err());
    }
}
