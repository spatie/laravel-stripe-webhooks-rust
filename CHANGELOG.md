# Changelog

All notable changes to `spatie-laravel-stripe-webhooks` will be documented in this file.

## 0.1.1 - 2026-12-01

- Make database driver selection opt-in, including the webhook-client dependency. When upgrading from 0.1.0 to 0.1.1, enable a `database-*` feature here or on the application's Laravel dependency.
- Use Laravel's clock when validating HTTP request signatures, retaining the original signed body bytes and inclusive five-minute tolerance.
- Build isolated native test applications and cover both HTTP signature tolerance boundaries with frozen time.

## 0.1.0 - 2026-12-01

- Verify Stripe signatures, store webhook calls and dispatch event-specific jobs and events through Laravel Rust.
- Support Connect endpoint secrets, stored-call retries and replaceable webhook policies and models.
