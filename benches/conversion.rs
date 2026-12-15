use laravel_rust_jalali::{
    DateFormat, Error, GregorianDate, JalaliDate, JalaliDateTime, Locale, MonthOverflow, Numerals,
    Timestamp, time_zone,
};
use std::{hint::black_box, time::Instant};

const SAMPLES: usize = 40;
const ITERATIONS: usize = 20_000;

fn measure(
    label: &str,
    mut operation: impl FnMut(usize) -> Result<(), Error>,
) -> Result<(), Error> {
    let mut batch = || {
        let start = Instant::now();
        for index in 0..ITERATIONS {
            operation(index % 4)?;
        }
        Ok::<_, Error>(start.elapsed().as_secs_f64() * 1e9 / ITERATIONS as f64)
    };
    for _ in 0..3 {
        batch()?;
    }
    let mut samples = [0.0; SAMPLES];
    for sample in &mut samples {
        *sample = batch()?;
    }
    samples.sort_by(f64::total_cmp);
    let median = (samples[SAMPLES / 2 - 1] + samples[SAMPLES / 2]) / 2.0;
    let p95 = samples[(SAMPLES * 95).div_ceil(100) - 1];
    println!("{label},{median:.2},{p95:.2}");
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let gregorian = [
        "1900-07-01".parse::<GregorianDate>()?,
        "2021-03-20".parse()?,
        "2025-03-21".parse()?,
        "2119-03-22".parse()?,
    ];
    let dates = gregorian.map(|date| JalaliDate::try_from(date).unwrap());
    let pattern = DateFormat::new("dddd DD MMMM YYYY")?;
    let texts = dates.map(|date| pattern.format(date, Locale::Persian, Numerals::Persian));
    let instants = [
        "1900-07-01T21:00:00Z".parse::<Timestamp>()?,
        "1969-12-31T23:59:59.875Z".parse()?,
        "2022-07-01T21:00:00Z".parse()?,
        "2025-03-20T21:00:00Z".parse()?,
    ];
    let tehran = time_zone("Asia/Tehran")?;
    println!("operation,median_ns,p95_ns");
    measure("Gregorian to Jalali", |i| {
        black_box(JalaliDate::from_gregorian(black_box(gregorian[i]))?);
        Ok(())
    })?;
    measure("Jalali to Gregorian", |i| {
        black_box(black_box(dates[i]).to_gregorian()?);
        Ok(())
    })?;
    measure("Date construction", |i| {
        let date = black_box(dates[i]);
        black_box(JalaliDate::new(date.year(), date.month(), date.day())?);
        Ok(())
    })?;
    measure("Localized formatting", |i| {
        black_box(pattern.format(black_box(dates[i]), Locale::Persian, Numerals::Persian));
        Ok(())
    })?;
    measure("Localized parsing", |i| {
        black_box(pattern.parse(black_box(&texts[i]), Locale::Persian)?);
        Ok(())
    })?;
    measure("Persian digit conversion", |i| {
        let text = ["1404/01/01", "1403-12-30", "date 1399/12/30", "١٤٠٥/۰۱/01"][i];
        black_box(Numerals::Persian.convert(black_box(text)));
        Ok(())
    })?;
    measure("Date arithmetic", |i| {
        black_box(
            black_box(dates[i])
                .add_months(2, MonthOverflow::Clamp)?
                .add_days(-7)?,
        );
        Ok(())
    })?;
    measure("Timezone conversion", |i| {
        black_box(JalaliDateTime::from_instant(
            black_box(instants[i]),
            tehran.clone(),
        )?);
        Ok(())
    })?;
    Ok(())
}
