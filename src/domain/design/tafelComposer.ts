export interface TafelPanelSlotInput {
  anchorPersonId: string;
  subDocumentId: string;
  name: string;
  baseX: number;
  baseY: number;
  width: number;
  height: number;
  isPinned: boolean;
}

export interface TafelGridPlacement {
  anchorPersonId: string;
  subDocumentId: string;
  targetX: number;
  targetY: number;
  autoTransformX: number;
  autoTransformY: number;
  row: number;
  col: number;
}

export interface TafelMasterBounds {
  minX: number;
  minY: number;
  maxX: number;
  maxY: number;
}

export interface TafelAutoGridOptions {
  columns?: number;
  gapX?: number;
  gapY?: number;
  originX?: number;
  originY?: number;
  masterGapY?: number;
}

/**
 * Pure, deterministic multi-column Auto-Grid composer for detached stem panels.
 * Pinned panels are kept unchanged; unpinned panels are packed cleanly row by row
 * with zero overlap below the master overview tree (or from origin when hidden).
 */
export function computeAutoGridPlacements(
  panels: TafelPanelSlotInput[],
  masterBounds: TafelMasterBounds | null,
  options?: TafelAutoGridOptions
): TafelGridPlacement[] {
  const unpinned = panels.filter(p => !p.isPinned);
  if (unpinned.length === 0) return [];

  const gapX = options?.gapX ?? 80;
  const gapY = options?.gapY ?? 90;
  const masterGapY = options?.masterGapY ?? 110;
  const startX = masterBounds ? masterBounds.minX : (options?.originX ?? 100);
  const startY = masterBounds ? masterBounds.maxY + masterGapY : (options?.originY ?? 100);
  const cols =
    options?.columns && options.columns > 0
      ? Math.min(options.columns, unpinned.length)
      : Math.max(1, Math.ceil(Math.sqrt(unpinned.length)));

  const sorted = [...unpinned].sort((a, b) => a.name.localeCompare(b.name, 'de'));

  const rowHeights: number[] = [];
  const colWidths: number[] = new Array(cols).fill(0);

  for (let i = 0; i < sorted.length; i++) {
    const row = Math.floor(i / cols);
    const col = i % cols;
    const p = sorted[i];
    if (p.width > colWidths[col]) colWidths[col] = p.width;
    if ((rowHeights[row] ?? 0) < p.height) rowHeights[row] = p.height;
  }

  const colXs: number[] = [];
  let cursorX = startX;
  for (let c = 0; c < cols; c++) {
    colXs.push(cursorX);
    cursorX += colWidths[c] + gapX;
  }

  const rowYs: number[] = [];
  let cursorY = startY;
  for (let r = 0; r < rowHeights.length; r++) {
    rowYs.push(cursorY);
    cursorY += rowHeights[r] + gapY;
  }

  return sorted.map((p, i) => {
    const row = Math.floor(i / cols);
    const col = i % cols;
    const targetX = colXs[col];
    const targetY = rowYs[row];
    return {
      anchorPersonId: p.anchorPersonId,
      subDocumentId: p.subDocumentId,
      targetX,
      targetY,
      autoTransformX: targetX - p.baseX,
      autoTransformY: targetY - p.baseY,
      row,
      col,
    };
  });
}

export interface NestedQrSvgParts {
  viewBox: string;
  innerContent: string;
}

/**
 * Extracts `viewBox` and inner vector markup from an inline `<svg>...</svg>` QR code
 * so it can be nested safely inside a parent poster SVG at any `(x, y, width, height)`.
 */
export function extractNestedQrParts(qrSvg: string | null | undefined): NestedQrSvgParts | null {
  if (!qrSvg) return null;
  const vbMatch = qrSvg.match(/viewBox="([^"]+)"/);
  const openEnd = qrSvg.indexOf('>');
  const closeStart = qrSvg.lastIndexOf('</svg>');
  if (!vbMatch || openEnd < 0 || closeStart <= openEnd) return null;
  return {
    viewBox: vbMatch[1],
    innerContent: qrSvg.slice(openEnd + 1, closeStart),
  };
}
