use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("title").unique();
            table.timestamp("deleted_at").nullable();
            table.timestamps();
        })
        .await
}
