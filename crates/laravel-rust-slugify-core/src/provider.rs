//! Transliteration rule providers mirroring `Cocur\Slugify\RuleProvider`.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::error::SlugifyError;
use crate::generated::{RULESET_NAMES, ruleset_entries};
use crate::limits::Limits;

/// A deterministic map from source text sequences to their transliterated replacements.
pub type RuleMap = BTreeMap<String, String>;

/// Source of named transliteration rulesets.
///
/// PHP equivalent: `Cocur\Slugify\RuleProvider\RuleProviderInterface`.
pub trait RuleProvider: Send + Sync {
    /// Returns the transliteration rules for `ruleset`.
    ///
    /// PHP equivalent: `RuleProviderInterface::getRules(string $ruleset): array`.
    fn get_rules(&self, ruleset: &str) -> Result<RuleMap, SlugifyError>;
}

/// Built-in provider containing all 41 language rulesets from `cocur/slugify` v4.8.0.
///
/// PHP equivalent: `Cocur\Slugify\RuleProvider\DefaultRuleProvider`.
///
/// ```
/// use laravel_rust_slugify_core::{DefaultRuleProvider, RuleProvider};
///
/// let provider = DefaultRuleProvider::new();
/// assert!(DefaultRuleProvider::contains("german"));
/// let rules = provider.get_rules("german").expect("german ruleset exists");
/// assert_eq!(rules.get("ä").map(String::as_str), Some("ae"));
/// ```
#[derive(Debug, Clone, Copy, Default)]
#[non_exhaustive]
pub struct DefaultRuleProvider;

impl DefaultRuleProvider {
    /// Creates a new [`DefaultRuleProvider`].
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Returns all 41 built-in ruleset names in alphabetical order.
    #[must_use]
    pub const fn available_rulesets() -> &'static [&'static str] {
        RULESET_NAMES
    }

    /// Returns `true` if `ruleset` is one of the built-in rulesets.
    #[must_use]
    pub fn contains(ruleset: &str) -> bool {
        ruleset_entries(ruleset).is_some()
    }
}

impl RuleProvider for DefaultRuleProvider {
    fn get_rules(&self, ruleset: &str) -> Result<RuleMap, SlugifyError> {
        let Some(entries) = ruleset_entries(ruleset) else {
            return Err(SlugifyError::UnknownRuleset {
                ruleset: ruleset.to_owned(),
            });
        };

        let mut map = RuleMap::new();
        for &(from, to) in entries {
            map.insert(from.to_owned(), to.to_owned());
        }
        Ok(map)
    }
}

/// Reads rulesets from `<directory>/<ruleset>.json` files on disk.
///
/// Unlike PHP's `FileRuleProvider`, this provider validates that ruleset names cannot traverse
/// outside the configured directory (rejecting `/`, `\`, `..`, and NUL bytes) and bounds both
/// file size and rule count via [`Limits`]. Because standard file opens follow symlinks inside
/// the configured directory, point `FileRuleProvider` only at a trusted rules directory.
///
/// PHP equivalent: `Cocur\Slugify\RuleProvider\FileRuleProvider`.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct FileRuleProvider {
    directory: PathBuf,
    limits: Limits,
}

impl FileRuleProvider {
    /// Creates a [`FileRuleProvider`] reading JSON files from `directory` with default [`Limits`].
    #[must_use]
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
            limits: Limits::default(),
        }
    }

    /// Creates a [`FileRuleProvider`] reading JSON files from `directory` with custom [`Limits`].
    #[must_use]
    pub fn with_limits(directory: impl Into<PathBuf>, limits: Limits) -> Self {
        Self {
            directory: directory.into(),
            limits,
        }
    }

    /// Returns the base directory searched for `<ruleset>.json` files.
    #[must_use]
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// Returns the active resource [`Limits`].
    #[must_use]
    pub const fn limits(&self) -> &Limits {
        &self.limits
    }
}

fn validate_ruleset_filename(ruleset: &str) -> Result<(), SlugifyError> {
    if ruleset.is_empty()
        || ruleset == "."
        || ruleset == ".."
        || ruleset.contains('/')
        || ruleset.contains('\\')
        || ruleset.contains('\0')
        || ruleset.contains("..")
    {
        return Err(SlugifyError::InvalidRulesetName {
            ruleset: ruleset.to_owned(),
        });
    }
    Ok(())
}

