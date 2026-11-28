//! `DateTimeZone`: identifiers (tz database), UTC offsets and abbreviations.

use super::civil::Local;
use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::TimeZone;

/// What a zone says about one instant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OffsetInfo {
    /// The UTC offset in seconds.
    pub offset: i64,
    /// Whether daylight saving time is in effect.
    pub dst: bool,
    /// The abbreviation such as `CET`.
    pub abbreviation: String,
}

#[derive(Debug, Clone)]
enum Kind {
    /// An identifier of the tz database (PHP `timezone_type` 3), `UTC` included.
    Id(TimeZone),
    /// A fixed offset such as `+04:00` (type 1).
    Offset(i64),
    /// A zone abbreviation such as `EST` (type 2): offset and DST flag.
    Abbreviation(i64, bool),
}

/// A zone with the name PHP reports for it (`e`).
#[derive(Debug, Clone)]
pub struct Zone {
    name: String,
    kind: Kind,
}

impl PartialEq for Zone {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

/// Abbreviations PHP resolves without the tz database: `(name, offset seconds, dst)`.
const ABBREVIATIONS: [(&str, i64, bool); 22] = [
    ("z", 0, false),
    ("gmt", 0, false),
    ("utc", 0, false),
    ("cet", 3600, false),
    ("cest", 7200, true),
    ("eet", 7200, false),
    ("eest", 10800, true),
    ("wet", 0, false),
    ("west", 3600, true),
    ("bst", 3600, true),
    ("est", -18000, false),
    ("edt", -14400, true),
    ("cst", -21600, false),
    ("cdt", -18000, true),
    ("mst", -25200, false),
    ("mdt", -21600, true),
    ("pst", -28800, false),
    ("pdt", -25200, true),
    ("jst", 32400, false),
    ("ist", 19800, false),
    ("msk", 10800, false),
    ("hst", -36000, false),
];

/// Formats an offset as `+0100` or `+01:00`.
pub fn format_offset(seconds: i64, colon: bool) -> String {
    let sign = if seconds < 0 { '-' } else { '+' };
    let a = seconds.abs();
    let (h, m, s) = (a / 3600, a % 3600 / 60, a % 60);
    let sep = if colon { ":" } else { "" };
    if s != 0 {
        format!("{sign}{h:02}{sep}{m:02}{sep}{s:02}")
    } else {
        format!("{sign}{h:02}{sep}{m:02}")
    }
}

/// `[+-]H[H][:][MM[:SS]]` as seconds.
fn parse_offset(s: &str) -> Option<i64> {
    let (sign, rest) = match s.as_bytes().first()? {
        b'+' => (1, &s[1..]),
        b'-' => (-1, &s[1..]),
        _ => return None,
    };
    let digits: String = rest.chars().filter(|c| *c != ':').collect();
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) || digits.len() > 6 {
        return None;
    }
    let (h, m, sec) = match (rest.contains(':'), digits.len()) {
        (true, _) => {
            let mut parts = rest.split(':');
            let h = parts.next()?.parse::<i64>().ok()?;
            let m = parts.next().map_or(Some(0), |p| p.parse::<i64>().ok())?;
            let s = parts.next().map_or(Some(0), |p| p.parse::<i64>().ok())?;
            if parts.next().is_some() {
                return None;
            }
            (h, m, s)
        }
        (false, 1 | 2) => (digits.parse().ok()?, 0, 0),
        (false, 3 | 4) => {
            let n: i64 = digits.parse().ok()?;
            let cut = digits.len() - 2;
            (digits[..cut].parse().ok()?, n % 100, 0)
        }
        (false, _) => {
            let cut = digits.len() - 4;
            (
                digits[..cut].parse().ok()?,
                digits[cut..cut + 2].parse().ok()?,
                digits[cut + 2..].parse().ok()?,
            )
        }
    };
    (h <= 99 && m < 60 && sec < 60).then_some(sign * (h * 3600 + m * 60 + sec))
}

