//! Configuration, dependency injection, and validation for Laravel Rust 0.3.

mod config;
mod provider;
mod service;
mod validation;

pub use config::JalaliConfig;
pub use provider::JalaliServiceProvider;
pub use service::JalaliService;
pub use validation::{
    ConfiguredJalaliDateRule, DateBounds, JalaliDateRule, validate_after, validate_before,
    validate_jalali_date,
};
