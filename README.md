# {{description}}

Registry publication is disabled while this package is under development.

<!--delete-->
---
Use this template to create a Laravel Rust package:

1. Press "Use this template" and create a repository named `laravel-<name>-rust`.
2. Run `python3 configure.py` (Windows: `py -3 configure.py`) to replace the placeholders and remove the template-only files.
3. Have fun creating your package.

Requires Python 3.11+ for configuration and [Rust](https://rustup.rs/) 1.99+ for the library. See [SKELETON.md](SKELETON.md) for template maintenance and non-interactive use. This template follows `spatie/package-skeleton-laravel` and `spatie/package-skeleton-rust`; there is no `spatie/package-template-laravel` repository.

---
<!--/delete-->
{{description}}

## Support us

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

Requires Rust 1.99+ and `laravel-rust =0.1.0` from crates.io. Package-tools is pinned to a reviewed commit in its public Git repository. Use a path dependency during development:

```toml
[dependencies]
{{crate_name}} = { path = "../{{repository}}" }
laravel = { package = "laravel-rust", version = "=0.1.0", default-features = false }
```

For another repository, use a Git dependency pinned to a reviewed commit. Registry publication is disabled with `publish = false`. No GitHub token is needed for the template's public dependencies. See [installation and setup](docs/installation-and-setup.md).

## Usage

```rust
# #[tokio::main]
# async fn main() {
use laravel::{Application, config::Env};
use {{crate_import}}::{Config, service_provider};

let app = Application::configure()
    .replace_env(Env::default())
    .with_providers(|providers| {
        providers.add(service_provider());
    })
    .create();

assert!(app.config().section::<Config>().enabled);
# }
```

See the [usage guide](https://github.com/{{owner}}/{{repository}}/blob/main/docs/usage.md).

The example runs inside an application's async runtime; rustdoc supplies a hidden Tokio entry point. Real applications can keep their normal environment loading instead of `replace_env(Env::default())`.

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

See [all quality checks](https://github.com/{{owner}}/{{repository}}/blob/main/docs/testing.md). The README and Markdown guides are tested by rustdoc, including setup on hidden `# ` lines.

## Changelog

See [CHANGELOG.md](https://github.com/{{owner}}/{{repository}}/blob/main/CHANGELOG.md).

## Contributing

See [CONTRIBUTING.md](https://github.com/{{owner}}/{{repository}}/blob/main/CONTRIBUTING.md) and the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

Using an AI coding agent? Load Apollo's [rust-best-practices skill](https://github.com/apollographql/skills/tree/main/skills/rust-best-practices) when writing or reviewing code in this package.

## Security Vulnerabilities

Report vulnerabilities privately using the instructions in [SECURITY.md](https://github.com/{{owner}}/{{repository}}/blob/main/SECURITY.md).

## Credits

- [{{author_name}}](https://github.com/{{author_username}})
- [All contributors](https://github.com/{{owner}}/{{repository}}/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](https://github.com/{{owner}}/{{repository}}/blob/main/LICENSE.md).
