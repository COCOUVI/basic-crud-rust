use laravel::db::Condition;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use super::Post;

#[model]
pub struct Category {
    pub id: i64,
    pub title: String,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many(filter = Post::active())]
    pub posts: HasMany<Post>,
}

impl Category {
    pub fn active() -> Condition {
        Self::deleted_at.is_null()
    }
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        create!(Category {
            title: format!("{} {}", fake.word(), fake.unique().alphanumeric(8)),
        })
    }
}
