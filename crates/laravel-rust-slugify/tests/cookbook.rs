//! Compiled and asserted tests backing the recipes in `docs/cookbook.md` and `docs/home.toml`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::sync::Arc;

use laravel::{Application, testing::MakesHttpRequests};
use laravel_rust_slugify::{
    FileRuleProvider, Limits, Slugify, SlugifyCallOptions, SlugifyConfig, SlugifyError, SlugifyFacade,
    SlugifyOptions, SlugifyServiceProvider,
};

#[tokio::test]
async fn recipe_multilingual_blog_routes() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(SlugifyServiceProvider::new());
        })
        .with_config(|config, _env| {
            config.section_mut::<SlugifyConfig>().set_strip_tags(true);
        })
        .with_routing(|routing, _| {
            routing.routes(|router| {
                router.get("/slug-de", || async {
                    SlugifyFacade::slugify_current("<h1>Übergrößenträger &amp; Café</h1>").await
                });
                router.get("/slug-tr", || async {
                    SlugifyFacade::slugify_with_current(
                        "<h1>İstanbul için güneş</h1>",
                        &SlugifyCallOptions::new().ruleset("turkish"),
                    )
                    .await
                });
            });
        })
        .create();

    assert_eq!(
        app.get("/slug-de").await.assert_ok().text(),
        "uebergroessentraeger-amp-cafe"
    );
    assert_eq!(
        app.get("/slug-tr").await.assert_ok().text(),
        "istanbul-icin-gunes"
    );
}

#[test]
fn recipe_safe_filename_preserves_dots() -> Result<(), SlugifyError> {
    let slugify = Slugify::with_options(SlugifyOptions::new().regexp("/([^a-z0-9.]|-)+/"))?;
    assert_eq!(slugify.slugify("File Name.tar.gz")?, "file-name.tar.gz");
    Ok(())
}

#[test]
fn recipe_camel_to_snake_with_lowercase_after_regexp() -> Result<(), SlugifyError> {
    let slugify = Slugify::new();
    let opts = SlugifyCallOptions::new()
        .regexp("/(?<=[[:^upper:]])(?=[[:upper:]])/")
        .lowercase(true)
        .lowercase_after_regexp(true)
        .separator("_");
    assert_eq!(slugify.slugify_with("FooBarBaz", &opts)?, "foo_bar_baz");
    Ok(())
}

#[test]
fn recipe_file_rule_provider_brand_rules() -> Result<(), SlugifyError> {
    let dir = tempfile::tempdir().expect("tempdir");
    fs::write(dir.path().join("brand.json"), r#"{"&": " and ", "™": " tm "}"#).expect("write brand.json");

    let provider = Arc::new(FileRuleProvider::with_limits(
        dir.path(),
        Limits::new().max_rule_file_bytes(65_536),
    ));
    let slugify = Slugify::with_provider(SlugifyOptions::new().rulesets(["brand"]), provider)?;
    assert_eq!(slugify.slugify("A & B™")?, "a-and-b-tm");
    Ok(())
}

#[test]
fn migration_before_and_after_matches() -> Result<(), SlugifyError> {
    let mut slugify = Slugify::with_options(
        SlugifyOptions::new()
            .separator("_")
            .rulesets(["default", "turkish"]),
    )?;
    slugify.add_rule("+", " plus ")?;

    assert_eq!(slugify.slugify("Für + Dich")?, "fur_plus_dich");
    assert_eq!(
        slugify.slugify_with(
            "Für + Dich",
            &SlugifyCallOptions::new().ruleset("german").separator("-"),
        )?,
        "fuer-plus-dich"
    );
    Ok(())
}
