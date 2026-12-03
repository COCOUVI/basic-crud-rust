# Performance

## Environment and workload

Measured December 3, 2026, on Ubuntu 22.04.5 under WSL2 (`6.18.58.1-microsoft-standard-WSL2`). The Intel i7-12700H exposed 20 logical CPUs and WSL had 7.6 GiB of RAM. The server, Node 24.19.0 load client and Chromium 159 ran on the same machine. All three application copies, SQLite files and production assets were on the WSL Linux filesystem. Servers bound to loopback, one timed stack at a time. Startup, migrations, compilation and browser installation were outside measured requests. Windows-native toolchains were checked separately. The results below are from WSL.

| Application | Baseline revision | Runtime and production profile |
| --- | --- | --- |
| Laravel PHP | `a1ee55c` | Laravel `13.38.0`, PHP-FPM `8.4.13`, four workers, Nginx `1.18.0`, OPcache enabled with timestamp validation off, cached config/routes/views |
| Laravel Go | `721260f` | `go.laravel.com v0.1.0`, Go `1.27.4`, compiled with `-ldflags="-s -w"` |
| Laravel Rust | `c29b141` | `laravel-rust 0.1.2`, rustc and Cargo `1.100.1`, `cargo build --release --locked` |

The PHP source served as a reference from a disposable copy. Its working tree contained pre-existing local edits unrelated to the measured create, update and read operations. The PHP project and its data were left alone.

Each app used `APP_ENV=production`, `APP_DEBUG=false`, production Vite assets, warning-level logs, database-backed sessions and a disposable SQLite database in WAL mode. The Go driver enables WAL, foreign keys and a five-second busy timeout. SQLx defaults to a five-second busy timeout, and the fixture persists WAL mode before serving Rust. PHP used its own PDO SQLite connection through PHP-FPM. Engine builds and connection pool implementations differ. The fixture had 100, 10,000 or 100,000 posts and 10 categories, with 80% published and 10% featured. Every post had deterministic title, description, tags, timestamp and 1,584 bytes of rich text. The same 320 × 180 PNG belonged to the last post. Filenames follow each application's existing validation rules. Preflight checks matched the selected row IDs and ordering across the three stacks. HTML and health payload sizes differ because the reference renders its own templates. PHP serves the image through Nginx while Go and Rust check its post's soft-delete state on every image request.

## Reproduce locally

Use disposable application copies and databases. Set the same production variables described above and give each copy its own test-only `APP_KEY`, loopback `APP_URL`, and storage directory. Run `npm ci` and `npm run build` in each copy. The Go Vite integration reads `public/hot` when that development marker exists. Use a fresh production asset directory without the marker.

```sh
# Run in the corresponding application copy. Use a new SQLite file for each size.
go build -buildvcs=false -mod=readonly -ldflags="-s -w" -o ./crud-go .
cargo build --release --locked

# Go environment
export DATABASE_URL=sqlite:storage/app/bench.sqlite
./crud-go migrate --force
node docs/benchmark-seed.mjs go storage/app/bench.sqlite 10000 storage/app/public/posts
./crud-go serve

# Rust environment. Set the Rust-specific URL when reusing a shell.
export DB_CONNECTION=sqlite
export DATABASE_URL='sqlite://storage/app/bench.sqlite?mode=rwc'
./target/release/basic-crud-rust migrate --force
node docs/benchmark-seed.mjs rust storage/app/bench.sqlite 10000 storage/app/public/posts
./target/release/basic-crud-rust serve

# PHP reference environment. In the PHP copy, set DB_CONNECTION=sqlite and
# DB_DATABASE to the absolute path of a disposable, empty SQLite file.
touch database/bench.sqlite
php artisan migrate --force --no-interaction
php artisan config:cache --no-interaction
php artisan route:cache --no-interaction
php artisan view:cache --no-interaction
node /path/to/benchmark-seed.mjs php database/bench.sqlite 10000 storage/app/public/posts
# Serve public/ with Nginx and a four-worker local PHP-FPM pool.
# Forward dynamic requests to public/index.php and /storage/ to storage/app/public/.
```

