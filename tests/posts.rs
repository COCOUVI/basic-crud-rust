use app::models::{Category, Post, User};
use laravel::http::client::{self, Attachment};
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use sha2::{Digest, Sha256};

const TOKEN: &str = "test-bearer-token";

async fn api_user() -> laravel::Result<User> {
    create!(User::factory() {
        api_token: format!("{:x}", Sha256::digest(TOKEN.as_bytes())),
    })
    .await
}

#[laravel::test]
async fn api_authenticates_every_resource_route(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let url = format!("/api/posts/{}", post.id);
    app.get("/api/posts")
        .await
        .assert_unauthorized()
        .assert_json_structure(json!(["message"]));
    app.post("/api/posts").await.assert_unauthorized();
    app.get(&url).token("invalid").await.assert_unauthorized();
    app.put(&url).await.assert_unauthorized();
    app.patch(&url).await.assert_unauthorized();
    app.delete(&url).await.assert_unauthorized();
    api_user().await?;
    app.get(&url)
        .token(TOKEN)
        .await
        .assert_ok()
        .assert_json_path("data.slug", &post.slug);
    Ok(())
}

#[laravel::test]
async fn api_crud_replaces_and_preserves_images_and_soft_deletes(app: Application) -> laravel::Result<()> {
    api_user().await?;
    let disk = storage::fake("public")?;
    let category = Category::factory().create().await?;
    let id = category.id.to_string();
    let fields = [
        ("title", "Image post"),
        ("slug", "image-post"),
        ("description", "Description"),
        ("content", "<h2>Safe heading</h2><script>unsafe()</script>"),
        ("category_id", id.as_str()),
    ];
    app.post("/api/posts")
        .token(TOKEN)
        .form(fields)
        .attach("image", Attachment::fake_image("irrelevant.png", 2, 2))
        .await
        .assert_created()
        .assert_json_path("data.title", "Image post");
    let post = Post::query()
        .filter(Post::slug.eq("image-post"))
        .first_or_fail()
        .await?;
    assert_eq!(post.content, "<h2>Safe heading</h2>");
    let image = post.image.as_deref().unwrap();
    disk.assert_exists(image).await;
    app.get(format!("/storage/{image}")).await.assert_ok();
    let route = format!("/api/posts/{}", post.id);
    let update = json!({
        "title":"Edited", "slug":"image-post", "description":"New description", "content":"<p>New</p>",
        "category_id":category.id, "is_featured":true, "tags":["Rust"], "published_at":"2026-01-01"
    });
    app.patch(&route)
        .token(TOKEN)
        .json(&update)
        .await
        .assert_ok()
        .assert_json_path("data.is_featured", 1);
    assert_eq!(Post::find_or_fail(post.id).await?.image.as_deref(), Some(image));

    app.put(&route)
        .token(TOKEN)
        .form(fields)
        .attach("image", Attachment::fake_image("replacement.png", 3, 3))
        .await
        .assert_ok();
    disk.assert_missing(image).await;
    let current = Post::find_or_fail(post.id).await?;
    disk.assert_exists(current.image.as_deref().unwrap()).await;

    app.delete(&route).token(TOKEN).await.assert_status(204);
    app.get(&route).token(TOKEN).await.assert_not_found();
    app.get(format!("/posts/{}", post.id)).await.assert_not_found();
    assert!(Post::find_or_fail(post.id).await?.deleted_at.is_some());
    let retired_image = current.image.as_deref().unwrap();
    app.get(format!("/storage/{retired_image}")).await.assert_not_found();
    disk.assert_exists(retired_image).await;
    Ok(())
}

#[laravel::test]
async fn validation_covers_fields_and_unsafe_uploads(app: Application) -> laravel::Result<()> {
    api_user().await?;
    let category = Category::factory().create().await?;
    let valid = json!({
        "title":"Example", "slug":"example", "description":"Description",
        "content":"<p>Content</p>", "category_id":category.id
    });
    app.post("/api/posts")
        .token(TOKEN)
        .json(&valid)
        .await
        .assert_unprocessable()
        .assert_json_path("errors.image.0", "An image is required.");
    let mut invalid = valid.clone();
    invalid["slug"] = json!("not a valid slug");
    invalid["category_id"] = json!(i64::MAX);
    invalid["tags"] = json!(["Eloquent", "Rust", "A very long tag exceeding the limit", "Mail"]);
    invalid["published_at"] = json!("2026-02-30");
    app.post("/api/posts")
        .token(TOKEN)
        .json(&invalid)
        .await
        .assert_unprocessable()
        .assert_json_structure(json!({"errors":["slug", "category_id", "tags", "published_at"]}));
    let mut remote = valid.clone();
    remote["image"] = json!("http://127.0.0.1/");
    app.post("/api/posts")
        .token(TOKEN)
        .json(&remote)
        .await
        .assert_unprocessable()
        .assert_json_path("errors.image.0", "The image could not be downloaded.");
    let category_id = category.id.to_string();
    app.post("/api/posts")
        .token(TOKEN)
        .form([
            ("title", "Example"),
            ("slug", "example"),
            ("description", "Description"),
            ("content", "Content"),
            ("category_id", &category_id),
        ])
        .attach("image", Attachment::from_data(b"not an image".to_vec(), "bad.png"))
        .await
        .assert_unprocessable()
        .assert_json_path("errors.image.0", "Upload a valid image.");
    let mut long = valid;
    long["title"] = json!("x".repeat(101));
    long["slug"] = json!("x".repeat(121));
    app.post("/api/posts")
        .token(TOKEN)
        .json(&long)
        .await
        .assert_unprocessable()
        .assert_json_structure(json!({"errors":["title", "slug"]}));
    Ok(())
}

