use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("posts", |table| {
        table.id();
        table.string("title");
        table.string("slug").unique();
        table.string("description");
        table.text("content");
        table.string("image").nullable();
        table.foreign_id("category_id").constrained();
        table.json("tags").nullable();
        table.boolean("is_featured").default(false);
        table.timestamp("published_at").nullable();
        table.timestamp("deleted_at").nullable();
        table.timestamps();
        table.index(["deleted_at", "created_at"]);
    }).await
}
