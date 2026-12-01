# Basic CRUD — Laravel Rust

An educational Rust counterpart of [Laravel Basic CRUD](https://github.com/MrPunyapal/basic-crud), built with the official [Laravel Rust framework](https://laravel.com/rust).

**Status: work in progress.** The initial source is an uncompiled design draft, not a runnable application. Do not deploy it. The official starter, dependency manifest, framework integration, templates, and test suite still need to be implemented and verified locally.

## Goals

- Posts CRUD, categories, tags, publication dates, featured status, and soft deletes.
- Title search, published filtering, allowlisted sorting, and pagination.
- Validated image uploads and safe remote image ingestion.
- Authenticated REST API and multilingual server-rendered UI.
- Idiomatic typed Rust using official framework conventions, with migrations, actions, and meaningful tests.

## Development

Start with the official [installation documentation](https://laravel.com/rust/docs/installation) and verify the current CLI, Rust toolchain, and framework versions. Generate an official starter in a temporary directory, integrate it into this repository, and use the original PHP application's source and tests as the behavior reference.

The `draft/` directory, when present, contains provisional implementation ideas. Verify every framework API against the actual installed version. SQLite is the proposed local default; review database compatibility before using the draft migration or seed statements.

No build, test, or runtime verification has been performed on the initial draft.
