# Laravel Rust framework feedback

The application pins `laravel-rust` 0.1.2. The findings below come from the documentation and source at that tag. They describe framework behavior and the resulting application design.

## Soft deletes and route binding

The model macro provides implicit route binding and reusable typed conditions. It does not expose an Eloquent-style `SoftDeletes` trait or an option that automatically filters soft-deleted rows from a model lookup. An implicit `post: Post` binding can find a persisted row after its `deleted_at` timestamp is set. Handlers require `post.ensure_active()?`, listings use `Post::active()`, and relationship definitions can use their own typed filters.

```rust
pub async fn show(post: Post) -> laravel::Result<laravel::http::Json<Post>> {
    Ok(laravel::http::Json(post.ensure_active()?))
}
```

A model-level opt-in that scopes queries and route binding together would simplify this pattern. [Model scopes and route model binding](https://github.com/laravel/rust-framework/blob/v0.1.2/docs/models.md)

## Filtered singular relationships

A required foreign key can point to an existing parent that an application filter hides. In 0.1.2, `#[model]` rejects an optional `BelongsTo` for a non-optional foreign key, including when the relationship has an explicit filter.

```rust
#[model]
pub struct Post {
    pub id: i64,
    pub category_id: i64,
    #[belongs_to(filter = Category::active())]
    pub category: BelongsTo<Option<Category>>,
}
```

The compiler reports that `category_id` is not an `Option` and requires `BelongsTo<Category>`. The application preserves the required foreign key and filters the category at the query or presentation boundary. The macro could allow an optional relation when an explicit filter means the parent may be absent from the result. [Foreign key validation in the model macro](https://github.com/laravel/rust-framework/blob/v0.1.2/macros/model/src/relation.rs#L1040-L1068)

## File validation

`UploadedFile` identifies content using the first bytes of the upload. The built-in `image` rule checks the detected format. Header identification can succeed on a truncated image because it does not decode the complete file. The upload service applies decoder limits and validates complete content before storing an image.

`LimitUploads` applies an HTTP body limit. A remote image download needs its own response limit and network destination checks. [Upload parsing and content detection](https://github.com/laravel/rust-framework/blob/v0.1.2/crates/http/src/http/upload.rs) · [Validation rules](https://github.com/laravel/rust-framework/blob/v0.1.2/docs/validation.md)

## API tokens

Laravel Rust provides stateless request guards through `RequestGuard` and `Authenticate::via`. Its application starter leaves token issuance, hashing, storage, and revocation to the application. The CRUD project uses a request guard and persists only the token digest. A first-party personal access token module could provide a common lifecycle and several scoped tokens per account. [Stateless authentication](https://github.com/laravel/rust-framework/blob/v0.1.2/docs/authentication.md#request-guards)

## Migrations

The migration runner is forward-only. To change a deployed schema, append a migration. An explicit inverse should also be a new migration, with care for affected data. `migrate:fresh` rebuilds the database during development. [Forward-only migration design](https://github.com/laravel/rust-framework/blob/v0.1.2/docs/migrations.md#changing-a-migration-that-has-run)

## Testing CSRF rejection

The framework test client adds `Sec-Fetch-Site: same-origin` by default. A CSRF rejection test should explicitly simulate a cross-site request and omit the session token.

```rust
app.post("/posts")
    .header("sec-fetch-site", "cross-site")
    .form([("title", "Cross-site submission")])
    .await
    .assert_status(419);
```

[Test request defaults](https://github.com/laravel/rust-framework/blob/v0.1.2/src/testing/request.rs) · [Request forgery middleware](https://github.com/laravel/rust-framework/blob/v0.1.2/crates/http/src/session/forgery.rs)

## SQLx in-memory test URL on Windows

With Laravel Rust 0.1.2 and SQLx SQLite 0.9.1, setting `DATABASE_URL=sqlite::memory:` before calling `refresh_database()` caused a boot panic on native Windows. Laravel asks SQLx to serialize the SQLite options to detect memory mode. SQLx's generated filename contains a colon that can be interpreted as an invalid port during that round-trip. The test harness uses a unique named memory database with `mode=memory` and a drive-independent path. The application still uses a regular file-backed SQLite URL. [Laravel refresh database source](https://github.com/laravel/rust-framework/blob/v0.1.2/crates/database/src/db/migrations/refresh.rs)
