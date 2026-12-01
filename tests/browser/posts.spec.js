import { expect, test, devices } from '@playwright/test';
import { mkdir } from 'node:fs/promises';
import { resolve } from 'node:path';

const screenshotDir = resolve(process.env.CRUD_SCREENSHOT_DIR || 'test-results/browser/screenshots');

async function screenshot(page, name) {
    await mkdir(screenshotDir, { recursive: true });
    await page.screenshot({ path: resolve(screenshotDir, name), fullPage: true, animations: 'disabled' });
}

async function coverImage(page, color) {
    const base64 = await page.evaluate(fill => {
        const image = document.createElement('canvas');
        image.width = 320;
        image.height = 180;
        const context = image.getContext('2d');
        context.fillStyle = fill;
        context.fillRect(0, 0, image.width, image.height);
        context.fillStyle = '#b91c1c';
        context.fillRect(32, 32, 80, 80);
        return image.toDataURL('image/png').split(',')[1];
    }, color);
    return { name: 'cover.png', mimeType: 'image/png', buffer: Buffer.from(base64, 'base64') };
}

test('creates, validates, uploads, edits, features and deletes a post', async ({ page }) => {
    const suffix = Date.now();
    const title = `Browser CRUD ${suffix}`;
    const updated = `${title} updated`;
    await page.goto('/posts');
    await page.getByRole('link', { name: 'Create Post' }).first().click();
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Create Post');
    await expect(page.locator('trix-editor')).toBeVisible();
    await screenshot(page, 'create-desktop.png');
    await page.getByRole('button', { name: 'Save Post' }).click();
    await expect(page.getByRole('alert')).toContainText('Check the highlighted fields.');
    await expect(page.getByLabel('Title', { exact: true })).toHaveAttribute('aria-invalid', 'true');
    await screenshot(page, 'validation-desktop.png');

    await page.getByLabel('Title', { exact: true }).fill(title);
    await expect(page.getByLabel('Slug')).toHaveValue(`browser-crud-${suffix}`);
    await page.getByLabel('Description').fill('Created through the browser with an actual PNG.');
    await page.getByRole('combobox', { name: 'Category', exact: true }).selectOption({ index: 1 });
    await page.getByLabel('Published At').fill('2024-01-01T12:00');
    await page.locator('trix-editor').fill('A rich-text post from the browser.');
    await page.getByLabel('Upload an image').setInputFiles(await coverImage(page, '#f5f5f4'));
    await expect(page.getByRole('img', { name: 'Image preview' })).toBeVisible();
    await expect.poll(() => page.locator('[data-image-preview]').evaluate(img => img.naturalWidth)).toBe(320);
    await page.getByRole('button', { name: 'Save Post' }).click();
    await expect(page).toHaveURL(/\/posts(?:\?|$)/);
    await expect(page.getByRole('status')).toContainText(/created/i);

    const search = page.getByRole('searchbox');
    await search.fill(title);
    await page.getByRole('button', { name: 'Search' }).click();
    await expect(page.locator('tbody tr')).toHaveCount(1);
    await page.getByRole('link', { name: title, exact: true }).click();
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(title);
    const cover = page.getByRole('img', { name: title });
    await expect.poll(() => cover.evaluate(img => img.naturalWidth)).toBe(320);
    const originalImage = await cover.getAttribute('src');
    await screenshot(page, 'post-desktop.png');

    await page.getByRole('link', { name: 'Edit', exact: true }).click();
    await expect(page.locator('[data-image-preview]')).toHaveAttribute('src', originalImage);
    await page.getByLabel('Title', { exact: true }).fill(updated);
    await page.getByRole('button', { name: 'Update Post' }).click();
    await expect(page.getByRole('status')).toContainText(/updated/i);
    expect(new URL(page.url()).searchParams.get('search')).toBe(title);
    await page.getByRole('link', { name: updated, exact: true }).click();
    await expect(page.getByRole('img', { name: updated })).toHaveAttribute('src', originalImage);
    await page.getByRole('link', { name: 'Edit', exact: true }).click();
    await page.getByLabel('Upload an image').setInputFiles(await coverImage(page, '#d6d3d1'));
    await page.getByRole('button', { name: 'Update Post' }).click();
    await page.getByRole('link', { name: updated, exact: true }).click();
    await expect(page.getByRole('img', { name: updated })).not.toHaveAttribute('src', originalImage);

    await page.getByRole('button', { name: 'Feature', exact: true }).click();
    await expect(page.locator('.detail-meta .badge.featured')).toHaveText('Featured');
    await page.getByRole('button', { name: 'Unfeature', exact: true }).click();
    await expect(page.locator('.detail-meta .badge.regular')).toHaveText('Regular');
    page.once('dialog', dialog => dialog.dismiss());
    await page.getByRole('button', { name: 'Delete', exact: true }).click();
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(updated);
    page.once('dialog', dialog => dialog.accept());
    await page.getByRole('button', { name: 'Delete', exact: true }).click();
    await expect(page.getByRole('status')).toContainText(/deleted/i);
    await expect(page.getByRole('heading', { name: 'No posts found' })).toBeVisible();
});

