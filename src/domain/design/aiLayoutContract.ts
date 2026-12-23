import type { TargetZoneShape } from './sceneTypes';
import { renderSceneSvgToRaster } from '../../utils/designSceneExport';

export const LGAI_FORMAT_V1 = 'lineagegraph-ai-layout-v1';

export type AiPrivacyMode = 'zero_pii' | 'local_full';

export interface AiCanvasSpec {
  x: number;
  y: number;
  width: number;
  height: number;
  growthDirection: string;
}

export interface AiPlacementRules {
  strictOuterShapeContainment: boolean;
  uprightCardsOnly: boolean;
  preventCardOverlaps: boolean;
  minCardGapPx: number;
  minimizeEdgeBridges: boolean;
  compactParentChildDistance: boolean;
  respectPinnedElements: boolean;
  allowedSubtreeScaleRange: [number, number];
  treatSubtreesAsRigidBlocks?: boolean;
}

export type AiTargetZoneShapeDto =
  | { kind: 'polygon'; points: [number, number][] }
  | {
      kind: 'circle_sector';
      cx: number;
      cy: number;
      inner_radius: number;
      outer_radius: number;
      start_angle_deg: number;
      end_angle_deg: number;
    }
  | { kind: 'svg_path'; d: string; view_box?: [number, number, number, number] | null };

export interface AiOuterShape {
  id: string;
  assignedSubtreeIds: string[];
  targetFillRatio: number;
  shape: AiTargetZoneShapeDto;
  localName?: string;
}

export interface AiSubtreeSpec {
  id: string;
  anchorNodeId: string;
  parentSubtreeId?: string | null;
  displayMode: string;
  nodeCount: number;
  generationSpan: number;
  isPinned: boolean;
  currentZoneId?: string | null;
  currentScale: number;
  currentX: number;
  currentY: number;
  localBox?: AiBox2D;
  pivot?: [number, number];
  localName?: string;
}

