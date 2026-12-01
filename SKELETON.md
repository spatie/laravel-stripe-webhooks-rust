# Laravel Rust package template

This template combines `spatie/package-skeleton-laravel`'s package-provider setup with `spatie/package-skeleton-rust`'s configurator, documentation layout and quality checks. The requested `spatie/package-template-laravel` repository does not exist.

## Create a package

1. Use GitHub's "Use this template" button to create a `spatie/laravel-<name>-rust` repository.
2. Install Python 3.11+ and Rust 1.99+.
3. Run `python3 configure.py` (Windows: `py -3 configure.py`).
4. Commit the generated Cargo.lock with the package source. Public dependencies need no GitHub token.

For non-interactive use:

```sh
python3 configure.py --defaults --package-name photo-tools \
  --owner spatie --author-name 'Freek Van der Herten' \
  --author-email freek@spatie.be --author-username freekmurze \
  --description 'Work with photos in your application'
```

Supply only the short package name. `photo-tools` produces:

- Repository `laravel-photo-tools-rust`.
- Cargo package `spatie-laravel-photo-tools`.
- Library import `spatie_photo_tools`.

Framework-free packages use `spatie/package-skeleton-rust` instead. The description becomes the README H1. For ports, use the PHP package's descriptive title, adapting language-specific claims.

The interactive script validates inputs and requires confirmation before editing. `--defaults` skips confirmation. `--no-check` skips Cargo commands. Unknown placeholders and invalid metadata fail before writes. Git files, build output and binary assets are not rewritten. The script removes itself, this file, its Python tests and template-only README text, then generates Cargo.lock and runs formatting, Clippy and tests. It never creates a repository, pushes code or publishes anything.

## Replace the example

The sample exports `Config` and `service_provider()`. It registers typed defaults through `spatie_package_tools::Package`, using Laravel's native provider lifecycle. Application configuration overrides those defaults. Keep only setup your package needs.

Add commands with `.command::<Command>()`, routes with `.routes(...)`, embedded views with `.views(...)`, and bindings with `.register(...)`. For migrations, enable package-tools' `database` feature and let the consuming application choose its database driver. `.migrations(...)` registers migrations; it does not execute them. Installation steps must run through an explicitly invoked command, never automatically during boot.

The template selects no database driver. Do not copy all the PHP skeleton's optional resources into every package.

## Documentation and CI

- `docs/_index.md` declares `title: v1`, `githubUrl` and `branch: main`; guide pages use title/weight frontmatter.
- README and recursive Markdown guides participate in rustdoc tests through build.rs. Hidden `# ` lines supply executable setup.
- Use lists rather than wide tables. Do not add compatibility or parity pages.
- CI tests the configurator, generates a sample, then checks stable Rust on Linux, macOS and Windows, MSRV 1.99.0 on Linux, and RustSec advisories.
- Generated packages retain the same workflow; template-only steps are conditional on configure.py existing.
- CI validates the package file list. It does not build a registry archive because the package uses a Git dependency and registry publication is disabled.
- Dependabot checks Actions weekly. Configuration enables Cargo updates for the generated package, once its manifest contains real values instead of placeholders. Review dependency pins deliberately.

Run the template tests before changing configuration:

```sh
python3 -m unittest discover -s tests -p 'test_configure.py' -v
```

## Dependencies and publication

The template and package-tools repository are public. Laravel itself comes from crates.io as `laravel-rust =0.1.0`; no framework source copy is included. Keep `publish = false` until a registry release is explicitly authorized; there is no publishing workflow. CI runs without a token by default. If a package later adds private Git dependencies, its optional `SPATIE_GITHUB_TOKEN` Actions secret enables authentication. Never put credentials in Cargo URLs, lockfiles or source files.
