#![doc = include_str!("../README.md")]

mod config;
mod job;
mod profile;
mod signature;

pub use config::Config;
pub use job::{ProcessStripeWebhookJob, StripeWebhookCall, StripeWebhookEvent};
pub use profile::StripeWebhookProfile;
pub use signature::StripeSignatureValidator;
pub use spatie_laravel_webhook_client as webhook_client;

use laravel::{
    config::Section,
    foundation::ServiceProvider,
    http::{Request, Response},
};
use spatie_laravel_webhook_client::Error;
use spatie_package_tools::Package;

/// Register typed Stripe defaults using the framework's provider lifecycle.
/// Register the webhook-client provider too for storage migrations and commands.
pub fn service_provider() -> impl ServiceProvider {
    Package::<Config>::new("stripe-webhooks").config(|config, env| {
        config.set(Config::new(
            env.get::<String>("STRIPE_WEBHOOK_SECRET")
                .unwrap_or_default(),
        ));
    })
}

/// A native route handler for the default configured Stripe endpoint.
pub async fn stripe_webhooks(config: Section<Config>, request: Request) -> Result<Response, Error> {
    config.processor().process(request).await
}

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
