mod actions;
pub mod api;
mod query;
pub mod web;

use laravel::time::Timestamp;
use serde::{Serialize, Serializer};
use serde_json::Value;

use crate::models::Post;

#[derive(Serialize)]
struct PostView {
    id: i64,
    title: String,
    slug: String,
    description: String,
    content: String,
    image: Option<String>,
    category_id: i64,
    category_title: Option<String>,
    tags: Option<Value>,
    #[serde(serialize_with = "numeric_bool")]
    is_featured: bool,
    published_at: Option<Timestamp>,
    created_at: Timestamp,
    updated_at: Timestamp,
    deleted_at: Option<Timestamp>,
}

fn numeric_bool<S: Serializer>(value: &bool, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_u8(u8::from(*value))
}

impl PostView {
    fn new(post: Post, category_title: Option<String>) -> Self {
        Self {
            id: post.id,
            title: post.title,
            slug: post.slug,
            description: post.description,
            content: post.content,
            image: post.image.map(|path| format!("/storage/{path}")),
            category_id: post.category_id,
            category_title,
            tags: post.tags,
            is_featured: post.is_featured,
            published_at: post.published_at,
            created_at: post.created_at,
            updated_at: post.updated_at,
            deleted_at: post.deleted_at,
        }
    }
}
