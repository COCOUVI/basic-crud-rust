import { createHash } from 'node:crypto';
import { mkdirSync, statSync, unlinkSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { DatabaseSync } from 'node:sqlite';
import { crc32, deflateSync } from 'node:zlib';

const [app, database, count, uploads] = process.argv.slice(2);
const rows = Number(count);
if (!['php', 'go', 'rust'].includes(app) || !database || !uploads ||
    !Number.isSafeInteger(rows) || rows < 1 || rows > 100_000) {
    throw new Error('Usage: node docs/benchmark-seed.mjs php|go|rust MIGRATED_DB POST_COUNT PUBLIC_POSTS_DIR');
}
if (!statSync(database).isFile()) throw new Error('Use a migrated SQLite file.');
const db = new DatabaseSync(database);
for (const table of ['categories', 'posts', 'users']) {
    if (db.prepare(`SELECT 1 FROM ${table} LIMIT 1`).get()) throw new Error(`${table} must be empty.`);
}

const token = 'crud-disposable-benchmark-token-1234567890';
const hash = createHash('sha256').update(token).digest('hex');
const cover = (app === 'go' ? 'b'.repeat(40) : 'e97d0ad8-642a-4e87-8a68-5c7edd36f68c') + '.png';
const coverPath = join(uploads, cover);
const timestamp = '2024-01-01 12:00:00';
const content = '<p>Deterministic <strong>benchmark markup</strong> with <a href="https://example.invalid/item">text</a> and <em>formatting</em>.</p>'.repeat(12);

function pngChunk(type, bytes) {
    const prefix = Buffer.alloc(8);
    prefix.writeUInt32BE(bytes.length);
    prefix.write(type, 4, 4, 'ascii');
    const suffix = Buffer.alloc(4);
    suffix.writeUInt32BE(crc32(Buffer.concat([prefix.subarray(4), bytes])));
    return Buffer.concat([prefix, bytes, suffix]);
}

const width = 320;
const height = 180;
const header = Buffer.alloc(13);
header.writeUInt32BE(width);
header.writeUInt32BE(height, 4);
header[8] = 8;
header[9] = 2;
const pixels = Buffer.alloc(height * (1 + width * 3));
for (let y = 0; y < height; y++) {
    pixels.fill(Buffer.from([0x82, 0x19, 0x1a]), y * (1 + width * 3) + 1, (y + 1) * (1 + width * 3));
}
const png = Buffer.concat([
    Buffer.from('89504e470d0a1a0a', 'hex'),
    pngChunk('IHDR', header),
    pngChunk('IDAT', deflateSync(pixels)),
    pngChunk('IEND', Buffer.alloc(0)),
]);

mkdirSync(uploads, { recursive: true });
writeFileSync(coverPath, png, { flag: 'wx' });
try {
    db.exec('PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; BEGIN');
    const categories = db.prepare('INSERT INTO categories (id, title, created_at, updated_at) VALUES (?, ?, ?, ?)');
    for (let i = 1; i <= 10; i++) {
        categories.run(i, `Category ${String(i).padStart(2, '0')}`, timestamp, timestamp);
    }
    const posts = db.prepare(`INSERT INTO posts
        (id, title, slug, description, content, category_id, tags, is_featured, published_at, created_at, updated_at, image)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)`);
    for (let i = 1; i <= rows; i++) {
        const id = String(i).padStart(6, '0');
        const time = new Date(Date.UTC(2024, 0, 1) + i * 1000).toISOString().slice(0, 19).replace('T', ' ');
        posts.run(i, `Benchmark post ${id}`, `benchmark-post-${id}`, `Deterministic description for post ${id}.`,
            content, (i - 1) % 10 + 1, '["Eloquent","Blade"]', i % 10 === 0 ? 1 : 0,
            i % 5 === 1 ? null : time, time, time, i === rows ? `posts/${cover}` : null);
    }
    const user = ['Benchmark', 'bench@example.invalid', '$2y$10$unused-benchmark-password', timestamp, timestamp];
    if (app === 'php') {
        db.prepare('INSERT INTO users (id, name, email, password, created_at, updated_at) VALUES (1, ?, ?, ?, ?, ?)').run(...user);
        db.prepare(`INSERT INTO personal_access_tokens
            (tokenable_type, tokenable_id, name, token, abilities, created_at, updated_at)
            VALUES (?, 1, 'benchmark', ?, '["*"]', ?, ?)`).run('App\\Models\\User', hash, timestamp, timestamp);
    } else {
        db.prepare('INSERT INTO users (id, name, email, password, created_at, updated_at, api_token) VALUES (1, ?, ?, ?, ?, ?, ?)')
            .run(...user, hash);
    }
    db.exec('ANALYZE; COMMIT');
} catch (error) {
    if (db.isTransaction) db.exec('ROLLBACK');
    unlinkSync(coverPath);
    throw error;
} finally {
    db.close();
}
console.log(JSON.stringify({ posts: rows, categories: 10, cover: `/storage/posts/${cover}`, token }));
