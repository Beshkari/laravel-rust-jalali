use crate::{Error, JalaliDate, LocalTime, TimeZone, Timestamp, ZonedDateTime};
use jiff::tz::{AmbiguousOffset, TimeZoneDatabase};
use std::sync::LazyLock;

static DATABASE: LazyLock<TimeZoneDatabase> = LazyLock::new(TimeZoneDatabase::bundled);

/// Loads an IANA timezone from the bundled database, independent of host timezone data.
pub fn time_zone(name: &str) -> Result<TimeZone, Error> {
    let zone = DATABASE.get(name).map_err(|_| Error::UnknownTimezone)?;
    require_named(&zone)?;
    Ok(zone)
}

fn require_named(zone: &TimeZone) -> Result<(), Error> {
    zone.iana_name().map(|_| ()).ok_or(Error::UnknownTimezone)
}

impl JalaliDate {
    /// Returns the local civil date at an explicit reference instant.
    ///
    /// An application can pass its clock's current timestamp or a fixed instant in tests.
    pub fn today_at(reference: Timestamp, timezone: &TimeZone) -> Result<Self, Error> {
        require_named(timezone)?;
        Self::from_gregorian(timezone.to_datetime(reference).date())
    }
}

/// A Unix instant projected into a named IANA timezone with a local Solar Hijri date.
///
/// Equality includes the instant, the zone name, and its UTC offset at that instant.
#[derive(Debug, Clone)]
pub struct JalaliDateTime {
    zoned: ZonedDateTime,
    date: JalaliDate,
}

impl JalaliDateTime {
    /// Projects a Unix timestamp with floor seconds and a nonnegative nanosecond fraction.
    ///
    /// For example, half a second before the epoch is `(-1, 500_000_000)`.
    /// A nanosecond fraction of one billion or more is invalid.
    pub fn from_unix_timestamp(
        seconds: i64,
        nanoseconds: u32,
        timezone: TimeZone,
    ) -> Result<Self, Error> {
        if nanoseconds >= 1_000_000_000 {
            return Err(Error::InvalidTimestamp);
        }
        let total = i128::from(seconds) * 1_000_000_000 + i128::from(nanoseconds);
        let timestamp = Timestamp::from_nanosecond(total).map_err(|_| Error::InvalidTimestamp)?;
        Self::from_instant(timestamp, timezone)
    }

    /// Projects an existing Jiff instant into the supplied named IANA timezone.
    pub fn from_instant(instant: Timestamp, timezone: TimeZone) -> Result<Self, Error> {
        Self::try_from(ZonedDateTime::new(instant, timezone))
    }

    /// Projects an instant into a timezone such as `Asia/Tehran`.
    pub fn from_instant_named(instant: Timestamp, timezone: &str) -> Result<Self, Error> {
        Self::from_instant(instant, time_zone(timezone)?)
    }

    /// Resolves a local date and wall time. Repeated and skipped times return distinct errors.
    pub fn from_local(
        date: JalaliDate,
        time: LocalTime,
        timezone: TimeZone,
    ) -> Result<Self, Error> {
        require_named(&timezone)?;
        let local = date.to_gregorian()?.to_datetime(time);
        let candidate = timezone.to_ambiguous_timestamp(local);
        match candidate.offset() {
            AmbiguousOffset::Gap { .. } => Err(Error::NonexistentLocalTime),
            AmbiguousOffset::Fold { .. } => Err(Error::AmbiguousLocalTime),
            AmbiguousOffset::Unambiguous { .. } => Self::from_instant(
                candidate.unambiguous().map_err(|_| Error::OutOfRange)?,
                timezone,
            ),
        }
    }

    /// Returns the same instant in a different named IANA timezone.
    pub fn with_timezone(&self, timezone: TimeZone) -> Result<Self, Error> {
        Self::from_instant(self.timestamp(), timezone)
    }

    /// Returns the local Solar Hijri date.
    pub const fn date(&self) -> JalaliDate {
        self.date
    }

    /// Returns the local wall-clock time.
    pub fn time(&self) -> LocalTime {
        self.zoned.time()
    }

    /// Returns the IANA timezone.
    pub fn timezone(&self) -> &TimeZone {
        self.zoned.time_zone()
    }

    /// Returns the absolute Jiff timestamp for instant persistence.
    pub fn timestamp(&self) -> Timestamp {
        self.zoned.timestamp()
    }

    /// Borrows the native Jiff zoned date and time, whose civil date is Gregorian.
    pub const fn as_zoned(&self) -> &ZonedDateTime {
        &self.zoned
    }
}

impl TryFrom<ZonedDateTime> for JalaliDateTime {
    type Error = Error;

    fn try_from(zoned: ZonedDateTime) -> Result<Self, Error> {
        require_named(zoned.time_zone())?;
        let date = JalaliDate::from_gregorian(zoned.date())?;
        Ok(Self { zoned, date })
    }
}

impl From<JalaliDateTime> for ZonedDateTime {
    fn from(value: JalaliDateTime) -> Self {
        value.zoned
    }
}

impl PartialEq for JalaliDateTime {
    fn eq(&self, other: &Self) -> bool {
        self.timestamp() == other.timestamp()
            && self.timezone().iana_name() == other.timezone().iana_name()
            && self.zoned.offset() == other.zoned.offset()
    }
}

impl Eq for JalaliDateTime {}
