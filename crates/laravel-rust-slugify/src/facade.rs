//! Laravel facade mirroring `Cocur\Slugify\Bridge\Laravel\SlugifyFacade`.

use std::sync::{Arc, LazyLock};

use laravel::container::{Container, Inject};
use laravel_rust_slugify_core::{Slugify, SlugifyCallOptions, SlugifyError};

use crate::SlugifyServiceProvider;

static DEFAULT_SLUGIFY: LazyLock<Slugify> = LazyLock::new(Slugify::new);

/// Static facade and container helper mirroring `Cocur\Slugify\Bridge\Laravel\SlugifyFacade`.
///
/// Static methods (`slugify`, `slugify_with_separator`, `slugify_with`) use default `cocur/slugify`
/// v4.8.0 options. To use application-configured [`crate::SlugifyConfig`] settings registered by
/// [`SlugifyServiceProvider`], resolve the singleton with [`SlugifyFacade::resolve`] or call
/// [`SlugifyFacade::slugify_in`].
///
/// ```
/// use laravel_rust_slugify::SlugifyFacade;
///
/// assert_eq!(SlugifyFacade::slugify("Welcome to the Homepage!").unwrap(), "welcome-to-the-homepage");
/// assert_eq!(SlugifyFacade::slugify_with_separator("Hällo Wörld", "_").unwrap(), "haello_woerld");
/// ```
pub struct SlugifyFacade;

impl SlugifyFacade {
    /// Returns the facade accessor name (`"slugify"`).
    ///
    /// PHP equivalent: `SlugifyFacade::getFacadeAccessor()`.
    #[must_use]
    pub const fn accessor() -> &'static str {
        SlugifyServiceProvider::SERVICE_NAME
    }

    /// Converts `input` into a slug using the default `cocur/slugify` configuration.
    ///
    /// PHP equivalent: `Slugify::slugify($string)`.
    pub fn slugify(input: &str) -> Result<String, SlugifyError> {
        DEFAULT_SLUGIFY.slugify(input)
    }

    /// Converts `input` into a slug using a custom separator.
    ///
    /// PHP equivalent: `Slugify::slugify($string, $separator)`.
    pub fn slugify_with_separator(input: &str, separator: &str) -> Result<String, SlugifyError> {
        DEFAULT_SLUGIFY.slugify_with_separator(input, separator)
    }

    /// Converts `input` into a slug with per-call option overrides.
    ///
    /// PHP equivalent: `Slugify::slugify($string, $options)`.
    pub fn slugify_with(input: &str, options: &SlugifyCallOptions) -> Result<String, SlugifyError> {
        DEFAULT_SLUGIFY.slugify_with(input, options)
    }

    /// Resolves the [`Slugify`] singleton from the current Laravel request or `Application::scope`.
    pub async fn current() -> laravel::Result<Inject<Slugify>> {
        laravel::resolve::<Slugify>().await
    }

    /// Resolves the current application's [`Slugify`] singleton and slugifies `input`.
    pub async fn slugify_current(input: &str) -> laravel::Result<String> {
        let slugify = Self::current().await?;
        slugify
            .slugify(input)
            .map_err(|error| laravel::abort_with(500, error.to_string()))
    }

    /// Resolves the current application's [`Slugify`] singleton and slugifies `input` with
    /// per-call options.
    pub async fn slugify_with_current(input: &str, options: &SlugifyCallOptions) -> laravel::Result<String> {
        let slugify = Self::current().await?;
        slugify
            .slugify_with(input, options)
            .map_err(|error| laravel::abort_with(500, error.to_string()))
    }

    /// Resolves the [`Slugify`] singleton registered by [`SlugifyServiceProvider`].
    ///
    /// ```
    /// use laravel::container::{Container, Inject};
    /// use laravel_rust_slugify::SlugifyFacade;
    ///
    /// async fn make_slug(app: &Container, title: &str) -> laravel::Result<String> {
    ///     let slugify = SlugifyFacade::resolve(app).await?;
    ///     slugify.slugify(title).map_err(|err| laravel::abort_with(500, err.to_string()))
    /// }
    /// ```
    pub async fn resolve(app: &Container) -> laravel::Result<Arc<Slugify>> {
        app.resolve::<Slugify>().await
    }

    /// Resolves the container's [`Slugify`] singleton and slugifies `input`.
    pub async fn slugify_in(app: &Container, input: &str) -> laravel::Result<String> {
        let slugify = Self::resolve(app).await?;
        slugify
            .slugify(input)
            .map_err(|error| laravel::abort_with(500, error.to_string()))
    }

    /// Resolves the container's [`Slugify`] singleton and slugifies `input` with per-call options.
    pub async fn slugify_with_in(
        app: &Container,
        input: &str,
        options: &SlugifyCallOptions,
    ) -> laravel::Result<String> {
        let slugify = Self::resolve(app).await?;
        slugify
            .slugify_with(input, options)
            .map_err(|error| laravel::abort_with(500, error.to_string()))
    }
}
