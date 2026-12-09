---
title: Upgrading
weight: 9
---

Releases stay in the 0.1 patch series. Keep your Cargo requirement at `"0.1"` and review the [changelog](changelog) before updating.

## From 0.1.1 to 0.1.2

Package-tools 0.1.8 requires Laravel Rust 0.3 or newer. Use `laravel::db::Transaction` in migrations and `laravel::config::database::SqliteOptions` for programmatic SQLite configuration. Slug options and stored values are unchanged.

## From 0.1.0 to 0.1.1

Remove the setter closure from `SlugOptions::create(Post::slug, |post, slug| post.slug = slug)`. Write `SlugOptions::create(Post::slug)` instead. Laravel's typed column now assigns the generated value on updates as well as creates.

`SlugOptions<Self>` now defaults to `Option<String>`. If your destination is a non-nullable string, return `SlugOptions<Self, String>` explicitly. Translated options keep their existing destination type.

`slug_hooks!` now adds a `find_by_slug` method. If your model already defines that method, implement Laravel's `Hooks` directly and call the options' `on_create` and `on_update` methods. This also lets you keep custom lifecycle behavior.

Keep the slug column, uniqueness scope, transliteration choices, and route-key separator stable if existing URLs must remain valid. Self-healing URLs continue to resolve by identifier when the displayed slug changes.
