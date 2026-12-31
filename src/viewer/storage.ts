import {
  isLgviewExpired,
  normalizeCachePolicy,
  type LgviewCachePolicy,
  type LgviewEnvelope,
} from './shared/lgviewFormat';
import type { UpdateTicket } from './shared/patchFormat';

const DB_NAME = 'lineagegraph_viewer_v1';
const DB_VERSION = 2;
const STORE_TREES = 'trees';
const STORE_SHARED = 'shared_files';
const STORE_TICKETS = 'tickets';
const MY_START_PREFIX = 'lgv_mystart_';
const KIOSK_TICKETS_PREFIX = 'lgv_kiosk_tickets_';

export interface StoredTreeRecord {
  treeId: string;
  treeLabel: string;
  createdAt: string;
  updatedAt: number;
  envelope: LgviewEnvelope;
  cryptoKey?: CryptoKey;
  myHenryCode?: string;
  cachePolicy?: LgviewCachePolicy;
  expiresAtIso?: string;
}

export function getSavedMyStart(treeId: string): string {
  if (!treeId || typeof localStorage === 'undefined') return '';
  try {
    return (localStorage.getItem(`${MY_START_PREFIX}${treeId}`) || '').trim();
  } catch {
    return '';
  }
}

export function setSavedMyStart(treeId: string, code: string): void {
  if (!treeId || typeof localStorage === 'undefined') return;
  try {
    const clean = (code || '').trim();
    if (clean) {
      localStorage.setItem(`${MY_START_PREFIX}${treeId}`, clean);
    } else {
      localStorage.removeItem(`${MY_START_PREFIX}${treeId}`);
    }
  } catch {
    // ignore storage quota / private mode errors
  }
}

export function clearSavedMyStart(treeId: string): void {
  setSavedMyStart(treeId, '');
}

function openViewerDb(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    if (typeof indexedDB === 'undefined') {
      reject(new Error('INDEXEDDB_UNAVAILABLE'));
      return;
    }
    const req = indexedDB.open(DB_NAME, DB_VERSION);
    req.onupgradeneeded = () => {
      const db = req.result;
      if (!db.objectStoreNames.contains(STORE_TREES)) {
        db.createObjectStore(STORE_TREES, { keyPath: 'treeId' });
      }
      if (!db.objectStoreNames.contains(STORE_SHARED)) {
        db.createObjectStore(STORE_SHARED);
      }
      if (!db.objectStoreNames.contains(STORE_TICKETS)) {
        db.createObjectStore(STORE_TICKETS, { keyPath: 'ticketId' });
      }
    };
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error || new Error('IDB_OPEN_FAILED'));
  });
}

export async function listStoredTrees(): Promise<StoredTreeRecord[]> {
  try {
    const db = await openViewerDb();
    return await new Promise<StoredTreeRecord[]>((resolve, reject) => {
      const tx = db.transaction(STORE_TREES, 'readonly');
      const req = tx.objectStore(STORE_TREES).getAll();
      req.onsuccess = () => {
        const list = (req.result as StoredTreeRecord[]) || [];
        list.sort((a, b) => (b.updatedAt || 0) - (a.updatedAt || 0));
        resolve(list);
      };
      req.onerror = () => reject(req.error);
    });
  } catch {
    return [];
  }
}

export async function getStoredTree(treeId: string): Promise<StoredTreeRecord | null> {
  try {
    const db = await openViewerDb();
    return await new Promise<StoredTreeRecord | null>((resolve, reject) => {
      const tx = db.transaction(STORE_TREES, 'readonly');
      const req = tx.objectStore(STORE_TREES).get(treeId);
      req.onsuccess = () => resolve((req.result as StoredTreeRecord) || null);
      req.onerror = () => reject(req.error);
    });
  } catch {
    return null;
  }
}

export async function saveStoredTree(record: StoredTreeRecord): Promise<void> {
  try {
    const db = await openViewerDb();
    await new Promise<void>((resolve, reject) => {
      const tx = db.transaction(STORE_TREES, 'readwrite');
      tx.objectStore(STORE_TREES).put(record);
      tx.oncomplete = () => resolve();
      tx.onerror = () => reject(tx.error);
    });
  } catch {
    // ignore private browsing quota errors
  }
}

export async function updateStoredTreeMeta(
  treeId: string,
  patch: Partial<Pick<StoredTreeRecord, 'cryptoKey' | 'myHenryCode'>>
): Promise<void> {
  const existing = await getStoredTree(treeId);
  if (!existing) return;
  const updated: StoredTreeRecord = {
    ...existing,
    ...patch,
    updatedAt: Date.now(),
  };
  if ('cryptoKey' in patch && patch.cryptoKey === undefined) {
    delete updated.cryptoKey;
  }
  if ('myHenryCode' in patch && patch.myHenryCode === undefined) {
    delete updated.myHenryCode;
  }
  await saveStoredTree(updated);
}

export async function deleteStoredTree(treeId: string): Promise<void> {
  try {
    const db = await openViewerDb();
    await new Promise<void>((resolve, reject) => {
      const tx = db.transaction(STORE_TREES, 'readwrite');
      tx.objectStore(STORE_TREES).delete(treeId);
      tx.oncomplete = () => resolve();
      tx.onerror = () => reject(tx.error);
    });
  } catch {
    // ignore
  }
}

