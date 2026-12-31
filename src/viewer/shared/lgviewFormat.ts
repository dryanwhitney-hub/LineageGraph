import type { ExportBranchSummary, ExportTreeNode } from '../../utils/exportTreeBuilder';
import type { PrivacyLevel } from './privacyFilter';

export const LGVIEW_MAGIC = 'LGVIEW1' as const;
export const LGVIEW_VERSION = 1 as const;
export const LGVIEW_PBKDF2_ITERATIONS = 310_000;
export const DEFAULT_VIEWER_BASE_URL =
  'https://dryanwhitney-hub.github.io/LineageGraph/viewer/';

export interface LgviewMeta {
  treeId: string;
  titleDe: string;
  titleEn: string;
  defaultLang: 'de' | 'en' | 'fr' | 'pt';
  exportDateIso: string;
  appVersion: string;
  privacyLevel: PrivacyLevel;
  filteredLivingCount: number;
  creatorName: string;
  creatorEmail: string;
  creatorPhone: string;
  enableFeedbackForm: boolean;
  viewerBaseUrl: string;
  backgroundImageDataUrl?: string;
  backgroundImageOpacity?: number;
}

export interface LgviewPayload {
  meta: LgviewMeta;
  rootNode: ExportTreeNode;
  branches: ExportBranchSummary[];
}

export interface LgviewEnvelope {
  magic: typeof LGVIEW_MAGIC;
  version: typeof LGVIEW_VERSION;
  treeId: string;
  treeLabel: string;
  createdAt: string;
  appVersion: string;
  kdf: 'PBKDF2-SHA256';
  iterations: number;
  salt: string;
  iv: string;
  cipher: 'AES-256-GCM';
  compressed: boolean;
  ciphertext: string;
  backgroundImageDataUrl?: string;
  backgroundImageOpacity?: number;
}

function bytesToBase64(bytes: Uint8Array): string {
  const chunks: string[] = [];
  const chunkSize = 0x8000;
  for (let i = 0; i < bytes.length; i += chunkSize) {
    const chunk = bytes.subarray(i, i + chunkSize);
    chunks.push(String.fromCharCode(...chunk));
  }
  return btoa(chunks.join(''));
}

function base64ToBytes(b64: string): Uint8Array {
  const binary = atob(b64);
  const out = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) {
    out[i] = binary.charCodeAt(i);
  }
  return out;
}

function toArrayBuffer(bytes: Uint8Array): ArrayBuffer {
  const copy = new Uint8Array(bytes.byteLength);
  copy.set(bytes);
  return copy.buffer;
}

async function gzipCompress(data: Uint8Array): Promise<{ bytes: Uint8Array; compressed: boolean }> {
  if (typeof CompressionStream === 'undefined') {
    return { bytes: data, compressed: false };
  }
  try {
    const stream = new Blob([toArrayBuffer(data)])
      .stream()
      .pipeThrough(new CompressionStream('gzip'));
    const out = await new Response(stream).arrayBuffer();
    return { bytes: new Uint8Array(out), compressed: true };
  } catch {
    return { bytes: data, compressed: false };
  }
}

async function gzipDecompress(data: Uint8Array): Promise<Uint8Array> {
  if (typeof DecompressionStream === 'undefined') {
    throw new Error('GZIP_UNSUPPORTED');
  }
  const stream = new Blob([toArrayBuffer(data)])
    .stream()
    .pipeThrough(new DecompressionStream('gzip'));
  const out = await new Response(stream).arrayBuffer();
  return new Uint8Array(out);
}

