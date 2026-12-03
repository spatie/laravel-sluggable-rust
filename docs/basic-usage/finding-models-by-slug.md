---
title: Finding models by slug
weight: 4
---

`find_by_slug_query` queries the configured slug column. Pass an existing model query, then keep using Laravel's query methods to add constraints or choose the selected columns.

```rust
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/example_app.rs"));
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/post.rs"));
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let app = example_app().await;
# app.scope(async || {
# let created = create!(Post { title: "My article" }).await?;
let post = Post::slug_options()
    .find_by_slug_query(Post::query(), "my-article", None, None)
    .first()
    .await?;
# assert_eq!(post.unwrap().id, created.id);
# Ok::<_, laravel::Error>(())
# }).await
# }
```

For translated JSON slugs, pass the current locale and optional fallback locale as the last two arguments. The resulting query searches either locale within your existing constraints. See [Translatable slugs](../translatable-slugs).
