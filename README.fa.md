# laravel-rust-jalali

[English](README.md)

کتابخانهٔ مستقل و غیررسمی تقویم هجری شمسی (جلالی) برای Rust، با امکان یکپارچه‌سازی با Laravel Rust. محاسبات در خود برنامه انجام می‌شوند و به شبکه، پایگاه داده یا پردازش پس‌زمینه نیاز ندارند.

## نصب و سازگاری

برای نصب از crates.io، دستور `cargo add laravel-rust-jalali@0.1.0` را اجرا کنید. برای اجرای نمونهٔ مستقل از سورس، از دستور `cargo run --example core` استفاده کنید.

```toml
[dependencies]
laravel-rust-jalali = "0.1.0"
# laravel-rust-jalali = { version = "0.1.0", features = ["laravel", "serde"] }
```

| قابلیت | نسخهٔ Rust | چارچوب |
| --- | --- | --- |
| پیش‌فرض (بدون قابلیت اختیاری) | ۱٫۹۹ به بالا | مستقل |
| `serde` | ۱٫۹۹ به بالا | مستقل، همراه با سریال‌سازی |
| `laravel` | ۱٫۹۹ به بالا | آزموده‌شده با Laravel Rust 0.3.0 |
| `laravel,serde` | ۱٫۹۹ به بالا | آزموده‌شده با Laravel Rust 0.3.0 |

## تبدیل، قالب‌بندی و محاسبات

```rust
use laravel_rust_jalali::{DateFormat, JalaliDate, Locale, MonthOverflow, Numerals, Weekday};

fn main() -> Result<(), laravel_rust_jalali::Error> {
    let date: JalaliDate = "۱۴۰۴/۰۱/۰۱".parse()?;
    let gregorian = date.to_gregorian()?;
    assert_eq!(gregorian.to_string(), "2025-03-21");
    assert_eq!(JalaliDate::try_from(gregorian)?, date);

    let format = DateFormat::new("dddd، DD MMMM YYYY")?;
    let text = format.format(date, Locale::Persian, Numerals::Persian);
    assert_eq!(text, "جمعه، ۰۱ فروردین ۱۴۰۴");
    assert_eq!(format.parse(&text, Locale::Persian)?, date);

    let leap_end = date.sub_days(1)?;
    assert_eq!(leap_end.to_string(), "1403-12-30");
    assert_eq!(leap_end.add_years(1, MonthOverflow::Clamp)?.to_string(), "1404-12-29");
    assert_eq!(leap_end.days_until(date), 1);
    assert_eq!(
        date.start_of_week(Weekday::Saturday)?.weekday(),
        Weekday::Saturday
    );
    Ok(())
}
```

- برای ساخت تاریخ معتبر از `JalaliDate::new` یا `from_gregorian_ymd` استفاده کنید. `is_leap_year` کبیسه بودن و `days_in_month` تعداد روزهای ماه شمسی را برمی‌گرداند. ورودی نامعتبر خطای نوع‌دار `Error` دارد.
- تاریخ متنی در قالب عددی `YYYY/MM/DD` یا `YYYY-MM-DD` با طول ثابت پذیرفته می‌شود. در هر تاریخ، دو جداکننده باید یکسان باشند. رقم‌های فارسی، عربی و لاتین حتی در یک ورودی ترکیبی قابل استفاده‌اند.
- `DateFormat` از `YYYY` (سال چهاررقمی)، `YY` (دو رقم آخر سال برای نمایش)، `MM` و `DD` (دورقمی)، `M` و `D` (بدون صفر پیشرو)، `MMMM` (نام کامل ماه) و `dddd` (نام کامل روز هفته) پشتیبانی می‌کند. متن ثابت را میان کروشه بگذارید، مانند `YYYY/MM/DD [هجری شمسی]`.
- `InputFormat::new(pattern, mode)` اعتبار الگوی ورودی را هنگام پیکربندی بررسی می‌کند. الگو باید یک سال چهاررقمی، یک ماه، یک روز و حداکثر یک نام روز هفته داشته باشد. در حالت `ParsingMode::Strict` طول هر جزء مطابق نشانهٔ آن است. حالت `ParsingMode::Flexible` ماه و روز عددی یک‌رقمی یا دورقمی را می‌پذیرد. پس از جزء با طول متغیر، برای جدا کردن رقم‌های بعدی از متن ثابت استفاده کنید. برای `YY` سیاست تعیین قرن تعریف نشده است. بزرگی حروف نام‌های انگلیسی اهمیتی ندارد و نام‌های فارسی، فاصله‌ها و متن ثابت دقیقاً تطبیق داده می‌شوند.
- `Numerals::convert` رقم‌ها را در متن معمولی هم تبدیل می‌کند. در تاریخ قالب‌بندی‌شده فقط رقم‌های تولیدشده از نشانه‌های عددی تبدیل می‌شوند.
- می‌توانید روز، ماه و سال را با مقدار علامت‌دار کم یا زیاد کنید. اگر روز مبدأ در ماه مقصد وجود نداشته باشد، `Clamp` آخرین روز ماه را انتخاب می‌کند و `Reject` خطای `Error::InvalidDay` می‌دهد. `days_until` اختلاف علامت‌دار روزها را می‌دهد. ابتدا و انتهای هفته، ماه و سال نیز در دسترس‌اند. برای محاسبهٔ ابتدا یا انتهای هفته، روز شروع هفته را مشخص کنید.

