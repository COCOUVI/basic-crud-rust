use app::models::{Category, Post, User};
use app::seeders;
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn post_and_category_relationships_exclude_soft_deleted_models(_app: Application) -> laravel::Result<()> {
    let mut category = Category::factory().create().await?;
    let active = Post::factory()
        .published()
        .for_(Post::category, &category)
        .create()
        .await?;
    let mut deleted = Post::factory().for_(Post::category, &category).create().await?;
    update!(deleted {
        deleted_at: laravel::now()
    })
    .await?;

    let loaded = Category::query()
        .with(Category::posts)
        .find_or_fail(category.id)
        .await?;
    assert_eq!(loaded.posts.iter().map(|post| post.id).collect::<Vec<_>>(), [active.id]);

    let loaded = Post::query().with(Post::category).find_or_fail(active.id).await?;
    assert_eq!(loaded.category.id, category.id);

    update!(category {
        deleted_at: laravel::now()
    })
    .await?;
    assert!(active.category().filter(Category::active()).first().await?.is_none());
    assert!(deleted.ensure_active().is_err());

    Ok(())
}

#[laravel::test]
async fn sqlite_enforces_slugs_and_category_foreign_keys(_app: Application) -> laravel::Result<()> {
    let category = Category::factory().create().await?;
    create!(Post::factory() { slug: "reserved", category: &category }).await?;
    let duplicate = create!(Post::factory() { slug: "reserved", category: &category }).await;
    assert!(db::is_unique_violation(&duplicate.unwrap_err()));

    let invalid = create!(Post::factory() { slug: "invalid slug", category: &category }).await;
    assert!(db::is_check_violation(&invalid.unwrap_err()));

    let missing_category = create!(Post::factory() { category_id: i64::MAX }).await;
    assert!(db::is_foreign_key_violation(&missing_category.unwrap_err()));

    Ok(())
}

#[laravel::test]
async fn seeding_categories_and_demo_posts_is_repeatable(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    app.assert_database_count("categories", 10).await;
    app.assert_database_count("posts", 0).await;

    app.seed(seeders::demo).await;
    app.seed(seeders::demo).await;
    app.assert_database_count("categories", 10).await;
    app.assert_database_count("posts", 60).await;
    app.assert_database_count("users", 0).await;

    assert_eq!(Post::query().filter(Post::is_published()).count().await?, 40);
    assert_eq!(Post::query().filter(Post::is_featured.eq(true)).count().await?, 10);

    Ok(())
}

#[laravel::test]
async fn user_json_omits_authentication_secrets(_app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        api_token: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
    })
    .await?;
    let serialized = serde_json::to_value(user).unwrap();
    assert!(serialized.get("api_token").is_none());
    assert!(serialized.get("password").is_none());
    assert!(serialized.get("remember_token").is_none());

    Ok(())
}
