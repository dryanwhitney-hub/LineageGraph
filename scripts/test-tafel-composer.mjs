import assert from 'node:assert/strict';
import jsQR from 'jsqr';
import {
  computeAutoGridPlacements,
  extractNestedQrParts,
} from '../src/domain/design/tafelComposer.ts';
import { createQrMatrix, generateQrSvg } from '../src/utils/eventPrintExport.ts';

// 1. Auto-Grid places unpinned panels cleanly below master bounds with zero overlap
const panels = [
  { anchorPersonId: 'I2', subDocumentId: 's2', name: 'Nordzweig', baseX: 0, baseY: 0, width: 420, height: 280, isPinned: false },
  { anchorPersonId: 'I3', subDocumentId: 's3', name: 'Ostzweig', baseX: 0, baseY: 0, width: 360, height: 340, isPinned: false },
  { anchorPersonId: 'I4', subDocumentId: 's4', name: 'Südzweig', baseX: 0, baseY: 0, width: 500, height: 220, isPinned: false },
  { anchorPersonId: 'I5', subDocumentId: 's5', name: 'Westzweig', baseX: 0, baseY: 0, width: 300, height: 260, isPinned: false },
  { anchorPersonId: 'I6', subDocumentId: 's6', name: 'PinnedZweig', baseX: 999, baseY: 999, width: 200, height: 200, isPinned: true },
];

const masterBounds = { minX: 100, minY: 80, maxX: 900, maxY: 420 };
const placements = computeAutoGridPlacements(panels, masterBounds, {
  gapX: 80,
  gapY: 90,
  masterGapY: 110,
});

assert.equal(placements.length, 4, 'Pinned panel must be excluded from auto-grid');
assert.ok(placements.every(p => p.anchorPersonId !== 'I6'));
assert.ok(placements.every(p => p.targetY >= masterBounds.maxY + 110), 'All panels must start below master tree');

// Verify zero pairwise overlap among placed panels
const rects = placements.map(pl => {
  const src = panels.find(p => p.anchorPersonId === pl.anchorPersonId);
  return { x1: pl.targetX, y1: pl.targetY, x2: pl.targetX + src.width, y2: pl.targetY + src.height, name: src.name };
});
for (let i = 0; i < rects.length; i++) {
  for (let j = i + 1; j < rects.length; j++) {
    const a = rects[i];
    const b = rects[j];
    const overlap = a.x1 < b.x2 && a.x2 > b.x1 && a.y1 < b.y2 && a.y2 > b.y1;
    assert.equal(overlap, false, `Panels ${a.name} and ${b.name} must not overlap`);
  }
}

// 2. When master overview is hidden, grid starts at origin (100, 100)
const hiddenMasterPlacements = computeAutoGridPlacements(panels, null, {
  columns: 2,
  originX: 100,
  originY: 100,
});
assert.equal(hiddenMasterPlacements[0].targetX, 100);
assert.equal(hiddenMasterPlacements[0].targetY, 100);

// 3. Nested SVG QR extraction preserves viewBox and vector path + jsQR decode check
const qrUrl = 'https://lineagegraph-viewer.web.app/treffen/#rel=12';
const qrSvg = generateQrSvg(qrUrl, { margin: 1, ariaLabel: '12' });
const nested = extractNestedQrParts(qrSvg);
assert.ok(nested, 'extractNestedQrParts must parse generated SVG');
assert.ok(/^\d+ \d+ \d+ \d+$/.test(nested.viewBox), 'viewBox must contain 4 numbers');
assert.ok(nested.innerContent.includes('<path d="M'), 'Inner content must preserve path');

const matrix = createQrMatrix(qrUrl, 'M');
const q = 4;
const sc = 4;
const dim = (matrix.size + q * 2) * sc;
const rgba = new Uint8ClampedArray(dim * dim * 4);
for (let py = 0; py < dim; py++) {
  const my = Math.floor(py / sc) - q;
  for (let px = 0; px < dim; px++) {
    const mx = Math.floor(px / sc) - q;
    const dark = mx >= 0 && my >= 0 && mx < matrix.size && my < matrix.size ? matrix.data[my * matrix.size + mx] === 1 : false;
    const v = dark ? 0 : 255;
    const idx = (py * dim + px) * 4;
    rgba[idx] = v;
    rgba[idx + 1] = v;
    rgba[idx + 2] = v;
    rgba[idx + 3] = 255;
  }
}
const decoded = jsQR(rgba, dim, dim);
assert.ok(decoded && decoded.data === qrUrl, 'Panel QR anchor must decode cleanly via jsQR');

console.log('test-tafel-composer.mjs PASSED (Auto-Grid, zero overlap, pinned guard, nested QR SVG + jsQR)');
