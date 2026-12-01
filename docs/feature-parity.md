# PHP feature parity

Reference revision [`a1ee55c`](https://github.com/MrPunyapal/basic-crud/commit/a1ee55c) of the original PHP repository.

| Feature | Rust implementation | Coverage |
| --- | --- | --- |
| Index, create, show, edit, update, delete | Web resource routes and shared actions, with soft deletion and post-image retention | HTTP CRUD and Playwright |
| Featured toggle | Active-row conditional update, computed in one SQL statement | HTTP and Playwright |
| Title search and publication filter | Bound title substring query and publication timestamp at or before the framework clock | HTTP and Playwright |
| Sort and pagination | Title, featured and creation-date enum values. Two directions and stable ten-post pages | HTTP and Playwright |
| Filter and page preservation | Explicit query strings on controls and a session fallback on returns | HTTP and Playwright |
| Validation and feedback | Framework validation, localized field errors, unique ASCII slug, current-row exclusion, existing category, three tags of 20 characters, publication date, image required on create | HTTP and Playwright |
| Database models and category relation | Post, Category and User with typed columns, factories, FK, indexes, slug and shape constraints, and repeatable seeding | Model and migration-backed tests |
| Image upload and preview | Local and public remote images, server-side decoding, generated storage keys, client-side local preview, safe replacement and cleanup | HTTP, unit tests, and Playwright |
| REST API | Authenticated resource routes, PHP-style wrappers and status codes, filters and ten-per-page pagination | HTTP |
| Locales | English, French, Arabic, Hindi and Gujarati, localized UI and validation, persistent encrypted locale cookie, and Arabic RTL | HTTP and Playwright |
| Layout, forms, and editing | MiniJinja, responsive table and cards, original typography, Trix, Tom Select, generated slug and accessible confirmation | Playwright and browser comparison |
| Defensive handling | CSRF and method spoofing, prepared SQL, sanitization, address validation, DNS pinning and scoped image paths | HTTP and unit tests |

The port renders localized form errors on the same page with status 422. Successful writes redirect to the filtered list. Laravel Rust's request guard replaces Sanctum. Publication times without an explicit offset are interpreted as UTC. A failed concurrent image replacement can return 409 so the browser or API client can reload before trying again. See [framework feedback](framework-feedback.md) for version-specific differences.
