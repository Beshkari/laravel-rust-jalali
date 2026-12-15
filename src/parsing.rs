use crate::{
    DateFormat, Error, JalaliDate, Locale, digits::digit_value, formatting::Part,
    localization::WEEKDAYS,
};
use std::str::FromStr;

/// Width policy for numeric months and days in an input pattern.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ParsingMode {
    /// Require exactly the display width, including leading zeroes for `MM` and `DD`.
    #[default]
    Strict,
    /// Accept one or two digits for numeric months and days, with or without a leading zero.
    Flexible,
}

/// A validated pattern for reading full Solar Hijri dates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputFormat {
    pattern: DateFormat,
    mode: ParsingMode,
}

impl InputFormat {
    /// Compiles a pattern containing one four-digit year, month and day and at most one weekday.
    /// A variable-width numeric field must be separated from any following digits.
    pub fn new(pattern: &str, mode: ParsingMode) -> Result<Self, Error> {
        let pattern = DateFormat::new(pattern)?;
        match mode {
            ParsingMode::Strict => {
                if let Some(error) = pattern.strict_input_error {
                    return Err(error);
                }
            }
            ParsingMode::Flexible => check_pattern(&pattern.parts, mode)?,
        }
        Ok(Self { pattern, mode })
    }

    /// Returns the numeric width policy used by this pattern.
    pub const fn mode(&self) -> ParsingMode {
        self.mode
    }

    /// Parses a Solar Hijri date. English names ignore ASCII case.
    /// Persian names, literals, and whitespace are matched exactly in both modes.
    pub fn parse(&self, input: &str, locale: Locale) -> Result<JalaliDate, Error> {
        parse_parts(&self.pattern.parts, self.mode, input, locale)
    }
}

impl Default for InputFormat {
    fn default() -> Self {
        Self {
            pattern: DateFormat::default(),
            mode: ParsingMode::Strict,
        }
    }
}

impl FromStr for InputFormat {
    type Err = Error;

    /// Compiles a strict pattern or a flexible pattern prefixed with `flexible:`.
    fn from_str(pattern: &str) -> Result<Self, Error> {
        match pattern.strip_prefix("flexible:") {
            Some(pattern) => Self::new(pattern, ParsingMode::Flexible),
            None => Self::new(pattern, ParsingMode::Strict),
        }
    }
}

impl FromStr for JalaliDate {
    type Err = Error;

    /// Parses `YYYY-MM-DD` or `YYYY/MM/DD` using any supported digit script.
    fn from_str(mut input: &str) -> Result<Self, Error> {
        let year = take_number(&mut input, 4)?;
        let separator = match input.chars().next() {
            Some(separator @ ('-' | '/')) => separator,
            _ => return Err(Error::InvalidDateText),
        };
        input = input
            .strip_prefix(separator)
            .ok_or(Error::InvalidDateText)?;
        let month = take_number(&mut input, 2)?;
        input = input
            .strip_prefix(separator)
            .ok_or(Error::InvalidDateText)?;
        let day = take_number(&mut input, 2)?;
        if !input.is_empty() {
            return Err(Error::InvalidDateText);
        }
        Self::new(year as i32, month as u8, day as u8)
    }
}

impl DateFormat {
    /// Parses a date in strict mode. Use [`InputFormat`] to check the pattern once up front.
    pub fn parse(&self, input: &str, locale: Locale) -> Result<JalaliDate, Error> {
        if self.strict_input_error.is_some() {
            return Err(Error::InvalidPattern);
        }
        parse_parts(&self.parts, ParsingMode::Strict, input, locale)
    }
}