#[laravel::test]
async fn web_lists_sorts_filters_pages_and_preserves_position(app: Application) -> laravel::Result<()> {
    api_user().await?;
    let category = Category::factory().create().await?;
    let featured = create!(Post::factory().published().featured() {
        title:"Result 00", slug:"result-00", category:&category
    })
    .await?;
    for number in 1..=11 {
        create!(Post::factory().published() {
            title: format!("Result {number:02}"), category:&category
        })
        .await?;
    }
    create!(Post::factory() { title:"Result unpublished", category:&category }).await?;
    create!(Post::factory().published() { title:"Other", category:&category }).await?;
    let query = "search=Result&published=1&sortBy=title&direction=asc&page=2";
    let list = format!("/posts?{query}");
    app.get(&list)
        .await
        .assert_ok()
        .assert_see_in_order(&["Result 10", "Result 11"])
        .assert_dont_see("Result 00")
        .assert_dont_see("Result unpublished");
    app.get(format!("/api/posts?{query}"))
        .token(TOKEN)
        .await
        .assert_ok()
        .assert_json_path("data.0.title", "Result 10")
        .assert_json_path("meta.total", 12);
    app.get("/api/posts?search=Result&published=1&sortBy=is_featured&direction=desc")
        .token(TOKEN)
        .await
        .assert_ok()
        .assert_json_path("data.0.id", featured.id);

    let feature = format!("/posts/{}/feature?{query}", featured.id);
    app.patch(&feature)
        .header("sec-fetch-site", "cross-site")
        .await
        .assert_status(419);
    app.patch(&feature).await.assert_status(303).assert_redirect_to(&list);
    assert!(!Post::find_or_fail(featured.id).await?.is_featured);
    app.patch(&feature).await.assert_status(303);
    assert!(Post::find_or_fail(featured.id).await?.is_featured);
    Ok(())
}

#[laravel::test]
async fn locale_redirect_persists_and_renders_rtl_and_errors(app: Application) {
    let switched = app.get("/set-locale/ar?return_to=%2Fposts%2Fcreate").await;
    switched
        .assert_redirect_to("/posts/create")
        .assert_cookie("crud_locale", "ar");
    app.get("/posts/create")
        .with_cookies_from(&switched)
        .await
        .assert_ok()
        .assert_see_html("lang=\"ar\" dir=\"rtl\"");
    app.get("/set-locale/fr?return_to=%2F%2Fexample.org")
        .await
        .assert_redirect_to("/posts");
    app.post("/posts")
        .with_cookies_from(&switched)
        .form([("title", "Demonstration")])
        .await
        .assert_unprocessable()
        .assert_see("Demonstration")
        .assert_see("هذا الحقل مطلوب.");
}

#[laravel::test]
async fn api_accepts_a_remote_image_and_rejects_a_duplicate_slug(app: Application) -> laravel::Result<()> {
    const REMOTE: &str = "https://1.1.1.1/cover.png";

    api_user().await?;
    let disk = storage::fake("public")?;
    let category = Category::factory().create().await?;
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(2, 2)
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let remote = client::fake()
        .with(REMOTE, client::response().body(png.into_inner()))
        .prevent_stray_requests();
    let data = json!({
        "title":"Remote cover", "slug":"remote-cover", "description":"Description",
        "content":"<p>Content</p>", "category_id":category.id, "image": REMOTE
    });

    app.post("/api/posts").token(TOKEN).json(&data).await.assert_created();
    let post = Post::query()
        .filter(Post::slug.eq("remote-cover"))
        .first_or_fail()
        .await?;
    disk.assert_exists(post.image.as_deref().unwrap()).await;
    app.post("/api/posts")
        .token(TOKEN)
        .json(&data)
        .await
        .assert_unprocessable()
        .assert_json_path("errors.slug.0", "The slug has already been taken.");
    remote.assert_sent_count(1);
    Ok(())
}
