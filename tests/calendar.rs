use jiff::ToSpan;
use laravel_rust_jalali::{
    DateFormat, Error, GregorianDate, JalaliDate, JalaliDateTime, LocalTime, Locale, MAX_YEAR,
    MIN_YEAR, MonthOverflow, Numerals, TimeZone, Timestamp, Weekday, ZonedDateTime, days_in_month,
    is_leap_year, time_zone,
};
use proptest::prelude::*;

// University of Tehran Calendar Center data from the CC0 transcription.
// The fixture header records its source and attribution.
#[test]
fn calendar_agrees_with_independent_nowruz_and_leap_year_fixtures() {
    let rows = include_str!("fixtures/tehran-nowruz.txt")
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'));
    let mut previous = None::<JalaliDate>;
    let mut checked_days = 0;
    let mut expected_year = MIN_YEAR;
    for row in rows {
        let (year, gregorian) = row.split_once(' ').unwrap();
        let leap = year.ends_with('*');
        let year: i32 = year.trim_end_matches('*').parse().unwrap();
        let gregorian: GregorianDate = gregorian.parse().unwrap();
        assert_eq!(year, expected_year);
        expected_year += 1;
        assert_eq!(is_leap_year(year), Ok(leap), "year {year}");
        let last_day = if leap { 30 } else { 29 };
        let last = JalaliDate::new(year, 12, last_day).unwrap();
        let first = JalaliDate::new(year, 1, 1).unwrap();
        let mut expected = gregorian;
        // Derive every date from the independent year anchor and civil month lengths.
        for (index, length) in [31, 31, 31, 31, 31, 31, 30, 30, 30, 30, 30, last_day]
            .into_iter()
            .enumerate()
        {
            let month = index as u8 + 1;
            assert_eq!(days_in_month(year, month), Ok(length));
            assert_eq!(JalaliDate::new(year, month, 0), Err(Error::InvalidDay));
            assert_eq!(
                JalaliDate::new(year, month, length + 1),
                Err(Error::InvalidDay)
            );
            let first_of_month = JalaliDate::new(year, month, 1).unwrap();
            let last_of_month = JalaliDate::new(year, month, length).unwrap();
            for day in 1..=length {
                let date = JalaliDate::new(year, month, day).unwrap();
                let actual = date.to_gregorian().unwrap();
                assert_eq!(actual, expected, "{date}");
                assert_eq!(JalaliDate::try_from(expected), Ok(date));
                assert_eq!(JalaliDate::try_from(actual), Ok(date));
                assert_eq!(date.weekday(), expected.weekday());
                assert_eq!(date.start_of_month(), first_of_month);
                assert_eq!(date.end_of_month(), last_of_month);
                assert_eq!(date.start_of_year(), first);
                assert_eq!(date.end_of_year(), last);
                assert_eq!(date.is_leap_year(), leap);
                if let Some(prior) = previous {
                    assert_eq!(prior.add_days(1), Ok(date));
                    assert_eq!(date.sub_days(1), Ok(prior));
                    assert_eq!(prior.days_until(date), 1);
                }
                previous = Some(date);
                checked_days += 1;
                expected = expected.tomorrow().unwrap();
            }
        }
    }
    assert_eq!(expected_year, MAX_YEAR + 1);
    assert_eq!(checked_days, 107_016);
}

#[test]
fn nowruz_recent_official_examples() {
    for (jalali, gregorian) in [
        ("1399-12-30", "2021-03-20"),
        ("1400-01-01", "2021-03-21"),
        ("1403-01-01", "2024-03-20"),
        ("1403-12-30", "2025-03-20"),
        ("1404-01-01", "2025-03-21"),
        ("1404-01-15", "2025-04-04"),
        ("1404-12-29", "2026-03-20"),
        ("1405-01-01", "2026-03-21"),
    ] {
        assert_eq!(
            jalali
                .parse::<JalaliDate>()
                .unwrap()
                .to_gregorian()
                .unwrap(),
            gregorian.parse::<GregorianDate>().unwrap()
        );
    }
}

