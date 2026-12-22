import { defineConfig } from '@playwright/test';

const PORT = 4173;

export default defineConfig({
  testDir: 'tests',
  fullyParallel: true,
  reporter: 'list',
  use: {
    baseURL: `http://localhost:${PORT}`,
    // Moves show their results at once, but in the tests of the motion itself
    contextOptions: { reducedMotion: 'reduce' },
  },
  // The app as it ships, built anew
  webServer: {
    command: `vite build && vite preview --port ${PORT} --strictPort`,
    port: PORT,
  },
});
