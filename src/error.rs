use std::fmt;

/// A date, format, arithmetic, or timezone operation failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The operation would produce a date outside the supported Solar Hijri range.
    OutOfRange,
    /// The Gregorian year, month, and day do not form a date.
    InvalidGregorianDate,
    /// A Solar Hijri month is outside 1–12.
    InvalidMonth,
    /// The day does not exist in the given Solar Hijri month.
    InvalidDay,
    /// The input does not match the date format.
    InvalidDateText,
    /// The pattern is empty, malformed, or lacks fields needed for parsing.
    InvalidPattern,
    /// An input pattern is missing a required year, month, or day.
    IncompleteInputPattern,
    /// The pattern repeats a field or places digits after a variable-width field without a separator.
    AmbiguousInputPattern,
    /// The pattern uses a display token that has no input interpretation.
    UnsupportedInputToken,
    /// The supplied weekday and the parsed date disagree.
    WeekdayMismatch,
    /// The timezone is unnamed or unknown to the bundled IANA database.
    UnknownTimezone,
    /// A backward timezone transition repeated the supplied local time.
    AmbiguousLocalTime,
    /// A forward timezone transition skipped the supplied local time.
    NonexistentLocalTime,
    /// An epoch timestamp has invalid seconds or a fractional part outside 0–999,999,999.
    InvalidTimestamp,
    /// The wire representation contains a leap second that Unix time cannot preserve.
    UnsupportedLeapSecond,
    /// An inclusive validation range is malformed or has its minimum after its maximum.
    InvalidDateBounds,
    /// A date is earlier than the inclusive validation minimum.
    BeforeMinimum,
    /// A date is later than the inclusive validation maximum.
    AfterMaximum,
    /// A date must be strictly before the comparison date.
    ExpectedBefore,
    /// A date must be strictly after the comparison date.
    ExpectedAfter,
    /// The locale, numeral system, or week start is unknown.
    InvalidLocalization,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::OutOfRange => "date is outside the supported Solar Hijri range",
            Self::InvalidGregorianDate => "invalid Gregorian date",
            Self::InvalidMonth => "Solar Hijri month must be between 1 and 12",
            Self::InvalidDay => "day is outside the Solar Hijri month",
            Self::InvalidDateText => "input does not match the date format",
            Self::InvalidPattern => "invalid date pattern",
            Self::IncompleteInputPattern => "an input pattern requires a year, month, and day",
            Self::AmbiguousInputPattern => {
                "input pattern repeats a field or joins ambiguous digits"
            }
            Self::UnsupportedInputToken => "the token is available for display only",
            Self::WeekdayMismatch => "weekday does not match the date",
            Self::UnknownTimezone => "unknown IANA timezone",
            Self::AmbiguousLocalTime => "local time is ambiguous",
            Self::NonexistentLocalTime => "local time does not exist",
            Self::InvalidTimestamp => "invalid Unix timestamp",
            Self::UnsupportedLeapSecond => "target timestamp does not represent leap seconds",
            Self::InvalidDateBounds => "invalid inclusive Solar Hijri date bounds",
            Self::BeforeMinimum => "date is before the minimum",
            Self::AfterMaximum => "date is after the maximum",
            Self::ExpectedBefore => "date must be strictly before the comparison date",
            Self::ExpectedAfter => "date must be strictly after the comparison date",
            Self::InvalidLocalization => "invalid localization setting",
        })
    }
}

impl std::error::Error for Error {}
