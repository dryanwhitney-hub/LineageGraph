/**
 * Schneller Unit-Test für `src/domain/design/pngMaskToPolygon.ts` (ohne DOM / ohne neue Abhängigkeiten).
 * Prüft:
 * 1. Binarisierung über Alpha-Transparenz und über Hell-/Dunkel-Kontrast (schwarz auf weiß & weiß auf schwarz).
 * 2. Konturextraktion + Douglas-Peucker-Vereinfachung für synthetisches Rechteck (4 Ecken, exakte Grenzen).
 * 3. Konturextraktion + adaptive Vereinfachung für synthetischen Kreis (24–120 Punkte, Radius-Treue, 0..1 Normierung).
 * 4. Rauschunterdrückung (kleiner Störfleck wird ignoriert, Hauptkontur bleibt erhalten).
 */
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import ts from 'typescript';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const srcPath = path.resolve(__dirname, '../src/domain/design/pngMaskToPolygon.ts');
const tsSource = fs.readFileSync(srcPath, 'utf8');

const transpiled = ts.transpileModule(tsSource, {
  compilerOptions: {
    module: ts.ModuleKind.ESNext,
    target: ts.ScriptTarget.ES2022,
  },
}).outputText;

const modUrl = `data:text/javascript;base64,${Buffer.from(transpiled, 'utf8').toString('base64')}`;
const { binarizeRgbaToMask, extractNormalizedPolygonFromMask } = await import(modUrl);

// --- Test 1: Synthetisches Rechteck (Alpha-Transparenz + Rauschfleck) ---
{
  const w = 100;
  const h = 100;
  const rgba = new Uint8ClampedArray(w * h * 4); // alles transparent (alpha = 0)
  // Rechteck [20..79] x [25..74] opak
  for (let y = 25; y <= 74; y++) {
    for (let x = 20; x <= 79; x++) {
      const i = (y * w + x) * 4;
      rgba[i] = 30;
      rgba[i + 1] = 60;
      rgba[i + 2] = 90;
      rgba[i + 3] = 255;
    }
  }
  // Kleiner Rauschfleck in der Ecke (2x2), muss ignoriert werden
  for (let y = 2; y <= 3; y++) {
    for (let x = 2; x <= 3; x++) {
      rgba[(y * w + x) * 4 + 3] = 255;
    }
  }

  const mask = binarizeRgbaToMask(rgba, w, h);
  const pts = extractNormalizedPolygonFromMask(mask, w, h);

  assert.equal(pts.length, 4, `Rechteck sollte exakt 4 Ecken liefern, erhalten: ${pts.length}`);
  const us = pts.map(([u]) => u);
  const vs = pts.map(([, v]) => v);
  const minU = Math.min(...us);
  const maxU = Math.max(...us);
  const minV = Math.min(...vs);
  const maxV = Math.max(...vs);

  assert.ok(Math.abs(minU - 20 / 99) < 0.02, `minU unerwartet: ${minU}`);
  assert.ok(Math.abs(maxU - 79 / 99) < 0.02, `maxU unerwartet: ${maxU}`);
  assert.ok(Math.abs(minV - 25 / 99) < 0.02, `minV unerwartet: ${minV}`);
  assert.ok(Math.abs(maxV - 74 / 99) < 0.02, `maxV unerwartet: ${maxV}`);
  console.log(`✓ Test 1 (Rechteck + Alpha + Rauschfilter): ${pts.length} Punkte, Bounds=[${minU.toFixed(2)}..${maxU.toFixed(2)}, ${minV.toFixed(2)}..${maxV.toFixed(2)}]`);
}

// --- Test 2: Synthetischer Kreis (dunkel auf weißem Hintergrund, ohne Alpha) ---
{
  const w = 160;
  const h = 160;
  const rgba = new Uint8ClampedArray(w * h * 4);
  const cx = 80;
  const cy = 80;
  const r = 56;
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const i = (y * w + x) * 4;
      const inside = (x - cx) ** 2 + (y - cy) ** 2 <= r * r;
      const val = inside ? 20 : 250;
      rgba[i] = val;
      rgba[i + 1] = val;
      rgba[i + 2] = val;
      rgba[i + 3] = 255;
    }
  }

  const mask = binarizeRgbaToMask(rgba, w, h);
  const pts = extractNormalizedPolygonFromMask(mask, w, h);

  assert.ok(
    pts.length >= 24 && pts.length <= 120,
    `Kreis-Polygon sollte zwischen 24 und 120 Punkten liegen, erhalten: ${pts.length}`
  );
  const expectedR = r / (w - 1);
  const cNorm = cx / (w - 1);
  for (const [u, v] of pts) {
    assert.ok(u >= 0 && u <= 1 && v >= 0 && v <= 1, `Punkt außerhalb 0..1: [${u}, ${v}]`);
    const dist = Math.hypot(u - cNorm, v - cNorm);
    assert.ok(
      Math.abs(dist - expectedR) < 0.035,
      `Kreispunkt [${u}, ${v}] weicht vom Radius ab: dist=${dist.toFixed(4)} vs ${expectedR.toFixed(4)}`
    );
  }
  console.log(`✓ Test 2 (Kreis dunkel auf weiß): ${pts.length} Punkte, alle innerhalb Radius-Toleranz`);
}

// --- Test 3: Weiße Silhouette auf schwarzem Hintergrund (z. B. ComfyUI/AI-Maske) ---
{
  const w = 120;
  const h = 120;
  const rgba = new Uint8ClampedArray(w * h * 4);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const i = (y * w + x) * 4;
      const inside = x >= 30 && x <= 90 && y >= 20 && y <= 100;
      const val = inside ? 255 : 0;
      rgba[i] = val;
      rgba[i + 1] = val;
      rgba[i + 2] = val;
      rgba[i + 3] = 255;
    }
  }

  const mask = binarizeRgbaToMask(rgba, w, h);
  const pts = extractNormalizedPolygonFromMask(mask, w, h);
  assert.equal(pts.length, 4, `Weiße Rechteck-Maske auf Schwarz sollte 4 Ecken liefern, erhalten: ${pts.length}`);
  console.log(`✓ Test 3 (Weiß auf Schwarz ComfyUI-Maske): ${pts.length} Punkte`);
}

// --- Test 4: Leeres/einfarbiges Bild liefert leeres Polygon ---
{
  const w = 32;
  const h = 32;
  const rgba = new Uint8ClampedArray(w * h * 4).fill(255);
  const mask = binarizeRgbaToMask(rgba, w, h);
  const pts = extractNormalizedPolygonFromMask(mask, w, h);
  assert.equal(pts.length, 0, 'Einfarbiges Bild muss leere Kontur liefern');
  console.log('✓ Test 4 (Kontrastloses Bild): 0 Punkte (korrekt abgelehnt)');
}

console.log('\nAlle PNG-Konturmasken-Tests erfolgreich bestanden.');
