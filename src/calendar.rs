use crate::Error;
use calendrical_calculations::persian;
use std::fmt;

/// First supported Solar Hijri year, inclusive.
pub const MIN_YEAR: i32 = 1206;
/// Last supported Solar Hijri year, inclusive.
pub const MAX_YEAR: i32 = 1498;

/// A validated Solar Hijri civil date independent of time and timezone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JalaliDate {
    year: i32,
    month: u8,
    day: u8,
}

impl JalaliDate {
    /// Constructs a Solar Hijri date from one-based month and day.
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self, Error> {
        if !(1..=days_in_month(year, month)?).contains(&day) {
            return Err(Error::InvalidDay);
        }
        Ok(Self { year, month, day })
    }

    /// Returns the Solar Hijri year.
    pub const fn year(self) -> i32 {
        self.year
    }

    /// Returns the month in 1–12.
    pub const fn month(self) -> u8 {
        self.month
    }

    /// Returns the one-based day of the month.
    pub const fn day(self) -> u8 {
        self.day
    }

    /// Returns whether this date's Solar Hijri year has 366 days.
    pub fn is_leap_year(self) -> bool {
        persian::is_leap_year(self.year)
    }

    /// Returns the number of days in this date's month.
    pub fn days_in_month(self) -> u8 {
        month_length(self.year, self.month)
    }

    /// Returns the first day of this date's month.
    pub const fn start_of_month(self) -> Self {
        Self { day: 1, ..self }
    }

    /// Returns the last day of this date's month.
    pub fn end_of_month(self) -> Self {
        Self {
            day: self.days_in_month(),
            ..self
        }
    }

    /// Returns Farvardin 1 of this date's year.
    pub const fn start_of_year(self) -> Self {
        Self {
            month: 1,
            day: 1,
            ..self
        }
    }

    /// Returns the last day of Esfand of this date's year.
    pub fn end_of_year(self) -> Self {
        Self {
            month: 12,
            day: month_length(self.year, 12),
            ..self
        }
    }
}

impl fmt::Display for JalaliDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Returns whether a supported Solar Hijri year has 366 days.
pub fn is_leap_year(year: i32) -> Result<bool, Error> {
    check_year(year)?;
    Ok(persian::is_leap_year(year))
}

/// Returns the length of a supported Solar Hijri year and month.
pub fn days_in_month(year: i32, month: u8) -> Result<u8, Error> {
    check_year(year)?;
    if !(1..=12).contains(&month) {
        return Err(Error::InvalidMonth);
    }
    Ok(month_length(year, month))
}

fn check_year(year: i32) -> Result<(), Error> {
    if (MIN_YEAR..=MAX_YEAR).contains(&year) {
        Ok(())
    } else {
        Err(Error::OutOfRange)
    }
}

fn month_length(year: i32, month: u8) -> u8 {
    match month {
        1..=6 => 31,
        12 if !persian::is_leap_year(year) => 29,
        _ => 30,
    }
}
