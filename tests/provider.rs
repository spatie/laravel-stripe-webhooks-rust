//! Package registration through the native application lifecycle.

use laravel::{Application, config::Env};
use spatie_laravel_stripe_webhooks::{Config, service_provider};

#[tokio::test]
async fn registers_package_defaults() {
    let app = Application::configure()
        .replace_env(Env::from_iter([(
            "STRIPE_WEBHOOK_SECRET",
            "whsec_environment",
        )]))
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .create();

    assert_eq!(
        app.config().section::<Config>().webhook.signing_secret,
        "whsec_environment"
    );
}

#[tokio::test]
async fn application_configuration_overrides_package_defaults() {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config.set(Config::new("whsec_application"));
        })
        .create();

    assert_eq!(
        app.config().section::<Config>().webhook.signing_secret,
        "whsec_application"
    );
}
