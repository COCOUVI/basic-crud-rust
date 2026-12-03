use laravel::db::{self, Builder};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::{Value, json};

use super::{PostView, numeric_bool};
use crate::models::{Category, Post};

pub const PER_PAGE: u64 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    Title,
    IsFeatured,
    CreatedAt,
}

impl Sort {
    const fn key(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::IsFeatured => "is_featured",
            Self::CreatedAt => "created_at",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Asc,
    Desc,
}

#[laravel::query]
#[derive(Debug, Clone, Default, Serialize)]
pub struct Filters {
    pub search: Option<String>,
    #[default]
    pub published: bool,
    #[serde(rename = "sortBy")]
    pub sort_by: Option<Sort>,
    pub direction: Option<Direction>,
    pub page: Option<u32>,
}

impl Filters {
    pub fn query_string(&self) -> String {
        let mut params = url::form_urlencoded::Serializer::new(String::new());
        if let Some(search) = &self.search {
            params.append_pair("search", search);
        }
        if self.published {
            params.append_pair("published", "1");
        }
        if let Some(sort) = self.sort_by {
            params.append_pair("sortBy", sort.key());
            if let Some(direction) = self.direction {
                params.append_pair(
                    "direction",
                    match direction {
                        Direction::Asc => "asc",
                        Direction::Desc => "desc",
                    },
                );
            }
        }
        if let Some(page) = self.page.filter(|page| *page > 1) {
            params.append_pair("page", &page.to_string());
        }
        let encoded = params.finish();
        if encoded.is_empty() {
            encoded
        } else {
            format!("?{encoded}")
        }
    }

    pub fn list_url(&self) -> String {
        format!("/posts{}", self.query_string())
    }

    pub fn sort_url(&self, sort: Sort) -> String {
        let (sort_by, direction) = match (self.sort_by == Some(sort), self.direction) {
            (true, Some(Direction::Desc)) => (None, None),
            (true, _) => (Some(sort), Some(Direction::Desc)),
            _ => (Some(sort), Some(Direction::Asc)),
        };
        Self {
            sort_by,
            direction,
            page: None,
            ..self.clone()
        }
        .list_url()
    }

    pub fn published_url(&self) -> String {
        Self {
            published: !self.published,
            page: None,
            ..self.clone()
        }
        .list_url()
    }
}

#[derive(db::FromRow, Serialize)]
pub struct ListPost {
    id: i64,
    title: String,
    category_title: Option<String>,
    #[serde(serialize_with = "numeric_bool")]
    is_featured: bool,
    created_at: Timestamp,
    updated_at: Timestamp,
}

fn filtered<M>(mut query: Builder<M>, filters: &Filters) -> Builder<M> {
    query = query.filter(Post::active());
    if let Some(search) = &filters.search {
        query = query.filter(Post::title.contains(search));
    }
    if filters.published {
        query = query.filter(Post::is_published());
    }
    let dir = filters.direction.unwrap_or(Direction::Asc);
    let order = match (filters.sort_by, dir) {
        (Some(Sort::Title), Direction::Asc) => Post::title.asc(),
        (Some(Sort::Title), Direction::Desc) => Post::title.desc(),
        (Some(Sort::IsFeatured), Direction::Asc) => Post::is_featured.asc(),
        (Some(Sort::IsFeatured), Direction::Desc) => Post::is_featured.desc(),
        (Some(Sort::CreatedAt), Direction::Asc) => Post::created_at.asc(),
        _ => Post::created_at.desc(),
    };
    query.order_by(order).order_by(Post::id.desc())
}

pub async fn listing_page(filters: &Filters) -> laravel::Result<Paginator<ListPost>> {
    let category = Category::query()
        .filter(Category::active())
        .select_column(Category::title)
        .filter(db::col("categories.id").eq(db::col("posts.category_id")));
    let query = db::table("posts")
        .select([
            "posts.id",
            "posts.title",
            "posts.is_featured",
            "posts.created_at",
            "posts.updated_at",
        ])
        .add_select([category.alias("category_title")]);
    Ok(filtered(query, filters).paginate(PER_PAGE).await?.with_query_string())
}

pub async fn api_page(filters: &Filters) -> laravel::Result<Paginator<Post>> {
    Ok(filtered(Post::query(), filters)
        .paginate(PER_PAGE)
        .await?
        .with_query_string())
}

pub async fn present(post: Post) -> laravel::Result<PostView> {
    let category_title = Category::query()
        .filter(Category::active())
        .find(post.category_id)
        .await?
        .map(|category| category.title);
    Ok(PostView::new(post, category_title))
}

// Laravel 0.1.2 exposes its link window through pagination serialization.
pub fn split_page<T>(page: Paginator<T>) -> (Vec<T>, Paginator<()>) {
    let mut items = Vec::with_capacity(page.items().len());
    let navigation = page.map(|item| items.push(item));
    (items, navigation)
}

pub fn page_range(page: &Paginator<()>) -> (Option<u64>, Option<u64>) {
    let count = page.items().len() as u64;
    let offset = (page.current_page() - 1) * page.per_page();
    ((count > 0).then_some(offset + 1), (count > 0).then_some(offset + count))
}

pub fn page_links(page: &Paginator<()>) -> Value {
    serde_json::to_value(page).expect("pagination metadata is serializable")["links"].take()
}

pub fn pagination(page: &Paginator<()>) -> Value {
    let (from, to) = page_range(page);
    let mut links = page_links(page);
    if let Some(links) = links.as_array_mut()
        && links.len() >= 2
    {
        links.remove(0);
        links.pop();
    }
    json!({
        "page":page.current_page(), "per_page":page.per_page(), "total":page.total(),
        "last_page":page.last_page(), "from":from, "to":to, "links":links,
        "previous":page.previous_page_url(), "next":page.next_page_url(),
    })
}
