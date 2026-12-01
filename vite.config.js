import { defineConfig } from 'vite';

export default defineConfig({
    base: '/build/',
    build: {
        assetsInlineLimit: 0,
        outDir: 'public/build',
        emptyOutDir: true,
        rollupOptions: {
            input: 'resources/frontend/app.js',
            output: {
                entryFileNames: 'app.js',
                assetFileNames: ({ names }) => names.includes('app.css')
                    ? 'app.css'
                    : 'fonts/[name]-[hash][extname]',
            },
        },
    },
    publicDir: false,
});
