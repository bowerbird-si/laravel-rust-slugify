//! Constructor and per-call options mirroring `Cocur\Slugify\Slugify::$options`.

use crate::generated::DEFAULT_RULESETS;
use crate::regexp::LOWERCASE_NUMBERS_DASHES;

/// Default separator string (`"-"`). PHP equivalent: `$options['separator']`.
pub const DEFAULT_SEPARATOR: &str = "-";

/// Configuration options for constructing a [`crate::Slugify`] instance.
///
/// Matches `Cocur\Slugify\Slugify::$options` defaults:
///
/// - `regexp`: `"/[^A-Za-z0-9]+/"` ([`LOWERCASE_NUMBERS_DASHES`])
/// - `separator`: `"-"`
/// - `lowercase`: `true`
/// - `lowercase_after_regexp`: `false`
/// - `trim`: `true`
/// - `strip_tags`: `false`
/// - `rulesets`: [`DEFAULT_RULESETS`] (21 language rulesets in upstream precedence order)
///
/// ```
/// use laravel_rust_slugify_core::SlugifyOptions;
///
/// let options = SlugifyOptions::new()
///     .separator("_")
///     .lowercase(false)
///     .rulesets(["default", "german"]);
/// assert_eq!(options.get_separator(), "_");
/// assert!(!options.get_lowercase());
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SlugifyOptions {
    regexp: String,
    separator: String,
    lowercase: bool,
    lowercase_after_regexp: bool,
    trim: bool,
    strip_tags: bool,
    rulesets: Vec<String>,
    ruleset: Option<String>,
}

impl Default for SlugifyOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl SlugifyOptions {
    /// Creates options matching PHP `cocur/slugify` v4.8.0 defaults.
    #[must_use]
    pub fn new() -> Self {
        Self {
            regexp: LOWERCASE_NUMBERS_DASHES.to_owned(),
            separator: DEFAULT_SEPARATOR.to_owned(),
            lowercase: true,
            lowercase_after_regexp: false,
            trim: true,
            strip_tags: false,
            rulesets: DEFAULT_RULESETS.iter().map(|&s| s.to_owned()).collect(),
            ruleset: None,
        }
    }

    /// Sets the PCRE delimited regular expression replaced with the separator.
    ///
    /// PHP equivalent: `$options['regexp']`.
    #[must_use]
    pub fn regexp(mut self, regexp: impl Into<String>) -> Self {
        self.regexp = regexp.into();
        self
    }

    /// Sets the separator string.
    ///
    /// PHP equivalent: `$options['separator']`.
    #[must_use]
    pub fn separator(mut self, separator: impl Into<String>) -> Self {
        self.separator = separator.into();
        self
    }

    /// Controls whether output is lowercased using Unicode case mapping.
    ///
    /// PHP equivalent: `$options['lowercase']`.
    #[must_use]
    pub const fn lowercase(mut self, lowercase: bool) -> Self {
        self.lowercase = lowercase;
        self
    }

    /// Controls whether lowercasing runs after the regular expression replacement instead of before.
    ///
    /// PHP equivalent: `$options['lowercase_after_regexp']`.
    #[must_use]
    pub const fn lowercase_after_regexp(mut self, lowercase_after_regexp: bool) -> Self {
        self.lowercase_after_regexp = lowercase_after_regexp;
        self
    }

    /// Controls whether complete leading and trailing separator sequences are trimmed.
    ///
    /// PHP equivalent: `$options['trim']`.
    #[must_use]
    pub const fn trim(mut self, trim: bool) -> Self {
        self.trim = trim;
        self
    }

    /// Controls whether HTML, XML, and PHP tags are stripped before transliteration.
    ///
    /// PHP equivalent: `$options['strip_tags']`.
    #[must_use]
    pub const fn strip_tags(mut self, strip_tags: bool) -> Self {
        self.strip_tags = strip_tags;
        self
    }

    /// Sets the ordered list of rulesets activated during construction.
    ///
    /// Later rulesets override earlier ones when both map the same source string.
    /// PHP equivalent: `$options['rulesets']`.
    #[must_use]
    pub fn rulesets<I, S>(mut self, rulesets: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.rulesets = rulesets.into_iter().map(Into::into).collect();
        self
    }

    /// Sets a default per-call ruleset layered on top of active rules unless overridden per call.
    ///
    /// PHP equivalent: `$options['ruleset']` passed to `Slugify::__construct`.
    #[must_use]
    pub fn ruleset(mut self, ruleset: impl Into<String>) -> Self {
        self.ruleset = Some(ruleset.into());
        self
    }

    /// Returns the configured regular expression string.
    #[must_use]
    pub fn get_regexp(&self) -> &str {
        &self.regexp
    }

    /// Returns the configured separator string.
    #[must_use]
    pub fn get_separator(&self) -> &str {
        &self.separator
    }

    /// Returns whether lowercasing is enabled.
    #[must_use]
    pub const fn get_lowercase(&self) -> bool {
        self.lowercase
    }

