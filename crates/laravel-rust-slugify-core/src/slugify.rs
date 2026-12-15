//! Core `Slugify` generator and `Slugifier` trait mirroring `Cocur\Slugify\Slugify`.

use std::fmt;
use std::sync::Arc;

use crate::error::SlugifyError;
use crate::generated::DEFAULT_RULESETS;
use crate::limits::Limits;
use crate::options::{SlugifyCallOptions, SlugifyOptions};
use crate::provider::{DefaultRuleProvider, RuleMap, RuleProvider};
use crate::regexp::{CompiledRegexp, LOWERCASE_NUMBERS_DASHES};
use crate::strip_tags::strip_tags;
use crate::transliterate::{Transliterator, default_rules_and_transliterator};

/// Trait implemented by slug generators.
///
/// PHP equivalent: `Cocur\Slugify\SlugifyInterface`.
pub trait Slugifier: Send + Sync {
    /// Converts `input` into a URL-safe slug using the generator's default options.
    ///
    /// PHP equivalent: `SlugifyInterface::slugify(string $string)`.
    fn slugify(&self, input: &str) -> Result<String, SlugifyError>;

    /// Converts `input` into a URL-safe slug using per-call option overrides.
    ///
    /// PHP equivalent: `SlugifyInterface::slugify(string $string, array|string|null $options = null)`.
    fn slugify_with(&self, input: &str, options: &SlugifyCallOptions) -> Result<String, SlugifyError>;
}

/// Multilingual URL slug generator with language rulesets and custom transliteration rules.
///
/// PHP equivalent: `Cocur\Slugify\Slugify`.
///
/// ```
/// use laravel_rust_slugify_core::{Slugify, SlugifyCallOptions};
///
/// let slugify = Slugify::new();
/// assert_eq!(slugify.slugify("Hello World!").unwrap(), "hello-world");
/// assert_eq!(slugify.slugify("Übergrößenträger").unwrap(), "uebergroessentraeger");
/// assert_eq!(
///     slugify
///         .slugify_with("für", &SlugifyCallOptions::new().ruleset("turkish"))
///         .unwrap(),
///     "fur"
/// );
/// assert_eq!(slugify.slugify("für").unwrap(), "fuer");
/// ```
#[derive(Clone)]
pub struct Slugify {
    options: SlugifyOptions,
    limits: Limits,
    provider: Arc<dyn RuleProvider>,
    rules: RuleMap,
    transliterator: Arc<Transliterator>,
    compiled_regexp: Arc<CompiledRegexp>,
}

impl fmt::Debug for Slugify {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Slugify")
            .field("options", &self.options)
            .field("limits", &self.limits)
            .field("rule_count", &self.rules.len())
            .finish()
    }
}

impl Default for Slugify {
    fn default() -> Self {
        Self::new()
    }
}

impl Slugify {
    /// Default regular expression constant (`"/[^A-Za-z0-9]+/"`).
    ///
    /// PHP equivalent: `Cocur\Slugify\Slugify::LOWERCASE_NUMBERS_DASHES`.
    pub const LOWERCASE_NUMBERS_DASHES: &'static str = LOWERCASE_NUMBERS_DASHES;

    /// Creates a new [`Slugify`] instance with default options, all 21 default language rulesets,
    /// [`DefaultRuleProvider`], and default [`Limits`].
    ///
    /// PHP equivalent: `new Slugify()`.
    #[must_use]
    pub fn new() -> Self {
        let options = SlugifyOptions::new();
        let limits = Limits::new();
        let (rules, transliterator) = default_rules_and_transliterator();
        let compiled_regexp = match CompiledRegexp::compile(LOWERCASE_NUMBERS_DASHES, &limits) {
            Ok(re) => re,
            Err(_) => unreachable!("default regexp constant is statically valid"),
        };

        Self {
            options,
            limits,
            provider: Arc::new(DefaultRuleProvider::new()),
            rules,
            transliterator,
            compiled_regexp,
        }
    }

    /// Creates a new [`Slugify`] instance with custom [`SlugifyOptions`].
    ///
    /// PHP equivalent: `Slugify::create($options)`.
    pub fn create(options: SlugifyOptions) -> Result<Self, SlugifyError> {
        Self::with_options(options)
    }

    /// Creates a new [`Slugify`] instance with custom [`SlugifyOptions`] and the built-in
    /// [`DefaultRuleProvider`].
    ///
    /// PHP equivalent: `new Slugify($options)`.
    pub fn with_options(options: SlugifyOptions) -> Result<Self, SlugifyError> {
        Self::with_provider_and_limits(options, Arc::new(DefaultRuleProvider::new()), Limits::new())
    }

