---
title: Testing
weight: 10
---

Test slugs through normal model writes. Register the package provider and your migrations in the application's test setup, just as in [Generating your first slug](basic-usage/getting-started). Use Laravel's `refresh_database()` to isolate each test.

```rust
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/example_app.rs"));
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/post.rs"));
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let app = example_app().await;
# app.scope(async || {
let post = create!(Post { title: "Hello World" }).await?;

assert_eq!(post.slug.as_deref(), Some("hello-world"));
app.assert_database_has("posts", json!({ "id": post.id, "slug": "hello-world" })).await;
# Ok::<_, laravel::Error>(())
# }).await
# }
```

Use your model's table name in the database assertion. Create a second record with the same title to check the uniqueness suffix, or update the title to check regeneration. No slug fake is needed.