    /// Returns whether lowercasing runs after regular expression replacement.
    #[must_use]
    pub const fn get_lowercase_after_regexp(&self) -> bool {
        self.lowercase_after_regexp
    }

    /// Returns whether trimming complete leading/trailing separators is enabled.
    #[must_use]
    pub const fn get_trim(&self) -> bool {
        self.trim
    }

    /// Returns whether HTML/XML/PHP tag stripping is enabled.
    #[must_use]
    pub const fn get_strip_tags(&self) -> bool {
        self.strip_tags
    }

    /// Returns the ordered list of rulesets to activate on construction.
    #[must_use]
    pub fn get_rulesets(&self) -> &[String] {
        &self.rulesets
    }

    /// Returns the optional default per-call ruleset configured at construction time.
    #[must_use]
    pub fn get_ruleset(&self) -> Option<&str> {
        self.ruleset.as_deref()
    }
}

/// Per-call option overrides passed to [`crate::Slugify::slugify_with`].
///
/// Any field left as `None` inherits the instance's configured value from [`SlugifyOptions`].
/// Setting [`SlugifyCallOptions::ruleset`] merges that ruleset on top of the active rules for
/// this call only without mutating the [`crate::Slugify`] instance.
///
/// PHP equivalent: the second `$options` argument to `Slugify::slugify($string, $options)`.
///
/// ```
/// use laravel_rust_slugify_core::SlugifyCallOptions;
///
/// let opts = SlugifyCallOptions::new()
///     .separator("_")
///     .ruleset("turkish");
/// assert_eq!(opts.get_separator(), Some("_"));
/// assert_eq!(opts.get_ruleset(), Some("turkish"));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct SlugifyCallOptions {
    regexp: Option<String>,
    separator: Option<String>,
    lowercase: Option<bool>,
    lowercase_after_regexp: Option<bool>,
    trim: Option<bool>,
    strip_tags: Option<bool>,
    ruleset: Option<String>,
}

impl SlugifyCallOptions {
    /// Creates an empty override set (inherits all instance options).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the regular expression for this call.
    #[must_use]
    pub fn regexp(mut self, regexp: impl Into<String>) -> Self {
        self.regexp = Some(regexp.into());
        self
    }

    /// Overrides the separator for this call.
    #[must_use]
    pub fn separator(mut self, separator: impl Into<String>) -> Self {
        self.separator = Some(separator.into());
        self
    }

    /// Overrides the `lowercase` flag for this call.
    #[must_use]
    pub const fn lowercase(mut self, lowercase: bool) -> Self {
        self.lowercase = Some(lowercase);
        self
    }

    /// Overrides the `lowercase_after_regexp` flag for this call.
    #[must_use]
    pub const fn lowercase_after_regexp(mut self, lowercase_after_regexp: bool) -> Self {
        self.lowercase_after_regexp = Some(lowercase_after_regexp);
        self
    }

    /// Overrides the `trim` flag for this call.
    #[must_use]
    pub const fn trim(mut self, trim: bool) -> Self {
        self.trim = Some(trim);
        self
    }

    /// Overrides the `strip_tags` flag for this call.
    #[must_use]
    pub const fn strip_tags(mut self, strip_tags: bool) -> Self {
        self.strip_tags = Some(strip_tags);
        self
    }

    /// Activates an extra ruleset for this call only, without mutating the [`crate::Slugify`] instance.
    ///
    /// PHP equivalent: `$options['ruleset']`.
    #[must_use]
    pub fn ruleset(mut self, ruleset: impl Into<String>) -> Self {
        self.ruleset = Some(ruleset.into());
        self
    }

    /// Returns the overridden regular expression, if set.
    #[must_use]
    pub fn get_regexp(&self) -> Option<&str> {
        self.regexp.as_deref()
    }

    /// Returns the overridden separator, if set.
    #[must_use]
    pub fn get_separator(&self) -> Option<&str> {
        self.separator.as_deref()
    }

    /// Returns the overridden `lowercase` flag, if set.
    #[must_use]
    pub const fn get_lowercase(&self) -> Option<bool> {
        self.lowercase
    }

    /// Returns the overridden `lowercase_after_regexp` flag, if set.
    #[must_use]
    pub const fn get_lowercase_after_regexp(&self) -> Option<bool> {
        self.lowercase_after_regexp
    }

    /// Returns the overridden `trim` flag, if set.
    #[must_use]
    pub const fn get_trim(&self) -> Option<bool> {
        self.trim
    }

    /// Returns the overridden `strip_tags` flag, if set.
    #[must_use]
    pub const fn get_strip_tags(&self) -> Option<bool> {
        self.strip_tags
    }

    /// Returns the temporary per-call ruleset override, if set.
    #[must_use]
    pub fn get_ruleset(&self) -> Option<&str> {
        self.ruleset.as_deref()
    }
}

impl From<&str> for SlugifyCallOptions {
    fn from(separator: &str) -> Self {
        Self::new().separator(separator)
    }
}

impl From<String> for SlugifyCallOptions {
    fn from(separator: String) -> Self {
        Self::new().separator(separator)
    }
}
