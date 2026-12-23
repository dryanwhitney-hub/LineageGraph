/**
 * Rein lokale Client-Vektorisierung von PNG-Konturmasken (Alpha-Transparenz oder
 * Hell-/Dunkel-Silhouette aus Bild-KIs/Ollama-Workflows) zu einem sauberen,
 * normierten Vektor-Polygon ([u, v] in 0..1) für `DesignTargetZone`.
 *
 * Keine externen Abhängigkeiten: nutzt ausschließlich HTML5 Canvas (im Browser)
 * sowie deterministische Moore-Neighbor-Konturverfolgung + Douglas-Peucker-Vereinfachung.
 */

export interface PolygonExtractOptions {
  /** Minimale Ziel-Punktzahl für geschwungene Konturen (Standard: 24; exakte Vielecke wie Rechtecke bleiben kompakt). */
  minCurvedPoints?: number;
  /** Maximale Punktzahl des vereinfachten Polygons (Standard: 120). */
  maxPoints?: number;
}

/**
 * Binarisiert ein RGBA-Pixelarray in eine Vordergrundmaske (1 = Silhouette, 0 = Hintergrund).
 * Erkennt automatisch:
 * 1. Alpha-Transparenz (wenn signifikant transparente Pixel vorhanden sind),
 * 2. Andernfalls Helligkeitskontrast gegenüber dem Bildrand (funktioniert sowohl
 *    für dunkle Silhouetten auf weißem Hintergrund als auch für weiße Masken auf Schwarz).
 */
export function binarizeRgbaToMask(
  rgba: Uint8ClampedArray | number[],
  width: number,
  height: number
): Uint8Array {
  const total = width * height;
  const mask = new Uint8Array(total);
  if (total <= 0 || rgba.length < total * 4) return mask;

  let transparentCount = 0;
  let opaqueCount = 0;
  for (let i = 0; i < total; i++) {
    const a = rgba[i * 4 + 3];
    if (a < 200) transparentCount++;
    if (a >= 128) opaqueCount++;
  }

  // Modus 1: Echte Alpha-Maske (mind. 2 % transparent und mind. 0.5 % opak)
  if (transparentCount >= total * 0.02 && opaqueCount >= Math.max(4, total * 0.005)) {
    for (let i = 0; i < total; i++) {
      mask[i] = rgba[i * 4 + 3] >= 128 ? 1 : 0;
    }
    return mask;
  }

  // Modus 2: Hell-/Dunkel-Konturmaske über Kontrast zum Bildrand
  const lum = new Float32Array(total);
  let minLum = 255;
  let maxLum = 0;
  for (let i = 0; i < total; i++) {
    const l = 0.299 * rgba[i * 4] + 0.587 * rgba[i * 4 + 1] + 0.114 * rgba[i * 4 + 2];
    lum[i] = l;
    if (l < minLum) minLum = l;
    if (l > maxLum) maxLum = l;
  }

  // Bild ohne Kontrast -> leere Maske
  if (maxLum - minLum < 16) {
    return mask;
  }

  // Rand-Luminanz mitteln, um Hintergrundpolarität (hell vs. dunkel) zu bestimmen
  let borderSum = 0;
  let borderCount = 0;
  for (let x = 0; x < width; x++) {
    borderSum += lum[x];
    borderSum += lum[(height - 1) * width + x];
    borderCount += 2;
  }
  for (let y = 1; y < height - 1; y++) {
    borderSum += lum[y * width];
    borderSum += lum[y * width + (width - 1)];
    borderCount += 2;
  }
  const borderMean = borderCount > 0 ? borderSum / borderCount : 255;
  const midThreshold = (minLum + maxLum) * 0.5;
  const darkForeground = borderMean >= midThreshold;
  const threshold = darkForeground
    ? Math.min(borderMean - 18, midThreshold)
    : Math.max(borderMean + 18, midThreshold);

  for (let i = 0; i < total; i++) {
    mask[i] = darkForeground ? (lum[i] <= threshold ? 1 : 0) : lum[i] >= threshold ? 1 : 0;
  }
  return mask;
}

/**
 * Behält ausschließlich die größte 4-zusammenhängende Vordergrund-Komponente,
 * damit vereinzelte Rauschpixel oder Kompressionsartefakte das Tracing nicht stören.
 */
