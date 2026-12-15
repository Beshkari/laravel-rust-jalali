use super::JalaliService;
use crate::{Error, JalaliDate, Locale};
use laravel::validation::{Field, RuleError, ValidationRule};
use std::str::FromStr;

/// Validates a Solar Hijri date in `YYYY-MM-DD` or `YYYY/MM/DD`.
pub fn validate_jalali_date(input: &str) -> Result<JalaliDate, Error> {
    input.parse()
}

/// Optional inclusive Solar Hijri date limits.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DateBounds {
    min: Option<JalaliDate>,
    max: Option<JalaliDate>,
}

impl DateBounds {
    /// Creates an inclusive range whose minimum may equal its maximum.
    pub fn new(min: Option<JalaliDate>, max: Option<JalaliDate>) -> Result<Self, Error> {
        if matches!((min, max), (Some(min), Some(max)) if min > max) {
            return Err(Error::InvalidDateBounds);
        }
        Ok(Self { min, max })
    }

    /// Validates a date against both configured limits.
    pub fn validate(self, date: JalaliDate) -> Result<JalaliDate, Error> {
        if self.min.is_some_and(|min| date < min) {
            return Err(Error::BeforeMinimum);
        }
        if self.max.is_some_and(|max| date > max) {
            return Err(Error::AfterMaximum);
        }
        Ok(date)
    }
}

impl FromStr for DateBounds {
    type Err = Error;

    /// Reads `min..max` with either endpoint optionally empty.
    fn from_str(input: &str) -> Result<Self, Error> {
        let (min, max) = input.split_once("..").ok_or(Error::InvalidDateBounds)?;
        Self::new(parse_endpoint(min)?, parse_endpoint(max)?)
    }
}

fn parse_endpoint(text: &str) -> Result<Option<JalaliDate>, Error> {
    if text.is_empty() {
        Ok(None)
    } else {
        text.parse().map(Some)
    }
}

/// Requires the date to be strictly before the comparison date.
pub fn validate_before(date: JalaliDate, limit: JalaliDate) -> Result<JalaliDate, Error> {
    (date < limit).then_some(date).ok_or(Error::ExpectedBefore)
}

/// Requires the date to be strictly after the comparison date.
pub fn validate_after(date: JalaliDate, limit: JalaliDate) -> Result<JalaliDate, Error> {
    (date > limit).then_some(date).ok_or(Error::ExpectedAfter)
}

/// A Laravel validation rule for the same formats as [`validate_jalali_date`].
///
/// Use `#[validate(required, JalaliDateRule)]` on a required string field.
#[derive(Debug, Default, Clone, Copy)]
pub struct JalaliDateRule;

impl ValidationRule for JalaliDateRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(value) if validate_jalali_date(value).is_ok() => Ok(()),
            _ => Err(field.reject(
                "The :attribute field must be a valid Solar Hijri date (YYYY-MM-DD or YYYY/MM/DD).",
            )),
        }
    }
}

/// Validates a field using the application's input pattern, language, and date limits.
///
/// Use `#[validate(required, ConfiguredJalaliDateRule)]` in a Laravel input
/// struct after registering [`super::JalaliServiceProvider`].
#[derive(Debug, Default, Clone, Copy)]
pub struct ConfiguredJalaliDateRule;

impl ValidationRule for ConfiguredJalaliDateRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let service = laravel::resolve::<JalaliService>().await?;
        let result = field
            .value
            .and_then(|value| value.as_str())
            .ok_or(Error::InvalidDateText)
            .and_then(|value| service.validate(value));
        result.map(|_| ()).map_err(|error| {
            let message = match (service.config().locale, error) {
                (Locale::English, Error::BeforeMinimum) => "The :attribute field is before the earliest allowed date.",
                (Locale::English, Error::AfterMaximum) => "The :attribute field is after the latest allowed date.",
                (Locale::Persian, Error::BeforeMinimum) => "تاریخ فیلد :attribute پیش از حداقل مجاز است.",
                (Locale::Persian, Error::AfterMaximum) => "تاریخ فیلد :attribute پس از حداکثر مجاز است.",
                (Locale::English, _) => "The :attribute field must be a valid Solar Hijri date in the configured format.",
                (Locale::Persian, _) => "فیلد :attribute باید تاریخ هجری شمسی معتبر با قالب تعیین‌شده باشد.",
            };
            field.reject(message)
        })
    }
}
