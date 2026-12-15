use crate::{Error as CalendarError, JalaliDate, JalaliDateTime, Timestamp};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

impl Serialize for JalaliDate {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for JalaliDate {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        let date: Self = text.parse().map_err(D::Error::custom)?;
        if !text.is_ascii() || text.as_bytes().get(4) != Some(&b'-') {
            return Err(D::Error::custom(
                "expected a Solar Hijri date in ASCII YYYY-MM-DD",
            ));
        }
        Ok(date)
    }
}

impl Serialize for JalaliDateTime {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let name = self.timezone().iana_name().ok_or_else(|| {
            <S::Error as serde::ser::Error>::custom(CalendarError::UnknownTimezone)
        })?;
        serializer.collect_str(&format_args!("{}[{}]", self.timestamp(), name,))
    }
}

impl<'de> Deserialize<'de> for JalaliDateTime {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        let (instant, timezone) = text
            .strip_suffix(']')
            .and_then(|text| text.split_once('['))
            .ok_or_else(|| {
                D::Error::custom("expected an RFC 3339 instant followed by [IANA timezone]")
            })?;
        let bytes = instant.as_bytes();
        if bytes.get(4) != Some(&b'-')
            || bytes.get(7) != Some(&b'-')
            || !matches!(bytes.get(10), Some(b'T' | b't'))
            || bytes.get(13) != Some(&b':')
            || bytes.get(16) != Some(&b':')
        {
            return Err(D::Error::custom(CalendarError::InvalidTimestamp));
        }
        if bytes.get(17..19) == Some(b"60") {
            return Err(D::Error::custom(CalendarError::UnsupportedLeapSecond));
        }
        let instant: Timestamp = instant.parse().map_err(D::Error::custom)?;
        Self::from_instant_named(instant, timezone).map_err(D::Error::custom)
    }
}
