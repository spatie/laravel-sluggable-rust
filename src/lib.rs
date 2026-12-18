#![doc = include_str!(concat!(env!("OUT_DIR"), "/README.md"))]

mod generator;
mod language_maps;
mod options;
mod routing;

pub use generator::{
    GenerateSlug, Generation, Rules, SlugGenerator, SuffixGenerator, Transliterator,
};
pub use options::{SlugContext, SlugOptions, SlugSource, SlugValue};
pub use routing::{RouteKeys, SelfHealingRouteKeys, StaleSelfHealingUrl};

use spatie_package_tools::Package;
use std::{fmt::Debug, sync::Arc};

/// Failures callers can inspect when configuring or generating slugs.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// No source column or callback was configured.
    #[error("Configure at least one slug source")]
    MissingSource,
    /// Maximum source length must be positive.
    #[error("The maximum slug source length must be positive")]
    InvalidMaximumLength,
    /// Separators cannot be empty.
    #[error("The slug separator cannot be empty")]
    EmptySeparator,
    /// A custom suffix generator exhausted the configured attempt budget.
    #[error("Could not generate a unique slug within {0} attempts")]
    ExhaustedSuffixes(usize),
    /// A locale must be supplied when generating translated slugs.
    #[error("Configure at least one locale for a translated slug column")]
    MissingLocale,
}

/// Replaceable actions. Application configuration takes precedence over defaults.
#[derive(Clone, Debug)]
pub struct Config {
    /// Replace the complete slug generation action.
    pub generator: Arc<dyn SlugGenerator>,
    /// Replace both route-key construction and parsing together.
    pub route_keys: Arc<dyn RouteKeys>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            generator: Arc::new(GenerateSlug),
            route_keys: Arc::new(SelfHealingRouteKeys),
        }
    }
}

/// Register the package's replaceable actions through Laravel package-tools.
pub fn service_provider() -> Package<Config> {
    Package::<Config>::new("sluggable")
        .config_defaults(Config::default())
        .register(|app| {
            app.errors().dont_report::<StaleSelfHealingUrl>();
            app.errors()
                .render(|error: &StaleSelfHealingUrl, request, _| error.redirect(request));
        })
}

/// Connect model options to Laravel's native create and update hooks.
///
/// Also adds `Model::find_by_slug`. The expression returns a fresh `SlugOptions`
/// for the model. Implement `Hooks` and a lookup method directly instead when
/// the model needs custom lifecycle or lookup behavior.
#[macro_export]
macro_rules! slug_hooks {
    ($model:ty, $options:expr) => {
        impl $model {
            /// Find a model by its configured slug, or the first configured locale.
            pub async fn find_by_slug(slug: &str) -> ::laravel::Result<Option<Self>> {
                ($options).find_by_slug(slug).await
            }
        }

        impl ::laravel::model::Hooks for $model {
            async fn creating(draft: &mut ::laravel::model::Draft<Self>) -> ::laravel::Result<()> {
                ($options).on_create(draft).await
            }

            async fn updating(
                &mut self,
                changes: &::laravel::model::Changes<Self>,
            ) -> ::laravel::Result<()> {
                ($options).on_update(self, changes).await
            }
        }
    };
}

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
