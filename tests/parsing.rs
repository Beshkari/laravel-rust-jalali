use laravel_rust_jalali::{
    DateFormat, Error, InputFormat, JalaliDate, Locale, Numerals, ParsingMode,
};
use proptest::prelude::*;

#[test]
fn widths_and_output_only_tokens_have_explicit_semantics() {
    let date = JalaliDate::new(1404, 1, 2).unwrap();
    let display = DateFormat::new("YY/M/D dddd").unwrap();
    assert_eq!(
        display.format(date, Locale::English, Numerals::Arabic),
        "٠٤/١/٢ Saturday"
    );
    assert_eq!(
        InputFormat::new("YY/MM/DD", ParsingMode::Strict),
        Err(Error::UnsupportedInputToken)
    );
    for unsupported in ["YYY/MM/DD", "YYYY/MMM/DD", "ddd YYYY/MM/DD", "YYYY/MM/DDD"] {
        assert_eq!(DateFormat::new(unsupported), Err(Error::InvalidPattern));
    }

    let strict = InputFormat::new("YYYY/M/D", ParsingMode::Strict).unwrap();
    assert_eq!(strict.parse("١٤۰4/۱/2", Locale::English), Ok(date));
    assert_eq!(
        strict.parse("1404/01/2", Locale::English),
        Err(Error::InvalidDateText)
    );
    assert_eq!(
        InputFormat::default().parse("1404/1/2", Locale::English),
        Err(Error::InvalidDateText)
    );

    let flexible: InputFormat = "flexible:YYYY/MM/DD".parse().unwrap();
    assert_eq!(flexible.mode(), ParsingMode::Flexible);
    for input in ["1404/1/2", "۱۴۰۴/۰۱/۲", "١٤٠٤/١/٠٢", "۱۴٠4/01/٠٢"] {
        assert_eq!(flexible.parse(input, Locale::English), Ok(date));
    }
    for input in [
        "1404/001/2",
        "1404/1/002",
        "1404/1/2 ",
        "1404/1/۲a",
        "۱۴۰۴/۱/🍎",
        "1404/١/२",
    ] {
        assert_eq!(
            flexible.parse(input, Locale::English),
            Err(Error::InvalidDateText)
        );
    }
    assert_eq!(
        flexible.parse("1404/12/30", Locale::English),
        Err(Error::InvalidDay)
    );
}

#[test]
fn ambiguous_patterns_fail_during_configuration() {
    for input in [
        "YYYYMMDD",
        "YYYY/MDD",
        "YYYY/M[۱]/DD",
        "YYYY/MM/MMMM/DD",
        "dddd/YYYY/MM/DD/dddd",
    ] {
        assert_eq!(
            InputFormat::new(input, ParsingMode::Flexible),
            Err(Error::AmbiguousInputPattern)
        );
    }
    assert_eq!(
        InputFormat::new("YYYY/MM", ParsingMode::Strict),
        Err(Error::IncompleteInputPattern)
    );
    assert_eq!(
        InputFormat::new("YYYY/[MM/DD", ParsingMode::Strict),
        Err(Error::InvalidPattern)
    );
    let compact = InputFormat::new("YYYYMMDD", ParsingMode::Strict).unwrap();
    assert_eq!(
        compact.parse("۱۴۰۴۰۱۰۲", Locale::Persian),
        JalaliDate::new(1404, 1, 2)
    );
    let named = InputFormat::new("dddd، DD MMMM YYYY", ParsingMode::Flexible).unwrap();
    assert_eq!(
        named.parse("شنبه، ۲ فروردین ۱۴۰۴", Locale::Persian),
        JalaliDate::new(1404, 1, 2)
    );
    assert_eq!(
        named.parse("جمعه، ۲ فروردین ۱۴۰۴", Locale::Persian),
        Err(Error::WeekdayMismatch)
    );
}

proptest! {
    #[test]
    fn flexible_input_accepts_padded_and_unpadded_date_output(
        year in 1206..=1498i32,
        month in 1..=12u8,
        day in 1..=29u8,
        digits in prop::sample::select(vec![Numerals::Latin, Numerals::Persian, Numerals::Arabic]),
        month_padded in any::<bool>(),
        day_padded in any::<bool>(),
    ) {
        let date = JalaliDate::new(year, month, day).unwrap();
        let month_token = if month_padded { "MM" } else { "M" };
        let day_token = if day_padded { "DD" } else { "D" };
        let display = DateFormat::new(&format!("YYYY/{month_token}/{day_token}")).unwrap();
        let text = display.format(date, Locale::English, digits);
        let pattern = InputFormat::new("YYYY/MM/DD", ParsingMode::Flexible).unwrap();
        prop_assert_eq!(pattern.parse(&text, Locale::English), Ok(date));
    }
}