impl Zone {
    /// The UTC zone.
    pub fn utc() -> Zone {
        Zone {
            name: "UTC".to_owned(),
            kind: Kind::Id(TimeZone::UTC),
        }
    }

    /// A fixed offset in seconds, named `+HH:MM` like PHP.
    pub fn from_offset(seconds: i64) -> Zone {
        Zone {
            name: format_offset(seconds, true),
            kind: Kind::Offset(seconds),
        }
    }

    /// `new DateTimeZone($name)`.
    pub fn parse(name: &str) -> Result<Zone, String> {
        if let Some(secs) = parse_offset(name) {
            return Ok(Zone::from_offset(secs));
        }
        let lower = name.to_ascii_lowercase();
        if lower == "utc" {
            return Ok(Zone::utc());
        }
        if let Some((abbr, secs, dst)) = ABBREVIATIONS.iter().find(|(a, _, _)| *a == lower) {
            return Ok(Zone {
                name: abbr.to_ascii_uppercase(),
                kind: Kind::Abbreviation(*secs, *dst),
            });
        }
        match TimeZone::get(name)
            .ok()
            .or_else(|| super::tzdata::lookup(name))
        {
            Some(tz) => {
                // PHP reports the spelling it was given (`europe/paris` stays lower-case).
                Ok(Zone {
                    name: name.to_owned(),
                    kind: Kind::Id(tz),
                })
            }
            None => Err(format!(
                "DateTimeZone::__construct(): Unknown or bad timezone ({name}){}",
                if cfg!(feature = "tzdb-bundled") || super::tzdata::has_provider() {
                    ""
                } else {
                    "; this build has no timezone database, register one with set_tz_provider"
                }
            )),
        }
    }

    /// The `e` format character.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// PHP's `timezone_type`.
    pub fn kind_id(&self) -> i64 {
        match self.kind {
            Kind::Offset(_) => 1,
            Kind::Abbreviation(..) => 2,
            Kind::Id(_) => 3,
        }
    }

    /// Offset, DST flag and abbreviation at an instant.
    pub fn info_at(&self, ts: i64) -> OffsetInfo {
        match &self.kind {
            Kind::Offset(o) => OffsetInfo {
                offset: *o,
                dst: false,
                abbreviation: format!("GMT{}", format_offset(*o - *o % 60, false)),
            },
            Kind::Abbreviation(o, dst) => OffsetInfo {
                offset: *o,
                dst: *dst,
                abbreviation: self.name.clone(),
            },
            Kind::Id(tz) => match Timestamp::new(ts.clamp(-377_705_023_201, 253_402_207_200), 0) {
                Ok(t) => {
                    let info = tz.to_offset_info(t);
                    OffsetInfo {
                        offset: i64::from(info.offset().seconds()),
                        dst: info.dst().is_dst(),
                        abbreviation: info.abbreviation().to_owned(),
                    }
                }
                Err(_) => OffsetInfo {
                    offset: 0,
                    dst: false,
                    abbreviation: "UTC".to_owned(),
                },
            },
        }
    }

