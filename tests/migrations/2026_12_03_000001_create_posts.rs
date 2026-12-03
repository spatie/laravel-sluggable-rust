pub async fn migrate(tx: &mut laravel::db::AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("posts", |table| {
        table.id();
        table.string("title");
        table.string("subtitle").nullable();
        table.string("slug").nullable();
        table.string("mode");
        table.big_integer("tenant_id");
        table.boolean("deleted");
    }).await
}
