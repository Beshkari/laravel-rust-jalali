use super::validation::DateBounds;
use crate::{DateFormat, Error, InputFormat, Locale, Numerals, TimeZone, WeekStart, time_zone};
use laravel::config::Env;
use std::str::FromStr;

struct BundledZone(TimeZone);

impl FromStr for BundledZone {
    type Err = Error;

    fn from_str(name: &str) -> Result<Self, Error> {
        time_zone(name).map(Self)
    }
}

/// Typed settings installed in Laravel's configuration by the provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JalaliConfig {
    /// Language for date names.
    pub locale: Locale,
    /// Digits used for display.
    pub numerals: Numerals,
    /// Pattern used only for display.
    pub format: DateFormat,
    /// Independently compiled input pattern and parsing mode.
    pub input_format: InputFormat,
    /// Inclusive limits used by configured validation.
    pub date_bounds: DateBounds,
    /// First day used for week arithmetic.
    pub week_start: WeekStart,
    /// Default timezone for projecting instants.
    pub timezone: TimeZone,
}

impl Default for JalaliConfig {
    fn default() -> Self {
        Self {
            locale: Locale::English,
            numerals: Numerals::Latin,
            format: DateFormat::default(),
            input_format: InputFormat::default(),
            date_bounds: DateBounds::default(),
            week_start: WeekStart::default(),
            timezone: jiff::tz::get!("Asia/Tehran"),
        }
    }
}

impl JalaliConfig {
    /// Reads `JALALI_*` environment settings through Laravel's typed loader.
    pub fn from_env(env: &Env) -> Self {
        let defaults = Self::default();
        Self {
            locale: env.get("JALALI_LOCALE").unwrap_or(defaults.locale),
            numerals: env.get("JALALI_NUMERALS").unwrap_or(defaults.numerals),
            format: env
                .get("JALALI_DISPLAY_FORMAT")
                .or_else(|| env.get("JALALI_FORMAT"))
                .unwrap_or(defaults.format),
            input_format: env
                .get("JALALI_INPUT_FORMAT")
                .unwrap_or(defaults.input_format),
            date_bounds: env
                .get("JALALI_DATE_BOUNDS")
                .unwrap_or(defaults.date_bounds),
            week_start: env.get("JALALI_WEEK_START").unwrap_or(defaults.week_start),
            timezone: env
                .get::<BundledZone>("JALALI_TIMEZONE")
                .map(|zone| zone.0)
                .unwrap_or(defaults.timezone),
        }
    }
}
