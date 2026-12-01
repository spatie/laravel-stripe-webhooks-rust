# Handle Stripe webhooks in a Laravel Rust application

Verify incoming Stripe signatures, store webhook calls, and handle event types with your own jobs or listeners. Built on [Laravel Webhook Client](https://github.com/spatie/laravel-webhook-client-rust).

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

Set `STRIPE_WEBHOOK_SECRET`, run the webhook-client migration, and map event types to your own jobs. Your application decides what each event means for payments and subscriptions.

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-stripe-webhooks-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/laravel-stripe-webhooks-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Documentation

All documentation is available [on our documentation site](https://spatie.be/docs/laravel-stripe-webhooks-rust/v1/introduction).

You can install the package with Cargo:

```sh
cargo add spatie-laravel-stripe-webhooks --features database-sqlite
```

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [All Contributors](https://github.com/spatie/laravel-stripe-webhooks-rust/graphs/contributors)

A big thank you to [Sebastiaan Luca](https://twitter.com/sebastiaanluca), whose Stripe webhook solution inspired the original package.

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
