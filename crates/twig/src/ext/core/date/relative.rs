//! Relative time units and their application (timelib's `do_adjust_relative`).

use super::civil::{Local, days_in_month};

/// Which end of the month `first day of` / `last day of` selects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DayOf {
    /// The first occurrence.
    First,
    /// The last occurrence.
    Last,
}

/// A weekday target: `weekday` in `0..=6` (Sunday = 0) and timelib's `weekday_behavior`
/// (`1`: today counts, `0`: strictly after/before today).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeekdayRel {
    /// The weekday, 0 = Sunday.
    pub weekday: i64,
    /// PHP's weekday behaviour flag.
    pub behavior: i64,
}

/// The relative part of a parsed time string.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Relative {
    /// Years to add.
    pub year: i64,
    /// Months to add.
    pub month: i64,
    /// Days to add.
    pub day: i64,
    /// Hours to add.
    pub hour: i64,
    /// Minutes to add.
    pub minute: i64,
    /// Seconds to add.
    pub second: i64,
    /// Microseconds to add.
    pub micro: i64,
    /// A weekday adjustment such as `next monday`.
    pub weekday: Option<WeekdayRel>,
    /// A `first/last day of` adjustment.
    pub day_of: Option<DayOf>,
    /// `first monday of`: `(n, weekday)` with `n` in `1..=5`, or `-1` for `last`.
    pub nth_weekday: Option<(i64, i64)>,
    /// Set by `this/next/last week`: weekday names then resolve inside that week (timelib's
    /// `weekday_behavior` 2).
    pub week_relative: bool,
}

impl Relative {
    /// `ago`: negates every relative field.
    pub fn negate(&mut self) {
        for v in [
            &mut self.year,
            &mut self.month,
            &mut self.day,
            &mut self.hour,
            &mut self.minute,
            &mut self.second,
            &mut self.micro,
        ] {
            *v = -*v;
        }
    }

    /// Whether no adjustment is set.
    pub fn is_empty(&self) -> bool {
        *self == Relative::default()
    }

    /// Adds `amount` of `unit` (a weekday name is handled by the caller).
    pub fn add_unit(&mut self, unit: Unit, amount: i64) {
        match unit {
            Unit::Micro => self.micro += amount,
            Unit::Milli => self.micro += amount * 1000,
            Unit::Second => self.second += amount,
            Unit::Minute => self.minute += amount,
            Unit::Hour => self.hour += amount,
            Unit::Day => self.day += amount,
            Unit::Week => self.day += amount * 7,
            Unit::Fortnight => self.day += amount * 14,
            Unit::Month => self.month += amount,
            Unit::Year => self.year += amount,
        }
    }

    /// Applies the calendar part (years, months, days, weekday, `first/last day of`) to a local
    /// time. Hours, minutes, seconds and micros are added to the instant by the caller.
    pub fn apply_calendar(&self, l: Local) -> Local {
        let (mut y, mut m, mut d) = (l.year, l.month, l.day);
        if let Some(w) = self.weekday {
            let current = Local::new(y, m, d, 0, 0, 0, 0).weekday();
            let mut diff = w.weekday - current;
            if self.week_relative {
                // Sunday ends the week: shift the target (or the current day) by a week.
                let mut target = w.weekday;
                if current == 0 && target != 0 {
                    target -= 7;
                }
                if target == 0 && current != 0 {
                    target = 7;
                }
                diff = target - current;
            } else if (self.day < 0 && diff < 0) || (self.day >= 0 && diff <= -w.behavior) {
                diff += 7;
            }
            d += diff;
            let n = Local::new(y, m, d, 0, 0, 0, 0);
            (y, m, d) = (n.year, n.month, n.day);
        }
        y += self.year;
        m += self.month;
        d += self.day;
        match self.day_of {
            Some(DayOf::First) => d = 1,
            Some(DayOf::Last) => {
                // `last day of`: day 0 of the following month, after the month arithmetic.
                let n = Local::new(y, m, 1, 0, 0, 0, 0);
                d = days_in_month(n.year, n.month);
                m = n.month;
                y = n.year;
            }
            None => {}
        }
        if let Some((nth, wanted)) = self.nth_weekday {
            // Day 1 of the (already shifted) month, then the nth `wanted` weekday.
            let first = Local::new(y, m, 1, 0, 0, 0, 0);
            let (y1, m1) = (first.year, first.month);
            if nth > 0 {
                let diff = (wanted - first.weekday() + 7) % 7;
                d = 1 + diff + (nth - 1) * 7;
            } else {
                let last = days_in_month(y1, m1);
                let back = (Local::new(y1, m1, last, 0, 0, 0, 0).weekday() - wanted + 7) % 7;
                d = last - back;
            }
            (y, m) = (y1, m1);
        }
        Local::new(y, m, d, l.hour, l.minute, l.second, l.micro)
    }
}

/// A relative time unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    /// Microseconds.
    Micro,
    /// Milliseconds.
    Milli,
    /// Seconds.
    Second,
    /// Minutes.
    Minute,
    /// Hours.
    Hour,
    /// Days.
    Day,
    /// Weeks.
    Week,
    /// Fortnights (two weeks).
    Fortnight,
    /// Months.
    Month,
    /// Years.
    Year,
}

