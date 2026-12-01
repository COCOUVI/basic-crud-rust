import { defineConfig } from '@playwright/test';

export default defineConfig({
    testDir: '.',
    outputDir: '../../test-results/browser',
    fullyParallel: false,
    workers: 1,
    timeout: 45_000,
    reporter: 'list',
    use: {
        baseURL: process.env.BROWSER_BASE_URL || 'http://127.0.0.1:8000',
        browserName: 'chromium',
        viewport: { width: 1440, height: 1080 },
        screenshot: 'only-on-failure',
        trace: 'retain-on-failure',
    },
});
