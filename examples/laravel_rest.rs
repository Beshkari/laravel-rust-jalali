use laravel::{
    Application, config::Env, container::Inject, http::Json, testing::MakesHttpRequests,
};
use laravel::{time::Timestamp, validation::Valid};
use laravel_rust_jalali::{
    InputFormat, JalaliDate,
    integration::{ConfiguredJalaliDateRule, JalaliConfig, JalaliService, JalaliServiceProvider},
};
use serde_json::{Value, json};

#[laravel::input]
#[validate(anyone)]
struct DateRequest {
    #[validate(required, ConfiguredJalaliDateRule)]
    date: String,
}

async fn convert(
    jalali: Inject<JalaliService>,
    Valid(input): Valid<DateRequest>,
) -> laravel::Result<Json<Value>> {
    let date = jalali.parse(&input.date)?;
    let gregorian = date.to_gregorian()?;
    Ok(Json(json!({
        "date": date.to_string(),
        "display": jalali.format(date),
        "gregorian_date": gregorian.to_string(),
    })))
}

#[tokio::main]
async fn main() -> laravel::Result<()> {
    for (locale, digits, display, error_fragment) in [
        ("en", "latin", "01 Farvardin 1404", "valid Solar Hijri date"),
        ("fa", "persian", "۰۱ فروردین ۱۴۰۴", "تاریخ هجری شمسی معتبر"),
    ] {
        let input_format =
            InputFormat::new("YYYY/M/D", laravel_rust_jalali::ParsingMode::Flexible)?;
        let app = Application::configure()
            .replace_env(Env::from_iter([
                ("JALALI_LOCALE", locale),
                ("JALALI_NUMERALS", digits),
                ("JALALI_DISPLAY_FORMAT", "DD MMMM YYYY"),
                ("JALALI_TIMEZONE", "Asia/Tehran"),
            ]))
            .with_providers(|providers| {
                providers.add(JalaliServiceProvider);
            })
            .with_config(move |config, _| {
                config.section_mut::<JalaliConfig>().input_format = input_format;
            })
            .with_routing(|routes, _| {
                routes.api(|router| {
                    router.post("/jalali", convert);
                });
            })
            .create();
        app.boot().await?;
        app.post("/api/jalali")
            .json(json!({"date": "۱۴۰۴/1/۱"}))
            .await
            .assert_ok()
            .assert_json_path("date", "1404-01-01")
            .assert_json_path("display", display)
            .assert_json_path("gregorian_date", "2025-03-21");

        let bad = app
            .post("/api/jalali")
            .json(json!({"date": "1404/12/30"}))
            .await;
        bad.assert_status(422);
        assert!(
            bad.json()["errors"]["date"][0]
                .as_str()
                .is_some_and(|message| message.contains(error_fragment))
        );

        let service = app.resolve::<JalaliService>().await;
        let framework_date = laravel::time::civil::date(2025, 3, 21);
        let date = JalaliDate::from_gregorian(framework_date)?;
        assert_eq!(date.to_gregorian()?, framework_date);
        let framework_time: Timestamp = "2025-03-20T21:00:00.123456789Z".parse()?;
        assert_eq!(
            service.at_instant(framework_time)?.timestamp(),
            framework_time
        );
        println!("{locale}: JSON response, validation, and native framework dates verified");
    }
    Ok(())
}
