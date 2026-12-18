# Testing the package

Run the model integration tests and executable guides with SQLite:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --features sqlite
cargo test --locked --doc --features sqlite
cargo doc --locked --no-deps --all-features
cargo package --locked --features sqlite
```

The tests create real Laravel applications with the package provider, host-owned migrations and routes. Model creates and updates verify persistence, unique suffixes, explicit slugs, skip settings, source callbacks, scopes, transliteration, JSON locales, and replaceable actions. HTTP requests verify canonical URLs and stale redirects.

README.md and all Markdown guides participate in rustdoc tests. `build.rs` adds a migrated SQLite application and the fixture model around the first README Rust example before including it in rustdoc. The GitHub README stays free of test setup; its displayed operation is the exact code executed. The remaining README examples and every guide are included unchanged. Hidden `# ` lines in guides provide imports, fixtures and assertions. Run doctests separately; `--all-targets` does not include them.

## Other databases

Point `TEST_DATABASE_URL` at a disposable test database and set `TEST_DATABASE_DRIVER` to `pgsql` or `mysql`. Then run the same integration tests with `--no-default-features --features postgres` or `--no-default-features --features mysql`. MariaDB uses the MySQL driver.

Laravel's `refresh_database()` creates isolated database copies and wraps each test in a rolled-back transaction. The database user needs permission to create databases. Never use production database credentials for this command.

## Version and platform coverage

CI tests Laravel Rust 0.3.0 and the latest compatible release on Linux, macOS and Windows with SQLite. The database matrix repeats both Laravel versions with PostgreSQL 17, MySQL 8.4 and MariaDB 11. The compatibility workflow explicitly covers Laravel 0.3, 0.4 and latest with Package Tools 0.1.10 or newer. A separate job tests Rust 1.99.0; the platform matrix uses stable Rust.

CI also regenerates the language maps from a pinned portable-ascii commit and checks for changes. The generated file contains the upstream MIT license. The package behavior was inventoried from `spatie/laravel-sluggable` at `bb23b584efcc133ab9bd72ff1f6c4fae589c039d`.

Run `cargo audit` with access to the RustSec advisory database to check dependency advisories.
