//! Configuration section for [`crate::SlugifyServiceProvider`], read from `SLUGIFY_*`
//! environment variables or set programmatically.

use laravel::config::{Env, Section};
use laravel_rust_slugify_core::{Limits, Slugify, SlugifyError, SlugifyOptions};

const ENV_SEPARATOR: &str = "SLUGIFY_SEPARATOR";
const ENV_REGEXP: &str = "SLUGIFY_REGEXP";
const ENV_LOWERCASE: &str = "SLUGIFY_LOWERCASE";
const ENV_LOWERCASE_AFTER_REGEXP: &str = "SLUGIFY_LOWERCASE_AFTER_REGEXP";
const ENV_TRIM: &str = "SLUGIFY_TRIM";
const ENV_STRIP_TAGS: &str = "SLUGIFY_STRIP_TAGS";
const ENV_RULESETS: &str = "SLUGIFY_RULESETS";
const ENV_MAX_INPUT_BYTES: &str = "SLUGIFY_MAX_INPUT_BYTES";
const ENV_MAX_PATTERN_BYTES: &str = "SLUGIFY_MAX_PATTERN_BYTES";
const ENV_MAX_REGEX_SIZE_BYTES: &str = "SLUGIFY_MAX_REGEX_SIZE_BYTES";
const ENV_MAX_BACKTRACK_STEPS: &str = "SLUGIFY_MAX_BACKTRACK_STEPS";
const ENV_MAX_RULES: &str = "SLUGIFY_MAX_RULES";
const ENV_MAX_RULE_FILE_BYTES: &str = "SLUGIFY_MAX_RULE_FILE_BYTES";

/// Invalid configuration for [`SlugifyConfig`].
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ConfigError {
    /// A boolean environment variable contained an unrecognized value.
    #[error("{key} must be a boolean (true/false/1/0), got '{value}'")]
    InvalidBool {
        /// Environment variable name.
        key: &'static str,
        /// Unrecognized raw value.
        value: String,
    },

    /// A numeric resource limit was zero or malformed.
    #[error("{key} must be a positive integer")]
    InvalidLimit {
        /// Environment variable name.
        key: &'static str,
    },

    /// The configured options or limits could not construct a valid [`Slugify`] instance.
    #[error(transparent)]
    InvalidOptions(#[from] SlugifyError),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct ParsedConfig {
    options: SlugifyOptions,
    limits: Limits,
    invalid_bool: Option<(&'static str, String)>,
}

/// Application settings for [`crate::SlugifyServiceProvider`].
///
/// Defaults match `cocur/slugify` v4.8.0. Individual settings can be overridden via `SLUGIFY_*`
/// environment variables or modified inside `Application::configure().with_config(...)`.
///
/// ```
/// use laravel::Application;
/// use laravel_rust_slugify::SlugifyConfig;
///
/// let _builder = Application::configure().with_config(|config, _env| {
///     config.section_mut::<SlugifyConfig>().set_separator("_");
/// });
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Section)]
#[non_exhaustive]
pub struct SlugifyConfig {
    #[env(with = read_config)]
    inner: ParsedConfig,
}

fn parse_bool(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "on" | "yes" => Some(true),
        "0" | "false" | "off" | "no" => Some(false),
        _ => None,
    }
}

