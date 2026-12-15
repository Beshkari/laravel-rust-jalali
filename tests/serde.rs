#![cfg(feature = "serde")]

use laravel_rust_jalali::{JalaliDate, JalaliDateTime, time_zone};

#[test]
fn civil_json_is_canonical_and_validated() {
    let date: JalaliDate = "۱۴۰۴/۰۱/۰۱".parse().unwrap();
    let json = serde_json::to_string(&date).unwrap();
    assert_eq!(json, "\"1404-01-01\"");
    assert_eq!(serde_json::from_str::<JalaliDate>(&json).unwrap(), date);
    for invalid in [
        r#""1404-12-30""#,
        r#""۱۴۰۴-۰۱-۰۱""#,
        r#""1404/01/01""#,
        "14040101",
    ] {
        assert!(serde_json::from_str::<JalaliDate>(invalid).is_err());
    }
}

#[test]
fn zoned_json_preserves_instant_and_zone() {
    let instant = "2025-03-20T21:00:00Z".parse().unwrap();
    let zoned = JalaliDateTime::from_instant_named(instant, "Asia/Tehran").unwrap();
    let json = serde_json::to_string(&zoned).unwrap();
    assert_eq!(json, "\"2025-03-20T21:00:00Z[Asia/Tehran]\"");
    assert_eq!(
        serde_json::from_str::<JalaliDateTime>(&json).unwrap(),
        zoned
    );
    assert!(serde_json::from_str::<JalaliDateTime>(r#""2025-03-20T21:00:00Z[Bad/Zone]""#).is_err());
    assert_eq!(
        serde_json::from_str::<JalaliDateTime>(r#""2025-03-21T00:30:00+03:30[Asia/Tehran]""#)
            .unwrap(),
        zoned
    );
}

#[test]
fn zoned_json_preserves_negative_fractional_instants() {
    let value =
        JalaliDateTime::from_unix_timestamp(-1, 123_456_789, time_zone("Asia/Tehran").unwrap())
            .unwrap();
    let json = serde_json::to_string(&value).unwrap();
    assert_eq!(json, "\"1969-12-31T23:59:59.123456789Z[Asia/Tehran]\"");
    assert_eq!(
        serde_json::from_str::<JalaliDateTime>(&json).unwrap(),
        value
    );
}

#[test]
fn zoned_json_rejects_leap_seconds_instead_of_normalizing_them() {
    let error = serde_json::from_str::<JalaliDateTime>(r#""2016-12-31T23:59:60Z[Asia/Tehran]""#)
        .unwrap_err();
    assert!(error.to_string().contains("leap seconds"));
}