    /// Creates a new [`Slugify`] instance with custom [`SlugifyOptions`] and [`Limits`].
    pub fn with_options_and_limits(options: SlugifyOptions, limits: Limits) -> Result<Self, SlugifyError> {
        Self::with_provider_and_limits(options, Arc::new(DefaultRuleProvider::new()), limits)
    }

    /// Creates a new [`Slugify`] instance with custom [`SlugifyOptions`] and a custom
    /// [`RuleProvider`].
    ///
    /// PHP equivalent: `new Slugify($options, $provider)`.
    pub fn with_provider(
        options: SlugifyOptions,
        provider: Arc<dyn RuleProvider>,
    ) -> Result<Self, SlugifyError> {
        Self::with_provider_and_limits(options, provider, Limits::new())
    }

    /// Creates a new [`Slugify`] instance with custom [`SlugifyOptions`], [`RuleProvider`], and
    /// [`Limits`].
    pub fn with_provider_and_limits(
        options: SlugifyOptions,
        provider: Arc<dyn RuleProvider>,
        limits: Limits,
    ) -> Result<Self, SlugifyError> {
        let compiled_regexp = CompiledRegexp::compile(options.get_regexp(), &limits)?;

        let mut rules = RuleMap::new();
        let max_rules = limits.get_max_rules();
        for ruleset in options.get_rulesets() {
            let loaded = provider.get_rules(ruleset)?;
            merge_rules_bounded(&mut rules, loaded, max_rules)?;
        }

        let transliterator = Arc::new(Transliterator::build(&rules)?);

        Ok(Self {
            options,
            limits,
            provider,
            rules,
            transliterator,
            compiled_regexp,
        })
    }

    /// Returns the instance's configured [`SlugifyOptions`].
    #[must_use]
    pub const fn options(&self) -> &SlugifyOptions {
        &self.options
    }

    /// Returns the instance's configured [`Limits`].
    #[must_use]
    pub const fn limits(&self) -> &Limits {
        &self.limits
    }

