use crate::{Error, Weekday};
use std::str::FromStr;

/// Language for month and weekday names.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Locale {
    /// English weekday names and transliterated Iranian month names.
    #[default]
    English,
    /// Persian weekday and Iranian month names.
    Persian,
}

const MONTHS_EN: [&str; 12] = [
    "Farvardin",
    "Ordibehesht",
    "Khordad",
    "Tir",
    "Mordad",
    "Shahrivar",
    "Mehr",
    "Aban",
    "Azar",
    "Dey",
    "Bahman",
    "Esfand",
];
const MONTHS_FA: [&str; 12] = [
    "فروردین",
    "اردیبهشت",
    "خرداد",
    "تیر",
    "مرداد",
    "شهریور",
    "مهر",
    "آبان",
    "آذر",
    "دی",
    "بهمن",
    "اسفند",
];
const WEEKDAYS_EN: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
const WEEKDAYS_FA: [&str; 7] = [
    "دوشنبه",
    "سه‌شنبه",
    "چهارشنبه",
    "پنجشنبه",
    "جمعه",
    "شنبه",
    "یکشنبه",
];
pub(crate) const WEEKDAYS: [Weekday; 7] = [
    Weekday::Monday,
    Weekday::Tuesday,
    Weekday::Wednesday,
    Weekday::Thursday,
    Weekday::Friday,
    Weekday::Saturday,
    Weekday::Sunday,
];

impl Locale {
    /// Returns the localized name of a one-based Solar Hijri month.
    pub fn month_name(self, month: u8) -> Result<&'static str, Error> {
        let index = month.checked_sub(1).ok_or(Error::InvalidMonth)?;
        self.month_names()
            .get(usize::from(index))
            .copied()
            .ok_or(Error::InvalidMonth)
    }

    pub(crate) fn valid_month_name(self, month: u8) -> &'static str {
        self.month_names()[usize::from(month - 1)]
    }

    fn month_names(self) -> &'static [&'static str; 12] {
        match self {
            Self::English => &MONTHS_EN,
            Self::Persian => &MONTHS_FA,
        }
    }

    /// Returns the localized name of the given weekday.
    pub fn weekday_name(self, weekday: Weekday) -> &'static str {
        let names = match self {
            Self::English => &WEEKDAYS_EN,
            Self::Persian => &WEEKDAYS_FA,
        };
        names[weekday.to_monday_zero_offset() as usize]
    }
}

impl FromStr for Locale {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Error> {
        match value {
            "en" => Ok(Self::English),
            "fa" => Ok(Self::Persian),
            _ => Err(Error::InvalidLocalization),
        }
    }
}

/// The first weekday in a week. Defaults to Saturday.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeekStart(pub Weekday);

impl Default for WeekStart {
    fn default() -> Self {
        Self(Weekday::Saturday)
    }
}

impl FromStr for WeekStart {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Error> {
        WEEKDAYS_EN
            .iter()
            .zip(WEEKDAYS)
            .find_map(|(name, weekday)| {
                (value.eq_ignore_ascii_case(name) || value.eq_ignore_ascii_case(&name[..3]))
                    .then_some(Self(weekday))
            })
            .ok_or(Error::InvalidLocalization)
    }
}
