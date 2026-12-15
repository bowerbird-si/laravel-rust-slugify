//! Rust port of [`cocur/slugify`](https://github.com/cocur/slugify): framework-free multilingual
//! URL slug generator with all 41 built-in language rulesets, custom rules, file-backed rule
//! providers, and bounded input and regex execution. Community package, not affiliated with
//! Laravel.
//!
//! # Quick start
//!
//! ```
//! use laravel_rust_slugify_core::{Slugify, SlugifyCallOptions};
//!
//! let slugify = Slugify::new();
//! assert_eq!(slugify.slugify("Hello World!").unwrap(), "hello-world");
//! assert_eq!(slugify.slugify("Übergrößenträger").unwrap(), "uebergroessentraeger");
//! assert_eq!(slugify.slugify_with_separator("Hello World!", "_").unwrap(), "hello_world");
//!
//! // Temporary per-call ruleset override without mutating the instance:
//! assert_eq!(
//!     slugify
//!         .slugify_with("für", &SlugifyCallOptions::new().ruleset("turkish"))
//!         .unwrap(),
//!     "fur"
//! );
//! assert_eq!(slugify.slugify("für").unwrap(), "fuer");
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod error;
mod generated;
mod limits;
mod options;
mod provider;
mod regexp;
mod strip_tags;
mod transliterate;

mod slugify;

pub use error::SlugifyError;
pub use generated::{
    DEFAULT_RULESETS, RULESET_NAMES, UPSTREAM_COMMIT, UPSTREAM_RULES_SHA256, UPSTREAM_VERSION,
};
pub use limits::{
    DEFAULT_MAX_BACKTRACK_STEPS, DEFAULT_MAX_INPUT_BYTES, DEFAULT_MAX_PATTERN_BYTES,
    DEFAULT_MAX_REGEX_SIZE_BYTES, DEFAULT_MAX_RULE_FILE_BYTES, DEFAULT_MAX_RULES, Limits,
};
pub use options::{DEFAULT_SEPARATOR, SlugifyCallOptions, SlugifyOptions};
pub use provider::{DefaultRuleProvider, FileRuleProvider, MemoryRuleProvider, RuleMap, RuleProvider};
pub use regexp::LOWERCASE_NUMBERS_DASHES;
pub use slugify::{Slugifier, Slugify};