export function keepLargestForegroundComponent(
  mask: Uint8Array,
  width: number,
  height: number
): Uint8Array {
  const total = width * height;
  const labels = new Int32Array(total);
  const stack = new Int32Array(total);
  let bestLabel = 0;
  let bestSize = 0;
  let nextLabel = 0;

  for (let i = 0; i < total; i++) {
    if (mask[i] === 0 || labels[i] !== 0) continue;
    nextLabel++;
    let sp = 0;
    stack[sp++] = i;
    labels[i] = nextLabel;
    let size = 0;

    while (sp > 0) {
      const idx = stack[--sp];
      size++;
      const x = idx % width;
      const y = (idx - x) / width;

      if (x > 0) {
        const n = idx - 1;
        if (mask[n] !== 0 && labels[n] === 0) {
          labels[n] = nextLabel;
          stack[sp++] = n;
        }
      }
      if (x + 1 < width) {
        const n = idx + 1;
        if (mask[n] !== 0 && labels[n] === 0) {
          labels[n] = nextLabel;
          stack[sp++] = n;
        }
      }
      if (y > 0) {
        const n = idx - width;
        if (mask[n] !== 0 && labels[n] === 0) {
          labels[n] = nextLabel;
          stack[sp++] = n;
        }
      }
      if (y + 1 < height) {
        const n = idx + width;
        if (mask[n] !== 0 && labels[n] === 0) {
          labels[n] = nextLabel;
          stack[sp++] = n;
        }
      }
    }

    if (size > bestSize) {
      bestSize = size;
      bestLabel = nextLabel;
    }
  }

  const out = new Uint8Array(total);
  if (bestLabel === 0) return out;
  for (let i = 0; i < total; i++) {
    if (labels[i] === bestLabel) out[i] = 1;
  }
  return out;
}

// 8-Nachbarschaft im Uhrzeigersinn beginnend links (W, NW, N, NE, E, SE, S, SW)
const MOORE_DX = [-1, -1, 0, 1, 1, 1, 0, -1];
const MOORE_DY = [0, -1, -1, -1, 0, 1, 1, 1];

/**
 * Extrahiert die geordnete Außenkontur der Vordergrundmaske per Moore-Neighbor-Tracing
 * (mit 1-Pixel-Rahmen-Padding, sodass auch randberührende Formen sauber geschlossen werden).
 */
export function traceOuterContourMoore(
  mask: Uint8Array,
  width: number,
  height: number
): [number, number][] {
  if (width <= 0 || height <= 0) return [];
  const pw = width + 2;
  const ph = height + 2;
  const padded = new Uint8Array(pw * ph);

  let startX = -1;
  let startY = -1;
  for (let y = 0; y < height; y++) {
    const srcRow = y * width;
    const dstRow = (y + 1) * pw + 1;
    for (let x = 0; x < width; x++) {
      if (mask[srcRow + x] !== 0) {
        padded[dstRow + x] = 1;
        if (startX === -1) {
          startX = x + 1;
          startY = y + 1;
        }
      }
    }
  }

  if (startX === -1) return [];

  const contour: [number, number][] = [];
  let cx = startX;
  let cy = startY;
  // Da (startX, startY) der oberste, linkeste Vordergrundpixel ist, liegt links davon (dir 0 = West) sicher Hintergrund.
  let backtrackDir = 0;
  const firstBacktrackX = startX - 1;
  const firstBacktrackY = startY;
  const maxSteps = pw * ph * 4;

  for (let step = 0; step < maxSteps; step++) {
    contour.push([cx - 1, cy - 1]);

    let foundNext = false;
    let prevBgX = cx + MOORE_DX[backtrackDir];
    let prevBgY = cy + MOORE_DY[backtrackDir];

    for (let k = 1; k <= 8; k++) {
      const dir = (backtrackDir + k) & 7;
      const nx = cx + MOORE_DX[dir];
      const ny = cy + MOORE_DY[dir];
      if (padded[ny * pw + nx] !== 0) {
        // Neuen Backtrack-Richtungsindex vom neuen Pixel (nx, ny) zurück zu (prevBgX, prevBgY) bestimmen
        const bdx = prevBgX - nx;
        const bdy = prevBgY - ny;
        let nextBacktrack = 0;
        for (let d = 0; d < 8; d++) {
          if (MOORE_DX[d] === bdx && MOORE_DY[d] === bdy) {
            nextBacktrack = d;
            break;
          }
        }
        cx = nx;
        cy = ny;
        backtrackDir = nextBacktrack;
        foundNext = true;
        break;
      }
      prevBgX = nx;
      prevBgY = ny;
    }

    if (!foundNext) break;
    // Jacob's Stopping Criterion
    if (
      cx === startX &&
      cy === startY &&
      cx + MOORE_DX[backtrackDir] === firstBacktrackX &&
      cy + MOORE_DY[backtrackDir] === firstBacktrackY
    ) {
      break;
    }
  }

  return contour;
}

