// Service worker: makes the site installable as a PWA and keeps the game's files after the first
// visit, so a repeat visit does not download the ~80 MB of artwork again.
//
// Every file of one deploy goes in one cache named after the build (build-web.sh replaces the
// placeholder below), so the wasm, its page and its artwork always come from the same deploy. A
// new deploy has a new cache; the old one is dropped when the new worker takes over. A local run
// keeps the placeholder and caches nothing, so edits show up on reload.

const BUILD = '__BUILD_ID__';
const CACHE = `iso-${BUILD}`;
const CACHING = !BUILD.startsWith('__');

self.addEventListener('install', () => self.skipWaiting());

self.addEventListener('activate', (event) => {
  event.waitUntil(
    (async () => {
      for (const name of await caches.keys()) {
        if (name.startsWith('iso-') && name !== CACHE) {
          await caches.delete(name);
        }
      }
      await self.clients.claim();
    })(),
  );
});

self.addEventListener('fetch', (event) => {
  const request = event.request;
  const url = new URL(request.url);
  if (!CACHING || request.method !== 'GET' || url.origin !== self.location.origin) {
    return;
  }
  // Video is fetched with Range requests, which a cached full response cannot answer (iOS refuses it).
  if (request.headers.has('range')) {
    return;
  }
  if (url.pathname === '/sw.js') {
    return;
  }
  event.respondWith(
    (async () => {
      const cache = await caches.open(CACHE);
      const hit = await cache.match(request, { ignoreSearch: false });
      if (hit) {
        return hit;
      }
      const response = await fetch(request);
      if (response.ok && response.status === 200) {
        event.waitUntil(cache.put(request, response.clone()));
      }
      return response;
    })(),
  );
});
