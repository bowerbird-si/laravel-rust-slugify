//! Quick start: the README shows this program, and CI builds and runs it.

use laravel::Application;
use laravel_rust_slugify::{Slugify, SlugifyCallOptions, SlugifyError, SlugifyServiceProvider};

fn main() -> Result<(), SlugifyError> {
    let slugify = Slugify::new();
    println!("{}", slugify.slugify("Hello World!")?);
    println!("{}", slugify.slugify("Übergrößenträger")?);
    println!(
        "{}",
        slugify.slugify_with("für", &SlugifyCallOptions::new().ruleset("turkish"))?
    );

    let _builder = Application::configure().with_providers(|providers| {
        providers.add(SlugifyServiceProvider::new());
    });

    Ok(())
}