/// Looks up a unit word (`days`, `min`, `fortnight`, ...).
pub fn unit_of(word: &str) -> Option<Unit> {
    Some(match word {
        "usec" | "usecs" | "microsecond" | "microseconds" | "µs" | "µsec" | "µsecs" => {
            Unit::Micro
        }
        "msec" | "msecs" | "millisecond" | "milliseconds" | "ms" => Unit::Milli,
        "sec" | "secs" | "second" | "seconds" => Unit::Second,
        "min" | "mins" | "minute" | "minutes" => Unit::Minute,
        "hour" | "hours" => Unit::Hour,
        "day" | "days" => Unit::Day,
        "week" | "weeks" => Unit::Week,
        "fortnight" | "fortnights" | "forthnight" | "forthnights" => Unit::Fortnight,
        "month" | "months" => Unit::Month,
        "year" | "years" => Unit::Year,
        _ => return None,
    })
}

/// A weekday name (`mon`, `tuesday`, ...) as `0..=6` with Sunday = 0.
pub fn weekday_of(word: &str) -> Option<i64> {
    Some(match word {
        "sun" | "sunday" => 0,
        "mon" | "monday" => 1,
        "tue" | "tues" | "tuesday" => 2,
        "wed" | "wednesday" => 3,
        "thu" | "thur" | "thurs" | "thursday" => 4,
        "fri" | "friday" => 5,
        "sat" | "saturday" => 6,
        _ => return None,
    })
}

/// A month name (`jan`, `september`, ...) as `1..=12`.
pub fn month_of(word: &str) -> Option<i64> {
    Some(match word {
        "jan" | "january" => 1,
        "feb" | "february" => 2,
        "mar" | "march" => 3,
        "apr" | "april" => 4,
        "may" => 5,
        "jun" | "june" => 6,
        "jul" | "july" => 7,
        "aug" | "august" => 8,
        "sep" | "sept" | "september" => 9,
        "oct" | "october" => 10,
        "nov" | "november" => 11,
        "dec" | "december" => 12,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(y: i64, m: i64, d: i64) -> Local {
        Local::new(y, m, d, 10, 20, 30, 0)
    }

    fn ymd(l: Local) -> (i64, i64, i64) {
        (l.year, l.month, l.day)
    }

    #[test]
    fn month_arithmetic_overflows_like_php() {
        let mut r = Relative::default();
        r.add_unit(Unit::Month, 1);
        assert_eq!(ymd(r.apply_calendar(at(2010, 1, 31))), (2010, 3, 3));
        let mut r = Relative::default();
        r.add_unit(Unit::Year, -1);
        r.add_unit(Unit::Week, 1);
        assert_eq!(ymd(r.apply_calendar(at(2012, 2, 29))), (2011, 3, 8));
        assert_eq!(r.apply_calendar(at(2012, 2, 29)).hour, 10);
    }

    #[test]
    fn weekday_targets() {
        // 2010-10-04 is a Monday.
        let target = |weekday, behavior, days| {
            let r = Relative {
                weekday: Some(WeekdayRel { weekday, behavior }),
                day: days,
                ..Relative::default()
            };
            ymd(r.apply_calendar(at(2010, 10, 4)))
        };
        assert_eq!(target(1, 1, 0), (2010, 10, 4)); // `monday`
        assert_eq!(target(1, 0, 0), (2010, 10, 11)); // `next monday`
        assert_eq!(target(3, 0, 0), (2010, 10, 6)); // `next wednesday`
        assert_eq!(target(1, 0, -7), (2010, 9, 27)); // `last monday`
        assert_eq!(target(5, 0, -7), (2010, 10, 1)); // `last friday`
        assert_eq!(target(0, 0, 0), (2010, 10, 10)); // `next sunday`
    }

    #[test]
    fn first_and_last_day_of() {
        let mut r = Relative {
            day_of: Some(DayOf::First),
            ..Relative::default()
        };
        r.add_unit(Unit::Month, 1);
        assert_eq!(ymd(r.apply_calendar(at(2010, 1, 31))), (2010, 2, 1));
        let mut r = Relative {
            day_of: Some(DayOf::Last),
            ..Relative::default()
        };
        assert_eq!(ymd(r.apply_calendar(at(2010, 2, 5))), (2010, 2, 28));
        r.add_unit(Unit::Month, 1);
        assert_eq!(ymd(r.apply_calendar(at(2010, 1, 31))), (2010, 2, 28));
        assert_eq!(ymd(r.apply_calendar(at(2010, 12, 15))), (2011, 1, 31));
    }

    #[test]
    fn negation_and_emptiness() {
        let mut r = Relative::default();
        assert!(r.is_empty());
        r.add_unit(Unit::Day, 2);
        r.add_unit(Unit::Hour, 1);
        r.add_unit(Unit::Fortnight, 1);
        r.add_unit(Unit::Micro, 5);
        r.add_unit(Unit::Milli, 2);
        r.add_unit(Unit::Second, 3);
        r.add_unit(Unit::Minute, 4);
        r.negate();
        assert_eq!(
            (r.day, r.hour, r.micro, r.second, r.minute),
            (-16, -1, -2005, -3, -4)
        );
        assert!(!r.is_empty());
    }

    #[test]
    fn word_tables() {
        assert_eq!(unit_of("fortnights"), Some(Unit::Fortnight));
        assert_eq!(unit_of("mins"), Some(Unit::Minute));
        assert_eq!(unit_of("bogus"), None);
        assert_eq!(weekday_of("thurs"), Some(4));
        assert_eq!(weekday_of("x"), None);
        assert_eq!(month_of("sept"), Some(9));
        assert_eq!(month_of("x"), None);
    }
}
