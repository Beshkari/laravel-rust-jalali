use crate::Error;
use std::str::FromStr;

/// Digit script for output. All three are accepted when parsing numbers.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Numerals {
    /// ASCII digits, 0–9.
    #[default]
    Latin,
    /// Persian digits, ۰–۹.
    Persian,
    /// Arabic-Indic digits, ٠–٩.
    Arabic,
}

impl Numerals {
    /// Converts the supported digits in arbitrary text, preserving other characters.
    pub fn convert(self, input: &str) -> String {
        let zero = match self {
            Self::Latin => '0',
            Self::Persian => '۰',
            Self::Arabic => '٠',
        };
        input
            .chars()
            .map(|ch| {
                digit_value(ch)
                    .and_then(|value| char::from_u32(u32::from(zero) + value))
                    .unwrap_or(ch)
            })
            .collect()
    }

    pub(crate) fn digit(self, value: u32) -> char {
        let digits = match self {
            Self::Latin => ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'],
            Self::Persian => ['۰', '۱', '۲', '۳', '۴', '۵', '۶', '۷', '۸', '۹'],
            Self::Arabic => ['٠', '١', '٢', '٣', '٤', '٥', '٦', '٧', '٨', '٩'],
        };
        digits[value as usize]
    }
}

impl FromStr for Numerals {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Error> {
        match value {
            "latin" => Ok(Self::Latin),
            "persian" => Ok(Self::Persian),
            "arabic" => Ok(Self::Arabic),
            _ => Err(Error::InvalidLocalization),
        }
    }
}

pub(crate) fn digit_value(ch: char) -> Option<u32> {
    let zero = match ch {
        '0'..='9' => '0',
        '۰'..='۹' => '۰',
        '٠'..='٩' => '٠',
        _ => return None,
    };
    Some(u32::from(ch) - u32::from(zero))
}
