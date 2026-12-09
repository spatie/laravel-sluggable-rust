---
title: Generating your first slug
weight: 1
---

This walkthrough takes a `Post` model from nothing to a working slug in three steps. An optional fourth step wires the slug into a route with self-healing URLs so renaming a model never breaks an old link.

## 1. Configure the model

Create `src/models/post.rs` and export it from `src/models/mod.rs` with `pub mod post;`. Tell the package which column to read and which to write:

```rust
use laravel::model::model;
use spatie_sluggable::{SlugOptions, slug_hooks};

#[model(hooks)]
pub struct Post {
    pub id: i64,
    pub title: String,
    pub slug: Option<String>,
}

impl Post {
    fn slug_options() -> SlugOptions<Self> {
        SlugOptions::create(Self::slug).generate_slugs_from(Self::title)
    }
}

slug_hooks!(Post, Post::slug_options());
```

The macro implements Laravel's `Hooks` trait and adds `Post::find_by_slug`. It is optional. If the model already has hooks, call `Post::slug_options().on_create(draft).await` in `creating` and `.on_update(self, changes).await` in `updating`. A custom lookup can call `Post::slug_options().find_by_slug(slug).await`.

## 2. Add a slug column to the migration

The package writes the slug into the column you configured, so the table needs a matching string column. In your table migration:

```rust
# async fn migrate() -> laravel::Result<()> {
# laravel::db::transaction(async |tx| {
tx.schema().create("posts", |table| {
    table.id();
    table.string("title");
    table.string("slug").nullable().unique();
}).await?;
# Ok(()) }).await }
```

## 3. Create a record

```rust
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/example_app.rs"));
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/post.rs"));
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let app = example_app().await;
# app.scope(async || {
let mut post = create!(Post { title: "Hello World" }).await?;
assert_eq!(post.slug.as_deref(), Some("hello-world"));

update!(post { title: "Hello Universe" }).await?;
assert_eq!(post.slug.as_deref(), Some("hello-universe"));
# Ok::<_, laravel::Error>(())
# }).await
# }
```

Slugs regenerate on model updates. Use `do_not_generate_slugs_on_update()` for permanent slugs or `prevent_overwrite()` to retain an existing value.

## 4. Use the slug in a URL

For immutable slugs, use Laravel's ordinary `{post:slug}` binding or set `#[model(hooks, route_key = "slug")]`.

If slugs may change, use [self-healing URLs](self-healing-urls). Resolve the composite key explicitly in the handler, passing the existing scoped query so tenant and relationship constraints stay in place.
