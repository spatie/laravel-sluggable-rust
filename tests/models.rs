//! Real model writes and HTTP requests against each supported database driver.
#![cfg(any(feature = "sqlite", feature = "postgres", feature = "mysql"))]

use laravel::{
    db::{Json, col},
    model::{Changes, Draft, Hooks, create, model, update},
    testing::prelude::*,
};
use spatie_sluggable::{
    Config, GenerateSlug, Generation, RouteKeys, SelfHealingRouteKeys, SlugGenerator, SlugOptions,
    StaleSelfHealingUrl, service_provider,
};
use std::{collections::BTreeMap, future::Future, pin::Pin, sync::Arc};

#[model(hooks)]
struct Post {
    id: i64,
    title: String,
    subtitle: Option<String>,
    slug: Option<String>,
    mode: String,
    tenant_id: i64,
    deleted: bool,
}

impl Post {
    fn slug_options(mode: &str) -> SlugOptions<Self> {
        let options = SlugOptions::create(Self::slug).generate_slugs_from(Self::title);
        match mode {
            "duplicates" => options.allow_duplicate_slugs(),
            "no-create" => options.do_not_generate_slugs_on_create(),
            "no-update" => options.do_not_generate_slugs_on_update(),
            "skip" => options.skip_generate_when(|context| {
                context
                    .get(Self::title)
                    .is_some_and(|value| value == "draft")
            }),
            "preserve" => options.prevent_overwrite(),
            "multiple" => options.generate_slugs_from(Self::subtitle),
            "callback" => options.generate_slugs_using(|context, _| {
                Ok(format!(
                    "{} Special",
                    context.get(Self::title).cloned().unwrap_or_default()
                ))
            }),
            "scoped" => options.extra_scope(|query, context| {
                query.filter(
                    col("tenant_id").eq(context.get(Self::tenant_id).copied().unwrap_or_default()),
                )
            }),
            "suffix" => options
                .start_slug_suffix_from(3)
                .use_suffix_on_first_occurrence(),
            "custom-suffix" => {
                options.using_suffix_generator(|_, iteration| format!("custom{iteration}"))
            }
            "exhaust" => options
                .using_suffix_generator(|_, _| "same".into())
                .maximum_suffix_attempts(2),
            "underscore" => options.using_separator("_"),
            "percent" => options.using_separator("%"),
            "german" => options.using_language("de-DE"),
            "turkish" => options.using_language("tr"),
            "short" => options.slugs_should_be_no_longer_than(3),
            "invalid-length" => options.slugs_should_be_no_longer_than(0),
            "invalid-separator" => options.using_separator(""),
            "invalid-source" => SlugOptions::create(Self::slug),
            "source-error" => options
                .generate_slugs_using(|_, _| Err(laravel::Error::msg("Source is unavailable"))),
            "transliterator" => {
                options.using_transliterator(|_, language| Ok(format!("Translated {language}")))
            }
            _ => options,
        }
    }
}

impl Hooks for Post {
    async fn creating(draft: &mut Draft<Self>) -> laravel::Result<()> {
        let mode = draft.get(Self::mode).cloned().unwrap_or_default();
        Self::slug_options(&mode).on_create(draft).await
    }
    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        Self::slug_options(&self.mode)
            .on_update(self, changes)
            .await
    }
}

#[model(hooks)]
struct Article {
    id: i64,
    title: Json<BTreeMap<String, String>>,
    slug: Json<BTreeMap<String, String>>,
}

impl Article {
    fn slug_options() -> SlugOptions<Self, Json<BTreeMap<String, String>>> {
        SlugOptions::create(Self::slug)
            .generate_slugs_from(Self::title)
            .with_locales(["en", "nl"])
    }
}

spatie_sluggable::slug_hooks!(Article, Article::slug_options());

