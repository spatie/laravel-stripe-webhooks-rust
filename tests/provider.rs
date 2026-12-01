//! Package registration through the native application lifecycle.

use laravel::{Application, config::Env};
use {{crate_import}}::{Config, service_provider};

#[tokio::test]
async fn registers_package_defaults() {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .create();

    assert!(app.config().section::<Config>().enabled);
}

#[tokio::test]
async fn application_configuration_overrides_package_defaults() {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config.set(Config { enabled: false });
        })
        .create();

    assert!(!app.config().section::<Config>().enabled);
}