pub(crate) fn check_pattern(parts: &[Part], mode: ParsingMode) -> Result<(), Error> {
    const YEAR: u8 = 1;
    const MONTH: u8 = 2;
    const DAY: u8 = 4;
    const WEEKDAY: u8 = 8;
    let mut fields = 0;
    let mut variable_width = false;
    for part in parts {
        let (field, starts_with_digit, variable) = match part {
            Part::Year => (YEAR, true, false),
            Part::ShortYear => return Err(Error::UnsupportedInputToken),
            Part::Month => (MONTH, true, mode == ParsingMode::Flexible),
            Part::UnpaddedMonth => (MONTH, true, true),
            Part::MonthName => (MONTH, false, false),
            Part::Day => (DAY, true, mode == ParsingMode::Flexible),
            Part::UnpaddedDay => (DAY, true, true),
            Part::Weekday => (WEEKDAY, false, false),
            Part::Literal(text) => (
                0,
                text.chars().next().and_then(digit_value).is_some(),
                false,
            ),
        };
        if fields & field != 0 || (variable_width && starts_with_digit) {
            return Err(Error::AmbiguousInputPattern);
        }
        fields |= field;
        variable_width = variable;
    }
    let required = YEAR | MONTH | DAY;
    if fields & required != required {
        return Err(Error::IncompleteInputPattern);
    }
    Ok(())
}

fn parse_parts(
    parts: &[Part],
    mode: ParsingMode,
    mut input: &str,
    locale: Locale,
) -> Result<JalaliDate, Error> {
    let (mut year, mut month, mut day, mut weekday) = (0, 0, 0, None);
    for part in parts {
        match part {
            Part::Year => year = take_number(&mut input, 4)? as i32,
            Part::ShortYear => return Err(Error::UnsupportedInputToken),
            Part::Month | Part::UnpaddedMonth => {
                month = take_component(&mut input, mode, matches!(part, Part::UnpaddedMonth))?;
            }
            Part::Day | Part::UnpaddedDay => {
                day = take_component(&mut input, mode, matches!(part, Part::UnpaddedDay))?;
            }
            Part::MonthName => {
                month = take_name(
                    &mut input,
                    (1..=12).map(|m| (m, locale.valid_month_name(m))),
                )?;
            }
            Part::Weekday => {
                weekday = Some(take_name(
                    &mut input,
                    WEEKDAYS.into_iter().map(|d| (d, locale.weekday_name(d))),
                )?);
            }
            Part::Literal(literal) => {
                input = input.strip_prefix(literal).ok_or(Error::InvalidDateText)?
            }
        }
    }
    if !input.is_empty() {
        return Err(Error::InvalidDateText);
    }
    let date = JalaliDate::new(year, month, day)?;
    if weekday.is_some_and(|weekday| weekday != date.weekday()) {
        return Err(Error::WeekdayMismatch);
    }
    Ok(date)
}

fn take_component(input: &mut &str, mode: ParsingMode, unpadded: bool) -> Result<u8, Error> {
    if mode == ParsingMode::Strict && !unpadded {
        return Ok(take_number(input, 2)? as u8);
    }
    let mut number = take_number(input, 1)?;
    if input.chars().next().and_then(digit_value).is_some() {
        if number == 0 && mode == ParsingMode::Strict {
            return Err(Error::InvalidDateText);
        }
        number = number * 10 + take_number(input, 1)?;
    }
    Ok(number as u8)
}

fn take_number(input: &mut &str, width: usize) -> Result<u32, Error> {
    let mut chars = input.chars();
    let mut number = 0;
    for _ in 0..width {
        let digit = chars
            .next()
            .and_then(digit_value)
            .ok_or(Error::InvalidDateText)?;
        number = number * 10 + digit;
    }
    *input = chars.as_str();
    Ok(number)
}

fn take_name<T>(
    input: &mut &str,
    names: impl Iterator<Item = (T, &'static str)>,
) -> Result<T, Error> {
    for (value, name) in names {
        if input
            .get(..name.len())
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(name))
        {
            *input = &input[name.len()..];
            return Ok(value);
        }
    }
    Err(Error::InvalidDateText)
}