## منطقهٔ زمانی و ذخیره‌سازی

`JalaliDate` تاریخ تقویمی است. `JalaliDateTime` یک `Timestamp` از Jiff را در یک منطقهٔ نام‌دار IANA نمایش می‌دهد. پایگاه دادهٔ همراه بسته تغییرات تاریخی ساعت تهران را هم پوشش می‌دهد. `from_local` برای ساعت محلی حذف‌شده یا تکرارشده خطای جداگانه می‌دهد. اگر لحظه از پیش مشخص است از `from_instant` استفاده کنید.

```rust
use laravel_rust_jalali::{JalaliDate, JalaliDateTime, Timestamp, time_zone};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let instant: Timestamp = "2025-03-20T21:00:00Z".parse()?;
    let tehran = time_zone("Asia/Tehran")?;
    let today = JalaliDate::today_at(instant, &tehran)?;
    let zoned = JalaliDateTime::from_instant(instant, tehran)?;
    assert_eq!(zoned.date(), today);
    assert_eq!(today.tomorrow()?.to_string(), "1404-01-02");
    assert_eq!(today.yesterday()?.to_string(), "1403-12-30");
    Ok(())
}
```

خروجی `date.to_gregorian()?` را در ستون DATE میلادی ذخیره کنید. اگر درایور تاریخ را به‌شکل رشته می‌پذیرد، مقدار ISO میلادی را به پرس‌وجو بدهید. برای خواندن تاریخ میلادی از `JalaliDate::from_gregorian` استفاده کنید. در ستون لحظهٔ زمانی خروجی `zoned.timestamp()` را ذخیره کنید. اگر بازیابی منطقهٔ زمانی اولیه اهمیت دارد، خروجی `zoned.timezone().iana_name()` را جداگانه ذخیره کنید.

[نمونهٔ ذخیره‌سازی در SQLite](examples/laravel_sqlite/persistence.rs) تاریخ میلادی را با API رسمی Laravel Rust می‌نویسد و می‌خواند. این نمونه در برنامه‌ای اجرا می‌شود که قابلیت `database-sqlite` را فعال کرده باشد.

`JalaliDate::today_at(instant, zone)` از لحظهٔ مرجع صریح استفاده می‌کند و در آزمون می‌توان لحظه‌ای ثابت به آن داد. دیروز و فردا با جابه‌جایی یک روزهٔ تاریخ مدنی به دست می‌آیند. `JalaliDateTime::from_unix_timestamp` ثانیهٔ گرد‌شده به پایین و کسر نانوثانیهٔ نامنفی می‌گیرد. برای نمونه، `(-1, 500_000_000)` یعنی نیم ثانیه پیش از مبدأ یونیکس.

| نوع با قابلیت `serde` | رشتهٔ JSON |
| --- | --- |
| `JalaliDate` | `"1404-01-01"` |
| `JalaliDateTime` | `"2025-03-20T21:00:00Z[Asia/Tehran]"` |

برای خواندن تاریخ JSON، قالب لاتین ثابت `YYYY-MM-DD` الزامی است. خروجی زمان به صورت لحظهٔ UTC با قالب RFC 3339، ارقام معنادار کسر ثانیه و نام منطقهٔ زمانی در کروشه است. ورودی می‌تواند آفست RFC 3339 داشته باشد و تاریخ محلی حاصل اعتبارسنجی می‌شود. ثانیهٔ کبیسهٔ `:60` در ورودی JSON پذیرفته نمی‌شود. تجزیهٔ مستقیم در Jiff آن را به `:59` تبدیل می‌کند.

## یکپارچه‌سازی با Laravel Rust

قابلیت `laravel` را فعال کنید. در سازندهٔ برنامه، سرویس‌پراوایدر را اضافه کنید و در کنترلر سرویس را از طریق `Inject<JalaliService>` بگیرید.

