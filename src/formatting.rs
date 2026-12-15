use crate::{Error, JalaliDate, Locale, Numerals};
use std::str::FromStr;

/// A reusable date pattern for display.
///
/// Available tokens are `YYYY` (four-digit year), `YY` (last two year digits),
/// `MM` and `DD` (two digits), `M` and `D` (unpadded), `MMMM` (full
/// month name), and `dddd` (full weekday name). See [`crate::InputFormat`]
/// for validated input patterns.
/// Surround literal text with brackets. Outside brackets, letters reserved for
/// tokens (`Y`, `M`, `D`, and `d`) must form a complete token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateFormat {
    pub(crate) parts: Vec<Part>,
    pub(crate) strict_input_error: Option<Error>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Part {
    Year,
    ShortYear,
    Month,
    UnpaddedMonth,
    Day,
    UnpaddedDay,
    MonthName,
    Weekday,
    Literal(String),
}

impl DateFormat {
    /// Compiles a custom date pattern, returning an error for malformed tokens or brackets.
    pub fn new(mut pattern: &str) -> Result<Self, Error> {
        let mut parts = Vec::new();
        while let Some(ch) = pattern.chars().next() {
            let (part, rest) = match ch {
                'Y' | 'M' | 'D' | 'd' => {
                    let width = pattern.bytes().take_while(|byte| *byte == ch as u8).count();
                    let part = match &pattern[..width] {
                        "YYYY" => Part::Year,
                        "YY" => Part::ShortYear,
                        "MMMM" => Part::MonthName,
                        "MM" => Part::Month,
                        "M" => Part::UnpaddedMonth,
                        "DD" => Part::Day,
                        "D" => Part::UnpaddedDay,
                        "dddd" => Part::Weekday,
                        _ => return Err(Error::InvalidPattern),
                    };
                    (part, &pattern[width..])
                }
                '[' => {
                    let (literal, rest) =
                        pattern[1..].split_once(']').ok_or(Error::InvalidPattern)?;
                    if literal.contains('[') || literal.is_empty() {
                        return Err(Error::InvalidPattern);
                    }
                    (Part::Literal(literal.into()), rest)
                }
                ']' => return Err(Error::InvalidPattern),
                _ => (Part::Literal(ch.into()), &pattern[ch.len_utf8()..]),
            };
            if let (Some(Part::Literal(previous)), Part::Literal(literal)) =
                (parts.last_mut(), &part)
            {
                previous.push_str(literal);
            } else {
                parts.push(part);
            }
            pattern = rest;
        }
        if parts.is_empty() {
            return Err(Error::InvalidPattern);
        }
        let strict_input_error =
            crate::parsing::check_pattern(&parts, crate::ParsingMode::Strict).err();
        Ok(Self {
            parts,
            strict_input_error,
        })
    }

    /// Formats a date. Numeral localization applies to numeric tokens.
    pub fn format(&self, date: JalaliDate, locale: Locale, numerals: Numerals) -> String {
        let mut output = String::with_capacity(24);
        for part in &self.parts {
            match part {
                Part::Year => push_number(&mut output, numerals, date.year() as u32, 1000),
                Part::ShortYear => push_number(&mut output, numerals, date.year() as u32 % 100, 10),
                Part::Month => push_number(&mut output, numerals, u32::from(date.month()), 10),
                Part::Day => push_number(&mut output, numerals, u32::from(date.day()), 10),
                Part::UnpaddedMonth => push_unpadded(&mut output, numerals, date.month()),
                Part::UnpaddedDay => push_unpadded(&mut output, numerals, date.day()),
                Part::MonthName => output.push_str(locale.valid_month_name(date.month())),
                Part::Weekday => output.push_str(locale.weekday_name(date.weekday())),
                Part::Literal(literal) => output.push_str(literal),
            }
        }
        output
    }
}

fn push_unpadded(output: &mut String, numerals: Numerals, value: u8) {
    let place = if value >= 10 { 10 } else { 1 };
    push_number(output, numerals, u32::from(value), place);
}

fn push_number(output: &mut String, numerals: Numerals, value: u32, mut place: u32) {
    while place != 0 {
        output.push(numerals.digit((value / place) % 10));
        place /= 10;
    }
}

impl Default for DateFormat {
    fn default() -> Self {
        Self {
            parts: vec![
                Part::Year,
                Part::Literal("/".into()),
                Part::Month,
                Part::Literal("/".into()),
                Part::Day,
            ],
            strict_input_error: None,
        }
    }
}

impl FromStr for DateFormat {
    type Err = Error;

    fn from_str(pattern: &str) -> Result<Self, Error> {
        Self::new(pattern)
    }
}
