use laravel::http::UploadedFile;
use laravel::time::Timestamp;
use super::models::{Category, Post};

#[laravel::input]
#[validate(anyone)]
pub struct StorePost {
    #[validate(required, max_length(100))]
    pub title: String,
    #[validate(required, max_length(120), alpha_dash, ascii, unique(Post::slug))]
    pub slug: String,
    #[validate(required, max_length(255))]
    pub description: String,
    #[validate(required)]
    pub content: String,
    #[validate(required, exists(Category::id, filter = Category::deleted_at.is_null()))]
    pub category_id: i64,
    #[validate(required, image, max_kilobytes(5120))]
    pub image: UploadedFile,
    pub published_at: Option<Timestamp>,
    #[serde(default)]
    #[validate(max_items(3), each(max_length(20)))]
    pub tags: Vec<String>,
    #[serde(default)]
    pub is_featured: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdatePost {
    #[validate(required, max_length(100))]
    pub title: String,
    #[validate(required, max_length(120), alpha_dash, ascii, unique(Post::slug, ignore = route("post")))]
    pub slug: String,
    #[validate(required, max_length(255))]
    pub description: String,
    #[validate(required)]
    pub content: String,
    #[validate(required, exists(Category::id, filter = Category::deleted_at.is_null()))]
    pub category_id: i64,
    #[validate(image, max_kilobytes(5120))]
    pub image: Option<UploadedFile>,
    pub published_at: Option<Timestamp>,
    #[serde(default)]
    #[validate(max_items(3), each(max_length(20)))]
    pub tags: Vec<String>,
    #[serde(default)]
    pub is_featured: bool,
}
