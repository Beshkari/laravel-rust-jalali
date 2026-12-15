//! Run in an application with Laravel Rust's `database-sqlite` feature enabled.

use laravel::{
    config::database::{ConnectionConfig, Database},
    db::{self, DatabaseManager},
    time::civil,
};
use laravel_rust_jalali::JalaliDate;

#[tokio::main]
async fn main() -> laravel::Result<()> {
    let mut config = ConnectionConfig::new("sqlite::memory:");
    config.max_connections = 1;
    let connection = DatabaseManager::new(&Database::default(), ".").connect(config)?;
    db::query!(connection, "CREATE TABLE events (occurs_on DATE NOT NULL)")
        .statement()
        .await?;

    let jalali: JalaliDate = "۱۴۰۴/۰۱/۰۱".parse()?;
    let database_date = jalali.to_gregorian()?.to_string();
    db::query!(connection, "INSERT INTO events VALUES ({database_date})")
        .insert()
        .await?;
    let rows = db::query!(connection, "SELECT occurs_on FROM events")
        .select()
        .await?;
    assert_eq!(rows.len(), 1);
    let stored: String = rows[0].try_get(0)?;
    assert_eq!(stored, "2025-03-21");
    assert_eq!(
        JalaliDate::from_gregorian(stored.parse::<civil::Date>()?)?,
        jalali
    );
    println!("Gregorian DATE write and read verified through Laravel SQLite");
    Ok(())
}
