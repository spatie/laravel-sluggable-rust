use laravel::testing::prelude::*;

async fn example_app() -> laravel::Application {
    let app = laravel::Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DB_CONNECTION", "sqlite")
        .with_env("DATABASE_URL", "sqlite::memory:")
        .with_config(|config, _| {
            use laravel::config::database::{ConnectionConfig, Database, SqliteOptions};

            let mut connection = ConnectionConfig::sqlite(
                SqliteOptions::new().filename("//localhost/sluggable-example").in_memory(true),
            );
            connection.max_connections = 1;
            config.section_mut::<Database>().add_connection("sqlite", connection);
        })
        .with_providers(|providers| { providers.add(spatie_sluggable::service_provider()); })
        .with_migrations(spatie_package_tools::migrations!("tests/fixtures/migrations"))
        .create();
    app.command("migrate --force").await.assert_successful();
    app
}
