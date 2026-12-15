//! Integration tests for `SlugifyConfig`, `SlugifyServiceProvider`, and `SlugifyFacade`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use laravel::{Application, config::Env};
use laravel_rust_slugify::{
    ConfigError, Limits, SlugifyConfig, SlugifyError, SlugifyFacade, SlugifyServiceProvider,
};

#[tokio::test]
async fn provider_applies_custom_config_section() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(SlugifyServiceProvider::new());
        })
        .with_config(|config, _env| {
            let section = config.section_mut::<SlugifyConfig>();
            section
                .set_separator("_")
                .set_rulesets(["default", "turkish"])
                .set_strip_tags(true);
        })
        .create();
    app.boot().await.expect("boot with custom config");

    let slug = app
        .scope(|| async { SlugifyFacade::slugify_current("<p>Für dich</p>").await })
        .await
        .expect("slugify_current");
    assert_eq!(slug, "fur_dich");
}

#[tokio::test]
async fn provider_boot_rejects_invalid_config() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(SlugifyServiceProvider::new());
        })
        .with_config(|config, _env| {
            config
                .section_mut::<SlugifyConfig>()
                .set_rulesets(["not-a-real-ruleset"]);
        })
        .create();

    let err = app.boot().await.expect_err("boot must reject unknown ruleset");
    assert!(err.to_string().contains("not-a-real-ruleset"));
}

#[test]
fn config_parses_slugify_env_vars_and_validates_bounds() {
    let env = Env::from_iter([
        ("SLUGIFY_SEPARATOR", "_"),
        ("SLUGIFY_REGEXP", "/[^a-z0-9.]+/"),
        ("SLUGIFY_LOWERCASE", "false"),
        ("SLUGIFY_LOWERCASE_AFTER_REGEXP", "true"),
        ("SLUGIFY_TRIM", "false"),
        ("SLUGIFY_STRIP_TAGS", "true"),
        ("SLUGIFY_RULESETS", "default, turkish"),
        ("SLUGIFY_MAX_INPUT_BYTES", "2048"),
        ("SLUGIFY_MAX_RULES", "1000"),
    ]);

    let config = SlugifyConfig::from_env(&env);
    config.validate().expect("valid env config");
    assert_eq!(config.options().get_separator(), "_");
    assert_eq!(config.options().get_regexp(), "/[^a-z0-9.]+/");
    assert!(!config.options().get_lowercase());
    assert!(config.options().get_lowercase_after_regexp());
    assert!(!config.options().get_trim());
    assert!(config.options().get_strip_tags());
    assert_eq!(config.options().get_rulesets(), &["default", "turkish"]);
    assert_eq!(config.limits().get_max_input_bytes(), 2048);
    assert_eq!(config.limits().get_max_rules(), 1000);

    let slugify = config.build_slugify().expect("build from env");
    assert_eq!(
        slugify.slugify("<p>für file.tar.gz </p>").expect("slugify"),
        "fur_file.tar.gz_"
    );
}

#[test]
fn config_rejects_invalid_bool_zero_limit_and_invalid_regexp() {
    let bad_bool_env = Env::from_iter([("SLUGIFY_LOWERCASE", "maybe")]);
    let bad_bool = SlugifyConfig::from_env(&bad_bool_env);
    assert!(matches!(
        bad_bool.validate(),
        Err(ConfigError::InvalidBool {
            key: "SLUGIFY_LOWERCASE",
            ..
        })
    ));

    let mut zero_limit = SlugifyConfig::default();
    zero_limit.set_limits(Limits::new().max_input_bytes(0));
    assert!(matches!(
        zero_limit.validate(),
        Err(ConfigError::InvalidLimit {
            key: "SLUGIFY_MAX_INPUT_BYTES"
        })
    ));

    let mut bad_re = SlugifyConfig::default();
    bad_re.set_regexp("missing-delimiters");
    assert!(matches!(
        bad_re.validate(),
        Err(ConfigError::InvalidOptions(SlugifyError::InvalidRegexp { .. }))
    ));
}
