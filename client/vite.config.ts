import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

export default defineConfig({
    plugins: [
        sveltekit({
            adapter: adapter({ fallback: 'index.html' }),
            output: {
                bundleStrategy: 'single'
            }
        })
    ],
    server: {
        proxy: {
            '/get_charts': 'http://localhost:9001',
            '/preview': 'http://localhost:9001',
        }
    },
    build: {
        minify: true,
        // sourcemap: true,
    }
});