#[test]
fn validation_and_calendar_endpoints() {
    assert_eq!(JalaliDate::new(1404, 12, 30), Err(Error::InvalidDay));
    assert_eq!(JalaliDate::new(1404, 13, 1), Err(Error::InvalidMonth));
    assert_eq!(JalaliDate::new(1404, 1, 0), Err(Error::InvalidDay));
    assert_eq!(JalaliDate::new(MIN_YEAR - 1, 1, 1), Err(Error::OutOfRange));
    assert_eq!(
        JalaliDate::from_gregorian_ymd(2025, 2, 29),
        Err(Error::InvalidGregorianDate)
    );
    assert_eq!(
        JalaliDate::from_gregorian_ymd(2024, 13, 1),
        Err(Error::InvalidGregorianDate)
    );
    let start = JalaliDate::new(MIN_YEAR, 1, 1).unwrap();
    let end = JalaliDate::new(MAX_YEAR, 1, 1).unwrap().end_of_year();
    assert_eq!(start.sub_days(1), Err(Error::OutOfRange));
    assert_eq!(end.add_days(1), Err(Error::OutOfRange));
    assert_eq!(
        start.sub_months(1, MonthOverflow::Clamp),
        Err(Error::OutOfRange)
    );
    assert_eq!(
        end.add_years(1, MonthOverflow::Clamp),
        Err(Error::OutOfRange)
    );
    assert_eq!(
        JalaliDate::try_from(GregorianDate::MIN),
        Err(Error::OutOfRange)
    );
    assert_eq!(
        JalaliDate::try_from(GregorianDate::MAX),
        Err(Error::OutOfRange)
    );
    assert_eq!(
        JalaliDate::from_gregorian_ymd(i32::MAX, 1, 1),
        Err(Error::InvalidGregorianDate)
    );
    assert_eq!(
        JalaliDate::from_gregorian_ymd(2025, u32::MAX, 1),
        Err(Error::InvalidGregorianDate)
    );
}

#[test]
fn localization_and_strict_patterns() {
    let date = JalaliDate::new(1404, 1, 1).unwrap();
    assert_eq!("۱۴٠4/۰١/01".parse(), Ok(date));
    assert_eq!("١٤٠٤-٠١-٠١".parse(), Ok(date));
    assert_eq!(
        "1404/01-01".parse::<JalaliDate>(),
        Err(Error::InvalidDateText)
    );
    assert_eq!(
        "1404/1/01".parse::<JalaliDate>(),
        Err(Error::InvalidDateText)
    );
    assert_eq!(
        "1404/01/01 ".parse::<JalaliDate>(),
        Err(Error::InvalidDateText)
    );
    assert_eq!(Numerals::Arabic.convert("کد ۱۲۳-456"), "کد ١٢٣-٤٥٦");
    let pattern = DateFormat::new("dddd, DD MMMM YYYY [AP 1]").unwrap();
    let fa = "جمعه, ۰۱ فروردین ۱۴۰۴ AP 1";
    assert_eq!(pattern.format(date, Locale::Persian, Numerals::Persian), fa);
    assert_eq!(pattern.parse(fa, Locale::Persian), Ok(date));
    assert_eq!(
        pattern.parse("friday, 01 FARVARDIN 1404 AP 1", Locale::English),
        Ok(date)
    );
    assert_eq!(
        pattern.parse("Monday, 01 Farvardin 1404 AP 1", Locale::English),
        Err(Error::WeekdayMismatch)
    );
    assert_eq!(DateFormat::new("YYYY/[bad"), Err(Error::InvalidPattern));
    assert_eq!(
        DateFormat::new("YYYY")
            .unwrap()
            .parse("1404", Locale::English),
        Err(Error::InvalidPattern)
    );
    assert_eq!(
        DateFormat::new("YYYY MM DD YYYY")
            .unwrap()
            .parse("1404 01 01 1404", Locale::English),
        Err(Error::InvalidPattern)
    );
}

