<a href="https://spatie.be/open-source"><picture><source media="(prefers-color-scheme: dark)" srcset="https://spatie.be/packages/header/laravel-sluggable/html/dark.webp"><img alt="Logo for laravel-sluggable" src="https://spatie.be/packages/header/laravel-sluggable/html/light.webp"></picture></a>

# Generate slugs when saving Laravel Rust models

[![Crates.io](https://img.shields.io/crates/v/spatie-laravel-sluggable.svg)](https://crates.io/crates/spatie-laravel-sluggable)
[![CI](https://github.com/spatie/laravel-sluggable-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/spatie/laravel-sluggable-rust/actions/workflows/ci.yml)
[![MIT License](https://img.shields.io/badge/license-MIT-brightgreen.svg)](LICENSE.md)

This package generates a unique slug for any Laravel Rust model whenever it is created or updated. Define the model's slug options and connect them to Laravel's native hooks.

```rust
# include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/example_app.rs"));
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let app = example_app().await;
# app.scope(async || {
use laravel::model::{model, create};
use spatie_sluggable::{SlugOptions, slug_hooks};

#[model(hooks, table = "example_posts")]
pub struct Post {
    pub id: i64,
    pub title: String,
    pub slug: Option<String>,
}

impl Post {
    fn slug_options() -> SlugOptions<Self, Option<String>> {
        SlugOptions::create(Self::slug, |post, slug| post.slug = slug)
            .generate_slugs_from(Self::title)
    }
}

slug_hooks!(Post, Post::slug_options());

let post = create!(Post { title: "activerecord is awesome" }).await?;
assert_eq!(post.slug.as_deref(), Some("activerecord-is-awesome"));
# Ok::<_, laravel::Error>(())
# }).await
# }
```

Slugs are unique by default. You can combine source columns, provide callbacks, scope uniqueness, change suffixes, or preserve existing slugs. JSON columns support one slug per locale. Self-healing route keys combine the slug with the primary key, so renamed titles can redirect old links with HTTP 308.

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-sluggable-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/laravel-sluggable-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

Requires Rust 1.99+, Laravel Rust >=0.1.0, <1.0 and Package Tools >=0.1.5, <1.0.

```toml
[dependencies]
spatie-laravel-sluggable = "0.1"
laravel = { package = "laravel-rust", version = ">=0.1.0, <1.0", default-features = false, features = ["database-sqlite"] }
```

Select your application's database driver, then register `spatie_sluggable::service_provider()` in `with_providers`. See [installation and setup](https://spatie.be/docs/laravel-sluggable-rust/v1/installation-setup).

## Documentation

All documentation is available [on our documentation site](https://spatie.be/docs/laravel-sluggable-rust).

See [generating your first slug](https://spatie.be/docs/laravel-sluggable-rust/v1/basic-usage/getting-started), [translatable slugs](https://spatie.be/docs/laravel-sluggable-rust/v1/translatable-slugs), and [overriding actions](https://spatie.be/docs/laravel-sluggable-rust/v1/advanced-usage/overriding-actions).

## Testing

```sh
cargo test --locked --all-targets --features sqlite
cargo test --locked --doc --features sqlite
```

CI tests Laravel Rust 0.1.0 and the latest compatible release with SQLite, PostgreSQL, MySQL, and MariaDB. Stable Rust runs on Linux, macOS, and Windows. See [testing](docs/testing.md) for the database setup and other checks.

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

See [CONTRIBUTING](CONTRIBUTING.md). Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

## Security

Report vulnerabilities privately using the instructions in [SECURITY.md](SECURITY.md).

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [All contributors](https://github.com/spatie/laravel-sluggable-rust/graphs/contributors)
- [voku/portable-ascii](https://github.com/voku/portable-ascii) for its MIT-licensed language maps.

Based on [spatie/laravel-sluggable](https://github.com/spatie/laravel-sluggable).

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
