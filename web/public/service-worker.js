// Keeps the app on the device, for it to open at once and without a connection. The files of a
// version are kept together, and the app is served from them alone: a newer version is fetched
// beside the one in use, and takes its place once it's whole.

// VERSION, which names it, and FILES, which it's made of: vite.config.ts writes them
importScripts('version.js');

// With the app's name, as the caches are shared with the other apps at the same address
const PREFIX = 'yacht-odds-';
const CACHE = PREFIX + VERSION;

async function keepFiles() {
  const cache = await caches.open(CACHE);
  // Asking the server whether the browser's own copy of each is still good
  await cache.addAll(FILES.map((file) => new Request(file, { cache: 'no-cache' })));
  // Rather than wait for the version in use to be closed
  await self.skipWaiting();
}

async function dropOlder() {
  const names = await caches.keys();
  const older = names.filter((name) => name.startsWith(PREFIX) && name !== CACHE);
  await Promise.all(older.map((name) => caches.delete(name)));
}

async function serve(request) {
  const cache = await caches.open(CACHE);
  // The same for every request, whatever the server says its answers vary by
  const kept = await cache.match(request, { ignoreVary: true });
  return kept ?? fetch(request);
}

self.addEventListener('install', (event) => event.waitUntil(keepFiles()));
self.addEventListener('activate', (event) => event.waitUntil(dropOlder()));
self.addEventListener('fetch', (event) => event.respondWith(serve(event.request)));
