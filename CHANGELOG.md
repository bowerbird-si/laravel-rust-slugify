# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.4.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5).

### Migration from 0.3
Update your dependencies in `Cargo.toml`.
Before:

```toml
[dependencies]
laravel-rust = { version = "0.5", default-features = false }
laravel-rust-slugify = "0.3"
```

After:

```toml
[dependencies]
laravel-rust = { version = "0.7", default-features = false }
laravel-rust-slugify = "0.4"
```

If you use only `laravel-rust-slugify-core`, update it to `"0.4"`. The core crate remains independent of Laravel.

## [0.3.0] - 2026-12-23

Requires `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The install lines in the README and the requirement line in the getting-started guide name the current versions.

### Migration from 0.2

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = { version = "0.4", default-features = false }
laravel-rust-slugify = "0.2"
```

After:

```toml
[dependencies]
laravel-rust = { version = "0.5", default-features = false }
laravel-rust-slugify = "0.3"
```

If you use only `laravel-rust-slugify-core`, update it to `"0.3"`. The core crate remains independent of Laravel.

## [0.2.0] - 2026-12-17

Requires `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `laravel-rust` 0.4 (was 0.3).

### Migration from 0.1

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = "0.3"
laravel-rust-slugify = "0.1"
```

After:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-slugify = "0.2"
```

If you use only `laravel-rust-slugify-core`, update it to `"0.2"`. The core crate remains independent of Laravel.

## [0.1.0] - 2026-12-15

Requires `laravel-rust` 0.3 (adapter crate) and Rust 1.99.

### Added

- Framework-free `laravel-rust-slugify-core` crate porting `cocur/slugify` v4.8.0: all 41 built-in language rulesets (10,808 generated rules), `Slugify`, `Slugifier`, `SlugifyOptions`, `SlugifyCallOptions`, `RuleProvider`, `DefaultRuleProvider`, `FileRuleProvider`, `MemoryRuleProvider`, `Limits`, and typed `SlugifyError`.
- Single-pass leftmost-longest transliteration (`aho-corasick`), bounded PCRE regular expression execution (linear-time `regex` by default with bounded `fancy-regex` fallback for lookarounds and backreferences), HTML/XML/PHP `strip_tags`, and complete-separator trimming.
- Laravel for Rust 0.3 adapter crate (`laravel-rust-slugify`) providing `SlugifyServiceProvider`, `SlugifyFacade`, and `SlugifyConfig` (`SLUGIFY_*` environment variables with boot-time validation).
- Pinned PHP parity oracle (`conformance/`) with 145 deterministic fixtures covering all 41 rulesets, every option, custom rules, rule providers, and Laravel bridge behaviour.
- User documentation suite under `docs/` and compiled cookbook tests.
