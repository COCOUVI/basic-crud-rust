use laravel::model::{create, update};
use laravel::prelude::*;
use super::models::Post;
use super::requests::{StorePost, UpdatePost};

pub async fn create_post(input: StorePost) -> laravel::Result<Post> {
    let path = input.image.store("posts").disk("public").await?;
    create!(Post {
        title: input.title, slug: input.slug, description: input.description,
        content: input.content, image: Some(path), category_id: input.category_id,
        published_at: input.published_at, tags: Some(serde_json::json!(input.tags)),
        is_featured: input.is_featured,
    }).await
}

pub async fn update_post(mut post: Post, input: UpdatePost) -> laravel::Result<Post> {
    let image = match input.image {
        Some(file) => Some(file.store("posts").disk("public").await?),
        None => post.image.clone(),
    };
    update!(post {
        title: input.title, slug: input.slug, description: input.description,
        content: input.content, image, category_id: input.category_id,
        published_at: input.published_at, tags: Some(serde_json::json!(input.tags)),
        is_featured: input.is_featured,
    }).await?;
    Ok(post)
}

pub async fn delete_post(mut post: Post) -> laravel::Result<()> {
    update!(post { deleted_at: laravel::now() }).await?;
    Ok(())
}

pub async fn toggle_feature(mut post: Post) -> laravel::Result<()> {
    let is_featured = !post.is_featured;
    update!(post { is_featured }).await?;
    Ok(())
}

pub async fn find_active(id: i64) -> laravel::Result<Post> {
    Post::query().filter(Post::deleted_at.is_null()).filter(Post::id.eq(id)).first_or_fail().await
}