The WSL run used PHP-FPM with `pm=static`, `pm.max_children=4`, `clear_env=no`, `opcache.enable=1` and `opcache.validate_timestamps=0`. Set the SQLite paths before building the PHP config cache. The Rust and Go binaries take the `serve` argument with `SERVER_HOST=127.0.0.1` and `SERVER_PORT=18220`. Both Node helpers also run on native Windows with the application's normal executable paths.

Use [benchmark-seed.mjs](benchmark-seed.mjs) to initialize a migrated empty database. It prints the fixture-only bearer token and image route. The [HTTP client](benchmark-http.mjs) starts each repetition with one warm-up request per worker, reuses HTTP connections and preserves a cookie jar per worker for web pages. Set `BENCH_SESSION_COOKIES=0` for a stateless probe.

```sh
node docs/benchmark-http.mjs 'http://127.0.0.1:18220/posts' 120 1 3
node docs/benchmark-http.mjs 'http://127.0.0.1:18220/posts?sortBy=title&direction=asc' 120 10 3
node docs/benchmark-http.mjs 'http://127.0.0.1:18220/posts' 300 50 3
node docs/benchmark-http.mjs 'http://127.0.0.1:18220/posts' 300 100 3
BENCH_TOKEN=crud-disposable-benchmark-token-1234567890   node docs/benchmark-http.mjs 'http://127.0.0.1:18220/api/posts' 120 10 3
```

Preflight covered `/up`, the listing, detail, search, published, title sort, a deep page, the authenticated API and the image. The deep page was 6 at 100 posts and half the last page at larger sizes. Each app first received 30 warm-up requests, then three timed batches per workload. Batches contained 120 requests or 300 at concurrency 50 and 100. The 100,000-post Go and Rust runs used 60 requests for the selected listing workloads. The PHP reference used 120 there. At 100 posts, 15 serial iterations created a post with the fixed PNG through multipart API upload, updated it over the API, and toggled the feature flag through the web route using its real CSRF token and session cookie. Browser timings used three fresh Chromium contexts followed by a reload on the same page. Cold refers to the browser context. Server caches stayed warm.

## Results

HTTP cells show **p50 / p95 / p99 in milliseconds / successful requests per second / error rate**. Values are medians across three batches where applicable. Write percentiles come from 15 operations of each type, with request throughput computed from operation time. Short batches and the shared client make the upper percentiles sensitive to scheduling and SQLite writer queues.

### Posts listing

