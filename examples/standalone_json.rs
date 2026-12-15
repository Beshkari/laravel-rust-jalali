use laravel_rust_jalali::{
    DateFormat, GregorianDate, InputFormat, JalaliDate, JalaliDateTime, Locale, Numerals,
    Timestamp, time_zone,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input: InputFormat = "flexible:YYYY/M/D".parse()?;
    let date = input.parse("۱۴۰۴/۱/۱", Locale::Persian)?;
    let display = DateFormat::new("DD MMMM YYYY")?;
    assert_eq!(
        display.format(date, Locale::Persian, Numerals::Persian),
        "۰۱ فروردین ۱۴۰۴"
    );
    let database_date = date.to_gregorian()?;
    assert_eq!(database_date, GregorianDate::new(2025, 3, 21)?);
    assert_eq!(JalaliDate::try_from(database_date)?, date);
    assert_eq!(date.tomorrow()?.yesterday()?, date);
    let json = serde_json::to_string(&date)?;
    assert_eq!(json, "\"1404-01-01\"");
    assert_eq!(serde_json::from_str::<JalaliDate>(&json)?, date);

    let tehran = time_zone("Asia/Tehran")?;
    let reference: Timestamp = "2025-03-20T21:00:00.123456789Z".parse()?;
    assert_eq!(JalaliDate::today_at(reference, &tehran)?, date);
    let zoned = JalaliDateTime::from_instant(reference, tehran)?;
    let json = serde_json::to_string(&zoned)?;
    let decoded: JalaliDateTime = serde_json::from_str(&json)?;
    assert_eq!(decoded.timestamp(), reference);
    assert_eq!(decoded.as_zoned().offset().seconds(), 12_600);
    println!("{json}");
    Ok(())
}
