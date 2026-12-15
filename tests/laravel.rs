#![cfg(feature = "laravel")]

use laravel::{
    Application, config::Env, container::Inject, testing::MakesHttpRequests, time::Timestamp,
    validation::Valid,
};
use laravel_rust_jalali::{
    DateFormat, Error, JalaliDate, Locale, Numerals, TimeZone, WeekStart, Weekday,
    integration::{
        ConfiguredJalaliDateRule, DateBounds, JalaliConfig, JalaliDateRule, JalaliService,
        JalaliServiceProvider, validate_after, validate_before, validate_jalali_date,
    },
};
use serde_json::json;

#[tokio::test]
async fn provider_registers_one_service_and_applies_app_config() {
    let app = Application::configure()
        .replace_env(Env::from_iter([
            ("JALALI_LOCALE", "fa"),
            ("JALALI_NUMERALS", "persian"),
            ("JALALI_FORMAT", "DD MMMM YYYY"),
            ("JALALI_INPUT_FORMAT", "YYYY-MM-DD"),
            ("JALALI_WEEK_START", "Monday"),
            ("JALALI_TIMEZONE", "UTC"),
        ]))
        .with_providers(|providers| {
            providers.add(JalaliServiceProvider);
        })
        .with_config(|config, _| {
            config.section_mut::<JalaliConfig>().format = DateFormat::new("DD/MM/YYYY").unwrap();
        })
        .create();
    app.boot().await.unwrap();
    let service = app.resolve::<JalaliService>().await;
    let second = app.resolve::<JalaliService>().await;
    assert!(std::ptr::eq(&*service, &*second));
    assert_eq!(service.config().locale, Locale::Persian);
    assert_eq!(service.config().numerals, Numerals::Persian);
    assert_eq!(service.config().week_start, WeekStart(Weekday::Monday));
    assert_eq!(service.config().timezone, TimeZone::UTC);
    let date = service.parse("۱۴۰۴-۰۱-۰۱").unwrap();
    assert_eq!(service.format(date), "۰۱/۰۱/۱۴۰۴");
    assert_eq!(service.parse("۰۱/۰۱/۱۴۰۴"), Err(Error::InvalidDateText));
    assert_eq!(
        service.start_of_week(date).unwrap().weekday(),
        Weekday::Monday
    );
    assert_eq!(
        JalaliDate::from_gregorian(laravel::time::civil::date(2025, 3, 21)),
        Ok(date)
    );
    assert_eq!(
        date.to_gregorian().unwrap(),
        laravel::time::civil::date(2025, 3, 21)
    );
}

#[test]
fn environment_reports_invalid_settings_and_validation_returns_typed_errors() {
    let env = Env::from_iter([
        ("JALALI_DISPLAY_FORMAT", "YYY"),
        ("JALALI_INPUT_FORMAT", "flexible:YYYYMMDD"),
        ("JALALI_DATE_BOUNDS", "1404-02-01..1404-01-01"),
        ("JALALI_TIMEZONE", "invalid"),
    ]);
    let _settings = JalaliConfig::from_env(&env);
    let error = env.validate().unwrap_err().to_string();
    assert!(error.contains("JALALI_DISPLAY_FORMAT"));
    assert!(error.contains("JALALI_INPUT_FORMAT"));
    assert!(error.contains("JALALI_DATE_BOUNDS"));
    assert!(error.contains("JALALI_TIMEZONE"));
    assert_eq!(validate_jalali_date("۱۴۰۴/۱۲/۳۰"), Err(Error::InvalidDay));
}

#[test]
fn native_jiff_keeps_fractional_instants_before_and_after_the_unix_epoch() {
    let service = JalaliService::new(JalaliConfig::default());
    for (input, expected_date) in [
        ("1969-12-31T23:59:59.875000001Z", "1348-10-11"),
        ("2025-03-20T21:00:00.125000009Z", "1404-01-01"),
    ] {
        let timestamp: Timestamp = input.parse().unwrap();
        let zoned = service.at_instant(timestamp).unwrap();
        assert_eq!(zoned.date().to_string(), expected_date);
        assert_eq!(zoned.timestamp(), timestamp);
        assert_eq!(zoned.as_zoned().timestamp(), timestamp);
    }
    let leap: Timestamp = "2016-12-31T23:59:60Z".parse().unwrap();
    assert_eq!(leap, "2016-12-31T23:59:59Z".parse::<Timestamp>().unwrap());
}

