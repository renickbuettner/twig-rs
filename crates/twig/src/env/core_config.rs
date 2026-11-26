//! Settings of `CoreExtension` (`setDateFormat()`, `setTimezone()`, `setNumberFormat()`) and the
//! host hooks for time and randomness.

use super::Environment;
use crate::sync::MaybeSendSync;
use std::sync::Arc;

/// The current time as `(seconds, microseconds)` since the epoch.
#[cfg(not(all(target_arch = "wasm32", not(target_feature = "atomics"))))]
pub type Clock = Arc<dyn Fn() -> (i64, i64) + Send + Sync>;
/// The current time as `(seconds, microseconds)` since the epoch.
#[cfg(all(target_arch = "wasm32", not(target_feature = "atomics")))]
pub type Clock = Arc<dyn Fn() -> (i64, i64)>;

/// A stream of random 32-bit words (what PHP's `mt_rand()` draws from).
#[cfg(not(all(target_arch = "wasm32", not(target_feature = "atomics"))))]
pub type Rng = Arc<dyn Fn() -> u32 + Send + Sync>;
/// A stream of random 32-bit words (what PHP's `mt_rand()` draws from).
#[cfg(all(target_arch = "wasm32", not(target_feature = "atomics")))]
pub type Rng = Arc<dyn Fn() -> u32>;

/// `CoreExtension`'s configurable state plus the clock and random hooks.
#[derive(Clone)]
pub struct CoreConfig {
    /// Default format of the `date` filter (`setDateFormat()`).
    pub date_format: String,
    /// Default format of the `date` filter for intervals.
    pub interval_format: String,
    /// The Twig-level default timezone (`setTimezone()`); `None` falls back to `default_timezone`.
    pub timezone: Option<String>,
    /// What PHP's `date_default_timezone_get()` returns.
    pub default_timezone: String,
    /// Defaults of `number_format`: decimals, decimal point, thousands separator.
    pub number_format: (i64, String, String),
    /// The time source used by `date("now")` and relative dates.
    pub clock: Clock,
    /// The random source of `random` and `shuffle`.
    pub rng: Rng,
    /// What `render_bytes()` writes for characters the output charset lacks.
    #[cfg(feature = "encoding")]
    pub unmappable: crate::charset::Unmappable,
    /// Enums the host registered for `enum()` and `enum_cases()`, by class name.
    pub enums: std::collections::HashMap<String, Arc<crate::ext::core::EnumDef>>,
    /// Resource limits applied while rendering.
    pub limits: super::Limits,
}

impl Default for CoreConfig {
    fn default() -> Self {
        Self {
            date_format: "F j, Y H:i".to_owned(),
            interval_format: "%d days".to_owned(),
            timezone: None,
            default_timezone: "UTC".to_owned(),
            number_format: (0, ".".to_owned(), ",".to_owned()),
            clock: crate::ext::core::system_clock(),
            rng: crate::ext::core::system_rng(),
            #[cfg(feature = "encoding")]
            unmappable: crate::charset::Unmappable::default(),
            enums: std::collections::HashMap::new(),
            limits: super::Limits::default(),
        }
    }
}

impl Environment {
    /// `CoreExtension::setDateFormat()`: `None` leaves a format unchanged.
    pub fn set_date_format(&mut self, format: Option<&str>, interval_format: Option<&str>) {
        if let Some(f) = format {
            self.core.date_format = f.to_owned();
        }
        if let Some(f) = interval_format {
            self.core.interval_format = f.to_owned();
        }
    }

    /// `CoreExtension::setTimezone()`; the name is validated by the `date` feature.
    pub fn set_timezone(&mut self, timezone: &str) -> Result<(), String> {
        crate::ext::core::validate_timezone(timezone)?;
        self.core.timezone = Some(timezone.to_owned());
        Ok(())
    }

    /// PHP's `date_default_timezone_set()`: the zone used for strings without one and when no
    /// Twig-level timezone is configured.
    pub fn set_default_timezone(&mut self, timezone: &str) -> Result<(), String> {
        crate::ext::core::validate_timezone(timezone)?;
        self.core.default_timezone = timezone.to_owned();
        Ok(())
    }

    /// `CoreExtension::setNumberFormat()`.
    pub fn set_number_format(&mut self, decimals: i64, point: &str, thousands: &str) {
        self.core.number_format = (decimals, point.to_owned(), thousands.to_owned());
    }

    /// Replaces the clock behind `date()` without arguments, `now` and relative formats.
    pub fn set_clock(&mut self, clock: impl Fn() -> (i64, i64) + MaybeSendSync + 'static) {
        self.core.clock = Arc::new(clock);
    }

    /// The policy for characters the output charset cannot represent (`render_bytes()`).
    #[cfg(feature = "encoding")]
    pub fn set_unmappable(&mut self, policy: crate::charset::Unmappable) {
        self.core.unmappable = policy;
    }

    /// Replaces the random source behind `random` and `shuffle`.
    pub fn set_rng(&mut self, rng: impl Fn() -> u32 + MaybeSendSync + 'static) {
        self.core.rng = Arc::new(rng);
    }

    /// Like PHP's `mt_srand($seed)`: a deterministic Mersenne Twister stream.
    pub fn seed_random(&mut self, seed: u32) {
        self.core.rng = crate::ext::core::seeded_rng(seed);
    }

    /// Registers a PHP enum for `enum()` and `enum_cases()`: `cases` are `(name, value)` in
    /// declaration order, with `None` as the value of unit cases.
    pub fn register_enum(&mut self, class: &str, cases: Vec<(String, Option<crate::Value>)>) {
        let def = crate::ext::core::EnumDef::new(class, cases);
        self.core
            .enums
            .insert(def.class().to_owned(), Arc::new(def));
    }

    /// Replaces the resource limits (see [`Limits`](super::Limits)).
    pub fn set_limits(&mut self, limits: super::Limits) {
        self.core.limits = limits;
    }

    /// The configured resource limits.
    pub fn limits(&self) -> super::Limits {
        self.core.limits
    }

    /// The core extension settings (date and number defaults, clock, rng, limits).
    pub fn core_config(&self) -> &CoreConfig {
        &self.core
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_setters() {
        let mut env = Environment::new();
        assert_eq!(env.core_config().date_format, "F j, Y H:i");
        env.set_date_format(Some("Y"), None);
        env.set_date_format(None, Some("%h"));
        assert_eq!(
            (
                env.core_config().date_format.as_str(),
                env.core_config().interval_format.as_str()
            ),
            ("Y", "%h")
        );
        env.set_number_format(2, ",", ".");
        assert_eq!(
            env.number_format_defaults(),
            (2, ",".to_owned(), ".".to_owned())
        );
        env.set_clock(|| (5, 6));
        assert_eq!((env.core_config().clock)(), (5, 6));
        env.register_enum("\\App\\E", vec![("A".to_owned(), None)]);
        assert!(env.core_config().enums.contains_key("App\\E"));
        env.set_rng(|| 7);
        assert_eq!((env.core_config().rng)(), 7);
    }
}
