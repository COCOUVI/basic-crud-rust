# Basic CRUD for Laravel Rust

A server-rendered port of [Basic CRUD for Laravel PHP](https://github.com/MrPunyapal/basic-crud). It shows how to build and test a Laravel for Rust application using database-backed models, typed filters, migrations, factories, request validation, and authenticated API routes.

[![CI](https://github.com/MrPunyapal/basic-crud-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/MrPunyapal/basic-crud-rust/actions/workflows/ci.yml)

## Prerequisites

- [Rustup](https://rustup.rs/) and Git. The repository pins Rust 1.100.1. The application and Laravel Rust 0.1.2 declare Rust 1.99 as their minimum.
- Node.js 22.12 or newer. CI uses Node.js 24.
- On Windows, install Visual Studio Build Tools with the **Desktop development with C++** workload and a Windows SDK. Use the native MSVC Rust target.
- On Linux, install a C compiler and linker (for example, `build-essential` on Debian/Ubuntu). On macOS, run `xcode-select --install`.
- SQLite is built into the application. The [official Laravel CLI](https://laravel.com/rust/docs/installation) is optional. The commands below work through Cargo alongside an existing Laravel PHP installer.

## Run locally

Clone this repository and open it in a terminal. Create the local environment file using the command for your shell.

```powershell
Copy-Item .env.example .env
```

```bash
cp .env.example .env
```

Then run these commands from the repository root.

```sh
npm ci
npm run build
cargo run --locked -- key:generate
cargo run --locked -- migrate
cargo run --locked -- db:seed
cargo run --locked -- serve
```

Open [http://127.0.0.1:8000/posts](http://127.0.0.1:8000/posts). The environment file creates `storage/app/database.sqlite` and uses database-backed sessions. Run `cargo run --locked -- db:seed demo` for 60 sample posts and the ten starter categories. The seeders can be run repeatedly on the same database. Local images are stored below `storage/app/public/posts`. Public image links return 404 after a soft delete. The files remain on disk so an administrator can recover them with the posts.

The web routes allow anonymous editing, as in the PHP example. Keep a shared deployment behind a trusted access gateway or private network. Use TLS, set `APP_ENV=production` and `APP_DEBUG=false`, and back up the SQLite database and public upload directory together. The API uses a separate bearer guard.

### API access

```sh
cargo run --locked -- api:token editor@example.com
```

Store the emitted token securely. Running the command again for the same address replaces its previous token. Send `Authorization: Bearer <token>` with API calls. The database holds only a SHA-256 digest of the randomly generated token.

| Method | Path | Success |
| --- | --- | --- |
| GET | `/api/posts` | 200, paginated `data`, `links`, and `meta` |
| POST | `/api/posts` | 201 with `data` |
| GET | `/api/posts/{post}` | 200 with `data` |
| PUT or PATCH | `/api/posts/{post}` | 200 with `data` |
| DELETE | `/api/posts/{post}` | 204 |

Create requests accept multipart `image` uploads or an HTTPS/HTTP public image URL as `image` in JSON. Updates accept the same fields, including the original API's required post fields on PATCH, and preserve the current image when omitted. List filters are `search`, `published=1`, `sortBy=title|is_featured|created_at`, `direction=asc|desc`, and `page`. Send `Accept-Language` to localize API validation errors. `cargo run --locked -- route:list` prints the registered routes.

## Architecture

| Laravel PHP | Laravel Rust in this repository |
| --- | --- |
| Resource routes and implicit route model binding | Official `Router`, `Resource`, and #[model] extraction in `src/routes.rs` |
| Eloquent models, casts, and relations | Typed `#[model]` records and `BelongsTo` and `HasMany` relations in `src/models` |
| Scopes and pagination | Typed query expressions, filter enums, eager loading, and framework `Paginator` in `src/posts/query.rs` |
| Form requests and reusable actions | `#[laravel::input]`, framework validation and field errors, and shared actions in `src/posts/actions.rs` |
| Blade, flash messages, and method spoofing | MiniJinja HTML, framework sessions, native method spoofing, and request-forgery middleware |
| Sanctum | Laravel Rust bearer `RequestGuard` resolved through its container |
| Filesystem facade and HTTP client | Framework public disk and HTTP transport with per-hop address verification in `src/uploads.rs` |
| Migrations, factories, seeders, and Pest | Framework schema builder, model factories, seeders, and `#[laravel::test]` |

Actions use database constraints for concurrent slug writes, update featured status in one statement, and apply soft-delete predicates to every read and mutation path. Image uploads use size and decode limits, UUID filenames, and cleanup on a failed database write. Remote requests reject non-public addresses, pin verified DNS results, and revalidate every redirect. Rich text is sanitized before storage. Five locales share one server-rendered frontend, and Arabic uses a right-to-left document layout.

## Verification

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets
npm ci
npm run build
cargo build --release --locked
```

For browser tests, run the seeded application and install Chromium with `npx playwright install chromium`. Set `BROWSER_BASE_URL` to its local address and run `npm run test:browser`. The suite exercises post writes against the specified database. Use a disposable development database. Set `CRUD_SCREENSHOT_DIR` to save screenshots to a chosen directory and `PHP_REFERENCE_URL` to include the seeded PHP app in the comparison.

See [feature parity](docs/feature-parity.md) and [framework feedback](docs/framework-feedback.md) for the PHP reference revision, behavior choices, and version-specific limitations.

## Screenshots

![Rust posts list](docs/screenshots/posts-desktop.png)

- [Create post](docs/screenshots/create-desktop.png) and [validation feedback](docs/screenshots/validation-desktop.png)
- [Post detail with an uploaded cover](docs/screenshots/post-desktop.png)
- [Mobile posts list](docs/screenshots/posts-mobile.png) and [Arabic RTL](docs/screenshots/posts-mobile-arabic.png)
- PHP reference on [desktop](docs/screenshots/php-posts-desktop.png) and [mobile](docs/screenshots/php-posts-mobile.png), plus the [create form](docs/screenshots/php-create-desktop.png)

Playwright captured these screens from both local applications. The port follows the PHP layout and typography. Its form also exposes the remote cover URL, and its pagination exposes numbered links and the current result range.
