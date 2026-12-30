import { defineConfig, type Plugin } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

/** Writes `version.js` for the service worker: the files the app is made of, and a name for this
 * version of them. It's a digest of the page alone, but changes with any file: the page has the
 * script's name in it, and the script the others', and each name has a digest of its file. */
const version: Plugin = {
  name: 'version',
  apply: 'build',
  enforce: 'post',
  async generateBundle(_options, bundle) {
    const { ['index.html']: page, ...rest } = bundle;
    if (page?.type !== 'asset') throw new Error('no index.html in the build');
    const digest = await crypto.subtle.digest(
      'SHA-256',
      new TextEncoder().encode(`${page.source}`),
    );
    const name = btoa(String.fromCharCode(...new Uint8Array(digest)));
    // The page by its address, and the values, which aren't part of the build
    const files = ['./', 'values.bin', ...Object.keys(rest)];
    this.emitFile({
      type: 'asset',
      fileName: 'version.js',
      source: `const VERSION = ${JSON.stringify(name)};\nconst FILES = ${JSON.stringify(files)};\n`,
    });
  },
};

export default defineConfig({
  plugins: [svelte(), version],
  // Relative paths, so the app works wherever it's served from, such as a GitHub Pages project
  base: './',
});
