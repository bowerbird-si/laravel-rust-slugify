//! Behavioural, bounds, provider, and trait tests for `laravel-rust-slugify-core`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::sync::Arc;

use laravel_rust_slugify_core::{
    DefaultRuleProvider, FileRuleProvider, Limits, MemoryRuleProvider, RuleProvider, Slugifier, Slugify,
    SlugifyCallOptions, SlugifyError, SlugifyOptions, UPSTREAM_COMMIT, UPSTREAM_VERSION,
};

#[test]
fn slugify_is_send_and_sync_and_implements_trait() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Slugify>();
    assert_send_sync::<DefaultRuleProvider>();
    assert_send_sync::<FileRuleProvider>();
    assert_send_sync::<MemoryRuleProvider>();

    let boxed: Box<dyn Slugifier> = Box::new(Slugify::new());
    assert_eq!(boxed.slugify("Hello World").unwrap(), "hello-world");
    assert_eq!(
        boxed
            .slugify_with("Hello World", &SlugifyCallOptions::from("_"))
            .unwrap(),
        "hello_world"
    );
}

#[test]
fn upstream_provenance_constants_match_pinned_release() {
    assert_eq!(UPSTREAM_VERSION, "4.8.0");
    assert_eq!(UPSTREAM_COMMIT, "63c4ca114ad5369422c9ca7b1db1cf337f2166e5");
    assert_eq!(DefaultRuleProvider::available_rulesets().len(), 41);
    assert!(DefaultRuleProvider::contains("german"));
    assert!(DefaultRuleProvider::contains("yiddish"));
    assert!(!DefaultRuleProvider::contains("nonexistent"));
}

#[test]
fn enforces_input_length_limit() {
    let limits = Limits::new().max_input_bytes(16);
    let slugify = Slugify::with_options_and_limits(SlugifyOptions::new(), limits).unwrap();
    assert_eq!(slugify.slugify("hello world").unwrap(), "hello-world");

    let err = slugify
        .slugify("this string is definitely longer than 16 bytes")
        .unwrap_err();
    assert!(matches!(err, SlugifyError::InputTooLong { limit: 16, .. }));
}

#[test]
fn enforces_pattern_length_and_regex_size_limits() {
    let limits = Limits::new().max_pattern_bytes(12);
    let err = Slugify::with_options_and_limits(SlugifyOptions::new().regexp("/[^A-Za-z0-9_.-]+/"), limits)
        .unwrap_err();
    assert!(matches!(err, SlugifyError::PatternTooLong { limit: 12, .. }));

    // Tiny compiled regex size limit triggers RegexLimitExceeded.
    let tiny_regex = Limits::new().max_regex_size_bytes(64);
    let err = Slugify::with_options_and_limits(
        SlugifyOptions::new().regexp("/[a-z]{1,200}[0-9]{1,200}/"),
        tiny_regex,
    )
    .unwrap_err();
    assert!(matches!(err, SlugifyError::RegexLimitExceeded { .. }));
}

#[test]
fn enforces_backtrack_limit_on_catastrophic_lookaround_pattern() {
    let limits = Limits::new().max_backtrack_steps(500);
    // Backreference inside nested quantifier forces fancy-regex VM backtracking.
    let slugify =
        Slugify::with_options_and_limits(SlugifyOptions::new().regexp("/(a+)+\\1b/"), limits).unwrap();

    let pathological = format!("{}c", "a".repeat(30));
    let err = slugify.slugify(&pathological).unwrap_err();
    assert!(
        matches!(err, SlugifyError::RegexLimitExceeded { .. }),
        "expected RegexLimitExceeded, got {err:?}"
    );
}

#[test]
fn rejects_invalid_pcre_regexp_patterns() {
    for bad in ["", "no-delimiters", "/unclosed", "/abc/e", "/(/"] {
        let err = Slugify::with_options(SlugifyOptions::new().regexp(bad)).unwrap_err();
        assert!(
            matches!(err, SlugifyError::InvalidRegexp { .. }),
            "pattern {bad:?} should return InvalidRegexp, got {err:?}"
        );
    }
}

#[test]
fn enforces_rule_count_limit() {
    let limits = Limits::new().max_rules(2);
    let mut slugify =
        Slugify::with_options_and_limits(SlugifyOptions::new().rulesets(Vec::<String>::new()), limits)
            .unwrap();
    slugify.add_rule("a", "1").unwrap();
    slugify.add_rule("b", "2").unwrap();
    // Updating existing key stays within limit.
    slugify.add_rule("a", "one").unwrap();
    // Adding a third distinct key fails.
    let err = slugify.add_rule("c", "3").unwrap_err();
    assert!(matches!(err, SlugifyError::RuleLimitExceeded { limit: 2, .. }));
}

#[test]
fn file_rule_provider_rejects_traversal_and_oversized_and_malformed_files() {
    let dir = tempfile::tempdir().unwrap();
    let provider = FileRuleProvider::with_limits(dir.path(), Limits::new().max_rule_file_bytes(64));

    for bad_name in ["", ".", "..", "../secret", "sub/dir", "a\\b", "foo\0bar"] {
        let err = provider.get_rules(bad_name).unwrap_err();
        assert!(
            matches!(err, SlugifyError::InvalidRulesetName { .. }),
            "expected InvalidRulesetName for {bad_name:?}, got {err:?}"
        );
    }

    let missing = provider.get_rules("missing").unwrap_err();
    assert!(matches!(missing, SlugifyError::UnknownRuleset { .. }));

    // Oversized rule file.
    let big_path = dir.path().join("big.json");
    fs::write(&big_path, format!("{{\"a\":\"{}\"}}", "x".repeat(100))).unwrap();
    let err = provider.get_rules("big").unwrap_err();
    assert!(matches!(err, SlugifyError::RuleFileTooLarge { limit: 64, .. }));

    // Non-object JSON.
    let arr_path = dir.path().join("arr.json");
    fs::write(&arr_path, "[\"not-an-object\"]").unwrap();
    let err = provider.get_rules("arr").unwrap_err();
    assert!(matches!(err, SlugifyError::InvalidRuleFile { .. }));

    // Non-string value.
    let num_path = dir.path().join("num.json");
    fs::write(&num_path, "{\"a\": 123}").unwrap();
    let err = provider.get_rules("num").unwrap_err();
    assert!(matches!(err, SlugifyError::InvalidRuleFile { .. }));
}

#[test]
fn memory_rule_provider_works_with_slugify() {
    let mut mem = MemoryRuleProvider::new();
    mem.add_ruleset("custom", [("★", "star"), ("♥", "heart")]);

    let slugify = Slugify::with_provider(SlugifyOptions::new().rulesets(["custom"]), Arc::new(mem)).unwrap();

    assert_eq!(slugify.slugify("★ & ♥").unwrap(), "star-heart");
}
