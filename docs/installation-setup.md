---
title: Installation and setup
weight: 3
---

You can install the package via Cargo:

```sh
cargo add spatie-laravel-sluggable
```

Enable a database driver in your application. The package does not select one for you:

```toml
[dependencies]
spatie-laravel-sluggable = "0.1"
laravel = { package = "laravel-rust", version = ">=0.1.0, <1.0", default-features = false, features = ["database-sqlite"] }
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

The provider registers replaceable actions and the stale-URL error renderer. It does not register models, change your schema, or install routes. Configure each model with typed slug options and connect those options to its hooks.

Add a nullable string slug column to the model's table, or a JSON column for translated slugs. See [Generating your first slug](basic-usage/getting-started).
