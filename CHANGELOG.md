# Changelog

All notable changes to `spatie-laravel-stripe-webhooks` will be documented in this file.

## 0.1.6 - 2026-12-18

- Require Package Tools 0.1.10 and Webhook Client 0.1.9 so nested providers retain each package's configuration and registrations.
- Identify the Stripe package by its existing `Config` type without changing the public provider function signature.

## 0.1.5 - 2026-12-17

- Require package-tools 0.1.9 and webhook-client 0.1.8, refresh dependencies, and verify Laravel Rust 0.3, 0.4, and latest compatibility.

## 0.1.4 - 2026-12-15

- Detect duplicate Stripe events through the processor's selected storage model, including custom tables, while retaining webhook-name and signed event-ID filtering.
- Require webhook-client 0.1.7 and Laravel Rust 0.3 or later. Custom models must implement `WebhookCallLookup`; custom profiles must accept the lookup parameter.

## 0.1.2 - Unreleased

- Allow Laravel Rust and package-tools releases below 1.0 while retaining the existing minimum versions.
- Add lowest/latest Laravel Rust compatibility checks and refresh the yanked pin-project-lite lockfile dependency.

## 0.1.1 - 2026-12-01

- Make database driver selection opt-in, including the webhook-client dependency. When upgrading from 0.1.0 to 0.1.1, enable a `database-*` feature here or on the application's Laravel dependency.
- Use Laravel's clock when validating HTTP request signatures, retaining the original signed body bytes and inclusive five-minute tolerance.
- Build isolated native test applications and cover both HTTP signature tolerance boundaries with frozen time.

## 0.1.0 - 2026-12-01

- Verify Stripe signatures, store webhook calls and dispatch event-specific jobs and events through Laravel Rust.
- Support Connect endpoint secrets, stored-call retries and replaceable webhook policies and models.
