use laravel::testing::prelude::*;

#[path = "migrations/2026_12_03_000001_create_example_posts.rs"]
mod example_migration;

async fn example_app() -> laravel::Application {
    let app = laravel::Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DB_CONNECTION", "sqlite")
        .with_env("DATABASE_URL", "sqlite::memory:")
        .with_config(|config, _| {
            use laravel::config::database::{ConnectionConfig, Database};

            let mut connection = ConnectionConfig::new("sqlite:////localhost/sluggable-example?mode=memory");
            connection.max_connections = 1;
            config.section_mut::<Database>().add_connection("sqlite", connection);
        })
        .with_providers(|providers| { providers.add(spatie_sluggable::service_provider()); })
        .with_migrations(example_migration::migrations())
        .create();
    app.command("migrate --force").await.assert_successful();
    app
}