export function computeTreeId(rootId: string, label: string): string {
  const raw = `${rootId || 'root'}::${(label || 'tree').trim().toLowerCase()}`;
  let h = 2166136261;
  for (let i = 0; i < raw.length; i++) {
    h ^= raw.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return `lg_${(h >>> 0).toString(36)}`;
}

export async function deriveLgviewKey(
  password: string,
  salt: Uint8Array,
  iterations: number = LGVIEW_PBKDF2_ITERATIONS,
  extractable: boolean = false
): Promise<CryptoKey> {
  const enc = new TextEncoder();
  const keyMaterial = await crypto.subtle.importKey(
    'raw',
    enc.encode(password),
    'PBKDF2',
    false,
    ['deriveKey']
  );
  return crypto.subtle.deriveKey(
    {
      name: 'PBKDF2',
      salt: toArrayBuffer(salt),
      iterations,
      hash: 'SHA-256',
    },
    keyMaterial,
    { name: 'AES-GCM', length: 256 },
    extractable,
    ['encrypt', 'decrypt']
  );
}

export async function encryptLgviewPayload(
  payload: LgviewPayload,
  password: string
): Promise<LgviewEnvelope> {
  const cleanPwd = password.trim();
  if (!cleanPwd) {
    throw new Error('EMPTY_PASSWORD');
  }
  const salt = crypto.getRandomValues(new Uint8Array(16));
  const iv = crypto.getRandomValues(new Uint8Array(12));
  const key = await deriveLgviewKey(cleanPwd, salt, LGVIEW_PBKDF2_ITERATIONS, false);

  const { backgroundImageDataUrl, backgroundImageOpacity, ...sensitiveMeta } = payload.meta;
  const payloadToEncrypt: LgviewPayload = {
    meta: sensitiveMeta,
    rootNode: payload.rootNode,
    branches: payload.branches,
  };

  const jsonBytes = new TextEncoder().encode(JSON.stringify(payloadToEncrypt));
  const { bytes: plainBytes, compressed } = await gzipCompress(jsonBytes);

  const cipherBuf = await crypto.subtle.encrypt(
    { name: 'AES-GCM', iv: toArrayBuffer(iv) },
    key,
    toArrayBuffer(plainBytes)
  );

  const treeLabel =
    payload.meta.titleDe ||
    payload.meta.titleEn ||
    payload.rootNode.last_name ||
    payload.rootNode.name ||
    'LineageGraph';

  const safeBgUrl =
    typeof backgroundImageDataUrl === 'string' && backgroundImageDataUrl.startsWith('data:image/')
      ? backgroundImageDataUrl
      : undefined;

  return {
    magic: LGVIEW_MAGIC,
    version: LGVIEW_VERSION,
    treeId: payload.meta.treeId,
    treeLabel,
    createdAt: payload.meta.exportDateIso,
    appVersion: payload.meta.appVersion,
    kdf: 'PBKDF2-SHA256',
    iterations: LGVIEW_PBKDF2_ITERATIONS,
    salt: bytesToBase64(salt),
    iv: bytesToBase64(iv),
    cipher: 'AES-256-GCM',
    compressed,
    ciphertext: bytesToBase64(new Uint8Array(cipherBuf)),
    ...(safeBgUrl
      ? {
          backgroundImageDataUrl: safeBgUrl,
          backgroundImageOpacity:
            typeof backgroundImageOpacity === 'number' ? backgroundImageOpacity : undefined,
        }
      : {}),
  };
}

export function serializeLgviewEnvelope(envelope: LgviewEnvelope): Uint8Array {
  return new TextEncoder().encode(JSON.stringify(envelope));
}

export function parseLgviewEnvelope(input: string | Uint8Array): LgviewEnvelope {
  const text =
    typeof input === 'string' ? input : new TextDecoder('utf-8').decode(input);
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    throw new Error('INVALID_LGVIEW_FORMAT');
  }
  if (
    !parsed ||
    typeof parsed !== 'object' ||
    (parsed as LgviewEnvelope).magic !== LGVIEW_MAGIC ||
    (parsed as LgviewEnvelope).version !== LGVIEW_VERSION ||
    typeof (parsed as LgviewEnvelope).ciphertext !== 'string' ||
    typeof (parsed as LgviewEnvelope).salt !== 'string' ||
    typeof (parsed as LgviewEnvelope).iv !== 'string'
  ) {
    throw new Error('INVALID_LGVIEW_FORMAT');
  }
  return parsed as LgviewEnvelope;
}

export async function decryptLgviewWithKey(
  envelope: LgviewEnvelope,
  key: CryptoKey
): Promise<LgviewPayload> {
  const iv = base64ToBytes(envelope.iv);
  const cipherBytes = base64ToBytes(envelope.ciphertext);

  let plainBuf: ArrayBuffer;
  try {
    plainBuf = await crypto.subtle.decrypt(
      { name: 'AES-GCM', iv: toArrayBuffer(iv) },
      key,
      toArrayBuffer(cipherBytes)
    );
  } catch {
    throw new Error('WRONG_PASSWORD');
  }

  let plainBytes: Uint8Array = new Uint8Array(plainBuf);
  if (envelope.compressed) {
    plainBytes = await gzipDecompress(plainBytes);
  }

  const jsonStr = new TextDecoder('utf-8').decode(plainBytes);
  const parsed = JSON.parse(jsonStr) as LgviewPayload;

  if (
    !parsed.meta.backgroundImageDataUrl &&
    typeof envelope.backgroundImageDataUrl === 'string' &&
    envelope.backgroundImageDataUrl.startsWith('data:image/')
  ) {
    parsed.meta.backgroundImageDataUrl = envelope.backgroundImageDataUrl;
    if (typeof envelope.backgroundImageOpacity === 'number') {
      parsed.meta.backgroundImageOpacity = envelope.backgroundImageOpacity;
    }
  }

  return parsed;
}

export async function decryptLgviewEnvelope(
  envelope: LgviewEnvelope,
  password: string
): Promise<{ payload: LgviewPayload; key: CryptoKey }> {
  const cleanPwd = password.trim();
  if (!cleanPwd) {
    throw new Error('WRONG_PASSWORD');
  }
  const salt = base64ToBytes(envelope.salt);
  const iterations =
    typeof envelope.iterations === 'number' && envelope.iterations >= 10_000
      ? envelope.iterations
      : LGVIEW_PBKDF2_ITERATIONS;
  const key = await deriveLgviewKey(cleanPwd, salt, iterations, false);
  const payload = await decryptLgviewWithKey(envelope, key);
  return { payload, key };
}

function randomInt(max: number): number {
  if (!Number.isInteger(max) || max <= 0 || max > 0x1_0000_0000) {
    throw new RangeError(`Invalid randomInt bound: ${max}`);
  }
  if (max === 1) return 0;
  const mask = 0xffff_ffff >>> Math.clz32(max - 1);
  const buf = new Uint32Array(1);
  while (true) {
    crypto.getRandomValues(buf);
    const val = (buf[0] & mask) >>> 0;
    if (val < max) {
      return val;
    }
  }
}

export function generateStrongPassphrase(): string {
  // Pure ASCII international words (no umlauts or diacritics) for easy typing on any phone keyboard
  const words = [
    'Amber', 'Atlas', 'Cedar', 'Coral', 'Crown', 'Delta',
    'Flora', 'Harbor', 'Maple', 'North', 'Olive', 'Pearl',
    'River', 'Solar', 'Spark', 'Stone', 'Tiger', 'Vista',
    'Cloud', 'Forest', 'Garden', 'Island', 'Meadow', 'Silver',
  ];
  const i1 = randomInt(words.length);
  let i2 = randomInt(words.length - 1);
  if (i2 >= i1) {
    i2 += 1;
  }
  const num = 100 + randomInt(900);
  return `${words[i1]}-${words[i2]}-${num}`;
}
