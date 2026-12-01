use laravel::db::{self, values};
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::time::{
    Timestamp,
    civil::{Date, DateTime},
    tz::TimeZone,
};
use laravel::validation::{InvalidInput, ValidationError};

use crate::locale::Locale;
use crate::models::{Category, Post};
use crate::uploads::{self, ImageUpload};

#[laravel::input]
#[validate(anyone)]
struct PostInput {
    #[validate(required, max_length(100))]
    title: String,
    #[validate(required, max_length(120))]
    slug: String,
    #[validate(required)]
    description: String,
    #[validate(required)]
    content: String,
    #[validate(required)]
    category_id: i64,
    tags: Option<Vec<String>>,
    is_featured: Option<bool>,
    published_at: Option<String>,
    image_url: Option<String>,
}

#[laravel::input]
struct TextImage {
    image: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
struct FileImage {
    image: Option<UploadedFile>,
}

fn publication_date(value: &str) -> Option<Timestamp> {
    value.parse().ok().or_else(|| {
        let civil = value
            .parse::<DateTime>()
            .ok()
            .or_else(|| value.parse::<Date>().ok().map(|date| date.at(0, 0, 0, 0)))?;
        TimeZone::UTC.to_timestamp(civil).ok()
    })
}

pub async fn save(request: &Request, previous: Option<&Post>, locale: Locale) -> Result<Post, ValidationError> {
    let input = request
        .validate::<PostInput>()
        .await
        .map_err(|error| locale.validation(error))?;
    let mut errors = InvalidInput::new();
    let mut reject = |field, key| {
        errors.add(field, locale.message(key));
    };

    if !input
        .slug
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
    {
        reject("slug", "slug_format");
    } else {
        let mut slug = Post::query().filter(Post::slug.eq(&input.slug));
        if let Some(post) = previous {
            slug = slug.filter(Post::id.ne(post.id));
        }
        if slug.exists().await.map_err(ValidationError::Failed)? {
            reject("slug", "slug_unique");
        }
    }
    if !Category::query()
        .filter(Category::active())
        .filter(Category::id.eq(input.category_id))
        .exists()
        .await
        .map_err(ValidationError::Failed)?
    {
        reject("category_id", "category_invalid");
    }
    if let Some(tags) = &input.tags {
        if tags.len() > 3 {
            reject("tags", "tag_count");
        }
        if tags.iter().any(|tag| tag.chars().count() > 20) {
            reject("tags", "tag_length");
        }
    }
    let published_at = input.published_at.as_deref().and_then(publication_date);
    if input.published_at.is_some() && published_at.is_none() {
        reject("published_at", "date_invalid");
    }
    let content = uploads::sanitize_content(&input.content);
    if content.trim().is_empty() {
        reject("content", "required");
    }

    let legacy_url = request.parse::<TextImage>().ok().and_then(|value| value.image);
    let remote = input.image_url.as_deref().or(legacy_url.as_deref());
    let file = if legacy_url.is_none() {
        match request.validate::<FileImage>().await {
            Ok(value) => value.image,
            Err(ValidationError::Invalid(_)) => {
                reject("image", "image_invalid");
                None
            }
            Err(error) => return Err(error),
        }
    } else {
        None
    };
    if previous.is_none() && file.is_none() && remote.is_none() && !errors.errors().contains_key("image") {
        errors.add("image", locale.message("image_required"));
    }
    if !errors.is_empty() {
        return Err(ValidationError::Invalid(errors));
    }
    let image = ImageUpload::prepare_file(file.as_ref(), remote)
        .await
        .map_err(|error| {
            ValidationError::Invalid(InvalidInput::new().with("image", locale.message(error.translation_key())))
        })?;
    if previous.is_none() && image.is_none() {
        return Err(ValidationError::Invalid(
            InvalidInput::new().with("image", locale.message("image_required")),
        ));
    }
    let uploaded = match image {
        Some(image) => Some(image.store().await.map_err(ValidationError::Failed)?),
        None => None,
    };
    let result = write(input, content, published_at, previous, uploaded.as_deref()).await;
    if let Err(error) = &result {
        if let Some(path) = &uploaded {
            remove_image(path).await;
        }
        if db::is_unique_violation(error) {
            return Err(ValidationError::Invalid(
                InvalidInput::new().with("slug", locale.message("slug_unique")),
            ));
        }
    } else if uploaded.is_some()
        && let Some(path) = previous.and_then(|post| post.image.as_deref())
    {
        remove_image(path).await;
    }
    result.map_err(ValidationError::Failed)
}

async fn write(
    input: PostInput,
    content: String,
    published_at: Option<Timestamp>,
    previous: Option<&Post>,
    uploaded: Option<&str>,
) -> laravel::Result<Post> {
    let tags = input.tags.map(|tags| serde_json::json!(tags));
    match previous {
        None => {
            Post::create()
                .title(input.title)
                .slug(input.slug)
                .description(input.description)
                .content(content)
                .category_id(input.category_id)
                .tags(tags)
                .published_at(published_at)
                .is_featured(input.is_featured.unwrap_or(false))
                .image(uploaded.map(ToOwned::to_owned))
                .await
        }
        Some(post) => {
            db::transaction(async |_| {
                let mut query = Post::query().filter(Post::active()).filter(Post::id.eq(post.id));
                let mut update = values! {
                    title: input.title, slug: input.slug, description: input.description,
                    content: content, category_id: input.category_id,
                    tags: tags.map(db::Json), published_at: published_at,
                };
                if let Some(featured) = input.is_featured {
                    update = update.set("is_featured", featured);
                }
                if let Some(path) = uploaded {
                    query = match &post.image {
                        Some(expected) => query.filter(Post::image.eq(expected)),
                        None => query.filter(Post::image.is_null()),
                    };
                    update = update.set("image", path);
                }
                if query.update_values(update).await? == 0 {
                    if !Post::query()
                        .filter(Post::active())
                        .filter(Post::id.eq(post.id))
                        .exists()
                        .await?
                    {
                        laravel::abort!(404);
                    }
                    laravel::abort!(409);
                }
                Post::find_or_fail(post.id).await
            })
            .await
        }
    }
}

pub async fn delete(post: Post) -> laravel::Result<()> {
    if Post::query()
        .filter(Post::active())
        .filter(Post::id.eq(post.id))
        .update()
        .deleted_at(laravel::now())
        .await?
        == 0
    {
        laravel::abort!(404);
    }
    Ok(())
}

pub async fn feature(post: Post) -> laravel::Result<()> {
    if Post::query()
        .filter(Post::active())
        .filter(Post::id.eq(post.id))
        .update_values(values! { is_featured: db::raw!("1 - is_featured") })
        .await?
        == 0
    {
        laravel::abort!(404);
    }
    Ok(())
}

async fn remove_image(path: &str) {
    if let Err(error) = uploads::delete(path).await {
        tracing::warn!(%error, %path, "could not remove unused image");
    }
}

#[cfg(test)]
mod tests {
    use super::publication_date;

    #[test]
    fn publication_dates_use_utc_for_local_form_values() {
        let expected = publication_date("2026-08-20T15:30:00Z").unwrap();
        assert_eq!(publication_date("2026-08-20T15:30"), Some(expected));
        assert_eq!(publication_date("2026-08-20T18:30:00+03:00"), Some(expected));
        assert!(publication_date("2026-02-30").is_none());
    }
}