function pointToSegmentDistSq(
  p: [number, number],
  a: [number, number],
  b: [number, number]
): number {
  const vx = b[0] - a[0];
  const vy = b[1] - a[1];
  const wx = p[0] - a[0];
  const wy = p[1] - a[1];
  const lenSq = vx * vx + vy * vy;
  if (lenSq <= 1e-12) {
    return wx * wx + wy * wy;
  }
  const t = Math.max(0, Math.min(1, (wx * vx + wy * vy) / lenSq));
  const dx = a[0] + t * vx - p[0];
  const dy = a[1] + t * vy - p[1];
  return dx * dx + dy * dy;
}

function douglasPeuckerOpen(
  pts: [number, number][],
  epsilon: number
): [number, number][] {
  if (pts.length <= 2) return pts.slice();
  const epsSq = epsilon * epsilon;
  const keep = new Uint8Array(pts.length);
  keep[0] = 1;
  keep[pts.length - 1] = 1;

  const stack: [number, number][] = [[0, pts.length - 1]];
  while (stack.length > 0) {
    const [start, end] = stack.pop()!;
    if (end <= start + 1) continue;
    let maxDistSq = -1;
    let maxIdx = -1;
    const a = pts[start];
    const b = pts[end];
    for (let i = start + 1; i < end; i++) {
      const dSq = pointToSegmentDistSq(pts[i], a, b);
      if (dSq > maxDistSq) {
        maxDistSq = dSq;
        maxIdx = i;
      }
    }
    if (maxIdx !== -1 && maxDistSq > epsSq) {
      keep[maxIdx] = 1;
      stack.push([start, maxIdx], [maxIdx, end]);
    }
  }

  const out: [number, number][] = [];
  for (let i = 0; i < pts.length; i++) {
    if (keep[i]) out.push(pts[i]);
  }
  return out;
}

/**
 * Douglas-Peucker-Vereinfachung für eine geschlossene Kontur:
 * Teilt die Kontur an den zwei am weitesten voneinander entfernten Randpunkten
 * und vereinfacht beide Bögen symmetrisch.
 */
export function simplifyClosedPolygonDouglasPeucker(
  contour: [number, number][],
  epsilon: number
): [number, number][] {
  const n = contour.length;
  if (n <= 4) return contour.slice();

  // Extrempunkte finden (Subsampling bei sehr langen Konturen für O(N)-Speed)
  const stride = Math.max(1, Math.floor(n / 180));
  let idxA = 0;
  let idxB = Math.floor(n / 2);
  let bestDistSq = -1;
  for (let i = 0; i < n; i += stride) {
    const pi = contour[i];
    for (let j = i + stride; j < n; j += stride) {
      const dx = pi[0] - contour[j][0];
      const dy = pi[1] - contour[j][1];
      const dSq = dx * dx + dy * dy;
      if (dSq > bestDistSq) {
        bestDistSq = dSq;
        idxA = i;
        idxB = j;
      }
    }
  }

  const arc1: [number, number][] = [];
  for (let k = idxA; k !== idxB; k = (k + 1) % n) {
    arc1.push(contour[k]);
  }
  arc1.push(contour[idxB]);

  const arc2: [number, number][] = [];
  for (let k = idxB; k !== idxA; k = (k + 1) % n) {
    arc2.push(contour[k]);
  }
  arc2.push(contour[idxA]);

  const s1 = douglasPeuckerOpen(arc1, epsilon);
  const s2 = douglasPeuckerOpen(arc2, epsilon);

  // Verbinden ohne doppelte Endpunkte
  const merged: [number, number][] = [...s1.slice(0, -1), ...s2.slice(0, -1)];
  return removeNearlyCollinearClosed(merged, Math.max(0.4, epsilon * 0.35));
}

function removeNearlyCollinearClosed(
  pts: [number, number][],
  tol: number
): [number, number][] {
  if (pts.length <= 3) return pts;
  const tolSq = tol * tol;
  let cur = pts.slice();
  let changed = true;
  while (changed && cur.length > 3) {
    changed = false;
    const next: [number, number][] = [];
    const len = cur.length;
    for (let i = 0; i < len; i++) {
      const prev = cur[(i - 1 + len) % len];
      const p = cur[i];
      const nxt = cur[(i + 1) % len];
      if (pointToSegmentDistSq(p, prev, nxt) <= tolSq) {
        changed = true;
      } else {
        next.push(p);
      }
    }
    if (next.length >= 3) {
      cur = next;
    } else {
      break;
    }
  }
  return cur;
}

/**
 * Vollständige reine Extraktions-Pipeline:
 * Binärmaske -> größte Komponente -> Moore-Kontur -> adaptives Douglas-Peucker -> normiertes [u, v]-Polygon (0..1).
 */
