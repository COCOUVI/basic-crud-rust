use laravel::prelude::*;
use laravel::view::View;
use super::{actions, filters::{Filters, Sort}, models::{Category, Post}, requests::{StorePost, UpdatePost}};

pub async fn home() -> Redirect { Redirect::to("/posts") }

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<View> {
    let mut query = Post::query().filter(Post::deleted_at.is_null());
    if !filters.search.is_empty() {
        query = query.filter(Post::title.contains(&filters.search));
    }
    if filters.published_only() {
        query = query.filter(Post::published_at.le(laravel::now()));
    }
    query = match filters.sort() {
        (Sort::Title, false) => query.order_by(Post::title.asc()),
        (Sort::Title, true) => query.order_by(Post::title.desc()),
        (Sort::Featured, false) => query.order_by(Post::is_featured.asc()),
        (Sort::Featured, true) => query.order_by(Post::is_featured.desc()),
        (Sort::Created, false) => query.order_by(Post::created_at.asc()),
        (Sort::Created, true) => query.order_by(Post::created_at.desc()),
    };
    let posts = query.order_by(Post::id.desc()).with(Post::category).paginate(10).await?.with_query_string();
    Ok(view("basic_crud.index", data! { posts, filters }))
}

const TAGS: &[&str] = &["Eloquent", "Blade", "Migrations", "Seeding", "Routing", "Controllers", "Middleware", "Requests", "Responses", "Views", "Forms", "Validation", "Mail", "Notifications", "Rust"];

pub async fn create() -> laravel::Result<View> {
    let categories = Category::query().filter(Category::deleted_at.is_null()).order_by(Category::title.asc()).get().await?;
    Ok(view("basic_crud.form", data! { categories, tags => TAGS, post => serde_json::Value::Null }))
}

pub async fn store(Valid(input): Valid<StorePost>) -> laravel::Result<Redirect> {
    actions::create_post(input).await?;
    Ok(Redirect::to("/posts").status(303).with("success", "Post created successfully"))
}

pub async fn show(Params(id): Params<i64>) -> laravel::Result<View> {
    let post = actions::find_active(id).await?;
    let category = Category::find_or_fail(post.category_id).await?;
    Ok(view("basic_crud.show", data! { post, category }))
}

pub async fn edit(Params(id): Params<i64>) -> laravel::Result<View> {
    let post = actions::find_active(id).await?;
    let categories = Category::query().filter(Category::deleted_at.is_null()).order_by(Category::title.asc()).get().await?;
    Ok(view("basic_crud.form", data! { post, categories, tags => TAGS }))
}

pub async fn update(Params(id): Params<i64>, Valid(input): Valid<UpdatePost>) -> laravel::Result<Redirect> {
    actions::update_post(actions::find_active(id).await?, input).await?;
    Ok(Redirect::to("/posts").status(303).with("success", "Post updated successfully"))
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    actions::delete_post(actions::find_active(id).await?).await?;
    Ok(Redirect::to("/posts").status(303).with("success", "Post deleted successfully"))
}

pub async fn feature(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    actions::toggle_feature(actions::find_active(id).await?).await?;
    Ok(Redirect::to("/posts").status(303).with("success", "Featured status updated"))
}
