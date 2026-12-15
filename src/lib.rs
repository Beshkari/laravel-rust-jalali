#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! An unofficial Solar Hijri calendar package for Rust and Laravel Rust.
//!
//! ```
//! use laravel_rust_jalali::{DateFormat, JalaliDate, Locale, Numerals};
//!
//! let date: JalaliDate = "۱۴۰۴/۰۱/۰۱".parse()?;
//! assert_eq!(date.to_gregorian()?.to_string(), "2025-03-21");
//! let pattern = DateFormat::new("DD MMMM YYYY")?;
//! assert_eq!(pattern.format(date, Locale::Persian, Numerals::Persian), "۰۱ فروردین ۱۴۰۴");
//! # Ok::<(), laravel_rust_jalali::Error>(())
//! ```

mod arithmetic;
mod calendar;
mod conversion;
mod digits;
mod error;
mod formatting;
mod localization;
mod parsing;
#[cfg(feature = "serde")]
mod serialization;
mod timezone;

#[cfg(feature = "laravel")]
pub mod integration;

pub use arithmetic::MonthOverflow;
pub use calendar::{JalaliDate, MAX_YEAR, MIN_YEAR, days_in_month, is_leap_year};
pub use digits::Numerals;
pub use error::Error;
pub use formatting::DateFormat;
pub use jiff::{
    Timestamp, ZonedDateTime,
    civil::{Date as GregorianDate, Time as LocalTime, Weekday},
    tz::TimeZone,
};
pub use localization::{Locale, WeekStart};
pub use parsing::{InputFormat, ParsingMode};
pub use timezone::{JalaliDateTime, time_zone};

#[cfg(all(doctest, feature = "laravel"))]
#[doc = include_str!("../README.md")]
mod readme_en {}

#[cfg(all(doctest, feature = "laravel"))]
#[doc = include_str!("../README.fa.md")]
mod readme_fa {}