| Posts | Concurrency | PHP | Go before | Go after | Rust before | Rust after |
| --- | --- | --- | --- | --- | --- | --- |
| 100 | 1 | 10.76 / 13.37 / 16.87 / 89 / 0.0% | 3.09 / 4.97 / 5.71 / 275 / 0.0% | 2.28 / 3.36 / 3.74 / 441 / 0.0% | 1.77 / 2.48 / 2.75 / 523 / 0.0% | 1.72 / 2.46 / 2.64 / 559 / 0.0% |
| 100 | 10 | 31.82 / 39.96 / 53.26 / 285 / 0.0% | 4.89 / 59.53 / 137.63 / 497 / 0.0% | 3.07 / 56.90 / 135.68 / 521 / 0.0% | 3.25 / 57.39 / 110.06 / 756 / 0.0% | 3.97 / 82.96 / 182.93 / 562 / 0.0% |
| 100 | 50 | 152.26 / 196.13 / 205.93 / 309 / 0.0% | 49.84 / 114.88 / 247.28 / 630 / 0.0% | 39.74 / 96.12 / 157.11 / 747 / 0.0% | 41.11 / 94.22 / 146.44 / 814 / 0.0% | 40.26 / 76.96 / 148.66 / 803 / 0.0% |
| 100 | 100 | 290.17 / 308.58 / 314.17 / 334 / 0.0% | 103.57 / 208.46 / 274.42 / 602 / 0.0% | 84.35 / 176.39 / 251.37 / 754 / 0.0% | 96.94 / 141.92 / 213.50 / 823 / 0.0% | 89.75 / 132.68 / 182.23 / 825 / 0.0% |
| 10,000 | 1 | 26.86 / 31.59 / 37.64 / 36 / 0.0% | 4.15 / 6.24 / 7.24 / 223 / 0.0% | 2.52 / 3.70 / 3.98 / 394 / 0.0% | 2.13 / 2.95 / 4.00 / 453 / 0.0% | 2.14 / 4.13 / 5.16 / 420 / 0.0% |
| 10,000 | 10 | 72.18 / 88.06 / 95.79 / 135 / 0.0% | 5.82 / 58.95 / 244.03 / 346 / 0.0% | 4.18 / 57.51 / 112.03 / 633 / 0.0% | 3.08 / 82.19 / 136.51 / 644 / 0.0% | 3.32 / 57.24 / 133.04 / 869 / 0.0% |
| 10,000 | 50 | 360.43 / 386.91 / 392.73 / 137 / 0.0% | 55.80 / 122.07 / 218.25 / 692 / 0.0% | 44.43 / 100.45 / 161.32 / 672 / 0.0% | 43.76 / 96.55 / 147.02 / 881 / 0.0% | 49.98 / 99.67 / 163.03 / 740 / 0.0% |
| 10,000 | 100 | 653.09 / 692.58 / 700.18 / 148 / 0.0% | 108.03 / 208.85 / 255.10 / 649 / 0.0% | 89.85 / 197.93 / 276.97 / 779 / 0.0% | 95.02 / 137.31 / 210.28 / 786 / 0.0% | 92.34 / 141.30 / 231.90 / 820 / 0.0% |
| 100,000 | 1 | 143.59 / 161.62 / 175.01 / 7 / 0.0% | 7.03 / 8.45 / 9.18 / 139 / 0.0% | 5.51 / 6.62 / 8.16 / 175 / 0.0% | 4.42 / 6.31 / 9.37 / 208 / 0.0% | 4.59 / 5.67 / 7.37 / 215 / 0.0% |
| 100,000 | 10 | 358.01 / 476.21 / 485.53 / 25 / 0.0% | 15.00 / 76.21 / 170.18 / 318 / 0.0% | 16.00 / 81.36 / 212.12 / 282 / 0.0% | 6.58 / 61.38 / 143.12 / 418 / 0.0% | 6.95 / 62.35 / 90.88 / 453 / 0.0% |

### Other read routes at 10,000 posts

