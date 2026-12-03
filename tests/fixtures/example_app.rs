use laravel::testing::prelude::*;

async fn example_app() -> laravel::Application {
    let app = laravel::Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DB_CONNECTION", "sqlite")
        .with_env("DATABASE_URL", "sqlite::memory:")
        .with_providers(|providers| { providers.add(spatie_sluggable::service_provider()); })
        .with_migrations(laravel::db::migrations!("tests/fixtures/migrations"))
        .create();
    app.command("migrate --force").await.assert_successful();
    app
}
