import type { LgviewEnvelope } from './shared/lgviewFormat';

const DB_NAME = 'lineagegraph_viewer_v1';
const DB_VERSION = 1;
const STORE_TREES = 'trees';
const STORE_SHARED = 'shared_files';

export interface StoredTreeRecord {
  treeId: string;
  treeLabel: string;
  createdAt: string;
  updatedAt: number;
  envelope: LgviewEnvelope;
  cryptoKey?: CryptoKey;
  myHenryCode?: string;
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
