---
title: Introduction
weight: 1
---

This package generates a unique slug for any Laravel Rust model whenever it is created or updated. Define the model's slug options and connect them to Laravel's native hooks.

```rust
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/example_app.rs"));
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/post.rs"));
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let app = example_app().await;
# app.scope(async || {
let post = create!(Post { title: "activerecord is awesome" }).await?;
assert_eq!(post.slug.as_deref(), Some("activerecord-is-awesome"));
# Ok::<_, laravel::Error>(())
# }).await
# }
```

Slugs are produced by Laravel's string helpers with language-specific transliteration, lowercasing, and a configurable separator.

Head to [Generating your first slug](basic-usage/getting-started) for the migration, the model, and the route binding in one walkthrough.

On top of generation, this package also ships:

- Self-healing URLs, with route keys that combine the slug with the primary key so changing a slug never breaks existing links.
- Translatable slugs, stored in locale-keyed JSON columns.
- Overridable actions for slug generation and self-healing URL formatting and parsing.

## Self-healing URLs at a glance

Rename a post and its URL changes with it. Every bookmark, search result, and shared link pointing at the old URL now returns a `404`.

Self-healing route keys use `{slug}-{id}`. The primary key resolves the model, so the slug can change without breaking lookups. Old URLs return a `308` redirect to the current one.

Read the full story in [Self-healing URLs](basic-usage/self-healing-urls).
