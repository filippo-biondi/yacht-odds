import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

export default defineConfig({
  plugins: [svelte()],
  // Relative paths, so the app works wherever it's served from, such as a GitHub Pages project
  base: './',
});