fn configure() -> laravel::foundation::ApplicationBuilder {
    let driver = std::env::var("TEST_DATABASE_DRIVER").unwrap_or_else(|_| "sqlite".into());
    let url = std::env::var("TEST_DATABASE_URL").unwrap_or_else(|_| "sqlite::memory:".into());
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DB_CONNECTION", driver)
        .with_env("DATABASE_URL", url)
        .with_config(|config, _| {
            #[cfg(feature = "sqlite")]
            if std::env::var("TEST_DATABASE_URL").is_err() {
                use laravel::config::database::{ConnectionConfig, Database};
                use laravel::db::sqlx::sqlite::SqliteConnectOptions;

                // A drive-free absolute name also survives SQLx's Windows URL conversion.
                let mut connection = ConnectionConfig::sqlite(
                    SqliteConnectOptions::new()
                        .filename("//localhost/sluggable-memory")
                        .in_memory(true),
                );
                connection.max_connections = 1;
                config
                    .section_mut::<Database>()
                    .add_connection("sqlite", connection);
            }
            let _ = config;
        })
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_migrations(laravel_rust_database_macros::migrations!(
            "tests/migrations"
        ))
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/posts/{key}", show);
                route.put("/posts/{key}", show);
            });
        })
        .refresh_database()
}

fn app() -> Application {
    configure().create()
}

async fn show(
    laravel::routing::Params(key): laravel::routing::Params<String>,
) -> laravel::Result<String> {
    let post = Post::slug_options("")
        .resolve_route_binding(Post::query(), &key, None)
        .await?
        .ok_or_else(|| laravel::Error::msg("Missing post"))?;
    Ok(post.title)
}

async fn post(title: &str, mode: &str) -> laravel::Result<Post> {
    create!(Post {
        title,
        mode,
        tenant_id: 7,
        deleted: false
    })
    .await
}

#[laravel::test(app = app)]
async fn creates_updates_and_persists_unique_slugs(app: Application) -> laravel::Result<()> {
    let mut first = post("Hello World", "").await?;
    let second = post("Hello World", "").await?;
    assert_eq!(first.slug.as_deref(), Some("hello-world"));
    assert_eq!(second.slug.as_deref(), Some("hello-world-1"));
    update!(first {
        title: "Renamed title"
    })
    .await?;
    assert_eq!(first.slug.as_deref(), Some("renamed-title"));
    update!(first {
        subtitle: "unrelated"
    })
    .await?;
    assert_eq!(first.slug.as_deref(), Some("renamed-title"));
    app.assert_database_has("posts", json!({"id": first.id, "slug": "renamed-title"}))
        .await;
    let found = Post::slug_options("")
        .find_by_slug_query(Post::query(), "hello-world-1", None, None)
        .first()
        .await?
        .unwrap();
    assert_eq!(found.id, second.id);
    Ok(())
}

#[laravel::test(app = app)]
async fn finds_slugs_in_the_configured_column_and_preserves_query_constraints(
    _app: Application,
) -> laravel::Result<()> {
    let first = post("First title", "").await?;
    let mut second = post("Second title", "").await?;
    update!(second {
        subtitle: "custom%_slug"
    })
    .await?;

    let found = Post::slug_options("")
        .find_by_slug("second-title")
        .await?
        .unwrap();
    assert_eq!(found.id, second.id);
    assert!(
        Post::slug_options("")
            .find_by_slug("missing")
            .await?
            .is_none()
    );
    let options = SlugOptions::create(Post::subtitle);
    assert_eq!(
        options.find_by_slug("custom%_slug").await?.unwrap().id,
        second.id
    );
    assert!(options.find_by_slug("custom-other-slug").await?.is_none());
    assert!(
        Post::slug_options("")
            .find_by_slug_query(
                Post::query().filter(Post::id.eq(first.id)),
                "second-title",
                None,
                None
            )
            .first()
            .await?
            .is_none()
    );
    Ok(())
}

#[laravel::test(app = app)]
async fn preserves_custom_slugs_and_rechecks_their_uniqueness(
    _app: Application,
) -> laravel::Result<()> {
    let mut first = create!(Post {
        title: "Title",
        mode: "",
        tenant_id: 7,
        deleted: false,
        slug: "My_Custom%Slug"
    })
    .await?;
    let duplicate = create!(Post {
        title: "Title",
        mode: "",
        tenant_id: 7,
        deleted: false,
        slug: "My_Custom%Slug"
    })
    .await?;
    assert_eq!(duplicate.slug.as_deref(), Some("My_Custom%Slug-1"));
    update!(first {
        slug: "Manual Value"
    })
    .await?;
    assert_eq!(first.slug.as_deref(), Some("Manual Value"));
    update!(first {
        slug: None::<String>
    })
    .await?;
    assert_eq!(first.slug.as_deref(), Some("title"));
    Ok(())
}

