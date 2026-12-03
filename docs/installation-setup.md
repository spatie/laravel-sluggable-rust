---
title: Installation and setup
weight: 3
---

You can install the package via Cargo:

```sh
cargo add spatie-laravel-sluggable
```

Enable your database driver on the application's existing `laravel` dependency. The package does not select one for you. For example, add `database-sqlite` to its existing features:

```toml
[dependencies]
laravel = { package = "laravel-rust", version = "0.1", features = ["database-sqlite"] }
```

Use `database-postgres` for PostgreSQL or `database-mysql` for MySQL and MariaDB. The package also exposes `sqlite`, `postgres`, and `mysql` convenience features that enable those same drivers.

Register the service provider in `src/app.rs`:

```rust
use laravel::Application;
use spatie_sluggable::service_provider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(service_provider());
    })
    .create();
# let _ = app;
```

The provider registers the replaceable actions and stale-URL error renderer. Configure each model's slug options and connect them to its hooks.

Add a nullable string slug column to the model's table, or a JSON column for translated slugs. See [Generating your first slug](basic-usage/getting-started).
