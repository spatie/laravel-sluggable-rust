pub async fn migrate(tx: &mut laravel::db::AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("articles", |table| {
        table.id();
        table.json("title");
        table.json("slug");
    }).await
}
