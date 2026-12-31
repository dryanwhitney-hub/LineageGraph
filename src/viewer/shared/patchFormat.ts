export const LGPATCH_MAGIC = 'LGPATCH1' as const;
export const LGPATCH_VERSION = 1 as const;
export const LGPATCH_BEGIN = '--- LGPATCH1-BEGIN ---';
export const LGPATCH_END = '--- LGPATCH1-END ---';

export type TicketKind = 'person' | 'spouse' | 'child' | 'parents_gap' | 'note';

export interface TicketFieldChange {
  old?: string;
  next: string;
}

export interface UpdateTicket {
  ticketId: string;
  createdAt: string;
  source: 'pwa_mobile' | 'kiosk_local';
  treeId: string;
  exportDateIso: string;
  targetPersonId?: string;
  targetHenryCode: string;
  targetDisplayName: string;
  targetSnapshotHash: string;
  kind: TicketKind;
  changes: Record<string, TicketFieldChange>;
  newEntity?: Record<string, string>;
  note?: string;
  senderName?: string;
  senderContact?: string;
}

export interface LgPatchBundle {
  magic: typeof LGPATCH_MAGIC;
  version: typeof LGPATCH_VERSION;
  treeId: string;
  exportedAt: string;
  tickets: UpdateTicket[];
}

export function generateTicketId(): string {
  if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
    return crypto.randomUUID();
  }
  const bytes = new Uint8Array(16);
  if (typeof crypto !== 'undefined' && typeof crypto.getRandomValues === 'function') {
    crypto.getRandomValues(bytes);
  } else {
    for (let i = 0; i < 16; i++) bytes[i] = Math.floor(Math.random() * 256);
  }
  bytes[6] = (bytes[6] & 0x0f) | 0x40;
  bytes[8] = (bytes[8] & 0x3f) | 0x80;
  const hex = Array.from(bytes, b => b.toString(16).padStart(2, '0')).join('');
  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
}

/**
 * Deterministic short FNV-1a hex hash of sorted target fields for conflict detection
 * when reviewing guest tickets against the live SQLite database.
 */
export function computeTicketSnapshotHash(
  fields: Record<string, string | undefined | null>
): string {
  const keys = Object.keys(fields).sort();
  const canonical = keys.map(k => `${k}=${(fields[k] || '').trim()}`).join('|');
  let h = 2166136261;
  for (let i = 0; i < canonical.length; i++) {
    h ^= canonical.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return (h >>> 0).toString(16).padStart(8, '0');
}

export async function sha256Hex(input: string): Promise<string> {
  const data = new TextEncoder().encode(input);
  const digest = await crypto.subtle.digest('SHA-256', data);
  return Array.from(new Uint8Array(digest), b => b.toString(16).padStart(2, '0')).join('');
}

function utf8ToBase64Url(text: string): string {
  const bytes = new TextEncoder().encode(text);
  const chunks: string[] = [];
  const chunkSize = 0x8000;
  for (let i = 0; i < bytes.length; i += chunkSize) {
    chunks.push(String.fromCharCode(...bytes.subarray(i, i + chunkSize)));
  }
  return btoa(chunks.join('')).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

function base64UrlToUtf8(b64url: string): string {
  const cleaned = b64url.replace(/\s+/g, '').replace(/-/g, '+').replace(/_/g, '/');
  const padded = cleaned + '='.repeat((4 - (cleaned.length % 4)) % 4);
  const binary = atob(padded);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) {
    bytes[i] = binary.charCodeAt(i);
  }
  return new TextDecoder('utf-8').decode(bytes);
}

function isValidTicket(val: unknown): val is UpdateTicket {
  if (!val || typeof val !== 'object') return false;
  const obj = val as Record<string, unknown>;
  const validKinds = new Set<string>(['person', 'spouse', 'child', 'parents_gap', 'note']);
  return (
    typeof obj.ticketId === 'string' &&
    obj.ticketId.trim().length > 0 &&
    typeof obj.kind === 'string' &&
    validKinds.has(obj.kind) &&
    typeof obj.targetHenryCode === 'string' &&
    typeof obj.targetDisplayName === 'string'
  );
}

export function encodePatchBlock(ticket: UpdateTicket): string {
  const encoded = utf8ToBase64Url(JSON.stringify(ticket));
  return `${LGPATCH_BEGIN}\n${encoded}\n${LGPATCH_END}`;
}

export function decodePatchBlocks(rawText: string): UpdateTicket[] {
  const results: UpdateTicket[] = [];
  const escapedBegin = LGPATCH_BEGIN.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const escapedEnd = LGPATCH_END.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const regex = new RegExp(`${escapedBegin}([\\s\\S]*?)${escapedEnd}`, 'g');
  let match: RegExpExecArray | null;
  while ((match = regex.exec(rawText)) !== null) {
    try {
      const jsonStr = base64UrlToUtf8(match[1]);
      const parsed = JSON.parse(jsonStr);
      if (isValidTicket(parsed)) {
        results.push(parsed);
      }
    } catch {
      // skip malformed block
    }
  }
  return results;
}

export function serializePatchBundle(treeId: string, tickets: UpdateTicket[]): string {
  const bundle: LgPatchBundle = {
    magic: LGPATCH_MAGIC,
    version: LGPATCH_VERSION,
    treeId,
    exportedAt: new Date().toISOString(),
    tickets,
  };
  return JSON.stringify(bundle, null, 2);
}

export function parsePatchInput(rawInput: string): UpdateTicket[] {
  const trimmed = (rawInput || '').trim();
  if (!trimmed) return [];

  // 1. Try JSON bundle or single ticket JSON
  if (trimmed.startsWith('{') || trimmed.startsWith('[')) {
    try {
      const parsed = JSON.parse(trimmed);
      if (parsed && typeof parsed === 'object' && !Array.isArray(parsed)) {
        const obj = parsed as Record<string, unknown>;
        if (obj.magic === LGPATCH_MAGIC && Array.isArray(obj.tickets)) {
          return obj.tickets.filter(isValidTicket);
        }
        if (isValidTicket(obj)) {
          return [obj];
        }
      } else if (Array.isArray(parsed)) {
        return parsed.filter(isValidTicket);
      }
    } catch {
      // fall through to block extraction
    }
  }

  // 2. Extract embedded LGPATCH1 blocks (e.g. from pasted WhatsApp / Email conversations)
  return decodePatchBlocks(trimmed);
}
