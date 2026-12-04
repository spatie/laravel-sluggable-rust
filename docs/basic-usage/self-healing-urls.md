---
title: Self-healing URLs
weight: 5
---

Say you publish a blog post titled "Hello World". Its URL is `/posts/hello-world`. A few days later you change the title to "Hello Universe". The slug regenerates to `hello-universe`, and every old link now returns `404`.

Self-healing URLs fix this. The route key becomes `{slug}-{id}`. The slug can change without breaking lookups, because the primary key still resolves the model. Stale keys trigger a `308` redirect to the canonical URL.

## Enabling

Use the model's options to build its key, then resolve incoming composite keys explicitly in the handler:

```rust
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/post.rs"));
# use laravel::testing::prelude::*;
use laravel::{Application, prelude::*};

async fn show(Params(key): Params<String>) -> laravel::Result<String> {
    let post = Post::slug_options()
        .resolve_route_binding(Post::query(), &key, None)
        .await?
        .or_abort(404)?;

    Ok(post.title)
}

# #[tokio::main]
# async fn main() -> laravel::Result<()> {
let app = Application::configure()
# .for_testing(env!("CARGO_MANIFEST_DIR"))
# .with_env("DB_CONNECTION", "sqlite")
# .with_config(|config, _| {
#     use laravel::config::database::{ConnectionConfig, Database};
#     use laravel::db::sqlx::sqlite::SqliteConnectOptions;
#     let mut connection = ConnectionConfig::sqlite(
#         SqliteConnectOptions::new().filename("//localhost/self-healing-example").in_memory(true),
#     );
#     connection.max_connections = 1;
#     config.section_mut::<Database>().add_connection("sqlite", connection);
# })
# .with_migrations(laravel_rust_database_macros::migrations!("tests/fixtures/migrations"))
    .with_providers(|providers| { providers.add(spatie_sluggable::service_provider()); })
    .with_routing(|routing, _| {
        routing.web(|route| { route.get("/posts/{key}", show); });
    })
    .create();
# app.command("migrate --force").await.assert_successful();
# app.scope(async || {
# let post = create!(Post { title: "Hello World" }).await?;

let url = route!(show, Post::slug_options().route_key(&post, None)?)?;
# assert!(url.ends_with(&format!("/posts/hello-world-{}", post.id)));
# app.get(&url).await.assert_ok().assert_see("Hello World");
# app.get("/posts/missing-999").await.assert_not_found();
# app.get(&format!("/posts/outdated-{}", post.id)).await.assert_status(308);
# Ok::<_, laravel::Error>(())
# }).await
# }
```

Put the handler in `src/http/handlers/posts.rs` and register it in `src/app.rs`. The `route!` helper builds the URL from the handler, so changing the route's path also updates generated links. The default key separator is `-`; `.self_healing("--")` changes it.

## Request behavior

| Incoming path | Result |
| --- | --- |
| `/posts/hello-world-5` | The post with identifier `5`, if this is its current key. |
| `/posts/outdated-slug-5` | `308 Permanent Redirect` to `/posts/hello-world-5`. |
| `/posts/hello-world-99` | No match when identifier `99` does not exist. |
| `/posts/hello-world` | No match when the final part cannot be parsed as the key type. |

The provider renders `StaleSelfHealingUrl` as a redirect, replacing the stale URL segment and preserving the query string. A `308` preserves the request method, including `PUT`, `PATCH`, and `DELETE`. Your route must accept that method too.

Plain identifiers also resolve. If the model has no slug, its canonical route key is the identifier alone. Visiting an old URL never writes to the database.

## Scoped bindings and query-based lookups

Pass your existing model or relationship query into `resolve_route_binding`. The package adds the identifier constraint without discarding the query's tenant, relationship, or visibility filters. Never replace an already authorized query with an unrestricted one.

This explicit resolver does not change Laravel's ordinary implicit model bindings. Named bindings such as `{post:id}` or `{post:slug}` keep their native behavior.

## UUID and ULID models

The model keeps its native Laravel key type and identifier generation. No combined identifier trait is needed. Keys only need to implement `FromStr` in addition to Laravel's `ModelKey` contract.

For UUID primary keys, use a separator that cannot occur inside the UUID, such as `--`. The default parser splits at the last separator; `-` would split inside a UUID. Keep the separator unchanged when upgrading so existing URLs remain valid.

## Translatable slugs

Pass the locale to `route_key(&model, Some("nl"))` and `resolve_route_binding(query, value, Some("nl"))`. The package reads that locale without changing any model or application state.

## Customizing the redirect

Register an application error renderer after the package provider. Laravel tries later renderers first:

```rust
use laravel::{Application, http::Redirect};
use spatie_sluggable::{StaleSelfHealingUrl, service_provider};

let app = Application::configure()
    .with_providers(|providers| { providers.add(service_provider()); })
    .with_errors(|errors, _| {
        errors.render(|error: &StaleSelfHealingUrl, request, _| {
            error.redirect(request).map(|redirect: Redirect| redirect.status(307))
        });
    })
    .create();
# let _ = app;
```

The error exposes `stale` and `canonical` keys. Your renderer can log the access, reject it, or return a different response. To change the key layout itself, replace the [route-key actions](../advanced-usage/overriding-actions).
