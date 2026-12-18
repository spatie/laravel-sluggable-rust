---
title: Requirements
weight: 2
---

This package requires Rust 1.99 or higher, Laravel Rust >=0.3.0, <1.0 and `spatie-laravel-package-tools` >=0.1.10, <1.0.

`service_provider()` returns `spatie_package_tools::Package<spatie_sluggable::Config>`. The package-owned marker keeps this provider distinct from other nested package providers.

SQLite, PostgreSQL, MySQL and MariaDB are supported. Enable the matching Laravel database feature in your application. No database driver is enabled by default.

Slug generation runs in Laravel's async model hooks. Bulk updates, inserts, upserts and direct query-builder writes bypass hooks. Use model creates and updates when slugs need to regenerate.

Uniqueness checks are not a substitute for a database unique index. Concurrent transactions can both select the same unused slug. Add a unique index for the required scope and handle a constraint failure by retrying the model write in a new transaction.
