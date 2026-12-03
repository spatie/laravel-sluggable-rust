use crate::Error;
use laravel::{
    db::{Builder, col},
    str::Str,
};
use std::{fmt::Debug, future::Future, pin::Pin, sync::Arc};

/// A complete, scoped generation request passed to replaceable actions.
#[derive(Clone, Debug)]
pub struct Generation {
    /// Source text, already truncated to the configured Unicode character limit.
    pub source: String,
    /// An explicitly supplied nonempty slug, kept verbatim before uniqueness.
    pub custom_slug: Option<String>,
    /// Query on the correct connection, with scope and current-row exclusion applied.
    pub query: Builder,
    /// Destination column, including a JSON path for a translated slug.
    pub column: String,
    /// Generation options shared by ordinary and translated slugs.
    pub rules: Rules,
}

/// Options for the default generation action.
#[derive(Clone)]
pub struct Rules {
    /// Resolve collisions when true.
    pub unique: bool,
    /// Word and suffix separator.
    pub separator: String,
    /// Source language or locale.
    pub language: String,
    /// First numeric collision suffix.
    pub start_suffix: u64,
    /// Append a suffix to the first occurrence too.
    pub suffix_first: bool,
    /// Maximum collision attempts before returning an error.
    pub max_attempts: usize,
    /// Custom suffix callback, receiving base slug and zero-based iteration.
    pub suffix: Option<Arc<SuffixGenerator>>,
    /// Custom transliteration callback, receiving source and language.
    pub transliterate: Option<Arc<Transliterator>>,
}

/// A custom suffix callback.
pub type SuffixGenerator = dyn Fn(&str, usize) -> String + Send + Sync;
/// A custom language-aware transliteration callback.
pub type Transliterator = dyn Fn(&str, &str) -> laravel::Result<String> + Send + Sync;

impl Debug for Rules {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Rules")
            .field("unique", &self.unique)
            .field("separator", &self.separator)
            .field("language", &self.language)
            .field("start_suffix", &self.start_suffix)
            .field("suffix_first", &self.suffix_first)
            .field("max_attempts", &self.max_attempts)
            .finish_non_exhaustive()
    }
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            unique: true,
            separator: "-".into(),
            language: "en".into(),
            start_suffix: 1,
            suffix_first: false,
            max_attempts: 10_000,
            suffix: None,
            transliterate: None,
        }
    }
}

/// Replace the complete action, including transliteration and collision resolution.
pub trait SlugGenerator: Debug + Send + Sync + 'static {
    /// Generate a slug or stop the model write with an error.
    fn generate(
        &self,
        input: Generation,
    ) -> Pin<Box<dyn Future<Output = laravel::Result<String>> + Send + '_>>;
}

/// Laravel string helpers followed by exact-match, scoped uniqueness checks.
#[derive(Debug, Default, Clone, Copy)]
pub struct GenerateSlug;

impl SlugGenerator for GenerateSlug {
    fn generate(
        &self,
        input: Generation,
    ) -> Pin<Box<dyn Future<Output = laravel::Result<String>> + Send + '_>> {
        Box::pin(async move {
            let rules = &input.rules;
            let original = match input.custom_slug {
                Some(custom) => custom,
                None => {
                    let ascii = if let Some(transliterate) = &rules.transliterate {
                        transliterate(&input.source, &rules.language)?
                    } else {
                        transliterate(&input.source, &rules.language)
                    };
                    ascii.replace('@', " at ").slug_with(&rules.separator)
                }
            };
            if !rules.unique {
                return Ok(original);
            }
            if !rules.suffix_first
                && !original.is_empty()
                && !input
                    .query
                    .clone()
                    .filter(col(&input.column).eq(original.clone()))
                    .exists()
                    .await?
            {
                return Ok(original);
            }
            for iteration in 0..rules.max_attempts {
                let suffix = match &rules.suffix {
                    Some(generator) => generator(&original, iteration),
                    None => rules
                        .start_suffix
                        .checked_add(iteration as u64)
                        .ok_or(Error::ExhaustedSuffixes(rules.max_attempts))?
                        .to_string(),
                };
                let candidate = format!("{original}{}{suffix}", rules.separator);
                if !candidate.is_empty()
                    && !input
                        .query
                        .clone()
                        .filter(col(&input.column).eq(candidate.clone()))
                        .exists()
                        .await?
                {
                    return Ok(candidate);
                }
            }
            Err(Error::ExhaustedSuffixes(rules.max_attempts).into())
        })
    }
}

fn transliterate(source: &str, language: &str) -> String {
    let normalized = language.to_lowercase().replace('-', "_");
    let mut map = crate::language_maps::language_map(&normalized);
    if map.is_empty() {
        map = crate::language_maps::language_map(normalized.split('_').next().unwrap_or_default());
    }
    let mut remaining = source;
    let mut output = String::new();
    while !remaining.is_empty() {
        if let Some((from, to)) = map.iter().find(|(from, _)| remaining.starts_with(from)) {
            output.push_str(to);
            remaining = &remaining[from.len()..];
        } else if let Some(character) = remaining.chars().next() {
            output.push(character);
            remaining = &remaining[character.len_utf8()..];
        }
    }
    output.ascii()
}