#[laravel::test(app = app)]
async fn uniqueness_uses_exact_matches_and_fills_numeric_gaps(
    _app: Application,
) -> laravel::Result<()> {
    post("Hello", "").await?;
    create!(Post {
        title: "Other",
        slug: "hello-2",
        mode: "",
        tenant_id: 7,
        deleted: false
    })
    .await?;
    create!(Post {
        title: "Other",
        slug: "hello-01",
        mode: "",
        tenant_id: 7,
        deleted: false
    })
    .await?;
    assert_eq!(post("Hello", "").await?.slug.as_deref(), Some("hello-1"));
    assert_eq!(post("Hello", "").await?.slug.as_deref(), Some("hello-3"));
    for (mode, slug) in [("underscore", "a_b"), ("percent", "a%b")] {
        assert_eq!(post("A B", mode).await?.slug.as_deref(), Some(slug));
        assert_eq!(
            post("A B", mode).await?.slug,
            Some(format!(
                "{slug}{}1",
                if mode == "underscore" { "_" } else { "%" }
            ))
        );
    }
    assert_eq!(post("", "").await?.slug.as_deref(), Some("-1"));
    assert_eq!(post("", "").await?.slug.as_deref(), Some("-2"));
    Ok(())
}

#[laravel::test(app = app)]
async fn scopes_uniqueness_but_reserves_deleted_rows(_app: Application) -> laravel::Result<()> {
    let first = create!(Post {
        title: "Scoped",
        mode: "scoped",
        tenant_id: 7,
        deleted: true
    })
    .await?;
    let same = create!(Post {
        title: "Scoped",
        mode: "scoped",
        tenant_id: 7,
        deleted: false
    })
    .await?;
    let other = create!(Post {
        title: "Scoped",
        mode: "scoped",
        tenant_id: 9,
        deleted: false
    })
    .await?;
    assert_eq!(same.slug.as_deref(), Some("scoped-1"));
    assert_eq!(other.slug, first.slug);
    Ok(())
}

#[laravel::test(app = app)]
async fn generation_controls_preserve_null_empty_and_existing_values(
    _app: Application,
) -> laravel::Result<()> {
    let disabled = post("No create", "no-create").await?;
    assert_eq!(disabled.slug, None);
    let mut disabled_update = post("Original", "no-update").await?;
    update!(disabled_update { title: "Changed" }).await?;
    assert_eq!(disabled_update.slug.as_deref(), Some("original"));
    let mut skipped = post("draft", "skip").await?;
    assert_eq!(skipped.slug, None);
    update!(skipped { title: "Published" }).await?;
    assert_eq!(skipped.slug.as_deref(), Some("published"));
    let mut preserved = post("Permanent", "preserve").await?;
    update!(preserved {
        title: "Changed again"
    })
    .await?;
    assert_eq!(preserved.slug.as_deref(), Some("permanent"));
    let empty = create!(Post {
        title: "Title",
        mode: "preserve",
        slug: "",
        tenant_id: 7,
        deleted: false
    })
    .await?;
    assert_eq!(empty.slug.as_deref(), Some(""));
    Post::slug_options("preserve")
        .generate_slug(&mut preserved)
        .await?;
    assert_eq!(preserved.slug.as_deref(), Some("changed-again"));
    Ok(())
}