```rust,no_run
use laravel::{Application, container::Inject};
use laravel_rust_jalali::{JalaliDate, integration::{JalaliService, JalaliServiceProvider}};

fn main() {
    let _app = Application::configure()
        .with_providers(|providers| { providers.add(JalaliServiceProvider); })
        .with_routing(|routing, _| {
            routing.api(|route| { route.get("/nowruz", show); });
        })
        .create();
}

async fn show(jalali: Inject<JalaliService>) -> laravel::Result<String> {
    Ok(jalali.format(JalaliDate::new(1404, 1, 1)?))
}
```

| متغیر محیطی | پیش‌فرض | مقادیر |
| --- | --- | --- |
| `JALALI_LOCALE` | `en` | `en` و `fa` |
| `JALALI_NUMERALS` | `latin` | `latin`، `persian` و `arabic` |
| `JALALI_DISPLAY_FORMAT` | `YYYY/MM/DD` | الگوی نمایش. `JALALI_FORMAT` نام جایگزین است. |
| `JALALI_INPUT_FORMAT` | `YYYY/MM/DD` | الگوی ورودی. پیشوند `flexible:` طول یک یا دو رقم را می‌پذیرد. |
| `JALALI_DATE_BOUNDS` | محدودهٔ تقویم | بازهٔ شامل دو سر مانند `1404-01-01..1404-12-29`. هر سر می‌تواند خالی باشد. |
| `JALALI_WEEK_START` | `Saturday` | نام کامل یا کوتاه انگلیسی روز هفته |
| `JALALI_TIMEZONE` | `Asia/Tehran` | نام منطقهٔ زمانی IANA |

تنظیمات نوع‌دار `JalaliConfig` را با `config.section_mut::<JalaliConfig>()` در `with_config` تغییر دهید. `JalaliService::parse` از الگوی ورودی و زبان تنظیم‌شده استفاده می‌کند. `JalaliService::validate` حد پایین و بالا را هم بررسی می‌کند. `laravel::time::civil::Date` را مستقیم به `JalaliDate::from_gregorian` و `laravel::time::Timestamp` را به `JalaliService::at_instant` بدهید. تبدیل برعکس همین نوع‌های Jiff را با دقت نانوثانیه برمی‌گرداند.

در ساختار `#[laravel::input]` از `#[validate(required, ConfiguredJalaliDateRule)]` برای اعمال الگوی ورودی، بازهٔ تاریخ و پیام خطای فارسی یا انگلیسی استفاده کنید. `JalaliDateRule` و `validate_jalali_date` همچنان دو قالب عددی ثابت قبلی را می‌پذیرند. `validate_before` و `validate_after` برابری با تاریخ مقایسه را نمی‌پذیرند.

اگر پیش‌تر برای تغییر قالب ورودی سرویس از `JALALI_FORMAT` یا `JalaliConfig::format` استفاده می‌کردید، اکنون الگوی ورودی را جداگانه در `JALALI_INPUT_FORMAT` یا `JalaliConfig::input_format` تنظیم کنید. اگر `JalaliConfig` را با مقداردهی مستقیم فیلدها می‌سازید، `input_format` و `date_bounds` یا عبارت `..JalaliConfig::default()` را اضافه کنید.

```sh
cargo run --features laravel --example laravel_controller
cargo run --features laravel --example laravel_validation
cargo run --features laravel --example laravel_rest
cargo run --features serde --example standalone_json
```

## محدوده و دقت

سال‌های شمسی ۱۲۰۶ تا ۱۴۹۸، معادل ۲۲ مارس ۱۸۲۷ تا ۲۰ مارس ۲۱۲۰، پشتیبانی می‌شوند. تبدیل بر پایهٔ الگوریتم اصلاح‌شدهٔ چرخهٔ ۳۳‌سالهٔ ICU4X است. آزمون‌ها همهٔ ۱۰۷٬۰۱۶ روز این بازه را با استفاده از تاریخ آغاز سال و نشانه‌های کبیسه در نسخهٔ متنی مستقل داده‌های مرکز تقویم دانشگاه تهران بررسی می‌کنند. برای مناسبت‌های رسمی، لحظهٔ نجومی تحویل سال و اصلاحات آینده به مرجع تقویم مراجعه کنید. منبع و مجوز داده‌ها در [فایل مرجع تقویم](tests/fixtures/tehran-nowruz.txt) آمده است.

## مشارکت

راهنمای اجرای آزمون‌ها در [راهنمای مشارکت](CONTRIBUTING.md) و تغییرات هر نسخه در [تاریخچهٔ تغییرات](CHANGELOG.md) آمده است. کد بسته با [مجوز MIT](LICENSE) ارائه می‌شود.
