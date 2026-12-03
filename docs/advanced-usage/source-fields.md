---
title: Combining multiple source columns
weight: 1
---

Call `generate_slugs_from` more than once to join source columns in order. The package joins them with the slug separator before truncating and slugifying the result.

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