#[laravel::test(app = app)]
async fn supports_sources_unicode_language_and_suffix_customization(
    _app: Application,
) -> laravel::Result<()> {
    let combined = create!(Post {
        title: "Jane",
        subtitle: "Doe",
        mode: "multiple",
        tenant_id: 7,
        deleted: false
    })
    .await?;
    assert_eq!(combined.slug.as_deref(), Some("jane-doe"));
    assert_eq!(
        post("Hello", "callback").await?.slug.as_deref(),
        Some("hello-special")
    );
    assert_eq!(
        post("Ignored source", "transliterator")
            .await?
            .slug
            .as_deref(),
        Some("translated-en")
    );
    assert_eq!(
        post("Ärger über Öl", "german").await?.slug.as_deref(),
        Some("aerger-ueber-oel")
    );
    assert_eq!(
        post("İstanbul Şehir", "turkish").await?.slug.as_deref(),
        Some("istanbul-sehir")
    );
    assert_eq!(post("éééxyz", "short").await?.slug.as_deref(), Some("eee"));
    assert_eq!(
        post("éééabc", "short").await?.slug.as_deref(),
        Some("eee-1")
    );
    assert_eq!(
        post("Counter", "suffix").await?.slug.as_deref(),
        Some("counter-3")
    );
    assert_eq!(
        post("Counter", "suffix").await?.slug.as_deref(),
        Some("counter-4")
    );
    post("Custom", "custom-suffix").await?;
    assert_eq!(
        post("Custom", "custom-suffix").await?.slug.as_deref(),
        Some("custom-custom0")
    );
    assert_eq!(
        post("Custom", "custom-suffix").await?.slug.as_deref(),
        Some("custom-custom1")
    );
    assert_eq!(
        post("Duplicate", "duplicates").await?.slug,
        post("Duplicate", "duplicates").await?.slug
    );
    Ok(())
}

#[laravel::test(app = app)]
async fn invalid_options_and_exhausted_generators_abort_writes(
    app: Application,
) -> laravel::Result<()> {
    for mode in [
        "invalid-length",
        "invalid-source",
        "invalid-separator",
        "source-error",
    ] {
        assert!(post("Invalid", mode).await.is_err());
    }
    app.assert_database_count("posts", 0).await;
    post("Exhaust", "exhaust").await?;
    post("Exhaust", "exhaust").await?;
    let error = post("Exhaust", "exhaust").await.unwrap_err();
    assert!(error.to_string().contains("2 attempts"));
    app.assert_database_count("posts", 2).await;
    Ok(())
}

#[laravel::test(app = app)]
async fn translated_slugs_use_locale_specific_uniqueness_and_fallbacks(
    _app: Application,
) -> laravel::Result<()> {
    let titles = || {
        Json(BTreeMap::from([
            ("en".into(), "Hello World".into()),
            ("nl".into(), "Hallo Wereld".into()),
        ]))
    };
    let mut first = create!(Article { title: titles() }).await?;
    let second = create!(Article { title: titles() }).await?;
    assert_eq!(first.slug.0["en"], "hello-world");
    assert_eq!(first.slug.0["nl"], "hallo-wereld");
    assert_eq!(second.slug.0["en"], "hello-world-1");
    assert_eq!(second.slug.0["nl"], "hallo-wereld-1");
    assert_eq!(
        Article::find_by_slug("hello-world").await?.unwrap().id,
        first.id
    );
    assert!(Article::find_by_slug("hallo-wereld").await?.is_none());
    assert!(Article::find_by_slug("missing").await?.is_none());
    let found = Article::slug_options()
        .find_by_slug_query(Article::query(), "hello-world", Some("fr"), Some("en"))
        .first()
        .await?
        .unwrap();
    assert_eq!(found.id, first.id);
    assert!(
        Article::slug_options()
            .find_by_slug_query(
                Article::query().filter(Article::id.eq(second.id)),
                "hello-world",
                Some("fr"),
                Some("en"),
            )
            .first()
            .await?
            .is_none()
    );
    let new_titles = Json(BTreeMap::from([
        ("en".into(), "Updated English".into()),
        ("nl".into(), "Hallo Wereld".into()),
    ]));
    update!(first { title: new_titles }).await?;
    assert_eq!(first.slug.0["en"], "updated-english");
    assert_eq!(first.slug.0["nl"], "hallo-wereld");
    let nl_key = Article::slug_options().route_key(&first, Some("nl"))?;
    assert_eq!(nl_key, format!("hallo-wereld-{}", first.id));
    assert_eq!(first.slug.0["en"], "updated-english");
    let manual = Json(BTreeMap::from([
        ("en".into(), "Custom-English".into()),
        ("nl".into(), "hallo-wereld".into()),
        ("fr".into(), "kept-unconfigured".into()),
    ]));
    update!(first { slug: manual }).await?;
    assert_eq!(first.slug.0["en"], "Custom-English");
    assert_eq!(first.slug.0["nl"], "hallo-wereld");
    assert_eq!(first.slug.0["fr"], "kept-unconfigured");
    Ok(())
}

