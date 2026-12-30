import { invoke } from '@tauri-apps/api/core';
import { save } from '@tauri-apps/plugin-dialog';
import {
  formatPersonYears,
  type FanChartScene,
  type FanSegment,
} from '../domain/fanchart/fanChartLayout';
import {
  generateSceneGraphPdfBytes,
  renderSceneSvgToRaster,
} from './designSceneExport';

export type FanExportFormat = 'svg' | 'png' | 'pdf';
export type FanPdfPaperSize = 'auto' | 'a4' | 'a3' | 'a2' | 'a1' | 'a0';

export interface FanExportOptions {
  format: FanExportFormat;
  scale: number; // 2, 3, 4
  paperSize: FanPdfPaperSize;
  includeTitle: boolean;
  includeLegend: boolean;
  titleText: string;
  subtitleText: string;
  horizonDescendantsLabel: string;
  horizonAncestorsLabel: string;
  legendLabels: Record<string, string>;
  dialogTitle: string;
  filterLabels: {
    svg: string;
    png: string;
    pdf: string;
  };
}

function escapeXml(str: string): string {
  return String(str)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&apos;');
}

function renderSegmentTextSvg(seg: FanSegment): string {
  const tl = seg.textLayout;
  if (tl.mode === 'hidden' || tl.lines.length === 0) return '';
  const transform =
    seg.branch === 'core'
      ? ''
      : ` transform="translate(${tl.x.toFixed(2)}, ${tl.y.toFixed(2)}) rotate(${tl.rotateDeg.toFixed(2)})"`;
  const tspans = tl.lines
    .map(
      l =>
        `<text x="0" y="${l.dy.toFixed(2)}" text-anchor="middle" font-size="${l.fontSize.toFixed(1)}" font-weight="${l.fontWeight}" fill="${l.fill}">${escapeXml(l.text)}</text>`
    )
    .join('');
  return `<g${transform} font-family="Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif">${tspans}</g>`;
}

export function generateFanChartSvg(
  scene: FanChartScene,
  options: Pick<
    FanExportOptions,
    | 'includeTitle'
    | 'includeLegend'
    | 'titleText'
    | 'subtitleText'
    | 'horizonDescendantsLabel'
    | 'horizonAncestorsLabel'
    | 'legendLabels'
  >
): { svgString: string; width: number; height: number } {
  const b = scene.bounds;
  const headerH = options.includeTitle ? 72 : 0;
  const footerH = options.includeLegend && scene.legendItems.length > 0 ? 54 : 0;
  const width = Math.ceil(Math.max(480, b.width));
  const height = Math.ceil(Math.max(360, b.height + headerH + footerH));

  const contentOffsetX = width / 2 - (b.minX + b.width / 2);
  const contentOffsetY = headerH - b.minY;

  const parts: string[] = [];
  parts.push(
    `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}">`
  );
  parts.push(`<rect x="0" y="0" width="${width}" height="${height}" fill="#ffffff" />`);

  // Optional title header
  if (options.includeTitle) {
    parts.push(
      `<g font-family="Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif">` +
        `<text x="${width / 2}" y="34" text-anchor="middle" font-size="22" font-weight="700" fill="#0f172a">${escapeXml(options.titleText)}</text>` +
        `<text x="${width / 2}" y="54" text-anchor="middle" font-size="12" font-weight="500" fill="#64748b">${escapeXml(options.subtitleText)}</text>` +
        `<line x1="36" y1="66" x2="${width - 36}" y2="66" stroke="#e2e8f0" stroke-width="1" />` +
        `</g>`
    );
  }

  parts.push(`<g transform="translate(${contentOffsetX.toFixed(2)}, ${contentOffsetY.toFixed(2)})">`);

  // Non-core segments first, then companion arcs, then core on top
  for (const seg of scene.segments) {
    if (seg.branch === 'core') continue;
    const dashAttr = seg.strokeDasharray ? ` stroke-dasharray="${seg.strokeDasharray}"` : '';
    parts.push(
      `<path d="${seg.pathD}" fill="${seg.fill}" stroke="${seg.stroke}" stroke-width="${seg.strokeWidth}"${dashAttr} />`
    );
  }

  for (const comp of scene.companionArcs) {
    const dashAttr = comp.isDivorced ? ' stroke-dasharray="3 2"' : '';
    parts.push(
      `<path d="${comp.pathD}" fill="${comp.fill}" stroke="${comp.stroke}" stroke-width="0.9"${dashAttr} />`
    );
  }

  for (const seg of scene.segments) {
    if (seg.branch === 'core') continue;
    const txt = renderSegmentTextSvg(seg);
    if (txt) parts.push(txt);
  }

  // Horizon divider line and labels
  if (scene.variant === 'horizon') {
    const lineEnd = scene.maxRadius + 108;
    const labelX = scene.maxRadius + 24;
    parts.push(
      `<g font-family="Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif">` +
        `<line x1="${-lineEnd}" y1="0" x2="${-scene.coreRadius}" y2="0" stroke="#475569" stroke-width="1.5" stroke-dasharray="6 4" />` +
        `<line x1="${scene.coreRadius}" y1="0" x2="${lineEnd}" y2="0" stroke="#475569" stroke-width="1.5" stroke-dasharray="6 4" />` +
        `<text x="${-labelX}" y="-10" text-anchor="end" font-size="11" font-weight="700" fill="#15803d">${escapeXml(options.horizonDescendantsLabel)}</text>` +
        `<text x="${labelX}" y="-10" text-anchor="start" font-size="11" font-weight="700" fill="#15803d">${escapeXml(options.horizonDescendantsLabel)}</text>` +
        `<text x="${-labelX}" y="18" text-anchor="end" font-size="11" font-weight="700" fill="#1d4ed8">${escapeXml(options.horizonAncestorsLabel)}</text>` +
        `<text x="${labelX}" y="18" text-anchor="start" font-size="11" font-weight="700" fill="#1d4ed8">${escapeXml(options.horizonAncestorsLabel)}</text>` +
        `</g>`
    );
  }

  // Core circle & text on top
  const coreSeg = scene.segments.find(s => s.branch === 'core');
  if (coreSeg) {
    parts.push(
      `<path d="${coreSeg.pathD}" fill="${coreSeg.fill}" stroke="${coreSeg.stroke}" stroke-width="${coreSeg.strokeWidth}" />`
    );
    parts.push(renderSegmentTextSvg(coreSeg));
  }

  // Optional center partner badges
  for (const bp of scene.centerPartners) {
    parts.push(
      `<g font-family="Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif">` +
        `<rect x="${bp.x}" y="${bp.y}" width="${bp.width}" height="${bp.height}" rx="6" fill="#ffffff" stroke="#94a3b8" stroke-width="1" />` +
        `<text x="${bp.x + 7}" y="${bp.y + 13}" font-size="9.5" font-weight="600" fill="#0f172a">${escapeXml(`${bp.relationSymbol} ${bp.displayName}`)}</text>` +
        (bp.yearsText
          ? `<text x="${bp.x + 7}" y="${bp.y + 24}" font-size="8.2" fill="#475569">${escapeXml(bp.yearsText)}</text>`
          : '') +
        `</g>`
    );
  }

  parts.push(`</g>`);

  // Optional legend footer
  if (options.includeLegend && scene.legendItems.length > 0) {
    const ly = height - footerH;
    parts.push(`<line x1="36" y1="${ly}" x2="${width - 36}" y2="${ly}" stroke="#e2e8f0" stroke-width="1" />`);
    const itemW = Math.min(200, (width - 72) / scene.legendItems.length);
    const totalLegendW = itemW * scene.legendItems.length;
    const startX = (width - totalLegendW) / 2;
    parts.push(
      `<g font-family="Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif">`
    );
    scene.legendItems.forEach((item, idx) => {
      const ix = startX + idx * itemW + 8;
      const iy = ly + 22;
      const label = options.legendLabels[item.labelKey] || item.fallbackLabel;
      const stroke = item.stroke || '#cbd5e1';
      parts.push(
        `<rect x="${ix}" y="${iy}" width="14" height="14" rx="3" fill="${item.color}" stroke="${stroke}" stroke-width="1" />` +
          `<text x="${ix + 20}" y="${iy + 11}" font-size="11" font-weight="500" fill="#334155">${escapeXml(label)}</text>`
      );
    });
    parts.push(`</g>`);
  }

  parts.push(`</svg>`);

  return {
    svgString: parts.join('\n'),
    width,
    height,
  };
}

