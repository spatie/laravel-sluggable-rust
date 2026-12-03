---
title: Finding models by slug
weight: 4
---

The `slug_hooks!` macro adds a `find_by_slug` helper that queries the configured slug column. It returns `None` when no model matches.

```rust
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/example_app.rs"));
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/post.rs"));
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let app = example_app().await;
# app.scope(async || {
# let created = create!(Post { title: "My article" }).await?;
let post = Post::find_by_slug("my-article").await?;
# assert_eq!(post.unwrap().id, created.id);
# Ok::<_, laravel::Error>(())
# }).await
# }
```

To add constraints or select columns, pass an existing query to `find_by_slug_query`:

```rust
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/example_app.rs"));
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/post.rs"));
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let app = example_app().await;
# app.scope(async || {
# let created = create!(Post { title: "My article" }).await?;
let query = Post::query().filter(Post::title.eq("My article"));
let post = Post::slug_options()
    .find_by_slug_query(query, "my-article", None, None)
    .first()
    .await?;
# assert_eq!(post.unwrap().id, created.id);
# Ok::<_, laravel::Error>(())
# }).await
# }
```

For translated JSON slugs, `find_by_slug` uses the first configured locale. Pass a locale and optional fallback to `find_by_slug_query` to search other translations within your existing constraints. See [Translatable slugs](../translatable-slugs).
