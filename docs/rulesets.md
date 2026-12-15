# Rulesets and custom rules

Select from 41 built-in language rulesets, control precedence order when rules overlap, add custom single-pass transliteration rules, or load JSON rulesets from disk with `FileRuleProvider`.

## How ruleset precedence works

Many characters transliterate differently across languages. For example, German maps `ä` to `ae` and `ü` to `ue`, while Turkish maps `ä` to `a` and `ü` to `u`.

When multiple rulesets are activated, later rulesets overwrite conflicting keys from earlier ones. `Slugify::new()` activates 21 rulesets in upstream `cocur/slugify` v4.8.0 order:

`default`, `yiddish`, `armenian`, `azerbaijani`, `burmese`, `hindi`, `georgian`, `norwegian`, `vietnamese`, `ukrainian`, `latvian`, `finnish`, `greek`, `czech`, `arabic`, `slovak`, `turkish`, `polish`, `german`, `russian`, `romanian`.

Because `german` appears after `turkish`, `Slugify::new().slugify("für")` returns `"fuer"`.

## Built-in rulesets (41 total)

Inspect the complete list at runtime with `DefaultRuleProvider::available_rulesets()` or `RULESET_NAMES`:

`arabic`, `armenian`, `austrian`, `azerbaijani`, `bulgarian`, `burmese`, `chinese`, `croatian`, `custom-fonts`, `czech`, `danish`, `default`, `esperanto`, `estonian`, `finnish`, `french`, `georgian`, `german`, `greek`, `gujarati`, `hindi`, `hungarian`, `italian`, `korean`, `latvian`, `lithuanian`, `macedonian`, `norwegian`, `persian`, `polish`, `portuguese-brazil`, `romanian`, `russian`, `serbian`, `slovak`, `swedish`, `turkish`, `turkmen`, `ukrainian`, `vietnamese`, `yiddish`.

All 41 rule tables (10,808 entries) are generated from pinned `cocur/slugify` v4.8.0 data via `scripts/sync_upstream_data.py`.

## Activating rulesets permanently or per call

Pass an explicit list to `SlugifyOptions::rulesets(...)` to control the exact set and order:

```rust
use laravel_rust_slugify::{Slugify, SlugifyError, SlugifyOptions};

fn turkish_slug() -> Result<String, SlugifyError> {
    let slugify = Slugify::with_options(
        SlugifyOptions::new().rulesets(["default", "turkish"]),
    )?;
    slugify.slugify("für İstanbul")
}
```

Call `activate_ruleset` on a mutable `Slugify` instance to layer a language on top of existing rules:

```rust
use laravel_rust_slugify::{Slugify, SlugifyError};

fn esperanto_slug() -> Result<String, SlugifyError> {
    let mut slugify = Slugify::new();
    slugify.activate_ruleset("esperanto")?;
    slugify.slugify("serĉi")
}
```

Use `SlugifyCallOptions::new().ruleset(...)` to apply a ruleset for a single call without modifying the instance:

```rust
use laravel_rust_slugify::{Slugify, SlugifyCallOptions, SlugifyError};

fn temporary_turkish(slugify: &Slugify) -> Result<(String, String), SlugifyError> {
    let turkish = slugify.slugify_with("für", &SlugifyCallOptions::new().ruleset("turkish"))?;
    let default = slugify.slugify("für")?;
    Ok((turkish, default))
}
```

## Adding custom rules

Use `add_rule` or `add_rules` to override or add transliterations. Replacement runs in a single pass with leftmost-longest precedence (matching PHP `strtr`), so replacements are never re-scanned:

```rust
use laravel_rust_slugify::{Slugify, SlugifyError};

fn custom_rules() -> Result<String, SlugifyError> {
    let mut slugify = Slugify::new();
    slugify.add_rule("+", " plus ")?;
    slugify.add_rules([("&", " and "), ("@", " at ")])?;
    slugify.slugify("C++ & Rust @ Home")
}
```

Adding rules beyond `Limits::max_rules` returns `SlugifyError::RuleLimitExceeded`.

## Custom rule providers

Implement the `RuleProvider` trait, use `MemoryRuleProvider` for in-memory rulesets, or use `FileRuleProvider` to load `<directory>/<ruleset>.json` files:

```rust
use std::sync::Arc;
use laravel_rust_slugify::{FileRuleProvider, Slugify, SlugifyError, SlugifyOptions};

fn from_directory(dir: &std::path::Path) -> Result<String, SlugifyError> {
    let provider = Arc::new(FileRuleProvider::new(dir));
    let slugify = Slugify::with_provider(
        SlugifyOptions::new().rulesets(["brand"]),
        provider,
    )?;
    slugify.slugify("Hällo")
}
```

`FileRuleProvider` rejects path traversal names (`/`, `\`, `..`, NUL) with `SlugifyError::InvalidRulesetName`, missing files with `SlugifyError::UnknownRuleset`, oversized files with `SlugifyError::RuleFileTooLarge`, and non-string JSON entries with `SlugifyError::InvalidRuleFile`.
