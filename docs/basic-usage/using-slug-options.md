---
title: Using slug options
weight: 2
---

`SlugOptions` configures the generation rules for each model. Return a fresh options value from the model's `slug_options()` method. The model, its columns, and its hooks remain application-owned.

Select the destination with `SlugOptions::create(Post::slug)` and the source with `generate_slugs_from(Post::title)`. `SlugOptions<Self>` defaults to an `Option<String>` destination so a missing slug is distinct from an empty string. For a non-nullable `String` column, return `SlugOptions<Self, String>` instead.

## Separator and language

`using_separator("_")` changes the word separator and uniqueness suffix separator. The default is `-`. Separators must not be empty.

`using_language("de")` selects language-specific transliteration. English is the default. Language and locale spellings such as `de-DE` are normalized. The default generator uses portable-ascii's language maps, then Laravel's `ascii` and `slug_with` helpers. Use `using_transliterator` to supply different rules.

## Maximum length

`slugs_should_be_no_longer_than(100)` truncates the source string to 100 Unicode characters before slugification. The default is 250. Transliteration can expand characters and a uniqueness suffix can exceed this limit, so allow room in the database column. A zero limit returns an error.

## Duplicate slugs

`allow_duplicate_slugs()` disables uniqueness checks. By default the first slug has no suffix and collisions receive `-1`, `-2`, and so on. See [Tuning the uniqueness suffix](../advanced-usage/uniqueness).

## When to generate a slug

`do_not_generate_slugs_on_create()` leaves the destination untouched on creation. `do_not_generate_slugs_on_update()` leaves it untouched on updates.

`prevent_overwrite()` skips generation whenever the destination is non-NULL, including an explicitly stored empty string. A missing `Option<String>` still receives a slug.

`skip_generate_when` takes a callback over the pending model values. Returning true skips that save. Source callbacks and scopes use the same context, which reads typed columns with `context.get(Post::title)`. On creation, database defaults and database-generated identifiers are not available yet.

```rust
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/post.rs"));
# fn main() {
let options = Post::slug_options().skip_generate_when(|context| {
    context.get(Post::title).is_some_and(|title| title == "Draft")
});
# let _ = options;
# }
```

## Scope uniqueness

Use `extra_scope` to limit uniqueness checks, for example to a tenant:

```rust
use laravel::model::model;
use spatie_sluggable::SlugOptions;

#[model]
pub struct Post {
    pub id: i64,
    pub tenant_id: i64,
    pub title: String,
    pub slug: Option<String>,
}

let options = SlugOptions::create(Post::slug)
    .generate_slugs_from(Post::title)
    .extra_scope(|query, context| {
        query.filter(Post::tenant_id.eq(context.get(Post::tenant_id).copied().unwrap_or_default()))
    });
# let _ = options;
```

Require a tenant ID on creation and use a matching unique index on `(tenant_id, slug)`. This scopes slug generation, not model authorization. Keep tenant constraints on lookups too.

## Custom slugs

An explicitly supplied nonempty destination is kept verbatim, including its case and punctuation. Uniqueness still applies. Clearing the destination regenerates it from the source. On an ordinary update where the destination did not change, the package regenerates it from the current source values.

## Regenerate on demand

`options.generate_slug(&mut model).await?` forces generation, bypassing skip, create/update, and overwrite settings. It changes the in-memory model only. Persist the generated value through the model's normal update API.