    /// The instant a local time denotes in this zone; gaps move forward, folds pick the first.
    pub fn local_to_timestamp(&self, local: &Local) -> i64 {
        let naive = local.as_utc_seconds();
        match &self.kind {
            Kind::Offset(o) | Kind::Abbreviation(o, _) => naive - o,
            Kind::Id(tz) => {
                let dt = i16::try_from(local.year).ok().and_then(|y| {
                    DateTime::new(
                        y,
                        i8::try_from(local.month).ok()?,
                        i8::try_from(local.day).ok()?,
                        i8::try_from(local.hour).ok()?,
                        i8::try_from(local.minute).ok()?,
                        i8::try_from(local.second).ok()?,
                        0,
                    )
                    .ok()
                });
                dt.and_then(|dt| tz.to_ambiguous_timestamp(dt).compatible().ok())
                    .map_or(naive, |t| t.as_second())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_three_zone_kinds() {
        let z = Zone::parse("Europe/Paris").expect("id");
        assert_eq!((z.name(), z.kind_id()), ("Europe/Paris", 3));
        let z = Zone::parse("+04:00").expect("offset");
        assert_eq!((z.name(), z.kind_id()), ("+04:00", 1));
        let z = Zone::parse("est").expect("abbr");
        assert_eq!((z.name(), z.kind_id()), ("EST", 2));
        assert_eq!(Zone::parse("utc").expect("utc").name(), "UTC");
        assert_eq!(Zone::parse("UTC").expect("utc").kind_id(), 3);
    }

    #[test]
    fn rejects_unknown_zones() {
        assert_eq!(
            Zone::parse("Mars/Base").err().as_deref(),
            Some("DateTimeZone::__construct(): Unknown or bad timezone (Mars/Base)")
        );
    }

    #[test]
    fn offset_syntaxes() {
        for (s, want) in [
            ("+4", 14_400),
            ("-05", -18_000),
            ("+0530", 19_800),
            ("-0530", -19_800),
            ("+05:30", 19_800),
            ("+053015", 19_815),
            ("+5:30:15", 19_815),
        ] {
            assert_eq!(parse_offset(s), Some(want), "{s}");
        }
        for s in ["", "+", "4", "+ab", "+1234567", "+99:99", "+1:2:3:4"] {
            assert_eq!(parse_offset(s), None, "{s}");
        }
        assert_eq!(format_offset(19_815, true), "+05:30:15");
        assert_eq!(format_offset(-3600, false), "-0100");
    }

    #[test]
    fn offsets_and_abbreviations_at_an_instant() {
        let paris = Zone::parse("Europe/Paris").expect("id");
        let summer = paris.info_at(1_286_199_900);
        assert_eq!(
            (summer.offset, summer.dst, summer.abbreviation.as_str()),
            (7200, true, "CEST")
        );
        let winter = paris.info_at(1_264_690_800);
        assert_eq!(
            (winter.offset, winter.dst, winter.abbreviation.as_str()),
            (3600, false, "CET")
        );
        assert_eq!(
            Zone::from_offset(14_400).info_at(0).abbreviation,
            "GMT+0400"
        );
        let edt = Zone::parse("EDT").expect("abbr").info_at(0);
        assert_eq!(
            (edt.offset, edt.dst, edt.abbreviation.as_str()),
            (-14_400, true, "EDT")
        );
        assert_eq!(Zone::utc().info_at(i64::MAX).offset, 0);
    }

    #[test]
    fn local_times_map_to_instants() {
        let l = |h| Local::new(2010, 10, 4, h, 45, 0, 0);
        assert_eq!(Zone::utc().local_to_timestamp(&l(13)), 1_286_199_900);
        let paris = Zone::parse("Europe/Paris").expect("id");
        assert_eq!(paris.local_to_timestamp(&l(13)), 1_286_199_900 - 7200);
        assert_eq!(
            Zone::from_offset(3600).local_to_timestamp(&l(13)),
            1_286_199_900 - 3600
        );
        // 2010-03-28 02:30 does not exist in Paris: PHP moves it forward by an hour.
        let gap = Local::new(2010, 3, 28, 2, 30, 0, 0);
        assert_eq!(
            paris.local_to_timestamp(&gap),
            Local::new(2010, 3, 28, 3, 30, 0, 0).as_utc_seconds() - 7200
        );
        // 2010-10-31 02:30 happens twice: the first (summer) one wins.
        let fold = Local::new(2010, 10, 31, 2, 30, 0, 0);
        assert_eq!(
            paris.local_to_timestamp(&fold),
            fold.as_utc_seconds() - 7200
        );
        // Out-of-range years fall back to the naive reading.
        let far = Local::new(300_000, 1, 1, 0, 0, 0, 0);
        assert_eq!(paris.local_to_timestamp(&far), far.as_utc_seconds());
    }
}
