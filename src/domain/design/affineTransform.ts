import type { DesignTargetZone } from './sceneTypes';

/**
 * 2D-Affine-Matrix [a, b, c, d, e, f] gemäß SVG/CSS matrix(a, b, c, d, e, f):
 *   x' = a * x + c * y + e
 *   y' = b * x + d * y + f
 */
export type AffineMatrix2D = [number, number, number, number, number, number];

export const IDENTITY_AFFINE: AffineMatrix2D = [1, 0, 0, 1, 0, 0];

export interface WorldAabb {
  minX: number;
  minY: number;
  maxX: number;
  maxY: number;
}

export interface ZoneReferenceRect {
  x: number;
  y: number;
  width: number;
  height: number;
  naturalWidth: number;
  naturalHeight: number;
}

export function isIdentityAffine(m: AffineMatrix2D): boolean {
  return (
    Math.abs(m[0] - 1) < 1e-6 &&
    Math.abs(m[1]) < 1e-6 &&
    Math.abs(m[2]) < 1e-6 &&
    Math.abs(m[3] - 1) < 1e-6 &&
    Math.abs(m[4]) < 1e-4 &&
    Math.abs(m[5]) < 1e-4
  );
}

/**
 * Erzeugt die 2D-Matrix für: T(pivot + (tx, ty)) * R(rotationDeg) * S(scale) * T(-pivot).
 */
export function buildPivotTransformMatrix(
  pivotX: number,
  pivotY: number,
  tx: number,
  ty: number,
  rotationDeg: number,
  scale: number
): AffineMatrix2D {
  const safeScale = Number.isFinite(scale) && scale > 0 ? scale : 1;
  const rad = ((Number.isFinite(rotationDeg) ? rotationDeg : 0) * Math.PI) / 180;
  const cos = Math.cos(rad);
  const sin = Math.sin(rad);

  const a = cos * safeScale;
  const b = sin * safeScale;
  const c = -sin * safeScale;
  const d = cos * safeScale;

  const e = pivotX + tx - (a * pivotX + c * pivotY);
  const f = pivotY + ty - (b * pivotX + d * pivotY);

  return [a, b, c, d, e, f];
}

export function multiplyAffine(p: AffineMatrix2D, ch: AffineMatrix2D): AffineMatrix2D {
  return [
    p[0] * ch[0] + p[2] * ch[1],
    p[1] * ch[0] + p[3] * ch[1],
    p[0] * ch[2] + p[2] * ch[3],
    p[1] * ch[2] + p[3] * ch[3],
    p[0] * ch[4] + p[2] * ch[5] + p[4],
    p[1] * ch[4] + p[3] * ch[5] + p[5],
  ];
}

export function applyAffineToPoint(m: AffineMatrix2D, x: number, y: number): [number, number] {
  return [m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]];
}

/**
 * Transformiert einen Welt-Verschiebungsvektor (worldDx, worldDy) in das lokale Koordinatensystem
 * einer Eltern-Matrix `m` (invertiert nur die lineare 2x2-Teilmatrix).
 */
export function invertAffineDelta(
  m: AffineMatrix2D,
  worldDx: number,
  worldDy: number
): [number, number] {
  const det = m[0] * m[3] - m[1] * m[2];
  if (!Number.isFinite(det) || Math.abs(det) < 1e-8) {
    return [worldDx, worldDy];
  }
  const invDet = 1 / det;
  const lx = (m[3] * worldDx - m[2] * worldDy) * invDet;
  const ly = (-m[1] * worldDx + m[0] * worldDy) * invDet;
  return [lx, ly];
}

export function toCssMatrix(m: AffineMatrix2D): string {
  if (isIdentityAffine(m)) return '';
  return `matrix(${m[0].toFixed(6)}, ${m[1].toFixed(6)}, ${m[2].toFixed(6)}, ${m[3].toFixed(6)}, ${m[4].toFixed(3)}, ${m[5].toFixed(3)})`;
}

