---
title: Translatable slugs
weight: 5
---

Use locale-keyed JSON columns to store one slug per locale. The package works with Laravel's `Json<BTreeMap<String, String>>`; applications can implement `SlugSource` and `SlugValue` for other translation types.

```rust
use std::collections::BTreeMap;
use laravel::{db::Json, model::model};
use spatie_sluggable::{SlugOptions, slug_hooks};

#[model(hooks)]
pub struct Article {
    pub id: i64,
    pub title: Json<BTreeMap<String, String>>,
    pub slug: Json<BTreeMap<String, String>>,
}

impl Article {
    fn slug_options() -> SlugOptions<Self, Json<BTreeMap<String, String>>> {
        SlugOptions::create(Self::slug)
            .generate_slugs_from(Self::title)
            .with_locales(["en", "nl"])
    }
}

slug_hooks!(Article, Article::slug_options());
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/example_app.rs"));
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let app = example_app().await;
# app.scope(async || {
# use laravel::model::create;
let article = create!(Article {
    title: Json(BTreeMap::from([
        ("en".into(), "Hello World".into()),
        ("nl".into(), "Hallo Wereld".into()),
    ]))
}).await?;
assert_eq!(article.slug.0["en"], "hello-world");
assert_eq!(article.slug.0["nl"], "hallo-wereld");

let found = Article::find_by_slug("hello-world").await?;
# assert_eq!(found.unwrap().id, article.id);
# let found = Article::slug_options()
#     .find_by_slug_query(Article::query(), "hallo-wereld", Some("nl"), Some("en"))
#     .first().await?;
# assert_eq!(found.unwrap().id, article.id);
# Ok::<_, laravel::Error>(())
# }).await
# }
```

Both columns need a JSON type in the migration. Configure at least one locale. Slugs are generated and checked for uniqueness within each locale. Updating the English title does not make the Dutch slug collide with the model's own row. Unconfigured locales already present in the destination are preserved.

## Generating slugs from a callable per locale

Use `generate_slugs_using` for computed sources. Its second argument is the current locale. `context.get(column)` reads the pending JSON source on either creation or update.

Explicitly supplied, nonempty translated slugs are preserved per locale and still checked for uniqueness. Missing or cleared locale values regenerate from their sources.

## Finding models by slug

`find_by_slug` uses the first configured locale, English in this example. `find_by_slug_query(Article::query(), "my-article", Some("nl"), Some("en"))` searches both the Dutch slug and the English fallback in the same grouped condition. Add visibility or tenant constraints to the supplied query as usual.

## Self-healing URLs

`route_key(&article, Some("nl"))` uses the Dutch slug and the native primary key. `resolve_route_binding(query, value, Some("nl"))` resolves that key and reports stale slugs. Neither method changes the model's active locale or any global state.

See [Self-healing URLs](basic-usage/self-healing-urls) for route registration and redirect customization.
