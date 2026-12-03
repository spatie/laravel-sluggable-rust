pub async fn migrate(tx: &mut laravel::db::AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("example_posts", |table| {
        table.id();
        table.string("title");
        table.string("slug").nullable();
    }).await
}