#[laravel::test(app = app)]
async fn self_healing_requests_redirect_stale_keys_and_preserve_scope(
    app: Application,
) -> laravel::Result<()> {
    let first = post("Current Title", "").await?;
    app.get(format!("/posts/current-title-{}", first.id))
        .await
        .assert_ok()
        .assert_see("Current Title");
    app.get(format!("/posts/old-title-{}?tab=details", first.id))
        .await
        .assert_status(308)
        .assert_header(
            "location",
            &format!("/posts/current-title-{}?tab=details", first.id),
        );
    app.put(format!("/posts/old-title-{}?tab=edit", first.id))
        .await
        .assert_status(308)
        .assert_header(
            "location",
            &format!("/posts/current-title-{}?tab=edit", first.id),
        );
    app.get(format!("/posts/old%20title-{}", first.id))
        .await
        .assert_status(308)
        .assert_header("location", &format!("/posts/current-title-{}", first.id));
    app.assert_database_has("posts", json!({"id": first.id, "slug": "current-title"}))
        .await;
    let scoped = Post::query().filter(Post::tenant_id.eq(999));
    assert!(
        Post::slug_options("")
            .resolve_route_binding(scoped, &format!("current-title-{}", first.id), None)
            .await?
            .is_none()
    );
    assert!(
        Post::slug_options("")
            .resolve_route_binding(Post::query(), "not-an-id", None)
            .await?
            .is_none()
    );
    assert!(
        Post::slug_options("")
            .resolve_route_binding(Post::query(), "missing-999999", None)
            .await?
            .is_none()
    );
    Ok(())
}

#[derive(Debug)]
struct Uppercase;
impl SlugGenerator for Uppercase {
    fn generate(
        &self,
        mut input: Generation,
    ) -> Pin<Box<dyn Future<Output = laravel::Result<String>> + Send + '_>> {
        input.source = format!("Override {}", input.source);
        Box::pin(async move { GenerateSlug.generate(input).await })
    }
}

#[derive(Debug)]
struct IdFirst;
impl RouteKeys for IdFirst {
    fn build(&self, slug: &str, identifier: &str, separator: &str) -> String {
        format!("{identifier}{separator}{slug}")
    }
    fn identifier(&self, value: &str, separator: &str) -> Option<String> {
        value.split_once(separator).map(|(id, _)| id.into())
    }
}

fn custom_app() -> Application {
    configure()
        .with_config(|config, _| {
            let actions = config.section_mut::<Config>();
            actions.generator = Arc::new(Uppercase);
            actions.route_keys = Arc::new(IdFirst);
        })
        .with_errors(|errors, _| {
            errors.render(|error: &StaleSelfHealingUrl, request, _| {
                error.redirect(request).map(|redirect| redirect.status(307))
            });
        })
        .create()
}

#[laravel::test(app = custom_app)]
async fn application_actions_replace_defaults(app: Application) -> laravel::Result<()> {
    let model = post("Title", "").await?;
    assert_eq!(model.slug.as_deref(), Some("override-title"));
    let key = Post::slug_options("").route_key(&model, None)?;
    assert_eq!(key, format!("{}-override-title", model.id));
    assert!(
        Post::slug_options("")
            .resolve_route_binding(Post::query(), &key, None)
            .await?
            .is_some()
    );
    app.get(format!("/posts/{}-outdated", model.id))
        .await
        .assert_status(307)
        .assert_header("location", &format!("/posts/{key}"));
    Ok(())
}

#[test]
fn self_healing_keys_round_trip_empty_slugs_and_uuid_identifiers() {
    let keys = SelfHealingRouteKeys;
    let uuid = "0191a933-5daa-7cbd-bb65-3e590cbfe121";
    assert_eq!(
        keys.identifier(&keys.build("title", uuid, "--"), "--")
            .as_deref(),
        Some(uuid)
    );
    assert_eq!(
        keys.identifier(&keys.build("", "42", "-"), "-").as_deref(),
        Some("42")
    );
    assert_eq!(keys.identifier("bad-", "-"), None);
}
