use super::{JalaliConfig, JalaliService};
use laravel::{
    config::{Config, Env},
    container::Registrar,
    foundation::ServiceProvider,
};

/// Installs the typed package configuration and injectable Jalali singleton.
#[derive(Debug, Default, Clone, Copy)]
pub struct JalaliServiceProvider;

impl ServiceProvider for JalaliServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(JalaliConfig::from_env(env));
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(async |app| {
            Ok(JalaliService::new(
                app.config().section::<JalaliConfig>().clone(),
            ))
        });
    }
}
