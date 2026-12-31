const CACHE_NAME = 'lineagegraph-viewer-v4';

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches.open(CACHE_NAME).then((cache) =>
      cache.addAll([
        './',
        './index.html',
        './manifest.webmanifest',
        './icons/icon-192.png',
        './icons/icon-512.png',
      ]).catch(() => undefined)
    )
  );
  self.skipWaiting();
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches.keys().then((keys) =>
      Promise.all(
        keys.filter((k) => k !== CACHE_NAME).map((k) => caches.delete(k))
      )
    )
  );
  self.clients.claim();
});

function saveSharedTextToIdb(text) {
  return new Promise((resolve, reject) => {
    const req = indexedDB.open('lineagegraph_viewer_v1', 2);
    req.onupgradeneeded = () => {
      const db = req.result;
      if (!db.objectStoreNames.contains('trees')) {
        db.createObjectStore('trees', { keyPath: 'treeId' });
      }
      if (!db.objectStoreNames.contains('shared_files')) {
        db.createObjectStore('shared_files');
      }
      if (!db.objectStoreNames.contains('tickets')) {
        db.createObjectStore('tickets', { keyPath: 'ticketId' });
      }
    };
    req.onsuccess = () => {
      const db = req.result;
      const tx = db.transaction('shared_files', 'readwrite');
      tx.objectStore('shared_files').put(text, 'pending');
      tx.oncomplete = () => resolve();
      tx.onerror = () => reject(tx.error);
    };
    req.onerror = () => reject(req.error);
  });
}

self.addEventListener('fetch', (event) => {
  const url = new URL(event.request.url);

  // Android Web Share Target: receive .lgview file from WhatsApp and store in IndexedDB
  if (event.request.method === 'POST' && url.pathname.endsWith('/share-target')) {
    event.respondWith(
      (async () => {
        try {
          const formData = await event.request.formData();
          const file = formData.get('lgview');
          if (file && typeof file.text === 'function') {
            const text = await file.text();
            await saveSharedTextToIdb(text);
          }
        } catch {
          // fall through to viewer
        }
        return Response.redirect('./?shared=1', 303);
      })()
    );
    return;
  }

  if (event.request.method !== 'GET') return;

  // Network-first for tree.lgview; never persist ram_only envelopes in SW cache
  if (url.pathname.endsWith('/tree.lgview')) {
    event.respondWith(
      fetch(event.request)
        .then(async (res) => {
          if (res.ok) {
            const cloneForInspect = res.clone();
            const cloneForCache = res.clone();
            try {
              const txt = await cloneForInspect.text();
              if (/"cachePolicy"\s*:\s*"ram_only"/.test(txt)) {
                const c = await caches.open(CACHE_NAME);
                await c.delete(event.request);
              } else {
                const c = await caches.open(CACHE_NAME);
                await c.put(event.request, cloneForCache);
              }
            } catch {
              // ignore cache inspection failures
            }
          }
          return res;
        })
        .catch(() => caches.match(event.request))
    );
    return;
  }

  // Network-first for HTML navigation (so hosted updates arrive when online, cached offline)
  if (
    event.request.mode === 'navigate' ||
    url.pathname.endsWith('/index.html') ||
    url.pathname.endsWith('/')
  ) {
    event.respondWith(
      fetch(event.request)
        .then((res) => {
          if (res.ok) {
            const clone = res.clone();
            caches.open(CACHE_NAME).then((c) => c.put(event.request, clone));
          }
          return res;
        })
        .catch(() => caches.match(event.request))
    );
    return;
  }

  // Stale-while-revalidate / cache-first for static viewer shell & assets
  event.respondWith(
    caches.match(event.request).then((cached) => {
      const networkFetch = fetch(event.request)
        .then((res) => {
          if (res && res.ok && url.origin === self.location.origin) {
            const clone = res.clone();
            caches.open(CACHE_NAME).then((c) => c.put(event.request, clone));
          }
          return res;
        })
        .catch(() => cached);
      return cached || networkFetch;
    })
  );
});