    /// Returns the number of active transliteration rules on this instance.
    #[must_use]
    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }

    /// Returns the default ruleset names in upstream precedence order.
    #[must_use]
    pub const fn default_rulesets() -> &'static [&'static str] {
        DEFAULT_RULESETS
    }

    /// Adds a single custom transliteration rule to this instance.
    ///
    /// Updates are transactional: if rebuilding the transliterator fails, the active rule map
    /// remains unchanged.
    ///
    /// PHP equivalent: `Slugify::addRule($character, $replacement)`.
    pub fn add_rule(
        &mut self,
        character: impl Into<String>,
        replacement: impl Into<String>,
    ) -> Result<&mut Self, SlugifyError> {
        let key = character.into();
        if !key.is_empty() {
            let max_rules = self.limits.get_max_rules();
            if !self.rules.contains_key(&key) && self.rules.len() >= max_rules {
                return Err(SlugifyError::RuleLimitExceeded {
                    count: self.rules.len() + 1,
                    limit: max_rules,
                });
            }
            let mut next = self.rules.clone();
            next.insert(key, replacement.into());
            let transliterator = Arc::new(Transliterator::build(&next)?);
            self.rules = next;
            self.transliterator = transliterator;
        }
        Ok(self)
    }

    /// Adds multiple custom transliteration rules to this instance.
    ///
    /// PHP equivalent: `Slugify::addRules(array $rules)`.
    pub fn add_rules<I, K, V>(&mut self, rules: I) -> Result<&mut Self, SlugifyError>
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: Into<String>,
    {
        let mut next = self.rules.clone();
        let max_rules = self.limits.get_max_rules();
        for (k, v) in rules {
            let key = k.into();
            if key.is_empty() {
                continue;
            }
            if !next.contains_key(&key) && next.len() >= max_rules {
                return Err(SlugifyError::RuleLimitExceeded {
                    count: next.len() + 1,
                    limit: max_rules,
                });
            }
            next.insert(key, v.into());
        }
        let transliterator = Arc::new(Transliterator::build(&next)?);
        self.rules = next;
        self.transliterator = transliterator;
        Ok(self)
    }

    /// Activates a named ruleset from the configured [`RuleProvider`], overriding any conflicting
    /// rules currently loaded on this instance.
    ///
    /// PHP equivalent: `Slugify::activateRuleSet(string $ruleSet)`.
    pub fn activate_ruleset(&mut self, ruleset: &str) -> Result<&mut Self, SlugifyError> {
        let loaded = self.provider.get_rules(ruleset)?;
        let mut next = self.rules.clone();
        merge_rules_bounded(&mut next, loaded, self.limits.get_max_rules())?;
        let transliterator = Arc::new(Transliterator::build(&next)?);
        self.rules = next;
        self.transliterator = transliterator;
        Ok(self)
    }

    /// Converts `input` into a slug using this instance's configured options.
    ///
    /// PHP equivalent: `Slugify::slugify(string $string)`.
    pub fn slugify(&self, input: &str) -> Result<String, SlugifyError> {
        self.slugify_with(input, &SlugifyCallOptions::default())
    }

    /// Converts `input` into a slug using `separator` in place of the instance's configured
    /// separator.
    ///
    /// PHP equivalent: `Slugify::slugify(string $string, string $separator)`.
    pub fn slugify_with_separator(&self, input: &str, separator: &str) -> Result<String, SlugifyError> {
        self.slugify_with(input, &SlugifyCallOptions::from(separator))
    }

    /// Converts `input` into a slug with per-call option overrides.
    ///
    /// PHP equivalent: `Slugify::slugify(string $string, array|string|null $options = null)`.
    pub fn slugify_with(&self, input: &str, overrides: &SlugifyCallOptions) -> Result<String, SlugifyError> {
        let max_input = self.limits.get_max_input_bytes();
        if input.len() > max_input {
            return Err(SlugifyError::InputTooLong {
                len: input.len(),
                limit: max_input,
            });
        }

        let separator = overrides
            .get_separator()
            .unwrap_or_else(|| self.options.get_separator());
        let lowercase = overrides
            .get_lowercase()
            .unwrap_or_else(|| self.options.get_lowercase());
        let lowercase_after_regexp = overrides
            .get_lowercase_after_regexp()
            .unwrap_or_else(|| self.options.get_lowercase_after_regexp());
        let trim = overrides.get_trim().unwrap_or_else(|| self.options.get_trim());
        let do_strip_tags = overrides
            .get_strip_tags()
            .unwrap_or_else(|| self.options.get_strip_tags());

        let compiled_regexp = match overrides.get_regexp() {
            Some(pattern) if pattern != self.options.get_regexp() => {
                CompiledRegexp::compile(pattern, &self.limits)?
            }
            _ => Arc::clone(&self.compiled_regexp),
        };

        let effective_ruleset = overrides.get_ruleset().or_else(|| self.options.get_ruleset());
        let transliterator = match effective_ruleset {
            Some(ruleset) => {
                let extra = self.provider.get_rules(ruleset)?;
                let mut merged = self.rules.clone();
                merge_rules_bounded(&mut merged, extra, self.limits.get_max_rules())?;
                Arc::new(Transliterator::build(&merged)?)
            }
            None => Arc::clone(&self.transliterator),
        };

        // 1. Optional HTML/XML/PHP tag stripping.
        let stripped;
        let working = if do_strip_tags {
            stripped = strip_tags(input);
            stripped.as_str()
        } else {
            input
        };

        // 2. Single-pass, leftmost-longest transliteration (PHP `strtr`).
        let mut slug = transliterator.apply(working);

        // 3. Optional lowercase before regexp (default when lowercase=true).
        if lowercase && !lowercase_after_regexp {
            slug = slug.to_lowercase();
        }

        // 4. Regexp replacement with separator.
        slug = compiled_regexp.replace_all(&slug, separator)?;

        // 5. Optional lowercase after regexp.
        if lowercase && lowercase_after_regexp {
            slug = slug.to_lowercase();
        }

        // 6. Optional complete-separator trimming (cocur/slugify v4.8.0 PR #355).
        if trim && !separator.is_empty() {
            slug = trim_complete_separator(&slug, separator);
        }

        Ok(slug)
    }
}

impl Slugifier for Slugify {
    fn slugify(&self, input: &str) -> Result<String, SlugifyError> {
        Self::slugify(self, input)
    }

    fn slugify_with(&self, input: &str, options: &SlugifyCallOptions) -> Result<String, SlugifyError> {
        Self::slugify_with(self, input, options)
    }
}

fn merge_rules_bounded(
    target: &mut RuleMap,
    incoming: RuleMap,
    max_rules: usize,
) -> Result<(), SlugifyError> {
    for (k, v) in incoming {
        if k.is_empty() {
            continue;
        }
        if !target.contains_key(&k) && target.len() >= max_rules {
            return Err(SlugifyError::RuleLimitExceeded {
                count: target.len() + 1,
                limit: max_rules,
            });
        }
        target.insert(k, v);
    }
    Ok(())
}

/// Removes complete leading and trailing occurrences of `separator`.
///
/// Mirrors PHP `preg_replace('~\A(?:' . $sep . ')+|(?:' . $sep . ')+\z~', '', $string)`.
fn trim_complete_separator(mut s: &str, separator: &str) -> String {
    while let Some(rest) = s.strip_prefix(separator) {
        s = rest;
    }
    while let Some(rest) = s.strip_suffix(separator) {
        s = rest;
    }
    s.to_owned()
}