export async function purgeExpiredStoredTrees(nowMs: number = Date.now()): Promise<string[]> {
  const purged: string[] = [];
  const all = await listStoredTrees();
  for (const rec of all) {
    const policy = normalizeCachePolicy(rec.cachePolicy ?? rec.envelope?.cachePolicy);
    const expiresAt = rec.expiresAtIso ?? rec.envelope?.expiresAtIso;
    if (policy === 'ram_only' || isLgviewExpired(expiresAt, nowMs)) {
      await deleteStoredTree(rec.treeId);
      purged.push(rec.treeId);
    }
  }
  return purged;
}

export async function clearCachedHostedTreeFromSwCache(): Promise<void> {
  if (typeof caches === 'undefined') return;
  try {
    const names = await caches.keys();
    for (const name of names) {
      if (!name.startsWith('lineagegraph-viewer-')) continue;
      const cache = await caches.open(name);
      const reqs = await cache.keys();
      for (const req of reqs) {
        if (new URL(req.url).pathname.endsWith('/tree.lgview')) {
          await cache.delete(req);
        }
      }
    }
  } catch {
    // ignore cache API errors in restricted contexts
  }
}

export async function consumePendingSharedFile(): Promise<string | null> {
  try {
    const db = await openViewerDb();
    return await new Promise<string | null>((resolve, reject) => {
      const tx = db.transaction(STORE_SHARED, 'readwrite');
      const store = tx.objectStore(STORE_SHARED);
      const req = store.get('pending');
      req.onsuccess = () => {
        const val = typeof req.result === 'string' ? req.result : null;
        if (val !== null) {
          store.delete('pending');
        }
        resolve(val);
      };
      req.onerror = () => reject(req.error);
    });
  } catch {
    return null;
  }
}

function readLocalTicketsFallback(treeId: string): UpdateTicket[] {
  if (typeof localStorage === 'undefined') return [];
  try {
    const raw = localStorage.getItem(`${KIOSK_TICKETS_PREFIX}${treeId}`);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? (parsed as UpdateTicket[]) : [];
  } catch {
    return [];
  }
}

function writeLocalTicketsFallback(treeId: string, tickets: UpdateTicket[]): void {
  if (typeof localStorage === 'undefined') return;
  try {
    if (tickets.length === 0) {
      localStorage.removeItem(`${KIOSK_TICKETS_PREFIX}${treeId}`);
    } else {
      localStorage.setItem(`${KIOSK_TICKETS_PREFIX}${treeId}`, JSON.stringify(tickets));
    }
  } catch {
    // ignore storage quota errors
  }
}

export async function saveKioskTicket(ticket: UpdateTicket): Promise<void> {
  try {
    const db = await openViewerDb();
    await new Promise<void>((resolve, reject) => {
      const tx = db.transaction(STORE_TICKETS, 'readwrite');
      tx.objectStore(STORE_TICKETS).put(ticket);
      tx.oncomplete = () => resolve();
      tx.onerror = () => reject(tx.error);
    });
  } catch {
    const existing = readLocalTicketsFallback(ticket.treeId).filter(
      t => t.ticketId !== ticket.ticketId
    );
    existing.unshift(ticket);
    writeLocalTicketsFallback(ticket.treeId, existing);
  }
}

export async function listKioskTickets(treeId: string): Promise<UpdateTicket[]> {
  try {
    const db = await openViewerDb();
    const rows = await new Promise<UpdateTicket[]>((resolve, reject) => {
      const tx = db.transaction(STORE_TICKETS, 'readonly');
      const req = tx.objectStore(STORE_TICKETS).getAll();
      req.onsuccess = () => resolve((req.result as UpdateTicket[]) || []);
      req.onerror = () => reject(req.error);
    });
    return rows
      .filter(t => !treeId || t.treeId === treeId)
      .sort((a, b) => (b.createdAt || '').localeCompare(a.createdAt || ''));
  } catch {
    return readLocalTicketsFallback(treeId).sort((a, b) =>
      (b.createdAt || '').localeCompare(a.createdAt || '')
    );
  }
}

export async function deleteKioskTicket(ticketId: string, treeId: string): Promise<void> {
  try {
    const db = await openViewerDb();
    await new Promise<void>((resolve, reject) => {
      const tx = db.transaction(STORE_TICKETS, 'readwrite');
      tx.objectStore(STORE_TICKETS).delete(ticketId);
      tx.oncomplete = () => resolve();
      tx.onerror = () => reject(tx.error);
    });
  } catch {
    const filtered = readLocalTicketsFallback(treeId).filter(t => t.ticketId !== ticketId);
    writeLocalTicketsFallback(treeId, filtered);
  }
}

export async function clearKioskTickets(treeId: string): Promise<void> {
  try {
    const existing = await listKioskTickets(treeId);
    const db = await openViewerDb();
    await new Promise<void>((resolve, reject) => {
      const tx = db.transaction(STORE_TICKETS, 'readwrite');
      const store = tx.objectStore(STORE_TICKETS);
      for (const t of existing) {
        store.delete(t.ticketId);
      }
      tx.oncomplete = () => resolve();
      tx.onerror = () => reject(tx.error);
    });
  } catch {
    writeLocalTicketsFallback(treeId, []);
  }
}
