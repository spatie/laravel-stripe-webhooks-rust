---
title: Introduction
weight: 1
---

[Stripe](https://stripe.com) can notify your application of payment, invoice and subscription events using webhooks. This package verifies the signature, stores the webhook call and hands the event to your application's jobs or listeners.

Webhook storage, processing and extension points come from [Laravel Webhook Client](https://spatie.be/docs/laravel-webhook-client-rust/v1/introduction). Stripe-specific behavior includes timestamped signature validation, event-type dispatch and separate signing secrets for Connect endpoints.

The package does not manage payments or subscriptions. Write that application logic in your jobs and listeners. Read [Stripe's webhook guide](https://docs.stripe.com/webhooks) before exposing your endpoint.

Start with [installation and setup](installation-and-setup.md), then read [usage](usage.md) and [advanced usage](advanced-usage.md).