fn read_bool(
    env: &Env,
    key: &'static str,
    default: bool,
    invalid: &mut Option<(&'static str, String)>,
) -> bool {
    let Some(raw) = env.get::<String>(key) else {
        return default;
    };
    if raw.trim().is_empty() {
        return default;
    }
    match parse_bool(&raw) {
        Some(flag) => flag,
        None => {
            if invalid.is_none() {
                *invalid = Some((key, raw));
            }
            default
        }
    }
}

fn read_usize_limit(env: &Env, key: &'static str, default: usize) -> usize {
    env.get::<String>(key)
        .filter(|value| !value.trim().is_empty())
        .map_or(default, |value| value.trim().parse().unwrap_or(0))
}

fn read_u64_limit(env: &Env, key: &'static str, default: u64) -> u64 {
    env.get::<String>(key)
        .filter(|value| !value.trim().is_empty())
        .map_or(default, |value| value.trim().parse().unwrap_or(0))
}

fn read_config(env: &Env) -> Option<ParsedConfig> {
    let mut options = SlugifyOptions::default();
    let mut invalid_bool = None;

    if let Some(sep) = env.get::<String>(ENV_SEPARATOR) {
        options = options.separator(sep);
    }
    if let Some(regexp) = env.get::<String>(ENV_REGEXP)
        && !regexp.is_empty()
    {
        options = options.regexp(regexp);
    }

    let lowercase = read_bool(env, ENV_LOWERCASE, options.get_lowercase(), &mut invalid_bool);
    let lowercase_after_regexp = read_bool(
        env,
        ENV_LOWERCASE_AFTER_REGEXP,
        options.get_lowercase_after_regexp(),
        &mut invalid_bool,
    );
    let trim = read_bool(env, ENV_TRIM, options.get_trim(), &mut invalid_bool);
    let strip_tags = read_bool(env, ENV_STRIP_TAGS, options.get_strip_tags(), &mut invalid_bool);
    options = options
        .lowercase(lowercase)
        .lowercase_after_regexp(lowercase_after_regexp)
        .trim(trim)
        .strip_tags(strip_tags);

    if let Some(raw_rulesets) = env.get::<String>(ENV_RULESETS) {
        let names: Vec<String> = raw_rulesets
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect();
        options = options.rulesets(names);
    }

    let defaults = Limits::default();
    let limits = Limits::new()
        .max_input_bytes(read_usize_limit(
            env,
            ENV_MAX_INPUT_BYTES,
            defaults.get_max_input_bytes(),
        ))
        .max_pattern_bytes(read_usize_limit(
            env,
            ENV_MAX_PATTERN_BYTES,
            defaults.get_max_pattern_bytes(),
        ))
        .max_regex_size_bytes(read_usize_limit(
            env,
            ENV_MAX_REGEX_SIZE_BYTES,
            defaults.get_max_regex_size_bytes(),
        ))
        .max_backtrack_steps(read_usize_limit(
            env,
            ENV_MAX_BACKTRACK_STEPS,
            defaults.get_max_backtrack_steps(),
        ))
        .max_rules(read_usize_limit(env, ENV_MAX_RULES, defaults.get_max_rules()))
        .max_rule_file_bytes(read_u64_limit(
            env,
            ENV_MAX_RULE_FILE_BYTES,
            defaults.get_max_rule_file_bytes(),
        ));

    Some(ParsedConfig {
        options,
        limits,
        invalid_bool,
    })
}

impl SlugifyConfig {
    /// Returns the configured [`SlugifyOptions`].
    #[must_use]
    pub const fn options(&self) -> &SlugifyOptions {
        &self.inner.options
    }

    /// Returns the configured [`Limits`].
    #[must_use]
    pub const fn limits(&self) -> &Limits {
        &self.inner.limits
    }

    /// Replaces the [`SlugifyOptions`].
    pub fn set_options(&mut self, options: SlugifyOptions) -> &mut Self {
        self.inner.options = options;
        self.inner.invalid_bool = None;
        self
    }

    /// Replaces the [`Limits`].
    pub fn set_limits(&mut self, limits: Limits) -> &mut Self {
        self.inner.limits = limits;
        self
    }

    /// Sets the separator string.
    pub fn set_separator(&mut self, separator: impl Into<String>) -> &mut Self {
        let next = self.inner.options.clone().separator(separator);
        self.inner.options = next;
        self
    }

    /// Sets the PCRE delimited regular expression.
    pub fn set_regexp(&mut self, regexp: impl Into<String>) -> &mut Self {
        let next = self.inner.options.clone().regexp(regexp);
        self.inner.options = next;
        self
    }

    /// Sets whether output is lowercased.
    pub fn set_lowercase(&mut self, lowercase: bool) -> &mut Self {
        let next = self.inner.options.clone().lowercase(lowercase);
        self.inner.options = next;
        self
    }

    /// Sets whether lowercasing runs after regular expression replacement.
    pub fn set_lowercase_after_regexp(&mut self, lowercase_after_regexp: bool) -> &mut Self {
        let next = self
            .inner
            .options
            .clone()
            .lowercase_after_regexp(lowercase_after_regexp);
        self.inner.options = next;
        self
    }

    /// Sets whether complete leading and trailing separators are trimmed.
    pub fn set_trim(&mut self, trim: bool) -> &mut Self {
        let next = self.inner.options.clone().trim(trim);
        self.inner.options = next;
        self
    }

    /// Sets whether HTML, XML, and PHP tags are stripped before transliteration.
    pub fn set_strip_tags(&mut self, strip_tags: bool) -> &mut Self {
        let next = self.inner.options.clone().strip_tags(strip_tags);
        self.inner.options = next;
        self
    }

    /// Sets the ordered list of built-in rulesets activated on construction.
    pub fn set_rulesets<I, S>(&mut self, rulesets: I) -> &mut Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let next = self.inner.options.clone().rulesets(rulesets);
        self.inner.options = next;
        self
    }

    /// Validates all settings, limits, regular expression syntax, and ruleset names.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError`] if any boolean flag, positive integer limit, regular expression,
    /// or ruleset name is invalid.
    pub fn validate(&self) -> Result<(), ConfigError> {
        self.build_slugify().map(|_| ())
    }

    /// Validates and constructs a [`Slugify`] instance from this configuration.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError`] if any setting is invalid or fails [`Slugify`] construction.
    pub fn build_slugify(&self) -> Result<Slugify, ConfigError> {
        if let Some((key, value)) = &self.inner.invalid_bool {
            return Err(ConfigError::InvalidBool {
                key,
                value: value.clone(),
            });
        }

        for (key, value) in [
            (ENV_MAX_INPUT_BYTES, self.inner.limits.get_max_input_bytes()),
            (ENV_MAX_PATTERN_BYTES, self.inner.limits.get_max_pattern_bytes()),
            (
                ENV_MAX_REGEX_SIZE_BYTES,
                self.inner.limits.get_max_regex_size_bytes(),
            ),
            (
                ENV_MAX_BACKTRACK_STEPS,
                self.inner.limits.get_max_backtrack_steps(),
            ),
            (ENV_MAX_RULES, self.inner.limits.get_max_rules()),
        ] {
            if value == 0 {
                return Err(ConfigError::InvalidLimit { key });
            }
        }
        if self.inner.limits.get_max_rule_file_bytes() == 0 {
            return Err(ConfigError::InvalidLimit {
                key: ENV_MAX_RULE_FILE_BYTES,
            });
        }

        Ok(Slugify::with_options_and_limits(
            self.inner.options.clone(),
            self.inner.limits.clone(),
        )?)
    }
}