export function extractNormalizedPolygonFromMask(
  mask: Uint8Array,
  width: number,
  height: number,
  options?: PolygonExtractOptions
): [number, number][] {
  const maxPoints = Math.max(12, options?.maxPoints ?? 120);
  const minCurvedPoints = Math.max(8, Math.min(maxPoints, options?.minCurvedPoints ?? 24));

  const mainMask = keepLargestForegroundComponent(mask, width, height);
  const rawContour = traceOuterContourMoore(mainMask, width, height);
  if (rawContour.length < 3) return [];

  let minX = Infinity;
  let minY = Infinity;
  let maxX = -Infinity;
  let maxY = -Infinity;
  for (const [x, y] of rawContour) {
    if (x < minX) minX = x;
    if (y < minY) minY = y;
    if (x > maxX) maxX = x;
    if (y > maxY) maxY = y;
  }
  const diag = Math.hypot(Math.max(1, maxX - minX), Math.max(1, maxY - minY));

  // Initial-Epsilon proportional zur Konturdiagonale
  let eps = Math.max(0.9, diag * 0.0055);
  let simplified = simplifyClosedPolygonDouglasPeucker(rawContour, eps);

  // Zu viele Punkte -> Epsilon behutsam anheben bis <= maxPoints
  let guard = 0;
  while (simplified.length > maxPoints && guard < 18) {
    eps *= 1.35;
    simplified = simplifyClosedPolygonDouglasPeucker(rawContour, eps);
    guard++;
  }

  // Bei organischen Kurven, die sehr stark geschrumpft sind (z. B. Kreis mit < 24 Punkten),
  // Epsilon moderat absenken, solange es keine exakte geradlinige Form (z. B. Rechteck) ist.
  if (simplified.length < minCurvedPoints && rawContour.length >= minCurvedPoints * 2) {
    const fineCandidate = simplifyClosedPolygonDouglasPeucker(rawContour, Math.max(0.55, diag * 0.002));
    if (fineCandidate.length > simplified.length && fineCandidate.length <= maxPoints) {
      // Nur übernehmen, wenn die feinere Kontur tatsächlich Rundungen (signifikant mehr Ecken) beschreibt
      if (fineCandidate.length >= minCurvedPoints || fineCandidate.length >= simplified.length + 4) {
        simplified = fineCandidate;
      }
    }
  }

  if (simplified.length < 3) return [];

  const denomX = Math.max(1, width - 1);
  const denomY = Math.max(1, height - 1);
  return simplified.map(([x, y]) => {
    const u = Math.max(0, Math.min(1, x / denomX));
    const v = Math.max(0, Math.min(1, y / denomY));
    return [Number(u.toFixed(4)), Number(v.toFixed(4))];
  });
}

/**
 * Analysiert eine lokal ausgewählte PNG-/Bilddatei im Browser per HTML5 `<canvas>`
 * und extrahiert die Hauptkontur als normiertes Vektor-Polygon (`[u, v]` in `0..1`).
 */
export async function extractPolygonFromPngFile(
  file: File | Blob,
  maxWorkDim = 512,
  options?: PolygonExtractOptions
): Promise<{ points: [number, number][]; naturalWidth: number; naturalHeight: number }> {
  const objectUrl = URL.createObjectURL(file);
  try {
    const img = await new Promise<HTMLImageElement>((resolve, reject) => {
      const el = new Image();
      el.onload = () => resolve(el);
      el.onerror = () => reject(new Error('PNG-Datei konnte nicht dekodiert werden.'));
      el.src = objectUrl;
    });

    const naturalWidth = img.naturalWidth || img.width;
    const naturalHeight = img.naturalHeight || img.height;
    if (naturalWidth < 4 || naturalHeight < 4) {
      throw new Error('Bild ist zu klein für eine Konturextraktion.');
    }

    const scale = Math.min(1, maxWorkDim / Math.max(naturalWidth, naturalHeight));
    const workW = Math.max(8, Math.round(naturalWidth * scale));
    const workH = Math.max(8, Math.round(naturalHeight * scale));

    const canvas = document.createElement('canvas');
    canvas.width = workW;
    canvas.height = workH;
    const ctx = canvas.getContext('2d', { willReadFrequently: true });
    if (!ctx) {
      throw new Error('2D-Canvas-Kontext für PNG-Konturmaske nicht verfügbar.');
    }
    ctx.clearRect(0, 0, workW, workH);
    ctx.drawImage(img, 0, 0, workW, workH);
    const imageData = ctx.getImageData(0, 0, workW, workH);

    const mask = binarizeRgbaToMask(imageData.data, workW, workH);
    const points = extractNormalizedPolygonFromMask(mask, workW, workH, options);
    if (points.length < 3) {
      throw new Error(
        'Keine eindeutige Silhouette erkannt (bitte PNG mit Transparenz oder klarem Hell-/Dunkel-Kontrast verwenden).'
      );
    }

    return { points, naturalWidth, naturalHeight };
  } finally {
    URL.revokeObjectURL(objectUrl);
  }
}