test('paginates and sorts seeded posts and remembers the active filters', async ({ page }) => {
    await page.goto('/posts');
    await expect(page.locator('tbody .post-title')).toHaveCount(10);
    await screenshot(page, 'posts-desktop.png');
    await page.locator('thead').getByRole('link', { name: 'Title' }).click();
    const firstAsc = await page.locator('tbody .post-title').first().textContent();
    await expect(page).toHaveURL(/sortBy=title/);
    await expect(page.locator('th[aria-sort=ascending]')).toHaveText(/Title/);
    await page.locator('thead').getByRole('link', { name: 'Title' }).click();
    await expect(page).toHaveURL(/direction=desc/);
    await expect(page.locator('th[aria-sort=descending]')).toHaveText(/Title/);
    await expect(page.locator('tbody .post-title').first()).not.toHaveText(firstAsc);
    await page.locator('[rel=next]').click();
    await expect(page).toHaveURL(/page=2/);
    await expect(page).toHaveURL(/sortBy=title/);
    await expect(page.locator('nav [aria-current=page]')).toHaveText('2');
    await page.getByRole('link', { name: 'Published Posts' }).click();
    await expect(page).toHaveURL(/published=1/);
    await expect(page).not.toHaveURL(/page=2/);
    await expect(page.getByRole('link', { name: 'All Posts' })).toBeVisible();
});

test('switches languages on mobile, persists Arabic and renders RTL', async ({ browser, baseURL }) => {
    const context = await browser.newContext({ ...devices['Pixel 7'], baseURL });
    const page = await context.newPage();
    try {
        await page.goto('/posts?sortBy=title&direction=asc');
        await expect(page.getByRole('heading', { name: 'Posts', exact: true })).toBeVisible();
        await expect.poll(() => page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(412);
        await screenshot(page, 'posts-mobile.png');
        await page.locator('summary').click();
        await page.getByRole('link', { name: 'Français' }).click();
        await expect(page.getByRole('heading', { name: 'Articles', exact: true })).toBeVisible();
        await page.locator('summary').click();
        await page.getByRole('link', { name: 'العربية' }).click();
        await expect(page.locator('html')).toHaveAttribute('lang', 'ar');
        await expect(page.locator('html')).toHaveAttribute('dir', 'rtl');
        await expect(page).toHaveURL(/sortBy=title/);
        await expect(page.getByRole('heading', { name: 'المقالات', exact: true })).toBeVisible();
        await page.reload();
        await expect(page.locator('html')).toHaveAttribute('dir', 'rtl');
        await expect.poll(() => page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(412);
        await screenshot(page, 'posts-mobile-arabic.png');
    } finally {
        await context.close();
    }
});

test('captures the original PHP screens for visual comparison', async ({ page }) => {
    test.skip(!process.env.PHP_REFERENCE_URL, 'Set PHP_REFERENCE_URL to compare the original screens.');
    const original = process.env.PHP_REFERENCE_URL;
    await page.goto(new URL('/posts', original).href);
    await expect(page.getByRole('heading', { name: 'Posts', exact: true })).toBeVisible();
    await screenshot(page, 'php-posts-desktop.png');
    await page.goto(new URL('/posts/create', original).href);
    await expect(page.getByRole('heading', { name: 'Create Post', exact: true })).toBeVisible();
    await screenshot(page, 'php-create-desktop.png');
    const mobile = await page.context().browser().newContext({ ...devices['Pixel 7'] });
    try {
        const mobilePage = await mobile.newPage();
        await mobilePage.goto(new URL('/posts', original).href);
        await expect(mobilePage.getByRole('heading', { name: 'Posts', exact: true })).toBeVisible();
        await screenshot(mobilePage, 'php-posts-mobile.png');
    } finally {
        await mobile.close();
    }
});
