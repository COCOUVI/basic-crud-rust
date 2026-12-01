use laravel::model::{model, BelongsTo, HasMany};
use laravel::time::Timestamp;

#[model]
pub struct Category {
    pub id: i64,
    pub title: String,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub posts: HasMany<Post>,
}

#[model]
pub struct Post {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub description: String,
    pub content: String,
    pub image: Option<String>,
    pub category_id: i64,
    pub tags: Option<serde_json::Value>,
    #[default]
    pub is_featured: bool,
    pub published_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub category: BelongsTo<Category>,
}
