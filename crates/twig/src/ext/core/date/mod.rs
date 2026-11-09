//! The `date` and `date_modify` filters, the `date()` function and the DateTime, DateTimeZone
//! and DateInterval host values (feature `date`, built on `jiff`'s tz database).
//!
//! PHP's date parser (`strtotime()`) is only implemented for the subset documented in
//! [`parse`]; everything else fails with PHP's message.

pub mod civil;
mod convert;
pub mod datetime;
mod diff;
pub mod format;
pub mod interval;
mod natives;
pub mod parse;
pub mod relative;
mod tzdata;
pub mod zone;
pub mod zone_value;

pub use datetime::DateTimeValue;
pub use interval::IntervalValue;
pub use tzdata::{TzProvider, set_tz_provider};
pub use zone::Zone;
pub use zone_value::ZoneValue;

pub(super) use natives::register;

/// Checks a timezone name for `Environment::set_timezone()`.
pub(crate) fn validate_timezone(name: &str) -> Result<(), String> {
    Zone::parse(name).map(|_| ())
}
