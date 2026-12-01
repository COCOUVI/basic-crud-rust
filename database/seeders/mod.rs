use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Category, Post};

const CATEGORIES: &[(&str, &str)] = &[
    ("Laravel", "laravel"),
    ("PHP", "php"),
    ("JavaScript", "javascript"),
    ("Vue.js", "vue"),
    ("React.js", "react"),
    ("Angular.js", "angular"),
    ("Java", "java"),
    ("C#", "c-sharp"),
    ("C++", "cpp"),
    ("Python", "python"),
];

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    for &(title, _) in CATEGORIES {
        Category::first_or_create(Category::title.eq(title), create!(Category { title })).await?;
    }

    Ok(())
}

#[seeder(without_events)]
pub async fn demo() -> laravel::Result<()> {
    database().await?;

    for &(title, key) in CATEGORIES {
        let Some(category) = Category::first_where(Category::title.eq(title) & Category::active()).await? else {
            continue;
        };

        for index in 1..=6 {
            let slug = format!("demo-{key}-{index}");
            let published_at = (index % 3 != 0).then(laravel::now);
            Post::first_or_create(
                Post::slug.eq(&slug),
                create!(Post::factory() {
                    slug,
                    category: &category,
                    is_featured: index == 1,
                    published_at,
                }),
            )
            .await?;
        }
    }

    Ok(())
}
