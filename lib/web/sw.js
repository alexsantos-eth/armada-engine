// Service worker: makes the site installable as a PWA and keeps the game's files across deploys.
//
// build-web.sh writes asset-hashes.json ({ "/path": "<content hash>" }) for every file of the
// deploy. All files live in ONE cache, each under the key "<path>?h=<hash>", so a deploy only
// downloads the files whose content changed (a new atlas page, not the 80 MB again) and a hit
// never touches the network. The page, the worker and the manifest are never cached here: they
// are what announces a change. A local run has no asset-hashes.json and caches nothing.

const CACHE = 'iso-files';
const HASHES = '/asset-hashes.json';
const NEVER = new Set(['/sw.js', HASHES, '/index.html', '/manifest.json']);

let hashes = null;

async function loadHashes() {
  if (hashes) {
    return hashes;
  }
  hashes = (async () => {
    try {
      const response = await fetch(HASHES, { cache: 'no-cache' });
      if (response.ok) {
        const parsed = await response.json();
        return typeof parsed === 'object' && parsed ? parsed : {};
      }
    } catch (_) {}
    return {};
  })();
  return hashes;
}

function keyOf(path, hash) {
  return `${path}?h=${hash}`;
}

async function prune(known) {
  const cache = await caches.open(CACHE);
  const live = new Set(Object.entries(known).map(([path, hash]) => keyOf(path, hash)));
  for (const request of await cache.keys()) {
    const url = new URL(request.url);
    if (!live.has(url.pathname + url.search)) {
      await cache.delete(request);
    }
  }
}

self.addEventListener('install', () => self.skipWaiting());

self.addEventListener('activate', (event) => {
  event.waitUntil(
    (async () => {
      for (const name of await caches.keys()) {
        if (name !== CACHE && name.startsWith('iso-')) {
          await caches.delete(name);
        }
      }
      await self.clients.claim();
      const known = await loadHashes();
      if (Object.keys(known).length > 0) {
        await prune(known);
      }
    })(),
  );
});

self.addEventListener('fetch', (event) => {
  const request = event.request;
  const url = new URL(request.url);
  if (request.method !== 'GET' || url.origin !== self.location.origin || NEVER.has(url.pathname)) {
    return;
  }
  if (request.mode === 'navigate') {
    hashes = null;
    event.waitUntil(loadHashes().then((known) => Object.keys(known).length > 0 && prune(known)));
    return;
  }
  event.respondWith(
    (async () => {
      const known = await loadHashes();
      const hash = known[url.pathname];
      if (!hash) {
        return fetch(request);
      }
      const cache = await caches.open(CACHE);
      const key = new Request(new URL(keyOf(url.pathname, hash), self.location.origin));
      const hit = await cache.match(key);
      if (hit) {
        return hit;
      }
      const response = await fetch(request);
      if (response.ok && response.status === 200) {
        event.waitUntil(cache.put(key, response.clone()));
      }
      return response;
    })(),
  );
});