export function toSvgMatrix(m: AffineMatrix2D): string {
  if (isIdentityAffine(m)) return '';
  return `matrix(${m[0].toFixed(6)} ${m[1].toFixed(6)} ${m[2].toFixed(6)} ${m[3].toFixed(6)} ${m[4].toFixed(3)} ${m[5].toFixed(3)})`;
}

export function rectToWorldObbAndAabb(
  m: AffineMatrix2D,
  x: number,
  y: number,
  w: number,
  h: number
): {
  corners: [[number, number], [number, number], [number, number], [number, number]];
  aabb: WorldAabb;
} {
  const p0 = applyAffineToPoint(m, x, y);
  const p1 = applyAffineToPoint(m, x + w, y);
  const p2 = applyAffineToPoint(m, x + w, y + h);
  const p3 = applyAffineToPoint(m, x, y + h);
  const xs = [p0[0], p1[0], p2[0], p3[0]];
  const ys = [p0[1], p1[1], p2[1], p3[1]];
  return {
    corners: [p0, p1, p2, p3],
    aabb: {
      minX: Math.min(...xs),
      minY: Math.min(...ys),
      maxX: Math.max(...xs),
      maxY: Math.max(...ys),
    },
  };
}

// ============================================================================
// Normierte Hintergrund-Zonen <-> Weltkoordinaten & ComfyUI SVG-Austausch
// ============================================================================

export function normToWorld(ref: ZoneReferenceRect, u: number, v: number): [number, number] {
  return [ref.x + u * ref.width, ref.y + v * ref.height];
}

export function worldToNorm(ref: ZoneReferenceRect, wx: number, wy: number): [number, number] {
  const safeW = Math.max(1, ref.width);
  const safeH = Math.max(1, ref.height);
  return [(wx - ref.x) / safeW, (wy - ref.y) / safeH];
}

export function circleSectorToSvgPath(
  cx: number,
  cy: number,
  rIn: number,
  rOut: number,
  startDeg: number,
  endDeg: number
): string {
  const outer = Math.max(2, rOut);
  const inner = Math.max(0, Math.min(outer - 1, rIn));
  let span = endDeg - startDeg;
  if (!Number.isFinite(span)) span = 360;

  if (Math.abs(span) >= 359.5) {
    // Vollkreis oder voller Kreisring über zwei 180°-Bögen
    const outerPath = `M ${cx - outer} ${cy} A ${outer} ${outer} 0 1 0 ${cx + outer} ${cy} A ${outer} ${outer} 0 1 0 ${cx - outer} ${cy} Z`;
    if (inner <= 0.5) return outerPath;
    const innerPath = `M ${cx - inner} ${cy} A ${inner} ${inner} 0 1 1 ${cx + inner} ${cy} A ${inner} ${inner} 0 1 1 ${cx - inner} ${cy} Z`;
    return `${outerPath} ${innerPath}`;
  }

  // Sweep immer entlang aufsteigendem Winkel von startDeg -> endDeg
  if (span < 0) span += 360;
  const startRad = (startDeg * Math.PI) / 180;
  const endRad = ((startDeg + span) * Math.PI) / 180;
  const largeArc = span > 180 ? 1 : 0;

  const ox1 = cx + outer * Math.cos(startRad);
  const oy1 = cy + outer * Math.sin(startRad);
  const ox2 = cx + outer * Math.cos(endRad);
  const oy2 = cy + outer * Math.sin(endRad);

  if (inner <= 0.5) {
    return `M ${cx} ${cy} L ${ox1.toFixed(2)} ${oy1.toFixed(2)} A ${outer.toFixed(2)} ${outer.toFixed(2)} 0 ${largeArc} 1 ${ox2.toFixed(2)} ${oy2.toFixed(2)} Z`;
  }

  const ix2 = cx + inner * Math.cos(endRad);
  const iy2 = cy + inner * Math.sin(endRad);
  const ix1 = cx + inner * Math.cos(startRad);
  const iy1 = cy + inner * Math.sin(startRad);

  return [
    `M ${ox1.toFixed(2)} ${oy1.toFixed(2)}`,
    `A ${outer.toFixed(2)} ${outer.toFixed(2)} 0 ${largeArc} 1 ${ox2.toFixed(2)} ${oy2.toFixed(2)}`,
    `L ${ix2.toFixed(2)} ${iy2.toFixed(2)}`,
    `A ${inner.toFixed(2)} ${inner.toFixed(2)} 0 ${largeArc} 0 ${ix1.toFixed(2)} ${iy1.toFixed(2)}`,
    'Z',
  ].join(' ');
}

