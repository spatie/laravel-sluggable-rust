---
title: Overriding the underlying actions
weight: 3
---

The package delegates slug generation and self-healing URL logic to replaceable actions. Set them in your application's `with_config` callback; application configuration runs after package defaults.

- `Config::generator` implements `SlugGenerator` and receives the complete generation request, including scoped query, destination, custom slug, and rules.
- `Config::route_keys` implements `RouteKeys` and controls both building and parsing composite keys.

Per-model `SlugOptions` remain application-owned. Source callbacks, skip callbacks, scope, transliteration and suffix generation can all be replaced without replacing the complete action.

## Customizing one model

For a different transliteration rule, supply a callback on the model's options. This leaves uniqueness and suffix handling in place:

```rust
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/post.rs"));
# fn main() {
let options = Post::slug_options()
    .using_transliterator(|text, _language| Ok(text.replace('&', " and ")));
# let _ = options;
# }
```

## Replacing slug generation

Implement `SlugGenerator::generate`. It returns a boxed, sendable future yielding `laravel::Result<String>`. Return an error to abort the model write. Delegate to `GenerateSlug` when you only want to alter part of the request:

```rust
use std::{future::Future, pin::Pin, sync::Arc};
use spatie_sluggable::{Config, GenerateSlug, Generation, SlugGenerator};

#[derive(Debug)]
struct PrefixedSlug;

impl SlugGenerator for PrefixedSlug {
    fn generate(&self, mut input: Generation)
        -> Pin<Box<dyn Future<Output = laravel::Result<String>> + Send + '_>>
    {
        input.source = format!("Article {}", input.source);
        Box::pin(async move { GenerateSlug.generate(input).await })
    }
}

# let mut config = laravel::config::Config::default();
# config.set(Config::default());
config.section_mut::<Config>().generator = Arc::new(PrefixedSlug);
```

## Putting the identifier first

Implement both route-key operations together so formatting and parsing cannot drift apart:

```rust
use spatie_sluggable::RouteKeys;

#[derive(Debug)]
struct IdentifierFirst;

impl RouteKeys for IdentifierFirst {
    fn build(&self, slug: &str, id: &str, separator: &str) -> String {
        if slug.is_empty() { id.into() } else { format!("{id}{separator}{slug}") }
    }

    fn identifier(&self, value: &str, separator: &str) -> Option<String> {
        let id = value.split_once(separator).map_or(value, |(id, _)| id);
        (!id.is_empty()).then(|| id.into())
    }
}
# assert_eq!(IdentifierFirst.build("hello", "5", "-"), "5-hello");
# assert_eq!(IdentifierFirst.identifier("5-old-title", "-").as_deref(), Some("5"));
```

Set `config.section_mut::<Config>().route_keys = Arc::new(IdentifierFirst)` in `with_config`. Use a separator that cannot appear in your identifiers. With UUIDs, for example, choose `--` instead of `-`.

To customize the stale-link response rather than its key format, register an application [error renderer](../basic-usage/self-healing-urls#customizing-the-redirect).