| Request | Concurrency | PHP | Go before | Go after | Rust before | Rust after |
| --- | --- | --- | --- | --- | --- | --- |
| /up | 1 | 2.63 / 3.21 / 5.10 / 368 / 0.0% | 0.20 / 0.30 / 0.72 / 4,385 / 0.0% | 0.15 / 0.28 / 0.61 / 5,097 / 0.0% | 0.09 / 0.53 / 0.91 / 5,141 / 0.0% | 0.11 / 0.28 / 0.49 / 4,732 / 0.0% |
| /up | 10 | 6.64 / 8.54 / 8.77 / 1,393 / 0.0% | 0.59 / 1.24 / 1.53 / 14,214 / 0.0% | 0.50 / 2.12 / 2.41 / 13,905 / 0.0% | 0.51 / 1.18 / 1.41 / 16,010 / 0.0% | 0.63 / 1.66 / 1.86 / 10,608 / 0.0% |
| /posts/<id> | 1 | 9.97 / 11.85 / 12.61 / 97 / 0.0% | 1.59 / 2.26 / 3.27 / 580 / 0.0% | 1.51 / 2.44 / 3.37 / 591 / 0.0% | 1.18 / 1.95 / 2.49 / 725 / 0.0% | 1.67 / 2.88 / 3.36 / 543 / 0.0% |
| /posts/<id> | 10 | 29.05 / 42.00 / 79.99 / 307 / 0.0% | 2.94 / 56.37 / 132.07 / 646 / 0.0% | 3.16 / 55.27 / 186.62 / 505 / 0.0% | 3.17 / 59.01 / 113.00 / 618 / 0.0% | 2.66 / 81.25 / 136.88 / 633 / 0.0% |
| /posts?search=post+0000 | 1 | 22.36 / 25.22 / 27.92 / 44 / 0.0% | 19.84 / 22.64 / 24.37 / 50 / 0.0% | 12.21 / 14.08 / 15.59 / 80 / 0.0% | 13.28 / 14.90 / 15.98 / 74 / 0.0% | 8.87 / 10.71 / 11.69 / 110 / 0.0% |
| /posts?search=post+0000 | 10 | 55.09 / 65.93 / 76.48 / 176 / 0.0% | 161.19 / 279.26 / 287.12 / 58 / 0.0% | 102.24 / 132.10 / 160.05 / 95 / 0.0% | 26.41 / 60.19 / 131.80 / 287 / 0.0% | 23.27 / 50.08 / 135.23 / 339 / 0.0% |
| /posts?published=1 | 1 | 25.90 / 28.13 / 34.75 / 38 / 0.0% | 3.88 / 6.75 / 7.43 / 227 / 0.0% | 2.58 / 3.71 / 4.90 / 374 / 0.0% | 2.01 / 2.83 / 5.96 / 461 / 0.0% | 2.58 / 3.87 / 4.28 / 375 / 0.0% |
| /posts?published=1 | 10 | 67.27 / 76.73 / 84.65 / 145 / 0.0% | 5.66 / 58.51 / 367.27 / 254 / 0.0% | 3.75 / 56.01 / 134.31 / 637 / 0.0% | 3.07 / 39.39 / 86.86 / 819 / 0.0% | 3.42 / 58.23 / 87.89 / 700 / 0.0% |
| /posts?sortBy=title&direction=asc | 1 | 22.05 / 24.27 / 31.13 / 45 / 0.0% | 15.44 / 23.99 / 33.25 / 59 / 0.0% | 2.56 / 3.79 / 4.70 / 373 / 0.0% | 8.73 / 10.79 / 11.79 / 111 / 0.0% | 1.97 / 2.89 / 4.42 / 482 / 0.0% |
| /posts?sortBy=title&direction=asc | 10 | 55.73 / 63.09 / 75.36 / 176 / 0.0% | 101.63 / 284.54 / 303.10 / 80 / 0.0% | 4.24 / 56.14 / 182.63 / 618 / 0.0% | 99.92 / 106.67 / 112.98 / 103 / 0.0% | 4.27 / 109.85 / 192.88 / 490 / 0.0% |
| Deep page | 1 | 32.89 / 35.50 / 37.90 / 30 / 0.0% | 3.90 / 5.30 / 6.23 / 244 / 0.0% | 2.83 / 3.97 / 5.85 / 341 / 0.0% | 2.26 / 3.17 / 4.28 / 421 / 0.0% | 2.02 / 3.04 / 3.84 / 470 / 0.0% |
| Deep page | 10 | 88.40 / 114.14 / 117.77 / 107 / 0.0% | 8.01 / 83.92 / 133.16 / 503 / 0.0% | 4.49 / 57.59 / 109.26 / 633 / 0.0% | 3.39 / 39.87 / 109.27 / 715 / 0.0% | 3.34 / 57.98 / 86.82 / 675 / 0.0% |
| /api/posts (Bearer) | 1 | 27.01 / 32.41 / 46.19 / 36 / 0.0% | 1.73 / 3.54 / 4.45 / 486 / 0.0% | 1.46 / 2.33 / 3.19 / 620 / 0.0% | 0.79 / 1.11 / 3.46 / 1,101 / 0.0% | 0.70 / 1.01 / 1.67 / 1,271 / 0.0% |
| /api/posts (Bearer) | 10 | 63.40 / 88.62 / 96.36 / 138 / 0.0% | 3.75 / 6.02 / 9.61 / 2,433 / 0.0% | 4.14 / 8.09 / 10.66 / 2,135 / 0.0% | 2.11 / 3.90 / 4.19 / 4,418 / 0.0% | 1.46 / 3.03 / 3.47 / 6,065 / 0.0% |
| Managed image | 1 | 0.10 / 0.29 / 0.59 / 5,933 / 0.0% | 1.18 / 2.23 / 2.82 / 676 / 0.0% | 1.05 / 2.00 / 3.04 / 746 / 0.0% | 48.00 / 52.32 / 55.55 / 20 / 0.0% | 47.85 / 51.60 / 52.27 / 21 / 0.0% |
| Managed image | 10 | 0.58 / 1.14 / 1.19 / 14,808 / 0.0% | 2.05 / 55.17 / 108.36 / 831 / 0.0% | 2.15 / 55.78 / 190.98 / 497 / 0.0% | 44.39 / 63.19 / 242.94 / 178 / 0.0% | 44.38 / 55.17 / 90.32 / 204 / 0.0% |

