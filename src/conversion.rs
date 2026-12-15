use crate::{Error, GregorianDate, JalaliDate, Timestamp, Weekday};
use calendrical_calculations::{gregorian::fixed_from_gregorian, persian, rata_die::RataDie};
use jiff::tz::Offset;

const UNIX_EPOCH: RataDie = fixed_from_gregorian(1970, 1, 1);

impl JalaliDate {
    /// Converts a validated proleptic Gregorian date.
    pub fn from_gregorian(date: GregorianDate) -> Result<Self, Error> {
        Self::from_fixed(fixed_from_gregorian(
            i32::from(date.year()),
            date.month() as u8,
            date.day() as u8,
        ))
    }

    /// Validates Gregorian components and converts the resulting date.
    pub fn from_gregorian_ymd(year: i32, month: u32, day: u32) -> Result<Self, Error> {
        let year = i16::try_from(year).map_err(|_| Error::InvalidGregorianDate)?;
        let month = i8::try_from(month).map_err(|_| Error::InvalidGregorianDate)?;
        let day = i8::try_from(day).map_err(|_| Error::InvalidGregorianDate)?;
        Self::from_gregorian(
            GregorianDate::new(year, month, day).map_err(|_| Error::InvalidGregorianDate)?,
        )
    }

    /// Converts to a date suitable for a Gregorian database DATE column.
    pub fn to_gregorian(self) -> Result<GregorianDate, Error> {
        // A validated Jalali date is within 1827–2120, so its Unix midnight fits i64.
        let seconds = (self.fixed() - UNIX_EPOCH) * 86_400;
        let midnight = Timestamp::from_second(seconds).map_err(|_| Error::OutOfRange)?;
        Ok(Offset::UTC.to_datetime(midnight).date())
    }

    /// Returns the civil weekday shared with the corresponding Gregorian date.
    pub fn weekday(self) -> Weekday {
        // Rata Die 1 is Monday.
        match self.fixed().to_i64_date().rem_euclid(7) {
            1 => Weekday::Monday,
            2 => Weekday::Tuesday,
            3 => Weekday::Wednesday,
            4 => Weekday::Thursday,
            5 => Weekday::Friday,
            6 => Weekday::Saturday,
            _ => Weekday::Sunday,
        }
    }

    pub(crate) fn fixed(self) -> RataDie {
        persian::fixed_from_fast_persian(self.year(), self.month(), self.day())
    }

    pub(crate) fn from_fixed(date: RataDie) -> Result<Self, Error> {
        let (year, month, day) =
            persian::fast_persian_from_fixed(date).map_err(|_| Error::OutOfRange)?;
        Self::new(year, month, day)
    }
}

impl TryFrom<GregorianDate> for JalaliDate {
    type Error = Error;

    fn try_from(date: GregorianDate) -> Result<Self, Error> {
        Self::from_gregorian(date)
    }
}

impl TryFrom<JalaliDate> for GregorianDate {
    type Error = Error;

    fn try_from(date: JalaliDate) -> Result<Self, Error> {
        date.to_gregorian()
    }
}
