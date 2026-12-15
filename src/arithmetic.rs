use crate::{Error, JalaliDate, MAX_YEAR, MIN_YEAR, Weekday, days_in_month};

/// How to handle a month or year shift when the target month lacks the original day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MonthOverflow {
    /// Use the target month's last day.
    Clamp,
    /// Return [`Error::InvalidDay`].
    Reject,
}

impl JalaliDate {
    /// Adds signed civil days.
    pub fn add_days(self, days: i64) -> Result<Self, Error> {
        const MAX_SPAN: u64 = (MAX_YEAR - MIN_YEAR + 1) as u64 * 366;
        if days.unsigned_abs() >= MAX_SPAN {
            return Err(Error::OutOfRange);
        }
        Self::from_fixed(self.fixed().add(days))
    }

    /// Subtracts signed civil days.
    pub fn sub_days(self, days: i64) -> Result<Self, Error> {
        self.add_days(days.checked_neg().ok_or(Error::OutOfRange)?)
    }

    /// Returns the next civil date, even across a month or year boundary.
    pub fn tomorrow(self) -> Result<Self, Error> {
        self.add_days(1)
    }

    /// Returns the previous civil date, even across a month or year boundary.
    pub fn yesterday(self) -> Result<Self, Error> {
        self.sub_days(1)
    }

    /// Adds signed Solar Hijri months under an explicit overflow policy.
    pub fn add_months(self, months: i32, overflow: MonthOverflow) -> Result<Self, Error> {
        let index = i64::from(self.year()) * 12 + i64::from(self.month() - 1) + i64::from(months);
        let year = i32::try_from(index.div_euclid(12)).map_err(|_| Error::OutOfRange)?;
        self.shift_to(year, (index.rem_euclid(12) + 1) as u8, overflow)
    }

    /// Subtracts signed Solar Hijri months under an explicit overflow policy.
    pub fn sub_months(self, months: i32, overflow: MonthOverflow) -> Result<Self, Error> {
        self.add_months(months.checked_neg().ok_or(Error::OutOfRange)?, overflow)
    }

    /// Adds signed Solar Hijri years under an explicit overflow policy.
    pub fn add_years(self, years: i32, overflow: MonthOverflow) -> Result<Self, Error> {
        let year = self.year().checked_add(years).ok_or(Error::OutOfRange)?;
        self.shift_to(year, self.month(), overflow)
    }

    /// Subtracts signed Solar Hijri years under an explicit overflow policy.
    pub fn sub_years(self, years: i32, overflow: MonthOverflow) -> Result<Self, Error> {
        self.add_years(years.checked_neg().ok_or(Error::OutOfRange)?, overflow)
    }

    /// Returns `other - self` in signed civil days.
    pub fn days_until(self, other: Self) -> i64 {
        other.fixed() - self.fixed()
    }

    /// Returns the first day of the containing week under the supplied convention.
    pub fn start_of_week(self, first: Weekday) -> Result<Self, Error> {
        self.sub_days(self.days_from_week_start(first))
    }

    /// Returns the last day of the containing week under the supplied convention.
    pub fn end_of_week(self, first: Weekday) -> Result<Self, Error> {
        self.add_days(6 - self.days_from_week_start(first))
    }

    fn days_from_week_start(self, first: Weekday) -> i64 {
        i64::from(first.until(self.weekday()))
    }

    fn shift_to(self, year: i32, month: u8, overflow: MonthOverflow) -> Result<Self, Error> {
        let day = match overflow {
            MonthOverflow::Clamp => self.day().min(days_in_month(year, month)?),
            MonthOverflow::Reject => self.day(),
        };
        Self::new(year, month, day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_arithmetic_handles_extreme_inputs() {
        let date = JalaliDate::new(1404, 1, 1).unwrap();
        assert_eq!(date.sub_days(i64::MIN), Err(Error::OutOfRange));
        assert_eq!(date.add_days(i64::MIN), Err(Error::OutOfRange));
        assert_eq!(date.add_days(i64::MAX), Err(Error::OutOfRange));
        assert_eq!(
            date.sub_months(i32::MIN, MonthOverflow::Clamp),
            Err(Error::OutOfRange)
        );
        assert_eq!(
            date.add_years(i32::MAX, MonthOverflow::Reject),
            Err(Error::OutOfRange)
        );
    }
}