### Selected routes at 100,000 posts

| Request at concurrency 10 | PHP | Go before | Go after | Rust before | Rust after |
| --- | --- | --- | --- | --- | --- |
| /posts?search=post+0000 | 290.53 / 345.75 / 383.83 / 33 / 0.0% | 1,511.15 / 1,763.45 / 1,840.60 / 7 / 0.0% | 1,082.56 / 1,215.45 / 1,241.23 / 9 / 0.0% | 254.02 / 294.71 / 327.87 / 39 / 0.0% | 126.66 / 147.55 / 173.50 / 74 / 0.0% |
| /posts?published=1 | 418.11 / 528.50 / 548.65 / 22 / 0.0% | 14.37 / 74.37 / 171.07 / 350 / 0.0% | 13.21 / 73.40 / 149.17 / 350 / 0.0% | 6.07 / 60.67 / 119.25 / 455 / 0.0% | 5.33 / 85.95 / 90.54 / 516 / 0.0% |
| /posts?sortBy=title&direction=asc | 307.31 / 372.09 / 382.89 / 32 / 0.0% | 671.30 / 691.82 / 715.59 / 15 / 0.0% | 14.21 / 73.73 / 167.94 / 348 / 0.0% | 935.70 / 1,073.38 / 1,078.64 / 10 / 0.0% | 5.89 / 65.12 / 92.82 / 565 / 0.0% |
| Deep page | 613.97 / 823.14 / 907.24 / 15 / 0.0% | 28.08 / 63.53 / 90.34 / 271 / 0.0% | 24.13 / 69.55 / 120.89 / 299 / 0.0% | 9.16 / 60.93 / 118.24 / 497 / 0.0% | 8.55 / 42.21 / 92.13 / 501 / 0.0% |

### Serial writes at 100 posts

| Write | PHP | Go before | Go after | Rust before | Rust after |
| --- | --- | --- | --- | --- | --- |
| create-with-upload | 10.96 / 45.08 / 45.08 / 73 / 0.0% | 3.59 / 5.17 / 5.17 / 257 / 0.0% | 4.41 / 5.30 / 5.30 / 235 / 0.0% | 3.71 / 7.95 / 7.95 / 228 / 0.0% | 3.69 / 11.29 / 11.29 / 235 / 0.0% |
| update | 9.96 / 11.31 / 11.31 / 98 / 0.0% | 1.60 / 2.40 / 2.40 / 592 / 0.0% | 2.39 / 3.49 / 3.49 / 423 / 0.0% | 1.85 / 3.13 / 3.13 / 526 / 0.0% | 2.15 / 3.19 / 3.19 / 462 / 0.0% |
| feature | 9.04 / 10.69 / 10.69 / 110 / 0.0% | 2.09 / 2.75 / 2.75 / 489 / 0.0% | 2.47 / 5.28 / 5.28 / 352 / 0.0% | 1.85 / 2.89 / 2.89 / 505 / 0.0% | 2.01 / 3.89 / 3.89 / 457 / 0.0% |

### Browser and transfer sizes at 100 posts

| App | HTML bytes | Local JS bytes | Local CSS bytes | Cold TTFB ms | Cold load ms | Warm TTFB ms | Warm load ms |
| --- | --- | --- | --- | --- | --- | --- | --- |
| PHP | 78,406 | 1 | 35,476 | 15.20 | 349.10 | 14.90 | 31.80 |
| Go before | 20,628 | 254,491 | 38,945 | 4.10 | 46.80 | 6.10 | 26.30 |
| Go after | 20,627 | 1,240 | 13,810 | 3.90 | 41.80 | 5.50 | 17.70 |
| Rust before | 19,819 | 253,286 | 38,542 | 3.40 | 133.50 | 5.40 | 26.00 |
| Rust after | 19,824 | 1,240 | 13,447 | 3.10 | 119.00 | 3.60 | 14.90 |

