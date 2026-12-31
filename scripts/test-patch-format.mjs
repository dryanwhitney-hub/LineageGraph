import assert from 'node:assert/strict';
import {
  computeTicketSnapshotHash,
  decodePatchBlocks,
  encodePatchBlock,
  parsePatchInput,
  serializePatchBundle,
  sha256Hex,
} from '../src/viewer/shared/patchFormat.ts';

// 1. Snapshot hash stability
const h1 = computeTicketSnapshotHash({ birth_date: '1900', given_name: 'Anna' });
const h2 = computeTicketSnapshotHash({ given_name: 'Anna', birth_date: '1900' });
const h3 = computeTicketSnapshotHash({ given_name: 'Anna', birth_date: '1901' });
assert.equal(h1, h2);
assert.notEqual(h1, h3);

// 2. SHA-256 PIN digest
const pinHash = await sha256Hex('2026');
assert.equal(pinHash.length, 64);
assert.equal(pinHash, await sha256Hex('2026'));
assert.notEqual(pinHash, await sha256Hex('2027'));

// 3. Encode/decode multiple embedded WhatsApp blocks across all 5 kinds
const kinds = ['person', 'spouse', 'child', 'parents_gap', 'note'];
const tickets = kinds.map((kind, i) => ({
  ticketId: `tk-${i}`,
  createdAt: '2026-09-12T10:00:00Z',
  source: i % 2 === 0 ? 'pwa_mobile' : 'kiosk_local',
  treeId: 'lg_reunion',
  exportDateIso: '2026-09-01',
  targetPersonId: `@I${i + 1}@`,
  targetHenryCode: `1${i + 1}`,
  targetDisplayName: `Gast ${i + 1} äöüß`,
  targetSnapshotHash: h1,
  kind,
  changes: kind === 'person' ? { birth_place: { old: 'Alt', next: 'Münster' } } : {},
  newEntity: kind === 'parents_gap' ? { father_first_name: 'Karl', father_last_name: 'Test' } : undefined,
  note: `Notiz für ${kind}`,
  senderName: 'Tante Erna',
}));

const whatsappDump = tickets
  .map((tk, i) => `Nachricht ${i + 1}:\n${encodePatchBlock(tk)}\nViele Grüße!`)
  .join('\n\n');

const decodedBlocks = decodePatchBlocks(whatsappDump);
assert.equal(decodedBlocks.length, 5);
assert.deepEqual(
  decodedBlocks.map(t => t.kind),
  kinds
);
assert.equal(decodedBlocks[0].targetDisplayName, 'Gast 1 äöüß');
assert.equal(decodedBlocks[0].changes.birth_place.next, 'Münster');

// 4. Bundle serialization & parsePatchInput
const bundleJson = serializePatchBundle('lg_reunion', tickets);
const parsedBundle = parsePatchInput(bundleJson);
assert.equal(parsedBundle.length, 5);
assert.equal(parsedBundle[3].newEntity?.father_first_name, 'Karl');

// 5. parsePatchInput accepts multi-message text as well
const parsedText = parsePatchInput(whatsappDump);
assert.equal(parsedText.length, 5);

console.log('✓ All WP 4 patch format, UTF-8 block codec & SHA-256 PIN tests passed!');
