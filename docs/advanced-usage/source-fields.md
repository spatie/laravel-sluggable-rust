---
title: Combining multiple source columns
weight: 1
---

Call `generate_slugs_from` more than once to join source columns in order. The package joins them with the slug separator before truncating and slugifying the result.

For an `Author` model with `first_name` and `last_name` columns, return these options from `slug_options`:

```rust
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/example_app.rs"));
# use laravel::model::{model, create};
# use spatie_sluggable::{SlugOptions, slug_hooks};
# #[model(hooks)]
# pub struct Author {
#     pub id: i64,
#     pub first_name: String,
#     pub last_name: String,
#     pub slug: Option<String>,
# }
# impl Author {
    fn slug_options() -> SlugOptions<Self> {
        SlugOptions::create(Self::slug)
            .generate_slugs_from(Self::first_name)
            .generate_slugs_from(Self::last_name)
    }
# }
# slug_hooks!(Author, Author::slug_options());
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let app = example_app().await;
# app.scope(async || {
let author = create!(Author { first_name: "John", last_name: "Doe" }).await?;
assert_eq!(author.slug.as_deref(), Some("john-doe"));
# Ok::<_, laravel::Error>(())
# }).await
# }
```

For a slug derived from arbitrary logic, call `generate_slugs_using` instead. It replaces the configured source columns with a callback. The callback receives pending model values and an optional locale, and can return an error to abort the write.

```rust
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/post.rs"));
# fn main() {
let options = Post::slug_options().generate_slugs_using(|context, _locale| {
    let title = context.get(Post::title).map(String::as_str).unwrap_or_default();
    Ok(format!("Special {title}"))
});
# let _ = options;
# }
```

`SlugContext::Creating` contains Laravel's `Draft`; `SlugContext::Updating` contains the pending model. Read typed values with `context.get(column)` in either case. Pattern-match the context when you need model methods or relationships during an update. Keep creation callbacks independent of database-generated identifiers.

`extra_scope` takes a query and this same context, so uniqueness can depend on values such as the pending tenant ID. Keep that scope at least as strict as the database unique index.
