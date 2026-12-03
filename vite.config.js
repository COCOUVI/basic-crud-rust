import { defineConfig } from 'vite';

export default defineConfig({
    base: '/build/',
    build: {
        assetsInlineLimit: 0,
        outDir: 'public/build',
        emptyOutDir: true,
        rollupOptions: {
            input: {
                app: 'resources/frontend/app.js',
                'post-form': 'resources/frontend/post-form.js',
            },
            output: {
                entryFileNames: '[name].js',
                assetFileNames: ({ names }) => names.some(name => name === 'app.css' || name === 'post-form.css')
                    ? '[name][extname]'
                    : names.some(name => name.endsWith('.woff2'))
                        ? 'fonts/[name]-[hash][extname]'
                        : 'assets/[name]-[hash][extname]',
            },
        },
    },
    publicDir: false,
});