impl RuleProvider for FileRuleProvider {
    fn get_rules(&self, ruleset: &str) -> Result<RuleMap, SlugifyError> {
        validate_ruleset_filename(ruleset)?;

        let path = self.directory.join(format!("{ruleset}.json"));
        let file = File::open(&path).map_err(|source| {
            if source.kind() == std::io::ErrorKind::NotFound {
                SlugifyError::UnknownRuleset {
                    ruleset: ruleset.to_owned(),
                }
            } else {
                SlugifyError::Io {
                    path: path.clone(),
                    source,
                }
            }
        })?;

        let max_bytes = self.limits.get_max_rule_file_bytes();
        let meta = file.metadata().map_err(|source| SlugifyError::Io {
            path: path.clone(),
            source,
        })?;
        if meta.len() > max_bytes {
            return Err(SlugifyError::RuleFileTooLarge {
                path,
                size: meta.len(),
                limit: max_bytes,
            });
        }

        // Bound the actual read in case the file grows between metadata() and read().
        let mut buf = Vec::new();
        let read_cap = max_bytes.saturating_add(1);
        file.take(read_cap)
            .read_to_end(&mut buf)
            .map_err(|source| SlugifyError::Io {
                path: path.clone(),
                source,
            })?;
        if (buf.len() as u64) > max_bytes {
            return Err(SlugifyError::RuleFileTooLarge {
                path,
                size: buf.len() as u64,
                limit: max_bytes,
            });
        }

        let value: serde_json::Value =
            serde_json::from_slice(&buf).map_err(|err| SlugifyError::InvalidRuleFile {
                path: path.clone(),
                reason: err.to_string(),
            })?;

        let Some(object) = value.as_object() else {
            return Err(SlugifyError::InvalidRuleFile {
                path,
                reason: "expected a JSON object mapping strings to strings".to_owned(),
            });
        };

        let max_rules = self.limits.get_max_rules();
        if object.len() > max_rules {
            return Err(SlugifyError::RuleLimitExceeded {
                count: object.len(),
                limit: max_rules,
            });
        }

        let mut map = RuleMap::new();
        for (k, v) in object {
            let Some(replacement) = v.as_str() else {
                return Err(SlugifyError::InvalidRuleFile {
                    path,
                    reason: format!("rule value for key '{k}' must be a JSON string"),
                });
            };
            if k.is_empty() {
                continue;
            }
            map.insert(k.clone(), replacement.to_owned());
        }

        Ok(map)
    }
}

/// In-memory [`RuleProvider`] for custom rulesets and testing without filesystem I/O.
///
/// ```
/// use laravel_rust_slugify_core::{MemoryRuleProvider, RuleProvider};
///
/// let mut provider = MemoryRuleProvider::new();
/// provider.add_ruleset("custom", [("ä", "a"), ("ß", "ss")]);
/// let rules = provider.get_rules("custom").expect("custom ruleset exists");
/// assert_eq!(rules.get("ä").map(String::as_str), Some("a"));
/// ```
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct MemoryRuleProvider {
    rulesets: BTreeMap<String, RuleMap>,
}

impl MemoryRuleProvider {
    /// Creates an empty [`MemoryRuleProvider`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers or replaces a named ruleset.
    pub fn add_ruleset<I, K, V>(&mut self, name: impl Into<String>, rules: I) -> &mut Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: Into<String>,
    {
        let mut map = RuleMap::new();
        for (k, v) in rules {
            let key = k.into();
            if !key.is_empty() {
                map.insert(key, v.into());
            }
        }
        self.rulesets.insert(name.into(), map);
        self
    }
}

impl RuleProvider for MemoryRuleProvider {
    fn get_rules(&self, ruleset: &str) -> Result<RuleMap, SlugifyError> {
        self.rulesets
            .get(ruleset)
            .cloned()
            .ok_or_else(|| SlugifyError::UnknownRuleset {
                ruleset: ruleset.to_owned(),
            })
    }
}
