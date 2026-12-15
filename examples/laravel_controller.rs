use laravel::{
    Application, config::Env, container::Inject, http::StatusCode, testing::MakesHttpRequests,
};
use laravel_rust_jalali::JalaliDate;
use laravel_rust_jalali::integration::{JalaliService, JalaliServiceProvider};

async fn show_nowruz(jalali: Inject<JalaliService>) -> Result<String, StatusCode> {
    let gregorian = laravel::time::civil::date(2025, 3, 21);
    let date =
        JalaliDate::from_gregorian(gregorian).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(jalali.format(date))
}

#[tokio::main]
async fn main() -> laravel::Result<()> {
    let app = Application::configure()
        .replace_env(Env::from_iter([
            ("JALALI_LOCALE", "fa"),
            ("JALALI_NUMERALS", "persian"),
        ]))
        .with_providers(|providers| {
            providers.add(JalaliServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.get("/nowruz", show_nowruz);
            });
        })
        .create();
    app.boot().await?;
    let response = app.get("/api/nowruz").await;
    response.assert_ok().assert_see("۱۴۰۴/۰۱/۰۱");
    println!("Nowruz: ۱۴۰۴/۰۱/۰۱");
    Ok(())
}
