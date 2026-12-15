---
title: Advanced usage
weight: 5
---

## Retry handling a webhook

Inspect the stored call and its processing error before retrying. Correct the underlying problem, then dispatch processing for that stored call again. A retry must use the stored payload rather than making another unsigned HTTP request.

Inside an application scope with the configured database:

```rust,no_run
# async fn retry(config: &spatie_laravel_stripe_webhooks::Config) -> Result<(), spatie_laravel_stripe_webhooks::webhook_client::Error> {
use spatie_laravel_stripe_webhooks::webhook_client::WebhookCall;

if let Some(mut call) = WebhookCall::find(42).await? {
    config.processor().dispatch(&mut call).await?;
}
# Ok(())
# }
```

This clears the previous exception before dispatch and records a new one if dispatch fails. For asynchronous queue jobs, later execution failures belong to Laravel's failed-job handling; a successful enqueue does not mean the application job completed.

Your jobs should tolerate repeated execution. Sending a successful webhook response prevents an HTTP retry; it does not guarantee a queued job ran exactly once.

## Performing custom logic

Replace the webhook model or processing behavior to add application-specific persistence and business logic. Keep signature validation ahead of storage and processing. Prefer queueable jobs for work that could delay the HTTP response.

The webhook-client extension points allow applications to replace the signature validator, profile, response and model. Per-event jobs remain application-owned.

- Assign an `Arc<dyn SignatureValidator>` to `config.webhook.signature_validator`.
- Assign an `Arc<dyn WebhookProfile>` to `config.webhook.webhook_profile`.
- Assign an `Arc<dyn RespondsToWebhook>` to `config.webhook.webhook_response`.
- Pass a custom `WebhookCallModel` to `WebhookProcessor::new(config.webhook_config(None)?, model, jobs)`.
- Map an application dispatcher with `.job(event_type, dispatcher)` or replace the entire processing dispatcher.

A model's associated `Call` type remains intact through storage, retries, events and jobs. Implement `StripeWebhookCall::stripe_payload()` for your call type to use `ProcessStripeWebhookJob<YourCall>`, and listen for `StripeWebhookEvent<YourCall>`. You can instead implement `ProcessWebhookJob<YourCall>` directly.

Implement `WebhookCallLookup::exists(name, payload_key, value)` alongside `WebhookCallModel`, querying the same table, connection or store used by `store_webhook`. Match both the webhook name and the string payload field. The processor passes this lookup to the default Stripe profile, so custom storage no longer needs a replacement profile for duplicate detection. Lookup errors stop processing rather than allowing a duplicate through.

See the client's [customization guide](https://spatie.be/docs/laravel-webhook-client-rust/v1/customizing-the-package) for its trait contracts.

## Determine if a request should be processed

Use a custom profile to decide whether a validated request should be stored and processed. For example, a profile can restrict accepted event types or apply your own duplicate policy.

A profile is not a replacement for signature validation. Authorize the sender before trusting payload fields.

```rust
use std::sync::Arc;
use async_trait::async_trait;
use laravel::http::Request;
use spatie_laravel_stripe_webhooks::Config;
use spatie_laravel_stripe_webhooks::webhook_client::{Error, WebhookCallLookup, WebhookProfile};

struct OnlyInvoices;

#[async_trait]
impl WebhookProfile for OnlyInvoices {
    async fn should_process(&self, request: &Request, _: &dyn WebhookCallLookup) -> Result<bool, Error> {
        let event: serde_json::Value = request.parse()?;
        Ok(event["type"].as_str().is_some_and(|kind| kind.starts_with("invoice.")))
    }
}

let mut config = Config::new("whsec_example");
config.webhook.webhook_profile = Arc::new(OnlyInvoices);
```

This replaces, rather than wraps, the default duplicate lookup. Add `async-trait` to your application when implementing an async client trait.

## Handling multiple signing secrets

Stripe Connect can send account and connected-account events to different endpoints, each with its own signing secret. Select the configured secret using the endpoint's route, not the unverified `account` field in the payload.

An unknown endpoint key must fail rather than fall back to another endpoint's secret. Keep test-mode and live-mode endpoints separate too.

```rust
use spatie_laravel_stripe_webhooks::Config;

let mut config = Config::new("whsec_account");
config.signing_secrets.insert("connect".into(), "whsec_connect".into());
let connect = config.processor_for("connect")?;
# assert_eq!(connect.config.signing_secret, "whsec_connect");
# assert!(config.processor_for("unknown").is_err());
# Ok::<(), spatie_laravel_stripe_webhooks::webhook_client::Error>(())
```

For an explicitly routed endpoint, call `config.processor_for("connect")?.process(request).await`. Routes selecting a dynamic key must validate it against `signing_secrets`; `processor_for` already rejects unknown keys. The default route handler `stripe_webhooks` always uses the default secret.

After verification, the payload's `account` field identifies the connected account. Retain it when passing the webhook call to your job. If that job calls Stripe on the account's behalf, send the corresponding `Stripe-Account` header.

## Transforming the webhook payload

The stored payload contains the complete event. Deserialize `data.object` into an application-owned Rust type when typed access is useful. Stripe event payloads reflect the API version configured for the endpoint, so allow fields your application does not need to remain unmodeled.

```rust
use serde::Deserialize;

#[derive(Deserialize)]
struct Invoice { id: String, amount_paid: i64 }

# let payload = serde_json::json!({"data":{"object":{"id":"in_example", "amount_paid":2500}}});
let invoice: Invoice = serde_json::from_value(payload["data"]["object"].clone())?;
# assert_eq!(invoice.id, "in_example");
# assert_eq!(invoice.amount_paid, 2500);
# Ok::<(), serde_json::Error>(())
```

## Outgoing Stripe requests

Signature verification is local and needs no Stripe API request. If your application needs to retrieve a payment or invoice while handling an event, use Laravel Rust's `laravel::http::client` rather than introducing a separate HTTP client.

Keep API keys separate from webhook signing secrets. Use bounded timeouts, handle non-success statuses and avoid logging authorization headers. Test these calls with the framework's HTTP client fake.

This example executes against the framework fake, without calling Stripe:

```rust
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let app = laravel::Application::configure().replace_env(laravel::config::Env::default()).create();
# app.scope(async || -> laravel::Result<()> {
use laravel::{http::client, time::ToSpan};
use serde_json::{Value, json};

let http = client::fake()
    .with("https://api.stripe.com/v1/invoices/in_example", json!({"id":"in_example", "paid":true}))
    .prevent_stray_requests();

let invoice: Value = client::get("https://api.stripe.com/v1/invoices/in_example")
    .token("sk_test_example")
    .header("Stripe-Account", "acct_example")
    .timeout(5.seconds())
    .ensure_successful()
    .await?
    .json()?;

assert_eq!(invoice["paid"], true);
http.assert_sent_count(1);
# Ok(())
# }).await
# }
```

In a real job, use the verified event's connected account and your secret-store API key. Do not copy the example credentials into production.
