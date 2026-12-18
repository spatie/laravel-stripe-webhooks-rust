---
title: Installation and setup
weight: 3
---

Install the package with Cargo:

```sh
cargo add spatie-laravel-stripe-webhooks --features database-sqlite
```

Use Rust 1.99 or newer and `laravel-rust` >=0.3.0, <1.0. The package builds on `spatie-laravel-webhook-client` 0.1.9 and registers its defaults through `spatie-laravel-package-tools` 0.1.10 or later. Each package has its own provider type so Laravel Rust 0.4 retains both when nested.

When upgrading to 0.1.4, custom models must implement `WebhookCallLookup`, and custom profiles must accept a `&dyn WebhookCallLookup` parameter. The default profile now queries your selected model's store automatically. See [advanced usage](advanced-usage.md) for the storage contract.

No database driver is enabled by default. Select `database-sqlite`, `database-mysql` or `database-postgres`, matching your application's Laravel database driver. A driver enabled directly on the application's Laravel dependency also works through Cargo feature unification. When upgrading from 0.1.0 to 0.1.1, explicitly enable SQLite if you previously relied on the package default. Existing stored calls and signatures keep their formats.

## Signing secret

Create an endpoint in [Stripe Workbench](https://dashboard.stripe.com/webhooks) and copy its signing secret into your application's environment. A webhook signing secret starts with `whsec_`; it is not your Stripe API key. Keep it out of source control and logs.

The Stripe CLI uses a different signing secret from your Dashboard endpoint. Use the CLI's secret for forwarded local events and the Dashboard secret for events sent directly to your deployed endpoint.

## Storage and routing

Register both providers and a stateless route:

```rust
# #[tokio::main]
# async fn main() {
use laravel::Application;
use spatie_laravel_stripe_webhooks::{service_provider, stripe_webhooks, webhook_client};

let app = Application::configure()
#     .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(webhook_client::service_provider());
        providers.add(service_provider());
    })
    .with_routing(|routing, _| {
        routing.routes(|route| {
            route.post("/stripe-webhooks", stripe_webhooks);
        });
    })
    .create();
# assert_eq!(app.config().section::<spatie_laravel_stripe_webhooks::Config>().webhook.name, "stripe");
# }
```

Package Tools registers the client's migration but does not run it. Configure a persistent database connection, then run your application's `migrate` command to create `webhook_calls`. The client provider also registers its pruning command. Do not register a second copy of its migration in the Stripe provider.

Keep the endpoint reachable by Stripe, with HTTPS in production. `routing.routes` does not attach the web middleware group, so this route has no web CSRF check. If your application adds global CSRF middleware, exclude only this endpoint rather than disabling protection for the application.

The provider reads `STRIPE_WEBHOOK_SECRET` through Laravel's environment configuration. Application overrides run after package defaults:

```rust
# #[tokio::main]
# async fn main() {
use laravel::{Application, config::Env};
use spatie_laravel_stripe_webhooks::{Config, service_provider};

let app = Application::configure()
    .replace_env(Env::default())
    .with_providers(|providers| { providers.add(service_provider()); })
    .with_config(|config, _| {
        config.set(Config::new("whsec_from_your_secret_store"));
    })
    .create();
# assert_eq!(app.config().section::<Config>().webhook.signing_secret, "whsec_from_your_secret_store");
# }
```

The literal secret above is an example, not a usable Stripe credential. Production applications should load it from their secret store.

Pass the original request body to the handler. Parsing and re-encoding JSON before verification changes the signed bytes and invalidates the signature.

Configure Stripe to send only the event types your application needs. Run a queue worker for asynchronous jobs and monitor failed jobs. See [usage](usage.md) for dispatch behavior and [advanced usage](advanced-usage.md) for multiple endpoint secrets.
