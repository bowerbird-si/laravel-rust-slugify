# Cookbook

End-to-end recipes for common slug generation tasks in Laravel for Rust applications and standalone Rust services. Every recipe below is compiled and asserted in CI.

## Recipe 1: Multilingual blog post slugs in a Laravel route

**Goal:** Generate clean URL slugs from user-submitted titles with HTML stripped and per-locale rulesets while keeping a shared singleton in the container.

**Setup:** Register `SlugifyServiceProvider` and configure `strip_tags(true)` on `SlugifyConfig`.

```rust
use laravel::Application;
use laravel_rust_slugify::{
    SlugifyCallOptions, SlugifyConfig, SlugifyFacade, SlugifyServiceProvider,
};

pub fn blog_app() -> Application {
    Application::configure()
        .with_providers(|providers| {
            providers.add(SlugifyServiceProvider::new());
        })
        .with_config(|config, _env| {
            config.section_mut::<SlugifyConfig>().set_strip_tags(true);
        })
        .with_routing(|routing, _| {
            routing.routes(|router| {
                router.get("/slug-de", || async {
                    SlugifyFacade::slugify_current("<h1>Übergrößenträger &amp; Café</h1>").await
                });
                router.get("/slug-tr", || async {
                    SlugifyFacade::slugify_with_current(
                        "<h1>İstanbul için güneş</h1>",
                        &SlugifyCallOptions::new().ruleset("turkish"),
                    )
                    .await
                });
            });
        })
        .create()
}
```

**How it works and pitfalls:** `SlugifyFacade::slugify_with_current` merges the `turkish` ruleset on top of the singleton's active rules for that call only, without mutating the shared instance for concurrent requests. Notice that HTML entities like `&amp;` are not decoded by `strip_tags` (matching PHP `strip_tags`), so decode entities first if your input contains HTML-encoded text.

## Recipe 2: Safe filenames that preserve dots and extensions

**Goal:** Convert uploaded document names like `"Q4 Report (Final).tar.gz"` into safe ASCII filenames while keeping dots.

**Setup:** Construct a `Slugify` instance with a custom PCRE `regexp` that allows `.`.

```rust
use laravel_rust_slugify::{Slugify, SlugifyError, SlugifyOptions};

pub fn safe_filename(raw: &str) -> Result<String, SlugifyError> {
    let slugify = Slugify::with_options(
        SlugifyOptions::new().regexp("/([^a-z0-9.]|-)+/"),
    )?;
    slugify.slugify(raw)
}
```

**How it works and pitfalls:** For `"File Name.tar.gz"`, `safe_filename` produces `"file-name.tar.gz"`. Because `lowercase` runs before `regexp` by default, the pattern only needs lowercase `a-z` and digits `0-9`. If you disable `lowercase`, add `A-Z` or the `i` flag (`"/([^a-z0-9.]|-)+/i"`).

## Recipe 3: Convert CamelCase identifiers to snake_case

**Goal:** Split `CamelCase` strings such as `"FooBarBaz"` into `"foo_bar_baz"` using a lookaround expression evaluated before lowercasing.

**Setup:** Enable `lowercase_after_regexp(true)` and supply the lookaround pattern.

```rust
use laravel_rust_slugify::{Slugify, SlugifyCallOptions, SlugifyError};

pub fn camel_to_snake(identifier: &str) -> Result<String, SlugifyError> {
    let slugify = Slugify::new();
    let opts = SlugifyCallOptions::new()
        .regexp("/(?<=[[:^upper:]])(?=[[:upper:]])/")
        .lowercase(true)
        .lowercase_after_regexp(true)
        .separator("_");
    slugify.slugify_with(identifier, &opts)
}
```

**How it works and pitfalls:** Lookaround patterns run on the bounded `fancy-regex` engine. Keeping `lowercase_after_regexp(true)` ensures `[[:upper:]]` still sees uppercase characters when inserting `_`, then lowercases the result to `"foo_bar_baz"`.

## Recipe 4: Load domain-specific JSON rulesets with `FileRuleProvider`

**Goal:** Maintain custom brand or domain transliterations in JSON files on disk and layer them in a fixed order.

**Setup:** Create JSON files mapping source strings to replacements (for example `brand.json` containing `{"&": "and", "™": "tm"}`) in a dedicated directory.

```rust
use std::path::Path;
use std::sync::Arc;
use laravel_rust_slugify::{FileRuleProvider, Limits, Slugify, SlugifyError, SlugifyOptions};

pub fn brand_slug(rules_dir: &Path, title: &str) -> Result<String, SlugifyError> {
    let provider = Arc::new(FileRuleProvider::with_limits(
        rules_dir,
        Limits::new().max_rule_file_bytes(65_536),
    ));
    let slugify = Slugify::with_provider(
        SlugifyOptions::new().rulesets(["brand"]),
        provider,
    )?;
    slugify.slugify(title)
}
```

**How it works and pitfalls:** Always keep ruleset names validated; `FileRuleProvider` rejects names containing `/`, `\`, `..`, or NUL bytes with `SlugifyError::InvalidRulesetName` and bounds file reads to `max_rule_file_bytes`.
