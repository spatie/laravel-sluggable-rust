pub async fn migrate(tx: &mut laravel::db::AnyTransaction<'_>) -> laravel::Result<()> {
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
}
