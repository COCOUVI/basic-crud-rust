use laravel::prelude::*;
use laravel::validation::{InvalidInput, ValidationError};
use laravel::view::View;
use serde_json::{Map, Value, json};

use super::actions;
use super::query::{self, Filters, Sort};
use crate::locale::Locale;
use crate::models::{Category, Post};

fn page(name: &str, request: &Request, session: &Session, filters: &Filters, context: Value) -> View {
    let locale = Locale::web(request);
    let mut data = match context {
        Value::Object(data) => data,
        _ => Map::new(),
    };
    data.insert("lang".into(), json!(locale.code()));
    data.insert("dir".into(), json!(locale.direction()));
    data.insert("csrf_token".into(), json!(session.token()));
    data.insert("query".into(), json!(filters.query_string()));
    data.insert(
        "return_to".into(),
        json!(request.uri().path_and_query().map_or("/posts", |uri| uri.as_str())),
    );
    data.insert(
        "success".into(),
        json!(session.get::<String>("success").map(|message| locale.message(&message))),
    );
    view(name, data).with_header("Cache-Control", "no-store")
        .with_header("Content-Security-Policy", "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' blob: data: https:; base-uri 'none'; form-action 'self'; frame-ancestors 'none'; object-src 'none'")
        .with_header("Referrer-Policy", "no-referrer")
        .with_header("X-Content-Type-Options", "nosniff")
}

pub async fn index(session: Session, request: Request) -> laravel::Result<View> {
    let filters: Filters = request.query().await?;
    session.put("posts.query", filters.query_string());
    let (posts, pagination) = query::split_page(query::listing_page(&filters).await?);
    Ok(page(
        "posts.index",
        &request,
        &session,
        &filters,
        json!({
            "filters": { "search": filters.search, "published":filters.published, "sort_by":filters.sort_by, "direction":filters.direction },
            "posts": posts, "pagination":query::pagination(&pagination),
            "sort": {
                "title":filters.sort_url(Sort::Title), "is_featured":filters.sort_url(Sort::IsFeatured),
                "created_at":filters.sort_url(Sort::CreatedAt),
            },
            "published_url":filters.published_url(),
        }),
    ))
}

pub async fn show(post: Post, session: Session, request: Request) -> laravel::Result<View> {
    let filters = request.query().await?;
    let post = query::present(post.ensure_active()?).await?;
    Ok(page("posts.show", &request, &session, &filters, json!({"post": post})))
}

pub async fn create(session: Session, request: Request) -> laravel::Result<View> {
    let filters = request.query().await?;
    form(&request, &session, &filters, None, None).await
}

pub async fn edit(post: Post, session: Session, request: Request) -> laravel::Result<View> {
    let filters = request.query().await?;
    let post = post.ensure_active()?;
    form(&request, &session, &filters, Some(&post), None).await
}

#[laravel::input]
struct PreviousForm {
    title: Option<String>,
    slug: Option<String>,
    description: Option<String>,
    content: Option<String>,
    category_id: Option<String>,
    tags: Option<Vec<String>>,
    is_featured: Option<String>,
    published_at: Option<String>,
    image_url: Option<String>,
}

impl PreviousForm {
    fn to_json(&self) -> Value {
        json!({
            "title": self.title, "slug": self.slug, "description": self.description, "content": self.content,
            "category_id": self.category_id, "tags": self.tags, "is_featured": self.is_featured,
            "published_at": self.published_at, "image_url": self.image_url,
        })
    }
}

async fn form(
    request: &Request,
    session: &Session,
    filters: &Filters,
    post: Option<&Post>,
    errors: Option<InvalidInput>,
) -> laravel::Result<View> {
    let categories = Category::query()
        .filter(Category::active())
        .order_by(Category::title.asc())
        .get()
        .await?;
    let values = errors.as_ref().map(|_| {
        request
            .parse::<PreviousForm>()
            .map_or_else(|_| Value::Object(Map::new()), |input| input.to_json())
    });
    let post = post.map(|post| super::PostView::new(post.clone(), None));
    let view = page(
        "posts.form",
        request,
        session,
        filters,
        json!({
            "post": post, "categories": categories, "form": values, "errors": errors,
            "return_url": filters.list_url(),
        }),
    );
    Ok(if errors.is_some() { view.with_status(422) } else { view })
}

pub async fn store(session: Session, request: Request) -> laravel::Result<Response> {
    save(session, request, None).await
}

pub async fn update(post: Post, session: Session, request: Request) -> laravel::Result<Response> {
    save(session, request, Some(post.ensure_active()?)).await
}

async fn save(session: Session, mut request: Request, post: Option<Post>) -> laravel::Result<Response> {
    let filters = request.query().await?;
    request.load_input().await?;
    match actions::save(&request, post.as_ref(), Locale::web(&request)).await {
        Ok(_) => Ok(Response::new(after(
            &request,
            &session,
            &filters,
            if post.is_some() { "updated" } else { "created" },
        ))),
        Err(ValidationError::Invalid(errors)) => Ok(Response::new(
            form(&request, &session, &filters, post.as_ref(), Some(errors)).await?,
        )),
        Err(ValidationError::Failed(error)) => Err(error),
    }
}

pub async fn destroy(post: Post, session: Session, request: Request) -> laravel::Result<Redirect> {
    let filters = request.query().await?;
    actions::delete(post).await?;
    Ok(after(&request, &session, &filters, "deleted"))
}

#[laravel::input]
struct FeatureForm {
    from_detail: Option<bool>,
}

pub async fn feature(post: Post, session: Session, mut request: Request) -> laravel::Result<Redirect> {
    let filters: Filters = request.query().await?;
    request.load_input().await?;
    let form: FeatureForm = request.parse()?;
    let id = post.id;
    actions::feature(post).await?;
    if form.from_detail == Some(true) {
        return Ok(Redirect::to(format!("/posts/{id}{}", filters.query_string()))
            .status(303)
            .with("success", "featured"));
    }
    Ok(after(&request, &session, &filters, "featured"))
}

fn after(request: &Request, session: &Session, filters: &Filters, message: &str) -> Redirect {
    let target = if request.uri().query().is_some() {
        filters.list_url()
    } else {
        format!("/posts{}", session.get::<String>("posts.query").unwrap_or_default())
    };
    Redirect::to(target).status(303).with("success", message)
}
