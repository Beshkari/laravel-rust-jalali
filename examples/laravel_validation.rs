use laravel::{
    Application, config::Env, http::StatusCode, testing::MakesHttpRequests, validation::Valid,
};
use laravel_rust_jalali::integration::{
    JalaliDateRule, JalaliServiceProvider, validate_jalali_date,
};
use serde_json::json;

#[laravel::input]
#[validate(anyone)]
struct DateRequest {
    #[validate(required, JalaliDateRule)]
    date: String,
}

async fn validate_date(Valid(form): Valid<DateRequest>) -> Result<String, StatusCode> {
    let date = validate_jalali_date(&form.date).map_err(|_| StatusCode::UNPROCESSABLE_ENTITY)?;
    Ok(date
        .to_gregorian()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .to_string())
}

#[tokio::main]
async fn main() -> laravel::Result<()> {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(JalaliServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.post("/date", validate_date);
            });
        })
        .create();
    app.boot().await?;
    app.post("/api/date")
        .json(json!({"date": "۱۴۰۳/۱۲/۳۰"}))
        .await
        .assert_ok()
        .assert_see("2025-03-20");
    app.post("/api/date")
        .json(json!({"date": "۱۴۰۴/۱۲/۳۰"}))
        .await
        .assert_status(422);
    println!("Accepted leap Esfand and rejected non-leap Esfand");
    Ok(())
}
