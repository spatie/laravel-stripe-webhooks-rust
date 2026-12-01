---
title: Testing
weight: 6
---

Run these checks from the package directory:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
cargo doc --locked --no-deps --all-features
cargo package --locked --features database-sqlite
```

Set `RUSTDOCFLAGS` to `-D warnings` when running the documentation commands. In POSIX shells, prefix each command with `RUSTDOCFLAGS='-D warnings'`. In PowerShell, first run `$env:RUSTDOCFLAGS = '-D warnings'`.

README.md and all Markdown pages in docs/ participate in rustdoc tests. Setup lines prefixed with `# ` compile and execute but are hidden in rendered rustdoc. Assertions check the examples' results.

Check the minimum supported Rust version:

```sh
rustup toolchain install 1.99.0 --profile minimal
cargo +1.99.0 test --locked --all-targets --all-features
cargo +1.99.0 test --locked --doc --all-features
```

Check security advisories:

```sh
cargo install cargo-audit --locked
cargo audit
```

CI runs stable checks on Linux, macOS and Windows, and the MSRV and audit checks on Linux. An audit requires access to the RustSec advisory database.

The tests boot real Laravel applications with isolated in-memory SQLite databases. They run the client's migration through Package Tools, send signed HTTP requests, inspect stored calls and verify native event and queue dispatch. They cover body-ID duplicate filtering, named Connect secrets, retries, invalid event types and replacement signature, profile, response, model and per-event jobs. No live Stripe account is needed.

For package tests, build an application with `for_testing(env!("CARGO_MANIFEST_DIR"))`, set `DATABASE_URL` to `sqlite:////laravel-testing/memory?mode=memory&cache=private`, call `refresh_database()` and register both providers. The absolute forward-slash name avoids Laravel Rust 0.1.0 prepending a Windows drive path before SQLx inspects the URL; the database stays private and memory-only. Pass its factory to `#[laravel::test(app = create)]`. The framework migrates and isolates the database; tests do not need a manual `migrate` command. Use `queue::fake()` to inspect native jobs without running application side effects.

HTTP signature verification reads Laravel's clock. Use `app.travel_to(timestamp)` with a fixed date to test the exact 300-second boundary in both directions and rejection at 301 seconds. Sign literal request bytes, send those same bytes through the HTTP handler, and include a whitespace-only body change to confirm verification never re-encodes JSON.

Signature fixtures are independently computed with Python's standard `hmac` module. Boundary tests cover the exact five-minute tolerance, both sides of it, changed body bytes, multiple rotation signatures and malformed headers. The outgoing HTTP guide runs against Laravel's HTTP fake with stray requests forbidden.

SQLite is exercised locally. MySQL and PostgreSQL feature builds do not by themselves verify those servers. To test a real Stripe delivery, use Stripe CLI forwarding with its own webhook signing secret, then confirm the stored payload and your application's job effects.

CI compiles separate PostgreSQL-only and MySQL-only consumers without development dependencies and rejects SQLite in their normal dependency graphs. Laravel Rust 0.1.0 requires a concrete database driver to compile its database layer; package verification explicitly selects SQLite for that reason.
