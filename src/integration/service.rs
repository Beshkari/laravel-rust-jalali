use super::JalaliConfig;
use crate::{Error, JalaliDate, JalaliDateTime, Timestamp};

/// Calendar operations using the application's typed configuration.
#[derive(Debug, Clone)]
pub struct JalaliService {
    config: JalaliConfig,
}

impl JalaliService {
    /// Creates a configured service.
    pub const fn new(config: JalaliConfig) -> Self {
        Self { config }
    }

    /// Returns the active package settings.
    pub const fn config(&self) -> &JalaliConfig {
        &self.config
    }

    /// Displays a date in the configured pattern, language, and digit script.
    pub fn format(&self, date: JalaliDate) -> String {
        self.config
            .format
            .format(date, self.config.locale, self.config.numerals)
    }

    /// Parses a date using the configured pattern and language.
    pub fn parse(&self, input: &str) -> Result<JalaliDate, Error> {
        self.config.input_format.parse(input, self.config.locale)
    }

    /// Parses under the configured input pattern and enforces the inclusive date limits.
    pub fn validate(&self, input: &str) -> Result<JalaliDate, Error> {
        self.config.date_bounds.validate(self.parse(input)?)
    }

    /// Returns the start of the configured week containing the date.
    pub fn start_of_week(&self, date: JalaliDate) -> Result<JalaliDate, Error> {
        date.start_of_week(self.config.week_start.0)
    }

    /// Projects a Jiff timestamp, including Laravel's native timestamp, into the configured zone.
    pub fn at_instant(&self, instant: Timestamp) -> Result<JalaliDateTime, Error> {
        JalaliDateTime::from_instant(instant, self.config.timezone.clone())
    }
}
