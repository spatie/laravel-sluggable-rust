---
title: Tuning the uniqueness suffix
weight: 2
---

Slugs are unique by default. On a collision, the package appends a counter starting at `1`, for example `this-is-an-example`, `this-is-an-example-1`, and `this-is-an-example-2`.

## Starting the counter at a different number

`start_slug_suffix_from(2)` starts collisions at `-2`. Values below one are clamped to one. The package uses the first available suffix, so gaps can be reused.

```rust
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/post.rs"));
# fn main() {
let options = Post::slug_options().start_slug_suffix_from(2);
# let _ = options;
# }
```

## Always append a suffix

`use_suffix_on_first_occurrence()` adds a suffix even when the base slug is available. Combine it with `start_slug_suffix_from` to choose the first number.

```rust
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/post.rs"));
# fn main() {
let options = Post::slug_options()
    .start_slug_suffix_from(2)
    .use_suffix_on_first_occurrence();
# let _ = options;
# }
```

The first slug for "Hello World" is `hello-world-2`, followed by `hello-world-3`.

## A custom suffix generator

`using_suffix_generator` receives the original slug and a zero-based collision iteration. The callback controls the suffix, not the separator. It runs once for each candidate that needs a suffix.

```rust
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/post.rs"));
# fn main() {
let options = Post::slug_options()
    .using_suffix_generator(|_slug, iteration| format!("edition{}", iteration + 1));
# let _ = options;
# }
```

`maximum_suffix_attempts(100)` caps collision attempts. The default is 10,000, so a callback that keeps returning an occupied suffix fails rather than hanging a request. Errors stop the model write.

## Scope and concurrent writes

Uniqueness checks use exact equality, so `%`, `_`, and backslashes are not SQL wildcard patterns. The current row is excluded on updates. Other rows are checked without visibility filtering, including soft-deleted rows. Use `extra_scope` for tenant-scoped uniqueness.

A unique database index is still required when concurrent writes must not create duplicates. If two transactions choose the same slug, let the index reject one and retry the model write in a new transaction.

Uniqueness uses the model's configured connection, and updates retain the loaded model's connection. When creating through a query with a different runtime connection, set that same connection in `extra_scope(|query, _| query.connection("tenant"))`; Laravel's creation draft does not expose query connection overrides.
