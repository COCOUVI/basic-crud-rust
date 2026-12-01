use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.string("title").length(100);
            table.string("slug").length(120).unique();
            table.string("description");
            table.text("content");
            table.string("image").nullable();
            table.foreign_id("category_id").constrained().restrict_on_delete();
            table.json("tags").nullable();
            table.boolean("is_featured").default(false);
            table.timestamp("published_at").nullable();
            table.timestamps();
            table.timestamp("deleted_at").nullable();
            table.index("category_id");
            table.index(["deleted_at", "created_at", "id"]);
            table.index(["deleted_at", "published_at"]);

            table.check("posts_title_length", db::raw!("length(title) BETWEEN 1 AND 100"));
            table.check(
                "posts_slug_format",
                db::raw!("length(slug) BETWEEN 1 AND 120 AND slug NOT GLOB '*[^A-Za-z0-9_-]*'"),
            );
            table.check("posts_featured_value", db::raw!("is_featured IN (0, 1)"));
            table.check(
                "posts_tags_array",
                db::raw!("tags IS NULL OR (json_type(tags) = 'array' AND json_array_length(tags) <= 3)"),
            );
        })
        .await
}
