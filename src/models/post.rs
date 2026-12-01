use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use super::Category;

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
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    #[belongs_to]
    pub category: BelongsTo<Category>,
}

impl Post {
    pub fn active() -> Condition {
        Self::deleted_at.is_null()
    }

    pub fn is_published() -> Condition {
        Self::published_at.le(laravel::now())
    }

    pub fn ensure_active(self) -> laravel::Result<Self> {
        if self.deleted_at.is_some() {
            laravel::abort!(404);
        }

        Ok(self)
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post {
            title: fake.words(5),
            slug: fake.unique().slug(),
            description: fake.sentence(),
            content: format!("<p>{}</p>", fake.paragraph()),
            category: Category::factory(),
            tags: serde_json::json!(["Routing", "Validation"]),
        })
    }

    pub fn published(self) -> Self {
        self.state(|post, _| post.published_at(laravel::now()))
    }

    pub fn featured(self) -> Self {
        self.state(|post, _| post.is_featured(true))
    }
}