export interface AiBox2D {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface AiGroupSpec {
  id: string;
  ownerSubtreeId: string;
  anchorParentNodeId?: string | null;
  level: number;
  memberNodeIds: string[];
  maxColumnsPerRow?: number | null;
  isPinned: boolean;
  currentZoneId?: string | null;
  currentBox: AiBox2D;
}

export interface AiNodePos {
  x: number;
  y: number;
  scale: number;
}

export interface AiNodeSpec {
  id: string;
  groupId: string;
  ownerSubtreeId: string;
  level: number;
  siblingOrder: number;
  w: number;
  h: number;
  isCapsule: boolean;
  isPinned: boolean;
  currentPos: AiNodePos;
  localLabel?: string;
}

export interface AiEdgeSpec {
  id: string;
  fromNodeId: string;
  toGroupId: string;
  isPinned: boolean;
  currentWaypoints: [number, number][];
}

export interface AiSubtreePlacement {
  id: string;
  targetZoneId?: string | null;
  x: number;
  y: number;
  scale: number;
  rotationDeg?: number;
}

export interface AiGroupPlacement {
  id: string;
  targetZoneId?: string | null;
  x: number;
  y: number;
  maxColumnsPerRow?: number | null;
  detachFromLevelBand?: boolean;
  scale?: number;
  rotationDeg?: number;
}

export interface AiNodePlacement {
  id: string;
  x: number;
  y: number;
  scale?: number;
  rotationDeg?: number;
}

export interface AiEdgeWaypointSolution {
  id: string;
  waypoints: [number, number][];
}

export interface AiBackgroundSolution {
  dataUrl: string;
  width?: number;
  height?: number;
  x?: number;
  y?: number;
  scale?: number;
  opacity?: number;
}

export interface AiLayoutSolution {
  outerShapes?: AiOuterShape[] | null;
  subtreePlacements: AiSubtreePlacement[];
  groupPlacements: AiGroupPlacement[];
  nodePlacements: AiNodePlacement[];
  edgeWaypoints: AiEdgeWaypointSolution[];
  background?: AiBackgroundSolution | null;
}

export interface LgAiEnvelopeV1 {
  format: string;
  exportedAt: string;
  documentToken: string;
  privacyMode: AiPrivacyMode;
  dimensionRoundingPx: number;
  canvas: AiCanvasSpec;
  rules: AiPlacementRules;
  outerShapes: AiOuterShape[];
  subtrees: AiSubtreeSpec[];
  groups: AiGroupSpec[];
  nodes: AiNodeSpec[];
  edges: AiEdgeSpec[];
  solution: AiLayoutSolution;
}

export interface AiExportOptions {
  privacyMode: AiPrivacyMode;
  dimensionRoundingPx: 0 | 4 | 8;
  includeWireframePng: boolean;
  includeWireframeSvg: boolean;
  includeCompanionPrompt: boolean;
  rules?: Partial<AiPlacementRules>;
}

export interface AiImportValidationReport {
  valid: boolean;
  documentMatched: boolean;
  privacyMode: AiPrivacyMode;
  outerShapesCount: number;
  appliedSubtrees: number;
  appliedGroups: number;
  appliedNodes: number;
  appliedEdges: number;
  skippedPinnedCount: number;
  skippedRigidSubtreeItems?: number;
  unknownTokenCount: number;
  newUnplacedPersonCount: number;
  overlapCount: number;
  outOfBoundsCount: number;
  estimatedEdgeCrossings: number;
  hasBackgroundImage: boolean;
  errors: string[];
  warnings: string[];
}

function escapeXml(str: string): string {
  return String(str)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&apos;');
}

function outerShapeToSvgPath(shape: AiTargetZoneShapeDto, canvas: AiCanvasSpec): { d: string; transform?: string } {
  if (shape.kind === 'polygon') {
    if (!shape.points.length) return { d: '' };
    const pts = shape.points.map(([u, v]) => [
      canvas.x + u * canvas.width,
      canvas.y + v * canvas.height,
    ]);
    return {
      d: `M ${pts.map(([x, y]) => `${x.toFixed(2)} ${y.toFixed(2)}`).join(' L ')} Z`,
    };
  }
  if (shape.kind === 'circle_sector') {
    const cx = canvas.x + shape.cx * canvas.width;
    const cy = canvas.y + shape.cy * canvas.height;
    const base = Math.min(canvas.width, canvas.height);
    const rOut = Math.max(2, shape.outer_radius * base);
    const rIn = Math.max(0, Math.min(rOut - 1, shape.inner_radius * base));
    let span = shape.end_angle_deg - shape.start_angle_deg;
    if (!Number.isFinite(span)) span = 360;
    if (Math.abs(span) >= 359.5) {
      const outer = `M ${cx - rOut} ${cy} A ${rOut} ${rOut} 0 1 0 ${cx + rOut} ${cy} A ${rOut} ${rOut} 0 1 0 ${cx - rOut} ${cy} Z`;
      if (rIn <= 0.5) return { d: outer };
      const inner = `M ${cx - rIn} ${cy} A ${rIn} ${rIn} 0 1 1 ${cx + rIn} ${cy} A ${rIn} ${rIn} 0 1 1 ${cx - rIn} ${cy} Z`;
      return { d: `${outer} ${inner}` };
    }
    if (span < 0) span += 360;
    const sRad = (shape.start_angle_deg * Math.PI) / 180;
    const eRad = ((shape.start_angle_deg + span) * Math.PI) / 180;
    const largeArc = span > 180 ? 1 : 0;
    const ox1 = cx + rOut * Math.cos(sRad);
    const oy1 = cy + rOut * Math.sin(sRad);
    const ox2 = cx + rOut * Math.cos(eRad);
    const oy2 = cy + rOut * Math.sin(eRad);
    if (rIn <= 0.5) {
      return {
        d: `M ${cx.toFixed(2)} ${cy.toFixed(2)} L ${ox1.toFixed(2)} ${oy1.toFixed(2)} A ${rOut.toFixed(2)} ${rOut.toFixed(2)} 0 ${largeArc} 1 ${ox2.toFixed(2)} ${oy2.toFixed(2)} Z`,
      };
    }
    const ix2 = cx + rIn * Math.cos(eRad);
    const iy2 = cy + rIn * Math.sin(eRad);
    const ix1 = cx + rIn * Math.cos(sRad);
    const iy1 = cy + rIn * Math.sin(sRad);
    return {
      d: `M ${ox1.toFixed(2)} ${oy1.toFixed(2)} A ${rOut.toFixed(2)} ${rOut.toFixed(2)} 0 ${largeArc} 1 ${ox2.toFixed(2)} ${oy2.toFixed(2)} L ${ix2.toFixed(2)} ${iy2.toFixed(2)} A ${rIn.toFixed(2)} ${rIn.toFixed(2)} 0 ${largeArc} 0 ${ix1.toFixed(2)} ${iy1.toFixed(2)} Z`,
    };
  }
  const vb = shape.view_box;
  const transform =
    vb && vb[2] > 0 && vb[3] > 0
      ? `translate(${canvas.x.toFixed(2)}, ${canvas.y.toFixed(2)}) scale(${(canvas.width / vb[2]).toFixed(6)}, ${(canvas.height / vb[3]).toFixed(6)}) translate(${(-vb[0]).toFixed(2)}, ${(-vb[1]).toFixed(2)})`
      : `translate(${canvas.x.toFixed(2)}, ${canvas.y.toFixed(2)}) scale(${canvas.width.toFixed(4)}, ${canvas.height.toFixed(4)})`;
  return { d: shape.d, transform };
}

/**
 * Erzeugt ein strikt PII-freies Wireframe-SVG inkl. Abmessungen (nur neutrale
 * Kachel-Boxen mit Token-IDs, Kanten und Zielkonturen).
 */
export function generateAnonymizedWireframeSvgWithMetrics(envelope: LgAiEnvelopeV1): {
  svg: string;
  width: number;
  height: number;
} {
  const { canvas } = envelope;
  let minX = canvas.x;
  let minY = canvas.y;
  let maxX = canvas.x + canvas.width;
  let maxY = canvas.y + canvas.height;

  for (const n of envelope.nodes) {
    const sc = n.currentPos.scale > 0 ? n.currentPos.scale : 1;
    minX = Math.min(minX, n.currentPos.x);
    minY = Math.min(minY, n.currentPos.y);
    maxX = Math.max(maxX, n.currentPos.x + n.w * sc);
    maxY = Math.max(maxY, n.currentPos.y + n.h * sc);
  }

  const pad = 40;
  const vx = Math.floor(minX - pad);
  const vy = Math.floor(minY - pad);
  const vw = Math.max(64, Math.ceil(maxX - minX + pad * 2));
  const vh = Math.max(64, Math.ceil(maxY - minY + pad * 2));

  const nodeById = new Map(envelope.nodes.map(n => [n.id, n]));
  const groupById = new Map(envelope.groups.map(g => [g.id, g]));
  const shapes = envelope.solution.outerShapes ?? envelope.outerShapes;

  const zoneEls = shapes
    .map(z => {
      const { d, transform } = outerShapeToSvgPath(z.shape, canvas);
      if (!d) return '';
      const tfAttr = transform ? ` transform="${escapeXml(transform)}"` : '';
      return `    <path id="${escapeXml(z.id)}" d="${escapeXml(d)}"${tfAttr} fill="rgba(37,99,235,0.10)" stroke="#2563eb" stroke-width="2.5" stroke-dasharray="10 6" />`;
    })
    .filter(Boolean)
    .join('\n');

  const edgeEls = envelope.edges
    .map(e => {
      if (e.currentWaypoints && e.currentWaypoints.length >= 2) {
        const pts = e.currentWaypoints.map(([x, y]) => `${x.toFixed(1)},${y.toFixed(1)}`).join(' ');
        return `    <polyline id="${escapeXml(e.id)}" points="${pts}" fill="none" stroke="#64748b" stroke-width="1.4" />`;
      }
      const from = nodeById.get(e.fromNodeId);
      const grp = groupById.get(e.toGroupId);
      if (!from || !grp) return '';
      const x1 = from.currentPos.x + from.w / 2;
      const y1 = from.currentPos.y + from.h / 2;
      const x2 = grp.currentBox.x + grp.currentBox.w / 2;
      const y2 = grp.currentBox.y + grp.currentBox.h / 2;
      return `    <line id="${escapeXml(e.id)}" x1="${x1.toFixed(1)}" y1="${y1.toFixed(1)}" x2="${x2.toFixed(1)}" y2="${y2.toFixed(1)}" stroke="#94a3b8" stroke-width="1.2" />`;
    })
    .filter(Boolean)
    .join('\n');

  const nodeEls = envelope.nodes
    .map(n => {
      const sc = n.currentPos.scale > 0 ? n.currentPos.scale : 1;
      const w = n.w * sc;
      const h = n.h * sc;
      const fill = n.isPinned ? '#fef3c7' : '#f1f5f9';
      const stroke = n.isPinned ? '#d97706' : '#475569';
      const label = `${n.id}${n.isPinned ? ' [PIN]' : ''}`;
      return [
        `    <g id="${escapeXml(n.id)}">`,
        `      <rect x="${n.currentPos.x.toFixed(1)}" y="${n.currentPos.y.toFixed(1)}" width="${w.toFixed(1)}" height="${h.toFixed(1)}" rx="5" fill="${fill}" stroke="${stroke}" stroke-width="1.5" />`,
        `      <text x="${(n.currentPos.x + w / 2).toFixed(1)}" y="${(n.currentPos.y + h / 2 + 4).toFixed(1)}" text-anchor="middle" font-family="monospace" font-size="11" fill="#0f172a">${escapeXml(label)}</text>`,
        `    </g>`,
      ].join('\n');
    })
    .join('\n');

  const svg = [
    `<svg xmlns="http://www.w3.org/2000/svg" width="${vw}" height="${vh}" viewBox="${vx} ${vy} ${vw} ${vh}">`,
    `  <rect x="${vx}" y="${vy}" width="${vw}" height="${vh}" fill="#ffffff" />`,
    `  <g id="outer-shapes">`,
    zoneEls,
    `  </g>`,
    `  <g id="edges">`,
    edgeEls,
    `  </g>`,
    `  <g id="nodes">`,
    nodeEls,
    `  </g>`,
    `</svg>`,
  ].join('\n');

  return { svg, width: vw, height: vh };
}

/**
 * Erzeugt ein strikt PII-freies Wireframe-SVG (nur neutrale Kachel-Boxen mit Token-IDs,
 * Kanten und Zielkonturen) für Vision-KIs, ComfyUI-Masken oder visuelle Prüfung.
 */
export function generateAnonymizedWireframeSvg(envelope: LgAiEnvelopeV1): string {
  return generateAnonymizedWireframeSvgWithMetrics(envelope).svg;
}

function blobToDataUrl(blob: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result === 'string') {
        resolve(reader.result);
      } else {
        reject(new Error('PNG-Blob konnte nicht als Data-URL gelesen werden.'));
      }
    };
    reader.onerror = () => reject(new Error('Fehler beim Lesen des Wireframe-PNG-Blobs.'));
    reader.readAsDataURL(blob);
  });
}

