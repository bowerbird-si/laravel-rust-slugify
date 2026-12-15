# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.1.0] - 2026-12-15

Requires `laravel-rust` 0.3 (adapter crate) and Rust 1.99.

### Added

- Framework-free `laravel-rust-slugify-core` crate porting `cocur/slugify` v4.8.0: all 41 built-in language rulesets (10,808 generated rules), `Slugify`, `Slugifier`, `SlugifyOptions`, `SlugifyCallOptions`, `RuleProvider`, `DefaultRuleProvider`, `FileRuleProvider`, `MemoryRuleProvider`, `Limits`, and typed `SlugifyError`.
- Single-pass leftmost-longest transliteration (`aho-corasick`), bounded PCRE regular expression execution (linear-time `regex` by default with bounded `fancy-regex` fallback for lookarounds and backreferences), HTML/XML/PHP `strip_tags`, and complete-separator trimming.
- Laravel for Rust 0.3 adapter crate (`laravel-rust-slugify`) providing `SlugifyServiceProvider`, `SlugifyFacade`, and `SlugifyConfig` (`SLUGIFY_*` environment variables with boot-time validation).
- Pinned PHP parity oracle (`conformance/`) with 145 deterministic fixtures covering all 41 rulesets, every option, custom rules, rule providers, and Laravel bridge behaviour.
- User documentation suite under `docs/` and compiled cookbook tests.