export function buildFanExportFilename(scene: FanChartScene, format: FanExportFormat): string {
  const root = scene.rootPerson;
  const rawName = [root.given_name, root.surname].filter(Boolean).join('_') || root.id;
  const years = formatPersonYears(root).replace(/[^0-9-]+/g, '_');
  const clean = `${rawName}_${scene.variant}${years ? `_${years}` : ''}`
    .replace(/[^a-zA-Z0-9äöüÄÖÜß_-]+/g, '_')
    .replace(/_+/g, '_')
    .slice(0, 64);
  return `faechertafel_${clean}.${format}`;
}

export async function exportFanChartFile(
  scene: FanChartScene,
  options: FanExportOptions
): Promise<boolean> {
  const svgRes = generateFanChartSvg(scene, options);
  const ext = options.format;
  const filterMap: Record<FanExportFormat, { name: string; extensions: string[] }> = {
    svg: { name: options.filterLabels.svg, extensions: ['svg'] },
    png: { name: options.filterLabels.png, extensions: ['png'] },
    pdf: { name: options.filterLabels.pdf, extensions: ['pdf'] },
  };

  const filePath = await save({
    title: options.dialogTitle,
    defaultPath: buildFanExportFilename(scene, ext),
    filters: [filterMap[ext]],
  });

  if (!filePath || typeof filePath !== 'string') return false;

  if (ext === 'svg') {
    await invoke('save_design_file', { filePath, content: svgRes.svgString });
  } else if (ext === 'pdf') {
    const pdfBytes = await generateSceneGraphPdfBytes(
      svgRes.svgString,
      svgRes.width,
      svgRes.height,
      options.scale,
      options.paperSize
    );
    await invoke('save_binary_file', { filePath, data: Array.from(pdfBytes) });
  } else {
    const raster = await renderSceneSvgToRaster(
      svgRes.svgString,
      svgRes.width,
      svgRes.height,
      'png',
      options.scale
    );
    const buf = new Uint8Array(await raster.blob.arrayBuffer());
    await invoke('save_binary_file', { filePath, data: Array.from(buf) });
  }

  return true;
}