export function targetZoneToWorldSvg(
  zone: DesignTargetZone,
  ref: ZoneReferenceRect
): {
  svgPath: string;
  pathTransform?: string;
  guidePointsWorld: [number, number][];
  centerWorld: [number, number];
} {
  const guidePointsWorld = (zone.guideAxis || []).map(([u, v]) => normToWorld(ref, u, v));

  if (zone.shape.kind === 'polygon') {
    const pts = zone.shape.points.map(([u, v]) => normToWorld(ref, u, v));
    const svgPath =
      pts.length > 0
        ? `M ${pts.map(([x, y]) => `${x.toFixed(2)} ${y.toFixed(2)}`).join(' L ')} Z`
        : '';
    const centerWorld: [number, number] =
      pts.length > 0
        ? [
            pts.reduce((s, p) => s + p[0], 0) / pts.length,
            pts.reduce((s, p) => s + p[1], 0) / pts.length,
          ]
        : [ref.x + ref.width / 2, ref.y + ref.height / 2];
    return { svgPath, guidePointsWorld, centerWorld };
  }

  if (zone.shape.kind === 'circle_sector') {
    const [cx, cy] = normToWorld(ref, zone.shape.cx, zone.shape.cy);
    const baseDim = Math.min(ref.width, ref.height);
    const rIn = zone.shape.innerRadius * baseDim;
    const rOut = zone.shape.outerRadius * baseDim;
    const svgPath = circleSectorToSvgPath(
      cx,
      cy,
      rIn,
      rOut,
      zone.shape.startAngleDeg,
      zone.shape.endAngleDeg
    );
    const midDeg = (zone.shape.startAngleDeg + zone.shape.endAngleDeg) / 2;
    const midRad = (midDeg * Math.PI) / 180;
    const midR = Math.abs(zone.shape.endAngleDeg - zone.shape.startAngleDeg) >= 359.5 ? 0 : (rIn + rOut) / 2;
    const centerWorld: [number, number] = [
      cx + midR * Math.cos(midRad),
      cy + midR * Math.sin(midRad),
    ];
    return { svgPath, guidePointsWorld, centerWorld };
  }

  // svg_path (z. B. importierte ComfyUI-Maske)
  const vb = zone.shape.viewBox;
  const pathTransform =
    vb && vb[2] > 0 && vb[3] > 0
      ? `translate(${ref.x.toFixed(2)}, ${ref.y.toFixed(2)}) scale(${(ref.width / vb[2]).toFixed(6)}, ${(ref.height / vb[3]).toFixed(6)}) translate(${(-vb[0]).toFixed(2)}, ${(-vb[1]).toFixed(2)})`
      : `translate(${ref.x.toFixed(2)}, ${ref.y.toFixed(2)}) scale(${ref.width.toFixed(4)}, ${ref.height.toFixed(4)})`;

  const centerWorld: [number, number] =
    guidePointsWorld.length > 0
      ? guidePointsWorld[0]
      : [ref.x + ref.width / 2, ref.y + ref.height / 2];

  return {
    svgPath: zone.shape.d,
    pathTransform,
    guidePointsWorld,
    centerWorld,
  };
}

