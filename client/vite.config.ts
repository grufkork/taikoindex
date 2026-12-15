import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

export default defineConfig({
	plugins: [
		sveltekit({
			compilerOptions: {
				// Force runes mode for the project, except for libraries. Can be removed in svelte 6.
				runes: ({ filename }) =>
					filename.split(/[/\\]/).includes('node_modules') ? undefined : true
			},

			// Built as a single-page app, served by the Rust server.
			adapter: adapter({ fallback: 'index.html' })
		})
	],
	server: {
		// During `bun run dev`, forward the API to the Rust server.
		proxy: {
			'/api': 'http://localhost:9001',
		}
	},
    build: {
        minify: false,
        sourcemap: true,
    }
});
