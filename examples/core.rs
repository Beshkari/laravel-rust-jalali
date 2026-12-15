use laravel_rust_jalali::{DateFormat, JalaliDate, Locale, Numerals};

fn main() -> Result<(), laravel_rust_jalali::Error> {
    let date: JalaliDate = "۱۴۰۴/۰۱/۰۱".parse()?;
    let pattern = DateFormat::new("dddd، DD MMMM YYYY")?;
    println!(
        "{}",
        pattern.format(date, Locale::Persian, Numerals::Persian)
    );
    println!("Gregorian DATE: {}", date.to_gregorian()?);
    Ok(())
}