/**
 * Rastert das strikt PII-freie Wireframe-SVG lokal als PNG mit weißem Hintergrund
 * und begrenzter maximaler Kantenlänge (Standard: 1400 px) für Ollama Vision und
 * externe Bild-/Vision-Tools.
 */
export async function renderAnonymizedWireframePng(
  envelope: LgAiEnvelopeV1,
  maxEdgePx = 1400
): Promise<{ blob: Blob; dataUrl: string; width: number; height: number }> {
  const { svg, width, height } = generateAnonymizedWireframeSvgWithMetrics(envelope);
  const longest = Math.max(1, width, height);
  const fitScale = Math.min(1, maxEdgePx / longest);
  const targetW = Math.max(64, Math.round(width * fitScale));
  const targetH = Math.max(64, Math.round(height * fitScale));
  const { blob, pixelWidth, pixelHeight } = await renderSceneSvgToRaster(
    svg,
    targetW,
    targetH,
    'png',
    1
  );
  const dataUrl = await blobToDataUrl(blob);
  return {
    blob,
    dataUrl,
    width: pixelWidth,
    height: pixelHeight,
  };
}

/**
 * Erzeugt eine kompakte Begleit-Anweisung (.lgai.prompt.md) für Coding-Agenten und LLMs.
 */
export function generateCompanionAiPrompt(
  envelope: LgAiEnvelopeV1,
  jsonFileName: string,
  companionFiles?: { wireframePngFileName?: string; wireframeSvgFileName?: string }
): string {
  const r = envelope.rules;
  const visualLines: string[] = [];
  if (companionFiles?.wireframePngFileName) {
    visualLines.push(
      `- **Anonymes Wireframe-PNG (Vision-Vorschau):** \`${companionFiles.wireframePngFileName}\` (strikt PII-frei, nur Pseudonym-Boxen, Kanten & Zielkonturen)`
    );
  }
  if (companionFiles?.wireframeSvgFileName) {
    visualLines.push(
      `- **Anonymes Wireframe-SVG (Vektor-Vorlage):** \`${companionFiles.wireframeSvgFileName}\` (z. B. für Inkscape / ComfyUI)`
    );
  }
  const visualSection = visualLines.length > 0 ? `\n${visualLines.join('\n')}` : '';

  return `# LineageGraph KI-Layout-Auftrag (${envelope.format})

## Kontext & Dateien
- **Eingabedatei:** \`${jsonFileName}\`${visualSection}
- **Dokument-Token:** \`${envelope.documentToken}\`
- **Datenschutz-Modus:** \`${envelope.privacyMode}\` (alle IDs sind anonyme Tokens wie \`n1\`, \`g1\`, \`st1\`, \`z1\`, \`e1\`)
- **Umfang:** ${envelope.nodes.length} Kacheln, ${envelope.groups.length} Geschwistergruppen, ${envelope.subtrees.length} Stamm/Teilbäume, ${envelope.edges.length} Verbindungslinien, ${envelope.outerShapes.length} vorhandene Außenform(en)
- **Wuchsrichtung:** \`${envelope.canvas.growthDirection}\` (Canvas: \`x=${envelope.canvas.x}, y=${envelope.canvas.y}, width=${envelope.canvas.width}, height=${envelope.canvas.height}\`)

## Pflichtregeln (strikt einhalten!)
1. **Außenkontur nicht überschreiten (\`strictOuterShapeContainment: ${r.strictOuterShapeContainment}\`):** Alle 4 Ecken jeder platzierten Kachel müssen vollständig innerhalb der zugeordneten Außenform (\`outerShapes\`) liegen. Falls noch keine Außenformen vorhanden sind oder mehrere Stämme existieren, erzeuge passende, unterschiedlich große Baum-Silhouetten (\`solution.outerShapes\`) proportional zur Personenanzahl (\`nodeCount\`).
2. **Aufrechte Kacheln (\`uprightCardsOnly: ${r.uprightCardsOnly}\`):** Alle Kacheln bleiben bei \`rotationDeg = 0\`. Generationen dürfen innerhalb der Kontur organisch/flexibel verschoben werden (\`detachFromLevelBand: true\`).
3. **Keine Überlappungen (\`preventCardOverlaps: ${r.preventCardOverlaps}\`):** Mindestabstand zwischen Kacheln \`>= ${r.minCardGapPx} px\`.
4. **Linienbrücken & Kreuzungen minimieren (\`minimizeEdgeBridges: ${r.minimizeEdgeBridges}\`):** Ordne Zweige/Geschwister so an und liefere orthogonale/saubere \`solution.edgeWaypoints\`, dass möglichst wenige Linienkreuzungen entstehen.
5. **Geringe Eltern-Kind-Abstände (\`compactParentChildDistance: ${r.compactParentChildDistance}\`):** Direkte Nachfahren möglichst räumlich nah an ihrer Eltern-Kachel positionieren.
6. **Manuelle Pins respektieren (\`respectPinnedElements: ${r.respectPinnedElements}\`):** Elemente mit \`isPinned: true\` dürfen nicht verschoben werden.
7. **Moderate Skalierung:** Teilbaum-Skalierung im Bereich \`[${r.allowedSubtreeScaleRange[0]}, ${r.allowedSubtreeScaleRange[1]}]\`.${
    r.treatSubtreesAsRigidBlocks
      ? `\n8. **Feste Subtree-Blöcke (\`treatSubtreesAsRigidBlocks: true\`):** Eingebettete Teilbäume (\`subtrees\` mit \`displayMode !== "master"\`) wurden bereits separat optimiert und sind **starre Blöcke** mit den gemessenen Maßen \`localBox\` (\`x, y, w, h\`) und Ankerpunkt \`pivot\`. Positioniere und skaliere diese Stämme **ausschließlich** über \`solution.subtreePlacements\` (z. B. jeder Stamm in seiner eigenen Baum-Silhouette). Verändere **niemals** interne \`groups\`, \`nodes\` oder \`edges\` dieser eingebetteten Teilbäume (sie werden beim Re-Import sonst ignoriert).`
      : ''
  }

## Empfohlenes Vorgehen für Coding-Agenten (bei 300–1.000+ Kacheln)
Berechne Koordinaten **nicht manuell im Text**, sondern nutze bzw. verfeinere ein Python-Skript (\`shapely\`, \`networkx\`, \`numpy\`, \`scipy\` – siehe \`scripts/ai-layout-optimizer/optimize_lgai.py\`):
1. Lade \`${jsonFileName}\` (und nutze bei Vision-Modellen optional das beiliegende anonyme Wireframe-PNG zur visuellen Orientierung).
2. Optimiere Außenformen, Gruppen-/Kachelpositionen und \`edgeWaypoints\`.
3. Prüfe programmatisch: \`overlaps == 0\`, \`out_of_bounds == 0\`, minimale Kreuzungen.
4. Rendere eine Wireframe-Vorschau (PNG/SVG) zur visuellen Kontrolle.
5. Schreibe ausschließlich den Block \`solution\` in \`${jsonFileName}\` (alle bestehenden Top-Level-Felder inkl. \`format\` und \`documentToken\` unverändert lassen!).

## Erwartete Struktur in \`solution\`
- \`outerShapes\`: optional neue/angepasste Zielformen (\`polygon\` in normierten \`[u, v]\` 0..1 oder \`svg_path\` mit \`view_box\`)
- \`subtreePlacements\`: \`[{ id, targetZoneId, x, y, scale, rotationDeg: 0 }]\`
- \`groupPlacements\`: \`[{ id, targetZoneId, x, y, maxColumnsPerRow, detachFromLevelBand: true, scale: 1, rotationDeg: 0 }]\`
- \`nodePlacements\`: \`[{ id, x, y, scale, rotationDeg: 0 }]\` (Weltkoordinaten der linken oberen Kachelecke)
- \`edgeWaypoints\`: \`[{ id, waypoints: [[x1, y1], [x2, y2], ...] }]\`
- \`background\`: optional ein generiertes Hintergrundbild als PNG-Data-URL \`{ dataUrl: "data:image/png;base64,...", width, height, x, y, scale: 100, opacity: 45 }\` (wird beim Re-Import validiert und lokal im Design Studio gespeichert)
`;
}

export type _KeepTargetZoneShapeRef = TargetZoneShape;
