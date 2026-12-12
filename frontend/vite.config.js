import { defineConfig } from 'vite';
import tailwindcss from '@tailwindcss/vite';

export default defineConfig({
    root: '.',
    plugins: [
        tailwindcss(),
    ],
    build: {
        outDir: '../public/assets',
        emptyOutDir: true,
        manifest: true,
        rollupOptions: {
            input: 'src/main.js',
        },
    },
    server: {
        port: 5173,
        proxy: {
            '/api': {
                target: 'http://127.0.0.1:3000',
                changeOrigin: true,
            },
        },
    },
});
