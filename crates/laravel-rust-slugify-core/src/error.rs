//! Typed error definitions for `laravel-rust-slugify-core`.

use std::path::PathBuf;

/// Errors returned by [`crate::Slugify`] and [`crate::RuleProvider`] operations.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SlugifyError {
    /// The requested ruleset does not exist in the active [`crate::RuleProvider`].
    ///
    /// PHP equivalent: `OutOfBoundsException("ruleset '<name>' does not exist")`.
    #[error("ruleset '{ruleset}' does not exist")]
    UnknownRuleset {
        /// The unknown ruleset name.
        ruleset: String,
    },

    /// The ruleset name contains disallowed path characters (such as `/`, `\`, `..`, or NUL).
    #[error("invalid ruleset name '{ruleset}'")]
    InvalidRulesetName {
        /// The rejected ruleset name.
        ruleset: String,
    },

    /// A regular expression pattern could not be parsed or compiled.
    #[error("invalid regular expression '{pattern}': {reason}")]
    InvalidRegexp {
        /// The rejected pattern string.
        pattern: String,
        /// Human-readable reason for failure.
        reason: String,
    },

    /// The input string exceeded [`crate::Limits::max_input_bytes`].
    #[error("input length {len} bytes exceeds limit of {limit} bytes")]
    InputTooLong {
        /// Actual input length in bytes.
        len: usize,
        /// Configured byte limit.
        limit: usize,
    },

    /// A regular expression pattern exceeded [`crate::Limits::max_pattern_bytes`].
    #[error("pattern length {len} bytes exceeds limit of {limit} bytes")]
    PatternTooLong {
        /// Actual pattern length in bytes.
        len: usize,
        /// Configured byte limit.
        limit: usize,
    },

    /// Regular expression compilation or execution exceeded configured resource bounds.
    #[error("regular expression limit exceeded: {reason}")]
    RegexLimitExceeded {
        /// Human-readable description of the tripped bound.
        reason: String,
    },

    /// The active transliteration rule map exceeded [`crate::Limits::max_rules`].
    #[error("rule count {count} exceeds limit of {limit}")]
    RuleLimitExceeded {
        /// Actual rule count.
        count: usize,
        /// Configured maximum rule count.
        limit: usize,
    },

    /// A rule file exceeded [`crate::Limits::max_rule_file_bytes`].
    #[error("rule file '{}' ({size} bytes) exceeds limit of {limit} bytes", path.display())]
    RuleFileTooLarge {
        /// Path to the oversized file.
        path: PathBuf,
        /// Observed size in bytes.
        size: u64,
        /// Configured byte limit.
        limit: u64,
    },

    /// Reading a rule file from disk failed.
    #[error("failed to read ruleset file '{}': {source}", path.display())]
    Io {
        /// Path that failed to open or read.
        path: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },

    /// A rule file did not contain a valid JSON object mapping non-empty strings to strings.
    #[error("invalid rule file '{}': {reason}", path.display())]
    InvalidRuleFile {
        /// Path to the malformed rule file.
        path: PathBuf,
        /// Reason parsing or validation failed.
        reason: String,
    },
}