#[test]
fn arithmetic_respects_clamp_and_reject() {
    use MonthOverflow::{Clamp, Reject};
    let leap_end = JalaliDate::new(1403, 12, 30).unwrap();
    let nowruz = JalaliDate::new(1404, 1, 1).unwrap();
    let late_summer = JalaliDate::new(1404, 6, 31).unwrap();
    assert_eq!(leap_end.add_days(1), Ok(nowruz));
    assert_eq!(nowruz.sub_days(1), Ok(leap_end));
    assert_eq!(nowruz.days_until(leap_end), -1);
    assert_eq!(
        leap_end.add_years(1, Clamp).unwrap().to_string(),
        "1404-12-29"
    );
    assert_eq!(
        leap_end.sub_years(1, Clamp).unwrap().to_string(),
        "1402-12-29"
    );
    assert_eq!(leap_end.add_years(1, Reject), Err(Error::InvalidDay));
    assert_eq!(
        late_summer.add_months(1, Clamp).unwrap().to_string(),
        "1404-07-30"
    );
    assert_eq!(late_summer.add_months(1, Reject), Err(Error::InvalidDay));
    assert_eq!(
        nowruz.sub_months(1, Reject).unwrap().to_string(),
        "1403-12-01"
    );
    assert_eq!(late_summer.start_of_month().day(), 1);
    assert_eq!(late_summer.end_of_month(), late_summer);
    assert_eq!(late_summer.start_of_year(), nowruz);
    assert_eq!(
        nowruz.start_of_week(Weekday::Monday).unwrap().weekday(),
        Weekday::Monday
    );
    assert_eq!(
        nowruz.start_of_week(Weekday::Saturday).unwrap().weekday(),
        Weekday::Saturday
    );
}

#[test]
fn tehran_offset_and_local_date_follow_iana_history() {
    let tehran = time_zone("Asia/Tehran").unwrap();
    // IANA tzdb records LMT, DST through 2022, and standard time since 2023.
    for (year, offset) in [
        (1900, 3 * 3600 + 25 * 60 + 44),
        (2022, 16_200),
        (2023, 12_600),
    ] {
        let utc: Timestamp = format!("{year}-07-01T21:00:00Z").parse().unwrap();
        let zoned = JalaliDateTime::from_instant_named(utc, "Asia/Tehran").unwrap();
        assert_eq!(zoned.as_zoned().offset().seconds(), offset);
        assert_eq!(zoned.date().to_gregorian().unwrap().day(), 2);
        assert_eq!(zoned.timestamp(), utc);
    }
    let utc: Timestamp = "2025-03-20T21:00:00Z".parse().unwrap();
    let zoned = JalaliDateTime::from_instant(utc, tehran.clone()).unwrap();
    assert_eq!(zoned.date().to_string(), "1404-01-01");
    assert_eq!(
        zoned
            .with_timezone(TimeZone::UTC)
            .unwrap()
            .date()
            .to_string(),
        "1403-12-30"
    );
    assert_eq!(
        JalaliDateTime::from_local(zoned.date(), zoned.time(), tehran.clone()),
        Ok(zoned.clone())
    );
    assert_eq!(
        JalaliDateTime::try_from(ZonedDateTime::new(utc, tehran)),
        Ok(zoned.clone())
    );
    assert_eq!(ZonedDateTime::from(zoned).timestamp(), utc);
    assert_eq!(
        JalaliDateTime::from_instant_named(utc, "Iran/Invalid"),
        Err(Error::UnknownTimezone)
    );
}

#[test]
fn tehran_dst_gaps_and_folds_are_typed_errors() {
    let tehran = time_zone("Asia/Tehran").unwrap();
    let skipped = JalaliDate::from_gregorian_ymd(2022, 3, 22).unwrap();
    let repeated = JalaliDate::from_gregorian_ymd(2022, 9, 21).unwrap();
    assert_eq!(
        JalaliDateTime::from_local(
            skipped,
            "00:30:00".parse::<LocalTime>().unwrap(),
            tehran.clone()
        ),
        Err(Error::NonexistentLocalTime)
    );
    assert_eq!(
        JalaliDateTime::from_local(repeated, "23:30:00".parse::<LocalTime>().unwrap(), tehran),
        Err(Error::AmbiguousLocalTime)
    );
}