### Resource samples

| App at 10,000 posts | Idle RSS MiB | Peak RSS MiB | CPU seconds | Average CPU cores |
| --- | --- | --- | --- | --- |
| PHP before | 237.5 | 249.4 | 168.6 | 1.61 |
| Go before | 38.8 | 99.8 | 98.3 | 1.94 |
| Go after | 38.5 | 87.1 | 32.2 | 1.43 |
| Rust before | 59.0 | 142.3 | 43.3 | 1.03 |
| Rust after | 56.0 | 130.1 | 17.1 | 0.49 |

### Session driver comparison

| App at 10,000 posts | Concurrency | Database sessions | Cookie sessions |
| --- | --- | --- | --- |
| Go | 1 | 2.52 / 3.70 / 3.98 / 394 / 0.0% | 1.39 / 2.42 / 2.83 / 639 / 0.0% |
| Go | 10 | 4.18 / 57.51 / 112.03 / 633 / 0.0% | 4.29 / 7.34 / 8.94 / 2,175 / 0.0% |
| Go | 50 | 44.43 / 100.45 / 161.32 / 672 / 0.0% | 14.86 / 31.83 / 42.05 / 2,845 / 0.0% |
| Go | 100 | 89.85 / 197.93 / 276.97 / 779 / 0.0% | 25.64 / 52.04 / 62.59 / 3,118 / 0.0% |
| Rust | 1 | 2.14 / 4.13 / 5.16 / 420 / 0.0% | 0.81 / 1.02 / 1.20 / 1,149 / 0.0% |
| Rust | 10 | 3.32 / 57.24 / 133.04 / 869 / 0.0% | 1.81 / 5.38 / 7.13 / 4,339 / 0.0% |
| Rust | 50 | 49.98 / 99.67 / 163.03 / 740 / 0.0% | 6.73 / 13.38 / 15.52 / 6,228 / 0.0% |
| Rust | 100 | 92.34 / 141.30 / 231.90 / 820 / 0.0% | 13.19 / 30.05 / 33.71 / 5,786 / 0.0% |

## Bottlenecks and changes

- Go's 10,000-post in-process pprof run attributed 18.6% of sampled CPU to rich-text sanitization in the listing DTO and about 20% to template execution. The listing now reads a narrow projection with an active-category scalar lookup and avoids sanitizing unrendered content. Detail rendering still sanitizes stored legacy HTML. Edit uses the category list already required by the form. The merged English fallback catalogs are built once, and page links are reused.
- Rust's separately instrumented first 30 listing requests spent median 0.591 ms in the post query phase, 0.039 ms extracting paginator metadata and 0.249 ms creating and rendering the view context. The listing now uses a typed projection. The API skips category loads because its contract contains the category ID only. Pagination links come from the framework's serializer on a metadata-only paginator, and the view takes ownership of its JSON object.
- A SQLite A/B/A experiment at 10,000 posts measured the title sort at 5.028, 0.022 and 5.113 ms. The substring-search count measured 5.169, 0.765 and 5.129 ms. Both apps now add an index on `(deleted_at, title)`. SQLite uses it to narrow the title sort and to cover the title-count scan. The leading wildcard still requires a scan. The existing published and created-at indexes remain in use. Keeping exact counts and page links preserves numbered navigation.
- The listing previously sent editor libraries on every page. The common entry now contains layout, confirmations and date formatting. Both form views load a separate editor entry with the original editor-before-app stylesheet order. Local fonts already use font-display swap and Unicode ranges. Keep the same subset loading for localized pages.
- Without an asset proxy, the direct WSL servers returned JS and CSS without content encoding or explicit `Cache-Control` in these runs. Browser requests checked asset transfer with compression advertised. Go keeps hashed Vite assets and Rust keeps its application entry at `/build/app.js`. The separate editor assets remove most listing transfer without changing image cache behavior.
- The PHP browser requested Bunny Fonts and Alpine from unpkg. The Go and Rust listing dependencies were same-origin. The Go checkout also had a development hot marker pointing to `localhost:5173`. The benchmark used freshly built assets and bypassed Herd and proxy layers. Defender remained enabled. Process inspection did not establish its effect on latency. NTFS mount overhead was excluded from the timed environment. Debug-mode `cargo run` is appropriate for development, while the timed Rust binary used the release profile.

