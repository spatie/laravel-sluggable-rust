use std::hash::{DefaultHasher, Hash, Hasher};

pub fn migrations() -> laravel::db::Migrations {
    let mut build = DefaultHasher::new();
    include_str!("2026_12_03_000001_create_example_posts.rs").hash(&mut build);
    laravel::db::Migrations::__new(build.finish(), cfg!(test), vec![
        laravel::db::__Migration::__new("2026_12_03_000001_create_example_posts", laravel::db::__Step::Transaction(|tx| Box::pin(async move {
    tx.schema().create("posts", |table| {
        table.id();
        table.string("title");
        table.string("slug").nullable();
    }).await?;
    tx.schema().create("authors", |table| {
        table.id();
        table.string("first_name");
        table.string("last_name");
        table.string("slug").nullable();
    }).await?;
    tx.schema().create("articles", |table| {
        table.id();
        table.json("title");
        table.json("slug");
    }).await
        }))),
    ])
}
