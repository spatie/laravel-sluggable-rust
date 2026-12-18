# Changelog

All notable changes to `spatie-laravel-sluggable` will be documented in this file.

## 0.1.2 - Unreleased

- Require Package Tools >=0.1.10, <1.0 to keep nested package providers distinct. `service_provider()` now returns `Package<Config>` instead of `Package`.
- Require Laravel Rust >=0.3.0, <1.0 and test 0.3, 0.4 and the latest release.

## 0.1.1 - 2026-12-03

- Simplify slug options to `SlugOptions::create(Post::slug)` with an optional string destination by default.
- Add `Post::find_by_slug("my-article")` through `slug_hooks!`, retaining scoped and translated queries.
- Keep README examples executable without showing their test setup on GitHub.
- Expand the guides with source columns, translated slugs and native URL and 404 helpers. Move release instructions out of the user guide.

## 0.1.0 - 2026-12-03

- Generate unique slugs through Laravel Rust model hooks, with typed source and destination columns.
- Support custom sources, generation controls, tenant scopes, language maps, separators, suffixes and action replacements.
- Generate translated JSON slugs and resolve self-healing URLs with customizable 308 redirects.
- Test oldest and newest Laravel Rust with SQLite, PostgreSQL, MySQL and MariaDB, plus Linux, macOS and Windows CI.
