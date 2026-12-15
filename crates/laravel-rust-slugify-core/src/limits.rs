//! Resource bounds protecting slug generation against oversized inputs and costly regexes.

/// Default maximum input string length in bytes (1 MiB).
pub const DEFAULT_MAX_INPUT_BYTES: usize = 1_048_576;

/// Default maximum regular expression pattern length in bytes (4 KiB).
pub const DEFAULT_MAX_PATTERN_BYTES: usize = 4_096;

/// Default maximum compiled regular expression size in bytes (1 MiB).
pub const DEFAULT_MAX_REGEX_SIZE_BYTES: usize = 1_048_576;

/// Default maximum backtracking steps for lookaround or backreference regular expressions.
pub const DEFAULT_MAX_BACKTRACK_STEPS: usize = 1_000_000;

/// Default maximum number of transliteration rules in a single [`crate::Slugify`] instance.
pub const DEFAULT_MAX_RULES: usize = 50_000;

/// Default maximum rule file size read by [`crate::FileRuleProvider`] in bytes (2 MiB).
pub const DEFAULT_MAX_RULE_FILE_BYTES: u64 = 2_097_152;

/// Resource limits enforced by [`crate::Slugify`] and [`crate::FileRuleProvider`].
///
/// `max_input_bytes` bounds the raw input string length before transliteration and regular
/// expression replacement; transliteration and multi-character separators may expand the returned
/// slug beyond `max_input_bytes`.
///
/// Construct with [`Limits::default`] (or [`Limits::new`]) and adjust individual bounds with the
/// builder methods.
///
/// ```
/// use laravel_rust_slugify_core::Limits;
///
/// let limits = Limits::new()
///     .max_input_bytes(65_536)
///     .max_backtrack_steps(100_000);
/// assert_eq!(limits.get_max_input_bytes(), 65_536);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Limits {
    max_input_bytes: usize,
    max_pattern_bytes: usize,
    max_regex_size_bytes: usize,
    max_backtrack_steps: usize,
    max_rules: usize,
    max_rule_file_bytes: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self::new()
    }
}

impl Limits {
    /// Creates a [`Limits`] value with safe default bounds.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            max_input_bytes: DEFAULT_MAX_INPUT_BYTES,
            max_pattern_bytes: DEFAULT_MAX_PATTERN_BYTES,
            max_regex_size_bytes: DEFAULT_MAX_REGEX_SIZE_BYTES,
            max_backtrack_steps: DEFAULT_MAX_BACKTRACK_STEPS,
            max_rules: DEFAULT_MAX_RULES,
            max_rule_file_bytes: DEFAULT_MAX_RULE_FILE_BYTES,
        }
    }

    /// Sets the maximum input length in bytes.
    #[must_use]
    pub const fn max_input_bytes(mut self, bytes: usize) -> Self {
        self.max_input_bytes = bytes;
        self
    }

    /// Sets the maximum regular expression pattern length in bytes.
    #[must_use]
    pub const fn max_pattern_bytes(mut self, bytes: usize) -> Self {
        self.max_pattern_bytes = bytes;
        self
    }

    /// Sets the maximum compiled regex size in bytes.
    #[must_use]
    pub const fn max_regex_size_bytes(mut self, bytes: usize) -> Self {
        self.max_regex_size_bytes = bytes;
        self
    }

    /// Sets the maximum backtracking steps for patterns that use lookarounds or backreferences.
    #[must_use]
    pub const fn max_backtrack_steps(mut self, steps: usize) -> Self {
        self.max_backtrack_steps = steps;
        self
    }

    /// Sets the maximum number of transliteration rules held by a [`crate::Slugify`] instance.
    #[must_use]
    pub const fn max_rules(mut self, count: usize) -> Self {
        self.max_rules = count;
        self
    }

    /// Sets the maximum JSON rule file size read by [`crate::FileRuleProvider`].
    #[must_use]
    pub const fn max_rule_file_bytes(mut self, bytes: u64) -> Self {
        self.max_rule_file_bytes = bytes;
        self
    }

    /// Returns the configured maximum input length in bytes.
    #[must_use]
    pub const fn get_max_input_bytes(&self) -> usize {
        self.max_input_bytes
    }

    /// Returns the configured maximum regular expression pattern length in bytes.
    #[must_use]
    pub const fn get_max_pattern_bytes(&self) -> usize {
        self.max_pattern_bytes
    }

    /// Returns the configured maximum compiled regex size in bytes.
    #[must_use]
    pub const fn get_max_regex_size_bytes(&self) -> usize {
        self.max_regex_size_bytes
    }

    /// Returns the configured maximum backtracking steps.
    #[must_use]
    pub const fn get_max_backtrack_steps(&self) -> usize {
        self.max_backtrack_steps
    }

    /// Returns the configured maximum number of active transliteration rules.
    #[must_use]
    pub const fn get_max_rules(&self) -> usize {
        self.max_rules
    }

    /// Returns the configured maximum rule file size in bytes.
    #[must_use]
    pub const fn get_max_rule_file_bytes(&self) -> u64 {
        self.max_rule_file_bytes
    }
}
