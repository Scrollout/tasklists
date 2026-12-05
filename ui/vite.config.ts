import { paraglideVitePlugin } from '@inlang/paraglide-js';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

const API_ORIGIN = 'http://localhost:8080';

export default defineConfig({
  plugins: [
    paraglideVitePlugin({ project: './project.inlang', outdir: './src/lib/paraglide' }),
    sveltekit(),
  ],
  server: {
    proxy: {
      '/api': API_ORIGIN,
      '/health': API_ORIGIN,
    },
  },
});
