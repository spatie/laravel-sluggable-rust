use crate::{Config, Error, Generation, generator::Rules};
use laravel::{
    db::{self, Builder, IntoExpr, Json, col},
    model::{Changes, Column, Draft, Model},
};
use std::{collections::BTreeMap, fmt, sync::Arc};

/// Read pending values on creation and current model values on update.
#[derive(Debug)]
pub enum SlugContext<'a, M> {
    /// A model has not yet been inserted; database defaults and generated keys are absent.
    Creating(&'a Draft<M>),
    /// The model already contains the pending update's values.
    Updating(&'a M),
}

impl<M> SlugContext<'_, M> {
    /// Read a typed column from either stage of the model lifecycle.
    pub fn get<T: 'static>(&self, column: Column<M, T>) -> Option<&T> {
        match self {
            Self::Creating(draft) => draft.get(column),
            Self::Updating(model) => Some(column.get(model)),
        }
    }
}

/// A text or JSON column that can supply slug source text.
pub trait SlugSource: Send + Sync + 'static {
    /// Read the source for the requested locale, if any.
    fn slug_source(&self, locale: Option<&str>) -> String;
}

impl SlugSource for String {
    fn slug_source(&self, _: Option<&str>) -> String {
        self.clone()
    }
}

impl<T: SlugSource> SlugSource for Option<T> {
    fn slug_source(&self, locale: Option<&str>) -> String {
        self.as_ref()
            .map(|value| value.slug_source(locale))
            .unwrap_or_default()
    }
}

impl SlugSource for Json<BTreeMap<String, String>> {
    fn slug_source(&self, locale: Option<&str>) -> String {
        locale
            .and_then(|locale| self.0.get(locale))
            .cloned()
            .unwrap_or_default()
    }
}

/// Destination values supported by model hooks. Implement for a custom column type.
pub trait SlugValue: SlugSource + Clone + Default + IntoExpr {
    /// Whether generation needs a locale for this column type.
    const TRANSLATED: bool = false;
    /// Inspect a stored slug without conflating NULL and an empty string.
    fn slug(&self, locale: Option<&str>) -> Option<&str>;
    /// Replace one slug, preserving any other locales.
    fn set_slug(&mut self, locale: Option<&str>, slug: String);
}

impl SlugValue for String {
    fn slug(&self, _: Option<&str>) -> Option<&str> {
        Some(self)
    }
    fn set_slug(&mut self, _: Option<&str>, slug: String) {
        *self = slug;
    }
}

impl SlugValue for Option<String> {
    fn slug(&self, _: Option<&str>) -> Option<&str> {
        self.as_deref()
    }
    fn set_slug(&mut self, _: Option<&str>, slug: String) {
        *self = Some(slug);
    }
}

impl SlugValue for Json<BTreeMap<String, String>> {
    const TRANSLATED: bool = true;
    fn slug(&self, locale: Option<&str>) -> Option<&str> {
        locale.and_then(|locale| self.0.get(locale).map(String::as_str))
    }
    fn set_slug(&mut self, locale: Option<&str>, slug: String) {
        if let Some(locale) = locale {
            self.0.insert(locale.into(), slug);
        }
    }
}