/**
 * Erzeugt für ComfyUI / externe Masken-Tools saubere Pixel-SVG-Pfade im Original-Bildkoordinatenraum.
 */
export function targetZoneToExportSvgPath(
  zone: DesignTargetZone,
  natW: number,
  natH: number
): { id: string; name: string; d: string; viewBox: [number, number, number, number] } {
  const safeW = Math.max(1, natW);
  const safeH = Math.max(1, natH);
  const ref: ZoneReferenceRect = {
    x: 0,
    y: 0,
    width: safeW,
    height: safeH,
    naturalWidth: safeW,
    naturalHeight: safeH,
  };
  if (zone.shape.kind === 'svg_path') {
    return {
      id: zone.id,
      name: zone.name,
      d: zone.shape.d,
      viewBox: zone.shape.viewBox || [0, 0, safeW, safeH],
    };
  }
  const { svgPath } = targetZoneToWorldSvg(zone, ref);
  return {
    id: zone.id,
    name: zone.name,
    d: svgPath,
    viewBox: [0, 0, safeW, safeH],
  };
}

/**
 * Parst entweder einen einzelnen SVG-Pfad (`M ...`) oder ein komplettes `<svg ...><path d="..."/></svg>`-Snippet
 * (z. B. exportierte Masken aus ComfyUI / Inkscape).
 */
export function parseSvgSnippetForZoneImport(
  rawInput: string,
  fallbackSize?: { width: number; height: number }
): { name?: string; d: string; viewBox: [number, number, number, number] | null }[] {
  const trimmed = (rawInput || '').trim();
  if (!trimmed) return [];

  if (!trimmed.includes('<')) {
    const vb: [number, number, number, number] | null =
      fallbackSize && fallbackSize.width > 0 && fallbackSize.height > 0
        ? [0, 0, fallbackSize.width, fallbackSize.height]
        : null;
    return [{ d: trimmed, viewBox: vb }];
  }

  let viewBox: [number, number, number, number] | null = null;
  const vbMatch = trimmed.match(/viewBox\s*=\s*["']\s*([-\d.]+)[,\s]+([-\d.]+)[,\s]+([-\d.]+)[,\s]+([-\d.]+)\s*["']/i);
  if (vbMatch) {
    const nums = vbMatch.slice(1, 5).map(Number);
    if (nums.every(Number.isFinite) && nums[2] > 0 && nums[3] > 0) {
      viewBox = [nums[0], nums[1], nums[2], nums[3]];
    }
  } else {
    const wMatch = trimmed.match(/\bwidth\s*=\s*["']\s*([\d.]+)/i);
    const hMatch = trimmed.match(/\bheight\s*=\s*["']\s*([\d.]+)/i);
    if (wMatch && hMatch) {
      const w = Number(wMatch[1]);
      const h = Number(hMatch[1]);
      if (Number.isFinite(w) && Number.isFinite(h) && w > 0 && h > 0) {
        viewBox = [0, 0, w, h];
      }
    }
  }

  if (!viewBox && fallbackSize && fallbackSize.width > 0 && fallbackSize.height > 0) {
    viewBox = [0, 0, fallbackSize.width, fallbackSize.height];
  }

  const results: { name?: string; d: string; viewBox: [number, number, number, number] | null }[] = [];
  const pathTagRegex = /<path\b([^>]*)>/gi;
  let match: RegExpExecArray | null;
  while ((match = pathTagRegex.exec(trimmed)) !== null) {
    const attrs = match[1];
    const dMatch = attrs.match(/\bd\s*=\s*["']([^"']+)["']/i);
    if (!dMatch || !dMatch[1].trim()) continue;
    const idMatch = attrs.match(/\b(?:id|data-name)\s*=\s*["']([^"']+)["']/i);
    results.push({
      name: idMatch?.[1]?.trim(),
      d: dMatch[1].trim(),
      viewBox,
    });
  }

  return results;
}
