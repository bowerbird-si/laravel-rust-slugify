# Getting started

Install `laravel-rust-slugify` (or the framework-free `laravel-rust-slugify-core` crate), generate your first multilingual slugs, and wire the service provider into Laravel for Rust.

## Prerequisites

- Rust 1.99 or newer (edition 2024)
- Laravel for Rust `0.3` if you are using the `laravel-rust-slugify` adapter crate

## Installation

Add `laravel-rust-slugify` for a Laravel for Rust application:

```shellscript
cargo add --git https://github.com/bowerbird-si/laravel-rust-slugify laravel-rust-slugify
```

Or add only the framework-free core crate when you do not need Laravel integration:

```shellscript
cargo add --git https://github.com/bowerbird-si/laravel-rust-slugify laravel-rust-slugify-core
```

## Minimal example

Construct `Slugify::new()` to activate the 21 default language rulesets and generate slugs with PHP `cocur/slugify` v4.8.0 behaviour:

```rust
use laravel_rust_slugify::{Slugify, SlugifyCallOptions, SlugifyError};

fn main() -> Result<(), SlugifyError> {
    let slugify = Slugify::new();
    assert_eq!(slugify.slugify("Hello World!")?, "hello-world");
    assert_eq!(slugify.slugify("Übergrößenträger")?, "uebergroessentraeger");
    assert_eq!(slugify.slugify_with_separator("Hello World!", "_")?, "hello_world");

    // Override the ruleset for one call without mutating the instance:
    assert_eq!(
        slugify.slugify_with("für", &SlugifyCallOptions::new().ruleset("turkish"))?,
        "fur"
    );
    assert_eq!(slugify.slugify("für")?, "fuer");
    Ok(())
}
```

## Laravel for Rust setup

Register `SlugifyServiceProvider` in your application bootstrap so `SlugifyConfig` is discovered and a configured `Slugify` singleton is bound in the container:

```rust
use laravel::Application;
use laravel_rust_slugify::{SlugifyFacade, SlugifyServiceProvider};

fn build_app() -> Application {
    Application::configure()
        .with_providers(|providers| {
            providers.add(SlugifyServiceProvider::new());
        })
        .with_routing(|routing, _| {
            routing.routes(|router| {
                router.get("/slug", || async {
                    SlugifyFacade::slugify_current("Welcome to the Homepage!").await
                });
            });
        })
        .create()
}
```

At boot time, `SlugifyServiceProvider` validates `SlugifyConfig` and fails early if any `SLUGIFY_*` setting, regular expression, or ruleset name is invalid.

## Error handling

All slugification calls return `Result<String, SlugifyError>`. Common variants include:

- `SlugifyError::UnknownRuleset`: an unknown ruleset name was requested on construction, activation, or per-call override.
- `SlugifyError::InvalidRegexp`: a custom `regexp` option did not use valid PCRE delimiters, modifiers, or syntax.
- `SlugifyError::InputTooLong`: the input exceeded `Limits::max_input_bytes` (default 1 MiB).
- `SlugifyError::RegexLimitExceeded`: a custom regex exceeded compiled size or backtracking limits.

## Next

- [Rulesets and custom rules](rulesets.md) for all 41 languages, precedence order, and `FileRuleProvider`.
- [Configuration](configuration.md) for `SLUGIFY_*` environment variables and resource `Limits`.
- [Cookbook](cookbook.md) for end-to-end recipes.