#[test]
fn limits_distinguish_inclusive_and_exclusive_comparisons() {
    let min: JalaliDate = "1404/01/01".parse().unwrap();
    let max = min.add_days(2).unwrap();
    let bounds = DateBounds::new(Some(min), Some(max)).unwrap();
    assert_eq!(bounds.validate(min), Ok(min));
    assert_eq!(bounds.validate(max), Ok(max));
    assert_eq!(
        bounds.validate(min.sub_days(1).unwrap()),
        Err(Error::BeforeMinimum)
    );
    assert_eq!(
        bounds.validate(max.add_days(1).unwrap()),
        Err(Error::AfterMaximum)
    );
    assert_eq!(
        DateBounds::new(Some(max), Some(min)),
        Err(Error::InvalidDateBounds)
    );
    assert_eq!(validate_before(min, max), Ok(min));
    assert_eq!(validate_after(max, min), Ok(max));
    assert_eq!(validate_before(min, min), Err(Error::ExpectedBefore));
    assert_eq!(validate_after(max, max), Err(Error::ExpectedAfter));
}

#[laravel::input]
#[validate(anyone)]
struct ConfiguredRequest {
    #[validate(required, ConfiguredJalaliDateRule)]
    date: String,
}

#[laravel::input]
#[validate(anyone)]
struct LegacyRequest {
    #[validate(required, JalaliDateRule)]
    date: String,
}

async fn configured(
    service: Inject<JalaliService>,
    Valid(input): Valid<ConfiguredRequest>,
) -> laravel::Result<String> {
    let date = service.validate(&input.date)?;
    Ok(service.format(date))
}

async fn legacy(Valid(input): Valid<LegacyRequest>) -> laravel::Result<String> {
    Ok(validate_jalali_date(&input.date)?
        .to_gregorian()?
        .to_string())
}

#[tokio::test]
async fn http_validation_uses_the_registered_service_and_locale() {
    let app = Application::configure()
        .replace_env(Env::from_iter([
            ("JALALI_LOCALE", "fa"),
            ("JALALI_NUMERALS", "persian"),
            ("JALALI_DISPLAY_FORMAT", "DD MMMM YYYY"),
            ("JALALI_INPUT_FORMAT", "flexible:YYYY-MM-DD"),
            ("JALALI_DATE_BOUNDS", "1404-01-01..1404-01-03"),
        ]))
        .with_providers(|providers| {
            providers.add(JalaliServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.post("/configured", configured);
                route.post("/legacy", legacy);
            });
        })
        .create();
    app.boot().await.unwrap();

    app.post("/api/configured")
        .json(json!({"date": "۱۴٠4-۱-٢"}))
        .await
        .assert_ok()
        .assert_see("۰۲ فروردین ۱۴۰۴");
    for (input, message_fragment) in [
        ("1403-12-30", "پیش از حداقل مجاز"),
        ("1404-1-4", "پس از حداکثر مجاز"),
        ("1404/1/1", "تاریخ هجری شمسی معتبر"),
    ] {
        let response = app
            .post("/api/configured")
            .json(json!({"date": input}))
            .await;
        response.assert_status(422);
        let error = response.json();
        let message = error["errors"]["date"][0].as_str().unwrap();
        assert!(message.contains(message_fragment), "{message}");
    }

    app.post("/api/legacy")
        .json(json!({"date": "۱۴۰۳/۱۲/۳۰"}))
        .await
        .assert_ok()
        .assert_see("2025-03-20");
    app.post("/api/legacy")
        .json(json!({"date": "1404/12/30"}))
        .await
        .assert_status(422);
}