## SQL and framework behavior

The SQL samples were gathered separately from the HTTP table. A 10,000-post warm Go list ran five statements plus optional session pruning. One traced request reported 0.15 ms to read the session, 0.40 ms for the count, 0.16 ms for the page, 0.15 ms for categories and 2.58 ms for the session update. The optimized list combines page and category lookup. The Rust list ran five statements including session read and upsert. One isolated trace reported 0.21 ms for session read, 0.39 ms for the count, 0.22 ms for the page, 0.14 ms for categories and 4.79 ms for the upsert. The Rust SQL listener excludes connection acquisition time. The projected list and API remove one relationship statement each. PHP's isolated CLI trace reported 1.02 ms to read the session, 7.10 ms for its count, 10.59 ms for its page, 0.08 ms for the subsequent session lookup and 4.76 ms for the insert. That CLI trace documents queries, and its timings include a separate process context from the warmed FPM requests.

A minimal session probe is a GET route returning a literal response in the normal web stack with `SESSION_DRIVER=database`. Attach Laravel Go's `Options.QueryListener` or Laravel Rust's `db::listen` in an application boot callback, make two requests with the same session cookie, and compare the SQL with `/up`. The framework owns session persistence, including TTL and flash state. Rust's middleware calls its writer even when the application handler leaves the payload alone. Dropping the application's last-filter update would leave the session persistence call intact and change filter restoration. The database driver remains the default. Cookie sessions were tested separately to isolate database session overhead.

The default Go and Rust web routes also run session middleware on managed-image reads. Those image routes retain their active-post checks. Uploads retain the validation, file-size and decoded-image constraints. Rust's SQLite queries execute through SQLx workers, while image decoding still does CPU work inside the async upload path. The small sequential upload test does not isolate large-image decode or allocator behavior under concurrent writes. Rust's paginator link builder is private in 0.1.2. A local reproduction can map a `Paginator<T>` to `Paginator<()>` and compare the serialized `links` with the original. This implementation uses the same link-window rules without serializing post bodies.

## Scope and interpretation

The application responses and server model explain part of the cross-stack gap. The PHP baseline transfers a larger HTML document and uses four adaptive request workers, while the compiled frameworks have their own concurrency and rendering models. Nginx serves PHP's image directly, whereas the two compiled apps authorize managed access against the current post state. The index adds work to inserts and title updates. Serial write samples show that trade-off and have limited tail resolution. Search still visits matching index entries and deep OFFSET pagination still traverses preceding entries. High-concurrency listing performance remains sensitive to session writes and shared WSL scheduling. The timings describe this hardware, fixture, application code and configuration.

Peak and idle values below are process working-set sums after the initial warm-up. PHP workers share memory, so the summed RSS can count shared pages more than once. CPU seconds include the route matrix and warm-up at that size. Resource sampling ran every 200 ms. Browser navigation readings include local client execution and external resource effects. Browser screenshots and existing browser tests checked CRUD flows and localized layouts.

## Verification

- `cargo test --locked --all-targets` passed eight unit and ten integration tests. `cargo fmt --all -- --check` and `cargo clippy --locked --all-targets --all-features -- -D warnings` passed.
- `npm run build`, the editor entry syntax check and `npm run test:browser` passed. Playwright passed three tests and skipped the optional PHP screenshot capture. Editor borders, padding, backgrounds and font sizes matched the baseline in Chromium.
- The authenticated API payload's canonical digest matched before and after at all three fixture sizes, including pagination metadata. Listing, detail, filter, sort and pagination IDs also matched.
- The standalone literal web route ran a session SELECT and UPDATE, while the health route issued zero SQL statements. The instrumented profiler measured the query, paginator and template phases; it did not collect a Rust per-allocation trace.
