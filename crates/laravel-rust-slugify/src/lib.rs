//! Rust port of [`cocur/slugify`](https://github.com/cocur/slugify) for
//! [Laravel for Rust](https://github.com/laravel/rust-framework): multilingual URL slug generator
//! with all 41 language rulesets, custom rules, file-backed rule providers, bounded regex and input
//! limits, and Laravel service provider, configuration, and facade integration. Community package,
//! not affiliated with Laravel.
//!
//! # Quick start
//!
//! ```
//! use laravel::Application;
//! use laravel_rust_slugify::{Slugify, SlugifyCallOptions, SlugifyServiceProvider};
//!
//! let slugify = Slugify::new();
//! assert_eq!(slugify.slugify("Hello World!").unwrap(), "hello-world");
//! assert_eq!(slugify.slugify("Übergrößenträger").unwrap(), "uebergroessentraeger");
//! assert_eq!(
//!     slugify
//!         .slugify_with("für", &SlugifyCallOptions::new().ruleset("turkish"))
//!         .unwrap(),
//!     "fur"
//! );
//!
//! let _builder = Application::configure().with_providers(|providers| {
//!     providers.add(SlugifyServiceProvider::new());
//! });
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod config;
mod facade;
mod provider;

pub use config::{ConfigError, SlugifyConfig};
pub use facade::SlugifyFacade;
pub use provider::SlugifyServiceProvider;

pub use laravel_rust_slugify_core::{
    DEFAULT_MAX_BACKTRACK_STEPS, DEFAULT_MAX_INPUT_BYTES, DEFAULT_MAX_PATTERN_BYTES,
    DEFAULT_MAX_REGEX_SIZE_BYTES, DEFAULT_MAX_RULE_FILE_BYTES, DEFAULT_MAX_RULES, DEFAULT_RULESETS,
    DEFAULT_SEPARATOR, DefaultRuleProvider, FileRuleProvider, LOWERCASE_NUMBERS_DASHES, Limits,
    MemoryRuleProvider, RULESET_NAMES, RuleMap, RuleProvider, Slugifier, Slugify, SlugifyCallOptions,
    SlugifyError, SlugifyOptions, UPSTREAM_COMMIT, UPSTREAM_RULES_SHA256, UPSTREAM_VERSION,
};

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_slugify::version().is_empty());
/// ```
#[must_use]
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