type Source<M> = dyn Fn(&SlugContext<'_, M>, Option<&str>) -> laravel::Result<String> + Send + Sync;
type Scope<M> = dyn Fn(Builder, &SlugContext<'_, M>) -> Builder + Send + Sync;
type Skip<M> = dyn Fn(&SlugContext<'_, M>) -> bool + Send + Sync;

/// Per-model slug configuration, with typed columns and replaceable callbacks.
#[must_use]
pub struct SlugOptions<M, T = Option<String>> {
    destination: Column<M, T>,
    sources: Vec<Arc<Source<M>>>,
    skip: Option<Arc<Skip<M>>>,
    scope: Option<Arc<Scope<M>>>,
    maximum_length: usize,
    on_create: bool,
    on_update: bool,
    prevent_overwrite: bool,
    locales: Vec<String>,
    rules: Rules,
    self_healing_separator: String,
}

impl<M, T> fmt::Debug for SlugOptions<M, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SlugOptions")
            .field("destination", &self.destination)
            .field("maximum_length", &self.maximum_length)
            .field("locales", &self.locales)
            .field("rules", &self.rules)
            .finish_non_exhaustive()
    }
}

impl<M: Model, T: SlugValue> SlugOptions<M, T> {
    /// Choose the destination column for creates and updates.
    pub fn create(destination: Column<M, T>) -> Self {
        Self {
            destination,
            sources: vec![],
            skip: None,
            scope: None,
            maximum_length: 250,
            on_create: true,
            on_update: true,
            prevent_overwrite: false,
            locales: vec![],
            rules: Rules::default(),
            self_healing_separator: "-".into(),
        }
    }

    /// Read a typed source column. Calling again combines sources in order.
    pub fn generate_slugs_from<S: SlugSource>(mut self, column: Column<M, S>) -> Self {
        self.sources.push(Arc::new(move |context, locale| {
            Ok(context
                .get(column)
                .map(|value| value.slug_source(locale))
                .unwrap_or_default())
        }));
        self
    }

    /// Replace source columns with a callback, receiving pending values and the locale.
    pub fn generate_slugs_using(
        mut self,
        source: impl Fn(&SlugContext<'_, M>, Option<&str>) -> laravel::Result<String>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.sources = vec![Arc::new(source)];
        self
    }

    /// Allow duplicate slugs without running uniqueness queries.
    pub fn allow_duplicate_slugs(mut self) -> Self {
        self.rules.unique = false;
        self
    }
    /// Truncate source text by Unicode characters before slugification. Suffixes can exceed this.
    pub fn slugs_should_be_no_longer_than(mut self, length: usize) -> Self {
        self.maximum_length = length;
        self
    }
    /// Leave the slug untouched when the callback returns true.
    pub fn skip_generate_when(
        mut self,
        skip: impl Fn(&SlugContext<'_, M>) -> bool + Send + Sync + 'static,
    ) -> Self {
        self.skip = Some(Arc::new(skip));
        self
    }
    /// Do not generate slugs during inserts.
    pub fn do_not_generate_slugs_on_create(mut self) -> Self {
        self.on_create = false;
        self
    }
    /// Do not regenerate slugs during updates.
    pub fn do_not_generate_slugs_on_update(mut self) -> Self {
        self.on_update = false;
        self
    }
    /// Preserve non-NULL destinations, including an explicitly stored empty string.
    pub fn prevent_overwrite(mut self) -> Self {
        self.prevent_overwrite = true;
        self
    }
    /// Choose the separator used for source joins, words, and uniqueness suffixes.
    pub fn using_separator(mut self, separator: impl Into<String>) -> Self {
        self.rules.separator = separator.into();
        self
    }
    /// Choose transliteration language, with portable-ascii's language-specific maps.
    pub fn using_language(mut self, language: impl Into<String>) -> Self {
        self.rules.language = language.into();
        self
    }
    /// Replace transliteration without replacing collision handling.
    pub fn using_transliterator(
        mut self,
        callback: impl Fn(&str, &str) -> laravel::Result<String> + Send + Sync + 'static,
    ) -> Self {
        self.rules.transliterate = Some(Arc::new(callback));
        self
    }
    /// Scope uniqueness, for example to the pending model's tenant.
    pub fn extra_scope(
        mut self,
        scope: impl Fn(Builder, &SlugContext<'_, M>) -> Builder + Send + Sync + 'static,
    ) -> Self {
        self.scope = Some(Arc::new(scope));
        self
    }
    /// Start numeric suffixes at this value, clamped to at least one.
    pub fn start_slug_suffix_from(mut self, start: u64) -> Self {
        self.rules.start_suffix = start.max(1);
        self
    }
    /// Always append a suffix, even for the first occurrence.
    pub fn use_suffix_on_first_occurrence(mut self) -> Self {
        self.rules.suffix_first = true;
        self
    }
    /// Replace suffixes; the first collision has iteration zero.
    pub fn using_suffix_generator(
        mut self,
        suffix: impl Fn(&str, usize) -> String + Send + Sync + 'static,
    ) -> Self {
        self.rules.suffix = Some(Arc::new(suffix));
        self
    }
    /// Bound collision attempts, including a custom callback that repeatedly returns the same suffix.
    pub fn maximum_suffix_attempts(mut self, attempts: usize) -> Self {
        self.rules.max_attempts = attempts;
        self
    }
    /// Generate the listed locales into a JSON destination, preserving other locales.
    pub fn with_locales(mut self, locales: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.locales = locales.into_iter().map(Into::into).collect();
        self
    }
    /// Choose the self-healing route-key separator. Use `--` for UUID keys.
    pub fn self_healing(mut self, separator: impl Into<String>) -> Self {
        self.self_healing_separator = separator.into();
        self
    }

    /// Generate and assign a slug in Laravel's creating hook.
    pub async fn on_create(&self, draft: &mut Draft<M>) -> laravel::Result<()> {
        if !self.on_create {
            return Ok(());
        }
        let current = draft.get(self.destination).cloned();
        if let Some(value) = self
            .generate(&SlugContext::Creating(draft), current.as_ref(), None, false)
            .await?
        {
            draft.set(self.destination, value);
        }
        Ok(())
    }

    /// Generate and assign a slug in Laravel's updating hook.
    pub async fn on_update(&self, model: &mut M, changes: &Changes<M>) -> laravel::Result<()> {
        if !self.on_update {
            return Ok(());
        }
        let current = self.destination.get(model);
        let original = changes
            .has(self.destination)
            .then(|| changes.old(self.destination));
        if let Some(value) = self
            .generate(
                &SlugContext::Updating(model),
                Some(current),
                original,
                false,
            )
            .await?
        {
            *self.destination.__get_mut(model) = value;
        }
        Ok(())
    }

    /// Force regeneration, bypassing lifecycle skip and overwrite settings.
    /// Persist the new value with a normal model update afterwards.
    pub async fn generate_slug(&self, model: &mut M) -> laravel::Result<()> {
        if let Some(value) = self
            .generate(
                &SlugContext::Updating(model),
                Some(self.destination.get(model)),
                None,
                true,
            )
            .await?
        {
            *self.destination.__get_mut(model) = value;
        }
        Ok(())
    }

    async fn generate(
        &self,
        context: &SlugContext<'_, M>,
        current: Option<&T>,
        original: Option<&T>,
        force: bool,
    ) -> laravel::Result<Option<T>> {
        if !force && self.skip.as_ref().is_some_and(|skip| skip(context)) {
            return Ok(None);
        }
        if self.sources.is_empty() {
            return Err(Error::MissingSource.into());
        }
        if self.maximum_length == 0 {
            return Err(Error::InvalidMaximumLength.into());
        }
        if self.rules.separator.is_empty() {
            return Err(Error::EmptySeparator.into());
        }
        if T::TRANSLATED && self.locales.is_empty() {
            return Err(Error::MissingLocale.into());
        }
        let locales = if T::TRANSLATED {
            self.locales
                .iter()
                .map(|locale| Some(locale.as_str()))
                .collect::<Vec<_>>()
        } else {
            vec![None]
        };
        let mut value = current.cloned().unwrap_or_default();
        let config = laravel::config::config();
        let generator = &config.section::<Config>().generator;
        let mut generated = false;
        for locale in locales {
            let existing = current.and_then(|value| value.slug(locale));
            if !force && self.prevent_overwrite && existing.is_some() {
                continue;
            }
            let mut parts = Vec::new();
            for source in &self.sources {
                parts.push(source(context, locale)?);
            }
            let source = parts
                .join(&self.rules.separator)
                .chars()
                .take(self.maximum_length)
                .collect();
            let changed = match context {
                SlugContext::Creating(_) => true,
                SlugContext::Updating(_) => {
                    original.is_some_and(|old| old.slug(locale) != existing)
                }
            };
            let custom_slug = existing
                .filter(|slug| !slug.is_empty() && changed)
                .map(str::to_owned);
            let mut query = db::table(M::META.table);
            if let Some(connection) = M::META.connection {
                query = query.connection(connection);
            }
            if let SlugContext::Updating(model) = context {
                if let Some(connection) = model.__connection().name() {
                    query = query.connection(connection);
                }
                query = query.filter(!M::META.key.eq(M::META.key.get(model).clone()));
            }
            if let Some(scope) = &self.scope {
                query = scope(query, context);
            }
            let column = match locale {
                Some(locale) => format!("{}->{locale}", self.destination.name()),
                None => self.destination.name().into(),
            };
            let slug = generator
                .generate(Generation {
                    source,
                    custom_slug,
                    query,
                    column,
                    rules: self.rules.clone(),
                })
                .await?;
            value.set_slug(locale, slug);
            generated = true;
        }
        Ok(generated.then_some(value))
    }

    /// Find a model by its configured slug column, returning `None` when absent.
    /// Translated columns use the first configured locale without a fallback.
    /// Use `find_by_slug_query` to constrain the query or select other locales.
    pub async fn find_by_slug(&self, slug: &str) -> laravel::Result<Option<M>> {
        if T::TRANSLATED && self.locales.is_empty() {
            return Err(Error::MissingLocale.into());
        }
        let locale = T::TRANSLATED.then(|| self.locales[0].as_str());
        self.find_by_slug_query(laravel::model::__query::<M>(), slug, locale, None)
            .first()
            .await
    }

    /// Return a query for finding a model by this slug, optionally scoped by the caller.
    pub fn find_by_slug_query(
        &self,
        query: Builder<M>,
        slug: &str,
        locale: Option<&str>,
        fallback: Option<&str>,
    ) -> Builder<M> {
        let column = |locale: Option<&str>| match locale {
            Some(locale) => format!("{}->{locale}", self.destination.name()),
            None => self.destination.name().into(),
        };
        let condition = col(column(locale)).eq(slug.to_owned());
        match fallback {
            Some(fallback) => {
                query.filter(condition | col(column(Some(fallback))).eq(slug.to_owned()))
            }
            None => query.filter(condition),
        }
    }

    /// Build a route key using replaceable actions without changing a model's locale.
    pub fn route_key(&self, model: &M, locale: Option<&str>) -> laravel::Result<String> {
        if self.self_healing_separator.is_empty() {
            return Err(Error::EmptySeparator.into());
        }
        let config = laravel::config::config();
        Ok(config.section::<Config>().route_keys.build(
            self.destination.get(model).slug(locale).unwrap_or_default(),
            &M::META.key.get(model).to_string(),
            &self.self_healing_separator,
        ))
    }

    /// Resolve a self-healing key within the supplied model or relationship query.
    /// A stale key returns a typed error handled by the package provider.
    pub async fn resolve_route_binding(
        &self,
        query: Builder<M>,
        value: &str,
        locale: Option<&str>,
    ) -> laravel::Result<Option<M>>
    where
        M::Key: std::str::FromStr,
    {
        if self.self_healing_separator.is_empty() {
            return Err(Error::EmptySeparator.into());
        }
        let config = laravel::config::config();
        let keys = &config.section::<Config>().route_keys;
        let Some(identifier) = keys.identifier(value, &self.self_healing_separator) else {
            return Ok(None);
        };
        let Ok(identifier) = identifier.parse::<M::Key>() else {
            return Ok(None);
        };
        let Some(model) = query.filter(M::META.key.eq(identifier)).first().await? else {
            return Ok(None);
        };
        let canonical = self.route_key(&model, locale)?;
        if canonical != value {
            return Err(crate::StaleSelfHealingUrl {
                stale: value.into(),
                canonical,
            }
            .into());
        }
        Ok(Some(model))
    }
}