#[test]
fn explicit_clock_and_unix_timestamp_preserve_instant_and_precision() {
    let zone = time_zone("Asia/Tehran").unwrap();
    let tehran = JalaliDateTime::from_unix_timestamp(-1, 500_000_001, zone.clone()).unwrap();
    let utc = tehran.timestamp();
    assert_eq!(utc.as_nanosecond(), -499_999_999);
    assert_eq!(
        tehran.with_timezone(TimeZone::UTC).unwrap().timestamp(),
        utc
    );
    assert_eq!(
        JalaliDateTime::from_unix_timestamp(i64::MAX, 0, zone.clone()),
        Err(Error::InvalidTimestamp)
    );
    assert_eq!(
        JalaliDateTime::from_unix_timestamp(59, 1_000_000_000, zone.clone()),
        Err(Error::InvalidTimestamp)
    );

    let now = "2025-03-20T21:00:00Z".parse().unwrap();
    let today = JalaliDate::today_at(now, &zone).unwrap();
    assert_eq!(today.to_string(), "1404-01-01");
    assert_eq!(today.yesterday().unwrap().to_string(), "1403-12-30");
    assert_eq!(today.tomorrow().unwrap().to_string(), "1404-01-02");
    let start = today.start_of_week(Weekday::Saturday).unwrap();
    let end = today.end_of_week(Weekday::Saturday).unwrap();
    assert_eq!(start.days_until(end), 6);
    assert_eq!(end.weekday(), Weekday::Friday);
    let last = JalaliDate::new(MAX_YEAR, 1, 1).unwrap().end_of_year();
    assert_eq!(last.end_of_week(last.weekday()), Err(Error::OutOfRange));
    assert_eq!(
        JalaliDateTime::from_instant(Timestamp::MAX, zone),
        Err(Error::OutOfRange)
    );
    assert_eq!(
        JalaliDateTime::from_instant(now, TimeZone::fixed(jiff::tz::Offset::constant(1))),
        Err(Error::UnknownTimezone)
    );
}

proptest! {
    #[test]
    fn rejecting_month_shift_is_reversible(
        year in MIN_YEAR..=MAX_YEAR,
        month in 1..=12u8,
        day in 1..=31u8,
        months in -500..=500i32,
    ) {
        if let Ok(date) = JalaliDate::new(year, month, day)
            && let Ok(shifted) = date.add_months(months, MonthOverflow::Reject)
        {
            prop_assert_eq!(shifted.sub_months(months, MonthOverflow::Reject), Ok(date));
            prop_assert_eq!(shifted.day(), day);
        }
    }

    #[test]
    fn arbitrary_unicode_input_is_total(text in any::<String>()) {
        if let Ok(date) = text.parse::<JalaliDate>() {
            prop_assert_eq!(date.to_string().parse::<JalaliDate>(), Ok(date));
        }
        if let Ok(format) = DateFormat::new(&text) {
            let date = JalaliDate::new(1404, 1, 1).unwrap();
            let output = format.format(date, Locale::Persian, Numerals::Arabic);
            if let Ok(parsed) = format.parse(&output, Locale::Persian) {
                prop_assert_eq!(parsed, date);
            }
        }
    }

    #[test]
    fn gregorian_round_trip_and_day_shifts(day in 0..107_016i64, shift in -180..=180i64) {
        let origin = GregorianDate::constant(1827, 3, 22);
        let gregorian = origin.checked_add(day.days()).unwrap();
        let jalali = JalaliDate::try_from(gregorian).unwrap();
        prop_assert_eq!(GregorianDate::try_from(jalali).unwrap(), gregorian);
        if let Ok(shifted) = jalali.add_days(shift) {
            prop_assert_eq!(shifted.sub_days(shift), Ok(jalali));
            prop_assert_eq!(jalali.days_until(shifted), shift);
        }
    }

    #[test]
    fn localized_patterns_round_trip(
        year in MIN_YEAR..=MAX_YEAR,
        month in 1..=12u8,
        day in 1..=29u8,
        locale in prop::sample::select(vec![Locale::English, Locale::Persian]),
        numerals in prop::sample::select(vec![Numerals::Latin, Numerals::Persian, Numerals::Arabic])
    ) {
        let date = JalaliDate::new(year, month, day).unwrap();
        let pattern = DateFormat::new("dddd DD MMMM YYYY").unwrap();
        let text = pattern.format(date, locale, numerals);
        prop_assert_eq!(pattern.parse(&text, locale), Ok(date));
    }
}
