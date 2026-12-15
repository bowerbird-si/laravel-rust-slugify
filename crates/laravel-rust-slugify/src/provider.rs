//! Laravel service provider mirroring `Cocur\Slugify\Bridge\Laravel\SlugifyServiceProvider`.

use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;
use laravel_rust_slugify_core::Slugify;

use crate::SlugifyConfig;

/// Registers [`SlugifyConfig`] and a [`Slugify`] singleton in the Laravel for Rust container.
///
/// PHP equivalent: `Cocur\Slugify\Bridge\Laravel\SlugifyServiceProvider`.
///
/// ```
/// use laravel::Application;
/// use laravel_rust_slugify::SlugifyServiceProvider;
///
/// let _builder = Application::configure().with_providers(|providers| {
///     providers.add(SlugifyServiceProvider::new());
/// });
/// ```
#[derive(Debug, Clone, Copy, Default)]
#[non_exhaustive]
pub struct SlugifyServiceProvider;

impl SlugifyServiceProvider {
    /// Service name registered by PHP's `SlugifyServiceProvider` (`"slugify"`).
    pub const SERVICE_NAME: &'static str = "slugify";

    /// Creates a new [`SlugifyServiceProvider`].
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Returns the service names provided by this provider (`&["slugify"]`).
    ///
    /// PHP equivalent: `SlugifyServiceProvider::provides()`.
    #[must_use]
    pub const fn provides(&self) -> &'static [&'static str] {
        &[Self::SERVICE_NAME]
    }
}

impl ServiceProvider for SlugifyServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(|app: Container| async move {
            app.config()
                .section::<SlugifyConfig>()
                .build_slugify()
                .map_err(|error| laravel::abort_with(500, error.to_string()))
        });
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        app.config()
            .section::<SlugifyConfig>()
            .validate()
            .map_err(|error| laravel::abort_with(500, error.to_string()))?;
        app.resolve::<Slugify>().await?;
        Ok(())
    }
}
