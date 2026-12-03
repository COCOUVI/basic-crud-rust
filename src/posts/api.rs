use laravel::prelude::*;
use serde_json::{Value, json};

use super::{
    PostView, actions,
    query::{self, Filters},
};
use crate::locale::Locale;
use crate::models::Post;

pub async fn index(request: Request) -> laravel::Result<Json<Value>> {
    let filters: Filters = request.query().await?;
    let (posts, page) = query::split_page(query::api_page(&filters).await?);
    let origin = request.origin();
    let absolute = |path: Option<String>| {
        path.map(|path| {
            if path.starts_with('/') {
                format!("{origin}{path}")
            } else {
                path
            }
        })
    };
    let (from, to) = query::page_range(&page);
    let links = query::page_links(&page);
    Ok(Json(json!({
        "data": posts.into_iter().map(|post| api_post(&PostView::new(post, None), &origin)).collect::<Vec<_>>(),
        "links": { "first":absolute(Some(page.url(1))), "last":absolute(Some(page.url(page.last_page()))),
                   "prev":absolute(page.previous_page_url()), "next":absolute(page.next_page_url()) },
        "meta": { "current_page":page.current_page(), "from":from, "to":to,
                  "last_page":page.last_page(), "per_page":page.per_page(), "total":page.total(),
                  "links":links, "path":format!("{origin}/api/posts") },
    })))
}

pub async fn show(post: Post, request: Request) -> laravel::Result<Json<Value>> {
    let post = PostView::new(post.ensure_active()?, None);
    Ok(Json(json!({"data":api_post(&post, &request.origin())})))
}

pub async fn store(request: Request) -> laravel::Result<(StatusCode, Json<Value>)> {
    save(request, None).await
}

pub async fn update(post: Post, request: Request) -> laravel::Result<(StatusCode, Json<Value>)> {
    save(request, Some(post.ensure_active()?)).await
}

async fn save(mut request: Request, previous: Option<Post>) -> laravel::Result<(StatusCode, Json<Value>)> {
    request.load_input().await?;
    let post = actions::save(&request, previous.as_ref(), Locale::api(&request)).await?;
    let status = if previous.is_some() {
        StatusCode::OK
    } else {
        StatusCode::CREATED
    };
    let post = PostView::new(post, None);
    Ok((status, Json(json!({"data":api_post(&post, &request.origin())}))))
}

pub async fn destroy(post: Post) -> laravel::Result<StatusCode> {
    actions::delete(post).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn api_post(post: &PostView, origin: &str) -> Value {
    json!({
        "id":post.id, "title":post.title, "slug":post.slug, "description":post.description,
        "content":post.content, "image":post.image.as_ref().map(|path| format!("{origin}{path}")),
        "category_id":post.category_id, "tags":post.tags, "is_featured":u8::from(post.is_featured),
        "published_at":post.published_at, "created_at":post.created_at,
        "updated_at":post.updated_at, "deleted_at":post.deleted_at,
    })
}
