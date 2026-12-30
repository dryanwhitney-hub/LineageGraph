import { comparePersonsByBirth, type Person } from '../../composables/usePersons';
import { formatDisplayDate } from '../../composables/useDateFormat';
import { extractYearBounds } from '../../utils/gedcomDate';

export type FanChartVariant = 'ancestors' | 'descendants' | 'horizon';
export type FanAngle = 180 | 240 | 270 | 360;
export type FanColorScheme =
  | 'lineage'
  | 'sex'
  | 'implex_completeness'
  | 'generation'
  | 'print';

export interface FanLabelOptions {
  showYears: boolean;
  showBirthPlace: boolean;
  showCode: boolean;
}

export interface FanLayoutOptions {
  variant: FanChartVariant;
  angle: FanAngle;
  ancestorDepth: number; // 1..8
  descendantDepth: number; // 1..8
  showGaps: boolean;
  showCenterPartner: boolean;
  showDescendantPartners: boolean;
  colorScheme: FanColorScheme;
  labels: FanLabelOptions;
  activeProbandId?: string | null;
}

export type AncestorQuadrant =
  | 'paternal_paternal'
  | 'paternal_maternal'
  | 'maternal_paternal'
  | 'maternal_maternal'
  | 'paternal'
  | 'maternal';

export interface FanTextLine {
  text: string;
  fontSize: number;
  fontWeight: 400 | 500 | 600 | 700;
  fill: string;
  dy: number;
}

export interface FanSegmentTextLayout {
  mode: 'tangential' | 'radial' | 'hidden';
  x: number;
  y: number;
  rotateDeg: number;
  lines: FanTextLine[];
}

export interface FanSegment {
  key: string;
  branch: 'core' | 'ancestor' | 'descendant';
  personId: string | null;
  person: Person | null;
  isGap: boolean;
  depth: number; // 0 = core, 1..N = generation distance
  roleLabel?: string; // e.g., Kekulé or Henry
  kekule?: number | null;
  henryCode?: string | null;
  quadrant?: AncestorQuadrant;
  implexGroup: number | null; // >= 0 if duplicated ancestor
  implexCount: number;
  completeness: number; // 0..4
  startAngle: number; // radians, 0 = 12 o'clock, +PI/2 = 3 o'clock
  endAngle: number;
  innerRadius: number;
  outerRadius: number;
  pathD: string;
  fill: string;
  stroke: string;
  strokeWidth: number;
  strokeDasharray?: string;
  textColor: string;
  parentKey: string | null;
  ancestorKeys: string[]; // keys from parent back to core
  textLayout: FanSegmentTextLayout;
  partnerNames: string[];
  partnerSummary: string;
}

export interface FanCompanionArc {
  key: string;
  ownerSegmentKey: string;
  ownerPersonId: string;
  partnerId: string;
  partner: Person;
  displayName: string;
  yearsText: string;
  startAngle: number;
  endAngle: number;
  innerRadius: number;
  outerRadius: number;
  pathD: string;
  fill: string;
  stroke: string;
  isDivorced: boolean;
  isUnmarried: boolean;
}

export interface FanCenterPartnerBadge {
  partnerId: string;
  partner: Person;
  displayName: string;
  yearsText: string;
  relationSymbol: string;
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface FanLegendItem {
  labelKey: string;
  fallbackLabel: string;
  color: string;
  stroke?: string;
  dashed?: boolean;
}

export interface FanBounds {
  minX: number;
  minY: number;
  maxX: number;
  maxY: number;
  width: number;
  height: number;
}

export interface FanChartScene {
  rootPersonId: string;
  rootPerson: Person;
  variant: FanChartVariant;
  angle: FanAngle;
  colorScheme: FanColorScheme;
  coreRadius: number;
  maxRadius: number;
  horizonGapRad: number;
  ancestorMaxDepth: number;
  descendantMaxDepth: number;
  segments: FanSegment[];
  companionArcs: FanCompanionArc[];
  centerPartners: FanCenterPartnerBadge[];
  implexPersonIds: Set<string>;
  implexDuplicateCount: number;
  totalVisiblePersons: number;
  bounds: FanBounds;
  legendItems: FanLegendItem[];
  coreTextLines: FanTextLine[];
}

export const HORIZON_GAP_RAD = 0.048; // ~2.75 deg each side of horizontal axis

const CORE_RADIUS = 72;
const RING_BASE_WIDTH = 66;
const RING_MIN_WIDTH = 44;
const COMPANION_ARC_THICKNESS = 11;
const COMPANION_ARC_GAP = 2.5;

const IMPLEX_ACCENTS = [
  '#e11d48',
  '#d97706',
  '#9333ea',
  '#059669',
  '#0284c7',
  '#ea580c',
  '#c026d3',
  '#0d9488',
];

const GENERATION_ANCESTOR_COLORS = [
  '#1e3a8a',
  '#1d4ed8',
  '#2563eb',
  '#3b82f6',
  '#0284c7',
  '#0ea5e9',
  '#38bdf8',
  '#7dd3fc',
  '#bae6fd',
];

const GENERATION_DESCENDANT_COLORS = [
  '#14532d',
  '#15803d',
  '#16a34a',
  '#22c55e',
  '#10b981',
  '#34d399',
  '#6ee7b7',
  '#a7f3d0',
  '#d1fae5',
];

const COMPLETENESS_COLORS = ['#fee2e2', '#ffedd5', '#fef3c7', '#ecfccb', '#dcfce7'];
const COMPLETENESS_STROKES = ['#fca5a5', '#fdba74', '#fcd34d', '#bef264', '#86efac'];

const LINEAGE_COLORS: Record<AncestorQuadrant, string[]> = {
  paternal_paternal: ['#bfdbfe', '#dbeafe', '#eff6ff'],
  paternal_maternal: ['#bae6fd', '#e0f2fe', '#f0f9ff'],
  maternal_paternal: ['#fde68a', '#fef3c7', '#fffbeb'],
  maternal_maternal: ['#fecdd3', '#ffe4e6', '#fff1f2'],
  paternal: ['#bfdbfe', '#dbeafe', '#eff6ff'],
  maternal: ['#fde68a', '#fef3c7', '#fffbeb'],
};

const DESCENDANT_BRANCH_COLORS = ['#bbf7d0', '#dcfce7', '#ecfdf5'];

function normalizeAngle(rad: number): number {
  let a = rad % (2 * Math.PI);
  if (a < 0) a += 2 * Math.PI;
  return a;
}

function polarToCartesian(r: number, angleRad: number): { x: number; y: number } {
  return {
    x: r * Math.sin(angleRad),
    y: -r * Math.cos(angleRad),
  };
}

/**
 * Generates an SVG path string for an annular sector (0 rad = 12 o'clock, clockwise).
 */
export function buildArcPath(
  innerR: number,
  outerR: number,
  startAngle: number,
  endAngle: number
): string {
  const s = Math.min(startAngle, endAngle);
  const e = Math.max(startAngle, endAngle);
  const span = e - s;

  if (innerR <= 0.1 && span >= Math.PI * 2 - 0.001) {
    return [
      `M ${0} ${-outerR}`,
      `A ${outerR} ${outerR} 0 1 1 ${0} ${outerR}`,
      `A ${outerR} ${outerR} 0 1 1 ${0} ${-outerR}`,
      'Z',
    ].join(' ');
  }

  if (span >= Math.PI * 2 - 0.001) {
    return [
      `M ${0} ${-outerR}`,
      `A ${outerR} ${outerR} 0 1 1 ${0} ${outerR}`,
      `A ${outerR} ${outerR} 0 1 1 ${0} ${-outerR}`,
      `M ${0} ${-innerR}`,
      `A ${innerR} ${innerR} 0 1 0 ${0} ${innerR}`,
      `A ${innerR} ${innerR} 0 1 0 ${0} ${-innerR}`,
      'Z',
    ].join(' ');
  }

  const p1 = polarToCartesian(outerR, s);
  const p2 = polarToCartesian(outerR, e);
  const largeArc = span > Math.PI ? 1 : 0;

  if (innerR <= 0.1) {
    return [
      `M 0 0`,
      `L ${p1.x.toFixed(2)} ${p1.y.toFixed(2)}`,
      `A ${outerR.toFixed(2)} ${outerR.toFixed(2)} 0 ${largeArc} 1 ${p2.x.toFixed(2)} ${p2.y.toFixed(2)}`,
      'Z',
    ].join(' ');
  }

  const p3 = polarToCartesian(innerR, e);
  const p4 = polarToCartesian(innerR, s);

  return [
    `M ${p1.x.toFixed(2)} ${p1.y.toFixed(2)}`,
    `A ${outerR.toFixed(2)} ${outerR.toFixed(2)} 0 ${largeArc} 1 ${p2.x.toFixed(2)} ${p2.y.toFixed(2)}`,
    `L ${p3.x.toFixed(2)} ${p3.y.toFixed(2)}`,
    `A ${innerR.toFixed(2)} ${innerR.toFixed(2)} 0 ${largeArc} 0 ${p4.x.toFixed(2)} ${p4.y.toFixed(2)}`,
    'Z',
  ].join(' ');
}

function getCompletenessScore(p: Person | null): number {
  if (!p) return 0;
  let score = 0;
  if ((p.birth_date ?? '').trim()) score += 1;
  if ((p.birth_place ?? '').trim()) score += 1;
  if ((p.death_date ?? '').trim()) score += 1;
  if ((p.death_place ?? '').trim()) score += 1;
  return score;
}

export function formatPersonYears(p: Person | null): string {
  if (!p) return '';
  const b = extractYearBounds(p.birth_date).mid;
  const d = extractYearBounds(p.death_date).mid;
  if (b !== null && d !== null) return `${b}–${d}`;
  if (b !== null) return `*${b}`;
  if (d !== null) return `†${d}`;
  return '';
}

export function formatPersonLifeDates(p: Person | null): string {
  if (!p) return '';
  const parts: string[] = [];
  if ((p.birth_date ?? '').trim()) parts.push(`*${formatDisplayDate(p.birth_date)}`);
  if ((p.death_date ?? '').trim()) parts.push(`†${formatDisplayDate(p.death_date)}`);
  return parts.join(' · ');
}

export function getShortPlace(place: string | null | undefined): string {
  const raw = (place ?? '').trim();
  if (!raw) return '';
  const firstPart = raw.split(',')[0].trim();
  return firstPart || raw;
}

function getPersonFullName(p: Person | null): string {
  if (!p) return 'N.N.';
  const g = (p.given_name ?? '').trim();
  const s = (p.surname ?? '').trim();
  if (g && s) return `${g} ${s}`;
  return s || g || p.id;
}

function getInitialPlusSurname(p: Person): string {
  const g = (p.given_name ?? '').trim();
  const s = (p.surname ?? '').trim();
  const initial = g ? `${g.charAt(0)}.` : '';
  if (initial && s) return `${initial} ${s}`;
  return s || g || p.id;
}

function truncateText(text: string, maxChars: number): string {
  if (maxChars <= 1) return '';
  if (text.length <= maxChars) return text;
  if (maxChars <= 3) return text.slice(0, maxChars);
  return `${text.slice(0, maxChars - 1).trimEnd()}…`;
}

function resolveParents(
  person: Person,
  personById: Map<string, Person>
): { father: Person | null; mother: Person | null } {
  let father: Person | null = person.father_id ? personById.get(person.father_id) ?? null : null;
  let mother: Person | null = person.mother_id ? personById.get(person.mother_id) ?? null : null;

  const extraParents: Person[] = [];
  for (const pid of person.parent_ids || []) {
    if (father && pid === father.id) continue;
    if (mother && pid === mother.id) continue;
    const p = personById.get(pid);
    if (!p) continue;
    if (!father && p.sex === 'M') {
      father = p;
    } else if (!mother && p.sex === 'F') {
      mother = p;
    } else {
      extraParents.push(p);
    }
  }

  for (const p of extraParents) {
    if (!father) {
      father = p;
    } else if (!mother && p.id !== father.id) {
      mother = p;
    }
  }

  return { father, mother };
}

function computeRingWidth(depth: number, maxDepth: number): number {
  if (maxDepth <= 4) return RING_BASE_WIDTH;
  if (maxDepth === 5) return depth <= 2 ? 64 : 58;
  if (maxDepth === 6) return depth <= 2 ? 60 : 52;
  return depth <= 2 ? 56 : Math.max(RING_MIN_WIDTH, 52 - (depth - 3) * 2);
}

function computeRingRadii(maxDepth: number, coreRadius = CORE_RADIUS): number[] {
  // radii[0] = coreRadius, radii[d] = outerRadius of depth d
  const radii: number[] = [coreRadius];
  let r = coreRadius;
  for (let d = 1; d <= maxDepth; d++) {
    r += computeRingWidth(d, maxDepth);
    radii.push(r);
  }
  return radii;
}

function resolveSegmentStyle(params: {
  branch: 'core' | 'ancestor' | 'descendant';
  isGap: boolean;
  person: Person | null;
  depth: number;
  maxDepth: number;
  quadrant?: AncestorQuadrant;
  implexGroup: number | null;
  completeness: number;
  scheme: FanColorScheme;
}): { fill: string; stroke: string; strokeWidth: number; strokeDasharray?: string; textColor: string } {
  const { branch, isGap, person, depth, maxDepth, quadrant, implexGroup, completeness, scheme } =
    params;

  if (isGap) {
    return {
      fill: scheme === 'print' ? '#ffffff' : '#f8fafc',
      stroke: scheme === 'print' ? '#cbd5e1' : '#cbd5e1',
      strokeWidth: 0.9,
      strokeDasharray: '4 3',
      textColor: '#94a3b8',
    };
  }

  if (branch === 'core') {
    if (scheme === 'print') {
      return { fill: '#f1f5f9', stroke: '#0f172a', strokeWidth: 2, textColor: '#0f172a' };
    }
    return { fill: '#0f172a', stroke: '#ffffff', strokeWidth: 2.2, textColor: '#ffffff' };
  }

  switch (scheme) {
    case 'print':
      return {
        fill: depth % 2 === 1 ? '#ffffff' : '#f8fafc',
        stroke: '#334155',
        strokeWidth: 0.9,
        textColor: '#0f172a',
      };

    case 'sex': {
      const sx = (person?.sex ?? '').toUpperCase();
      if (sx === 'M') {
        return { fill: '#dbeafe', stroke: '#93c5fd', strokeWidth: 1, textColor: '#0f172a' };
      }
      if (sx === 'F') {
        return { fill: '#fce7f3', stroke: '#f9a8d4', strokeWidth: 1, textColor: '#0f172a' };
      }
      return { fill: '#ede9fe', stroke: '#c4b5fd', strokeWidth: 1, textColor: '#0f172a' };
    }

    case 'implex_completeness': {
      if (branch === 'ancestor' && implexGroup !== null) {
        const accent = IMPLEX_ACCENTS[implexGroup % IMPLEX_ACCENTS.length];
        return { fill: accent, stroke: '#ffffff', strokeWidth: 1.4, textColor: '#ffffff' };
      }
      const c = Math.min(4, Math.max(0, completeness));
      return {
        fill: COMPLETENESS_COLORS[c],
        stroke: COMPLETENESS_STROKES[c],
        strokeWidth: 1,
        textColor: '#0f172a',
      };
    }

    case 'generation': {
      const palette =
        branch === 'descendant' ? GENERATION_DESCENDANT_COLORS : GENERATION_ANCESTOR_COLORS;
      const idx = Math.min(palette.length - 1, Math.max(0, depth - 1));
      const darkText = branch === 'descendant' ? depth >= 4 : depth >= 5;
      void maxDepth;
      return {
        fill: palette[idx],
        stroke: '#ffffff',
        strokeWidth: 1.1,
        textColor: darkText ? '#0f172a' : '#ffffff',
      };
    }

    case 'lineage':
    default: {
      if (branch === 'descendant') {
        const shade = DESCENDANT_BRANCH_COLORS[(depth - 1) % DESCENDANT_BRANCH_COLORS.length];
        return { fill: shade, stroke: '#86efac', strokeWidth: 1, textColor: '#0f172a' };
      }
      const q = quadrant ?? 'paternal';
      const shades = LINEAGE_COLORS[q];
      const shade = shades[Math.min(shades.length - 1, Math.max(0, depth - 1) % shades.length)];
      return { fill: shade, stroke: '#ffffff', strokeWidth: 1.15, textColor: '#0f172a' };
    }
  }
}

function computeTextLayout(params: {
  person: Person | null;
  isGap: boolean;
  startAngle: number;
  endAngle: number;
  innerR: number;
  outerR: number;
  textColor: string;
  codeText: string | null;
  labels: FanLabelOptions;
  zoomLevel?: number;
}): FanSegmentTextLayout {
  const { person, isGap, startAngle, endAngle, innerR, outerR, textColor, codeText, labels } =
    params;
  const zoom = Math.max(0.15, params.zoomLevel ?? 1);
  if (isGap || !person) {
    return { mode: 'hidden', x: 0, y: 0, rotateDeg: 0, lines: [] };
  }

  const s = Math.min(startAngle, endAngle);
  const e = Math.max(startAngle, endAngle);
  const span = e - s;
  const midA = (s + e) / 2;
  const normMid = normalizeAngle(midA);
  const midR = (innerR + outerR) / 2;
  const thickness = outerR - innerR;
  const screenArcLen = midR * span * zoom;
  const screenThickness = thickness * zoom;
  const pos = polarToCartesian(midR, midA);

  const given = (person.given_name ?? '').trim();
  const surname = (person.surname ?? '').trim();
  const fullName = getPersonFullName(person);
  const shortName = getInitialPlusSurname(person);
  const years = labels.showYears ? formatPersonYears(person) : '';
  const place = labels.showBirthPlace ? getShortPlace(person.birth_place) : '';
  const code = labels.showCode && codeText ? codeText : '';

  const subColor = textColor === '#ffffff' ? 'rgba(255,255,255,0.88)' : '#334155';
  const metaColor = textColor === '#ffffff' ? 'rgba(255,255,255,0.76)' : '#475569';

  // Choose tangential when screen arc length is comfortable relative to ring thickness
  const preferTangential = screenArcLen >= Math.max(screenThickness * 0.92, 52);

  if (preferTangential) {
    if (screenThickness < 14 || screenArcLen < 16) {
      return { mode: 'hidden', x: pos.x, y: pos.y, rotateDeg: 0, lines: [] };
    }

    // Keep text upright everywhere
    let rotateDeg = (normMid * 180) / Math.PI;
    if (normMid > Math.PI / 2 && normMid < (Math.PI * 3) / 2) {
      rotateDeg -= 180;
    }

    const usableW = Math.max(18, screenArcLen * 0.86);
    const usableH = Math.max(12, screenThickness * 0.86);
    const fontSize =
      usableW >= 140 && usableH >= 48
        ? 12.5
        : usableW >= 108 && usableH >= 38
          ? 11.5
          : usableW >= 78 && usableH >= 28
            ? 10.2
            : usableW >= 54
              ? 9
              : 7.8;
    const charW = fontSize * 0.56;
    const maxChars = Math.max(3, Math.floor(usableW / charW));
    const lineGap = fontSize + 2.4;
    const maxLines = Math.max(1, Math.min(4, Math.floor(usableH / lineGap)));

    const rawLines: { text: string; size: number; weight: 400 | 500 | 600 | 700; color: string }[] = [];

    if (code && maxLines >= 3 && maxChars >= code.length + 1) {
      rawLines.push({
        text: truncateText(code, maxChars),
        size: Math.max(7.2, fontSize - 2),
        weight: 600,
        color: metaColor,
      });
    }

    if (fullName.length <= maxChars) {
      rawLines.push({ text: fullName, size: fontSize, weight: 700, color: textColor });
    } else if (given && surname && maxLines >= 2 && rawLines.length + 2 <= maxLines) {
      rawLines.push({ text: truncateText(given, maxChars), size: fontSize, weight: 500, color: textColor });
      rawLines.push({ text: truncateText(surname, maxChars), size: fontSize, weight: 700, color: textColor });
    } else {
      rawLines.push({
        text: truncateText(shortName.length <= maxChars ? shortName : surname || fullName, maxChars),
        size: fontSize,
        weight: 700,
        color: textColor,
      });
    }

    if (years && rawLines.length < maxLines) {
      rawLines.push({
        text: truncateText(years, maxChars),
        size: Math.max(7.4, fontSize - 1.5),
        weight: 400,
        color: subColor,
      });
    }
    if (place && rawLines.length < maxLines) {
      rawLines.push({
        text: truncateText(place, maxChars),
        size: Math.max(7, fontSize - 2),
        weight: 400,
        color: metaColor,
      });
    }

    const totalH = (rawLines.length - 1) * lineGap;
    const lines: FanTextLine[] = rawLines.map((l, idx) => ({
      text: l.text,
      fontSize: l.size,
      fontWeight: l.weight,
      fill: l.color,
      dy: -totalH / 2 + idx * lineGap + l.size * 0.34,
    }));

    return { mode: 'tangential', x: pos.x, y: pos.y, rotateDeg, lines };
  }

  // Radial mode for narrow outer wedges (reveals progressively when zooming in)
  if (screenArcLen < 9.5 || screenThickness < 18) {
    return { mode: 'hidden', x: pos.x, y: pos.y, rotateDeg: 0, lines: [] };
  }

  const isRightSide = normMid > 0 && normMid < Math.PI;
  const rotateDeg = isRightSide
    ? (normMid * 180) / Math.PI - 90
    : (normMid * 180) / Math.PI + 90;

  const usableLen = Math.max(20, screenThickness * 0.88);
  const fontSize = Math.min(12, Math.max(6.8, screenArcLen >= 28 ? 11.2 : screenArcLen * 0.48));
  const lineGap = fontSize + 1.8;
  const maxLines = Math.max(1, Math.min(4, Math.floor((screenArcLen * 0.86) / lineGap)));
  const charW = fontSize * 0.56;
  const maxChars = Math.max(3, Math.floor(usableLen / charW));

  const labelCandidate =
    fullName.length <= maxChars
      ? fullName
      : shortName.length <= maxChars
        ? shortName
        : surname || fullName;

  const rawLines: { text: string; size: number; weight: 400 | 500 | 600 | 700; color: string }[] = [];

  if (code && maxLines >= 3 && maxChars >= code.length) {
    rawLines.push({
      text: truncateText(code, maxChars),
      size: Math.max(6.6, fontSize - 1.8),
      weight: 600,
      color: metaColor,
    });
  }

  if (fullName.length <= maxChars) {
    rawLines.push({ text: fullName, size: fontSize, weight: 600, color: textColor });
  } else if (given && surname && maxLines >= 2 && rawLines.length + 2 <= maxLines) {
    rawLines.push({ text: truncateText(given, maxChars), size: fontSize, weight: 500, color: textColor });
    rawLines.push({ text: truncateText(surname, maxChars), size: fontSize, weight: 700, color: textColor });
  } else {
    rawLines.push({
      text: truncateText(labelCandidate, maxChars),
      size: fontSize,
      weight: 600,
      color: textColor,
    });
  }

  if (years && rawLines.length < maxLines) {
    const secondary = maxLines === 2 && code ? `${code} ${years}` : years;
    rawLines.push({
      text: truncateText(secondary, maxChars),
      size: Math.max(6.6, fontSize - 1.2),
      weight: 400,
      color: subColor,
    });
  }
  if (place && rawLines.length < maxLines) {
    rawLines.push({
      text: truncateText(place, maxChars),
      size: Math.max(6.4, fontSize - 1.6),
      weight: 400,
      color: metaColor,
    });
  }

  const totalH = (rawLines.length - 1) * lineGap;
  const lines: FanTextLine[] = rawLines.map((l, idx) => ({
    text: l.text,
    fontSize: l.size,
    fontWeight: l.weight,
    fill: l.color,
    dy: -totalH / 2 + idx * lineGap + l.size * 0.34,
  }));

  return { mode: 'radial', x: pos.x, y: pos.y, rotateDeg, lines };
}

/**
 * Recomputes crisp, readable text layout for a segment at the current screen zoom level.
 * Returned font sizes and offsets are in screen pixels (for rendering outside scale(zoom)).
 */
export function computeSegmentTextLayout(
  seg: FanSegment,
  labels: FanLabelOptions,
  zoomLevel: number
): FanSegmentTextLayout {
  const codeText =
    seg.branch === 'ancestor' && seg.kekule
      ? `K ${seg.kekule}`
      : seg.henryCode
        ? seg.henryCode.startsWith('[')
          ? seg.henryCode
          : `[${seg.henryCode}]`
        : null;
  return computeTextLayout({
    person: seg.person,
    isGap: seg.isGap,
    startAngle: seg.startAngle,
    endAngle: seg.endAngle,
    innerR: seg.innerRadius,
    outerR: seg.outerRadius,
    textColor: seg.textColor,
    codeText,
    labels,
    zoomLevel,
  });
}

/**
 * Computes crisp core-circle text lines scaled safely for the current screen zoom level.
 */
export function computeCoreTextLayout(
  seg: FanSegment,
  labels: FanLabelOptions,
  zoomLevel: number
): FanTextLine[] {
  const person = seg.person;
  if (!person) return [];
  const zoom = Math.max(0.2, zoomLevel);
  const screenRadius = seg.outerRadius * zoom;
  if (screenRadius < 18) return [];

  const given = (person.given_name ?? '').trim();
  const surname = (person.surname ?? '').trim();
  const years = labels.showYears ? formatPersonYears(person) : '';
  const code = labels.showCode
    ? seg.henryCode
      ? `[${seg.henryCode}]`
      : seg.kekule
        ? `K ${seg.kekule}`
        : ''
    : '';

  const baseSize = Math.min(15, Math.max(8, screenRadius * 0.165));
  const usableW = Math.max(24, screenRadius * 1.68);
  const maxChars = Math.max(4, Math.floor(usableW / (baseSize * 0.56)));

  const rawCore: { text: string; size: number; weight: 400 | 500 | 600 | 700; color: string }[] = [];
  if (code && screenRadius >= 38) {
    rawCore.push({
      text: truncateText(code, maxChars),
      size: Math.max(7.5, baseSize - 2.5),
      weight: 600,
      color: seg.textColor === '#ffffff' ? '#93c5fd' : '#2563eb',
    });
  }
  if (given && surname && screenRadius >= 34) {
    rawCore.push({ text: truncateText(given, maxChars), size: baseSize - 0.5, weight: 500, color: seg.textColor });
    rawCore.push({ text: truncateText(surname, maxChars), size: baseSize, weight: 700, color: seg.textColor });
  } else {
    rawCore.push({ text: truncateText(getPersonFullName(person), maxChars), size: baseSize, weight: 700, color: seg.textColor });
  }
  if (years && screenRadius >= 32) {
    rawCore.push({
      text: truncateText(years, maxChars),
      size: Math.max(7.5, baseSize - 2),
      weight: 400,
      color: seg.textColor === '#ffffff' ? 'rgba(255,255,255,0.82)' : '#475569',
    });
  }

  const lineGap = baseSize + 2.4;
  const totalH = (rawCore.length - 1) * lineGap;
  return rawCore.map((l, i) => ({
    text: l.text,
    fontSize: l.size,
    fontWeight: l.weight,
    fill: l.color,
    dy: -totalH / 2 + i * lineGap + l.size * 0.34,
  }));
}

function buildLegendItems(scheme: FanColorScheme, variant: FanChartVariant): FanLegendItem[] {
  switch (scheme) {
    case 'print':
      return [
        { labelKey: 'fanchart_legend_odd_gen', fallbackLabel: 'Ungerade Gen.', color: '#ffffff', stroke: '#334155' },
        { labelKey: 'fanchart_legend_even_gen', fallbackLabel: 'Gerade Gen.', color: '#f8fafc', stroke: '#334155' },
      ];
    case 'sex':
      return [
        { labelKey: 'stats_sex_male', fallbackLabel: 'Männlich', color: '#dbeafe', stroke: '#93c5fd' },
        { labelKey: 'stats_sex_female', fallbackLabel: 'Weiblich', color: '#fce7f3', stroke: '#f9a8d4' },
        { labelKey: 'stats_sex_unknown', fallbackLabel: 'Unbekannt', color: '#ede9fe', stroke: '#c4b5fd' },
      ];
    case 'implex_completeness':
      return [
        { labelKey: 'fanchart_legend_implex', fallbackLabel: 'Implex (Ahnenschwund)', color: IMPLEX_ACCENTS[0] },
        { labelKey: 'fanchart_legend_comp_low', fallbackLabel: 'Wenig Daten (0–1/4)', color: COMPLETENESS_COLORS[0], stroke: COMPLETENESS_STROKES[0] },
        { labelKey: 'fanchart_legend_comp_mid', fallbackLabel: 'Teilweise (2/4)', color: COMPLETENESS_COLORS[2], stroke: COMPLETENESS_STROKES[2] },
        { labelKey: 'fanchart_legend_comp_full', fallbackLabel: 'Vollständig (4/4)', color: COMPLETENESS_COLORS[4], stroke: COMPLETENESS_STROKES[4] },
      ];
    case 'generation': {
      const items: FanLegendItem[] = [];
      if (variant !== 'descendants') {
        items.push({ labelKey: 'fanchart_legend_ancestors_gen', fallbackLabel: 'Vorfahren (innen → außen)', color: GENERATION_ANCESTOR_COLORS[1] });
      }
      if (variant !== 'ancestors') {
        items.push({ labelKey: 'fanchart_legend_descendants_gen', fallbackLabel: 'Nachkommen (innen → außen)', color: GENERATION_DESCENDANT_COLORS[2] });
      }
      return items;
    }
    case 'lineage':
    default: {
      const items: FanLegendItem[] = [];
      if (variant !== 'descendants') {
        items.push(
          { labelKey: 'fanchart_legend_pat_pat', fallbackLabel: 'Väterl. Großvater-Linie', color: LINEAGE_COLORS.paternal_paternal[0] },
          { labelKey: 'fanchart_legend_pat_mat', fallbackLabel: 'Väterl. Großmutter-Linie', color: LINEAGE_COLORS.paternal_maternal[0] },
          { labelKey: 'fanchart_legend_mat_pat', fallbackLabel: 'Mütterl. Großvater-Linie', color: LINEAGE_COLORS.maternal_paternal[0] },
          { labelKey: 'fanchart_legend_mat_mat', fallbackLabel: 'Mütterl. Großmutter-Linie', color: LINEAGE_COLORS.maternal_maternal[0] },
        );
      }
      if (variant !== 'ancestors') {
        items.push({ labelKey: 'fanchart_legend_descendants', fallbackLabel: 'Nachkommen', color: DESCENDANT_BRANCH_COLORS[0], stroke: '#86efac' });
      }
      return items;
    }
  }
}

export function buildFanChartScene(
  persons: Person[],
  rootPersonId: string | null,
  options: FanLayoutOptions
): FanChartScene | null {
  if (!rootPersonId) return null;
  const personById = new Map<string, Person>();
  for (const p of persons) personById.set(p.id, p);

  const rootPerson = personById.get(rootPersonId);
  if (!rootPerson) return null;

  const variant = options.variant;
  const angle: FanAngle = variant === 'horizon' ? 180 : options.angle;
  const ancestorMaxDepth =
    variant === 'descendants' ? 0 : Math.min(8, Math.max(1, options.ancestorDepth));
  const descendantMaxDepth =
    variant === 'ancestors' ? 0 : Math.min(8, Math.max(1, options.descendantDepth));

  // Build children lookup map (deduplicated & chronologically sorted)
  const childrenByParent = new Map<string, Person[]>();
  const seenEdge = new Set<string>();
  for (const child of persons) {
    const pIds = new Set<string>(child.parent_ids || []);
    if (child.father_id) pIds.add(child.father_id);
    if (child.mother_id) pIds.add(child.mother_id);
    for (const pid of pIds) {
      const edgeKey = `${pid}->${child.id}`;
      if (seenEdge.has(edgeKey)) continue;
      seenEdge.add(edgeKey);
      if (!childrenByParent.has(pid)) childrenByParent.set(pid, []);
      childrenByParent.get(pid)!.push(child);
    }
  }
  childrenByParent.forEach(list => list.sort(comparePersonsByBirth));

  const getPartnerNames = (p: Person | null): string[] => {
    if (!p || !p.spouses?.length) return [];
    return p.spouses
      .map(sp => {
        const partner = personById.get(sp.id);
        return partner ? getPersonFullName(partner) : '';
      })
      .filter(Boolean);
  };

  // Pre-compute Implex counts in the visible ancestor subtree
  const ancestorOccurrences = new Map<string, number>();
  if (ancestorMaxDepth > 0) {
    const countAnc = (p: Person, depth: number, pathIds: Set<string>) => {
      if (depth >= ancestorMaxDepth) return;
      const { father, mother } = resolveParents(p, personById);
      for (const par of [father, mother]) {
        if (!par || pathIds.has(par.id)) continue;
        ancestorOccurrences.set(par.id, (ancestorOccurrences.get(par.id) ?? 0) + 1);
        const nextPath = new Set(pathIds);
        nextPath.add(par.id);
        countAnc(par, depth + 1, nextPath);
      }
    };
    countAnc(rootPerson, 0, new Set([rootPerson.id]));
  }

  const implexPersonIds = new Set<string>();
  const implexGroupByPersonId = new Map<string, number>();
  let nextImplexGroup = 0;
  let implexDuplicateCount = 0;
  ancestorOccurrences.forEach((count, pid) => {
    if (count > 1) {
      implexPersonIds.add(pid);
      implexGroupByPersonId.set(pid, nextImplexGroup++);
      implexDuplicateCount += count - 1;
    }
  });

  // Ring radii
  const ancRadii = computeRingRadii(ancestorMaxDepth, CORE_RADIUS);
  const descRadii = computeRingRadii(descendantMaxDepth, CORE_RADIUS);
  const companionExtra =
    options.showDescendantPartners && descendantMaxDepth > 0
      ? COMPANION_ARC_GAP + COMPANION_ARC_THICKNESS
      : 0;
  const maxAncR = ancRadii[ancRadii.length - 1] ?? CORE_RADIUS;
  const maxDescR = (descRadii[descRadii.length - 1] ?? CORE_RADIUS) + companionExtra;
  const maxRadius = Math.max(maxAncR, maxDescR);

  const segments: FanSegment[] = [];
  const companionArcs: FanCompanionArc[] = [];
  const visiblePersonIds = new Set<string>([rootPerson.id]);

  // Core segment (Proband)
  const coreStyle = resolveSegmentStyle({
    branch: 'core',
    isGap: false,
    person: rootPerson,
    depth: 0,
    maxDepth: Math.max(ancestorMaxDepth, descendantMaxDepth),
    implexGroup: null,
    completeness: getCompletenessScore(rootPerson),
    scheme: options.colorScheme,
  });

  const coreLines: FanTextLine[] = [];
  const coreGiven = (rootPerson.given_name ?? '').trim();
  const coreSurname = (rootPerson.surname ?? '').trim();
  const coreYears = options.labels.showYears ? formatPersonYears(rootPerson) : '';
  const coreCode = options.labels.showCode
    ? variant === 'ancestors'
      ? 'K 1'
      : options.activeProbandId && rootPerson.proband_data[options.activeProbandId]?.henry_code
        ? `[${rootPerson.proband_data[options.activeProbandId].henry_code}]`
        : ''
    : '';
  const rawCore: { text: string; size: number; weight: 400 | 500 | 600 | 700; color: string }[] = [];
  if (coreCode) {
    rawCore.push({
      text: truncateText(coreCode, 16),
      size: 8.5,
      weight: 600,
      color: coreStyle.textColor === '#ffffff' ? '#93c5fd' : '#2563eb',
    });
  }
  if (coreGiven && coreSurname) {
    rawCore.push({ text: truncateText(coreGiven, 16), size: 11, weight: 500, color: coreStyle.textColor });
    rawCore.push({ text: truncateText(coreSurname, 16), size: 12, weight: 700, color: coreStyle.textColor });
  } else {
    rawCore.push({ text: truncateText(getPersonFullName(rootPerson), 15), size: 11.5, weight: 700, color: coreStyle.textColor });
  }
  if (coreYears) {
    rawCore.push({
      text: coreYears,
      size: 9.5,
      weight: 400,
      color: coreStyle.textColor === '#ffffff' ? 'rgba(255,255,255,0.82)' : '#475569',
    });
  }
  const coreLineGap = 13.5;
  const coreTotalH = (rawCore.length - 1) * coreLineGap;
  rawCore.forEach((l, i) => {
    coreLines.push({
      text: l.text,
      fontSize: l.size,
      fontWeight: l.weight,
      fill: l.color,
      dy: -coreTotalH / 2 + i * coreLineGap + l.size * 0.34,
    });
  });

  const rootPartnerNames = getPartnerNames(rootPerson);
  segments.push({
    key: 'core',
    branch: 'core',
    personId: rootPerson.id,
    person: rootPerson,
    isGap: false,
    depth: 0,
    kekule: variant !== 'descendants' ? 1 : null,
    henryCode:
      options.activeProbandId && rootPerson.proband_data[options.activeProbandId]?.henry_code
        ? rootPerson.proband_data[options.activeProbandId].henry_code
        : null,
    implexGroup: null,
    implexCount: 1,
    completeness: getCompletenessScore(rootPerson),
    startAngle: 0,
    endAngle: Math.PI * 2,
    innerRadius: 0,
    outerRadius: CORE_RADIUS,
    pathD: buildArcPath(0, CORE_RADIUS, 0, Math.PI * 2),
    fill: coreStyle.fill,
    stroke: coreStyle.stroke,
    strokeWidth: coreStyle.strokeWidth,
    textColor: coreStyle.textColor,
    parentKey: null,
    ancestorKeys: [],
    textLayout: { mode: 'tangential', x: 0, y: 0, rotateDeg: 0, lines: coreLines },
    partnerNames: rootPartnerNames,
    partnerSummary: rootPartnerNames.join(', '),
  });

  // Optional Center Partner Badges
  const centerPartners: FanCenterPartnerBadge[] = [];
  if (options.showCenterPartner && rootPerson.spouses?.length) {
    const shownSpouses = rootPerson.spouses.slice(0, 2);
    shownSpouses.forEach((sp, idx) => {
      const partner = personById.get(sp.id);
      if (!partner) return;
      const relationSymbol = sp.is_unmarried ? '⚯' : sp.is_divorced || sp.divorce_date ? '⚮' : '⚭';
      const displayName = truncateText(getPersonFullName(partner), 20);
      const yearsText = formatPersonYears(partner);
      const badgeW = 114;
      const badgeH = yearsText ? 30 : 20;
      const offsetY = shownSpouses.length === 1 ? 0 : idx === 0 ? -19 : 19;
      centerPartners.push({
        partnerId: partner.id,
        partner,
        displayName,
        yearsText,
        relationSymbol,
        x: CORE_RADIUS + 10,
        y: offsetY - badgeH / 2,
        width: badgeW,
        height: badgeH,
      });
    });
  }

  // =========================================================================
  // 1. ANCESTORS (always Father LEFT, Mother RIGHT)
  // =========================================================================
  if (ancestorMaxDepth > 0) {
    const isBottomHalf = variant === 'horizon';
    // In top half: left = -span/2, right = +span/2 (increasing angle left -> right)
    // In bottom half: left = 3*PI/2 - gap, right = PI/2 + gap (decreasing angle left -> right)
    const spanRad = (angle * Math.PI) / 180;
    const ancLeftBound = isBottomHalf ? (Math.PI * 3) / 2 - HORIZON_GAP_RAD : -spanRad / 2;
    const ancRightBound = isBottomHalf ? Math.PI / 2 + HORIZON_GAP_RAD : spanRad / 2;

    const padRad = 0.004;

    const visitAncestor = (
      person: Person | null,
      depth: number,
      kekule: number,
      leftAngle: number,
      rightAngle: number,
      parentKey: string,
      ancestorKeys: string[],
      quadrant: AncestorQuadrant | undefined,
      pathIds: Set<string>
    ) => {
      if (depth > ancestorMaxDepth) return;
      if (!person && !options.showGaps) return;

      const a0 = Math.min(leftAngle, rightAngle);
      const a1 = Math.max(leftAngle, rightAngle);
      const effPad = Math.min(padRad, (a1 - a0) * 0.08);
      const s = a0 + effPad;
      const e = a1 - effPad;
      if (e <= s) return;

      const innerR = ancRadii[depth - 1];
      const outerR = ancRadii[depth];
      const segKey = `anc-${kekule}`;
      const isGap = !person;
      if (person) visiblePersonIds.add(person.id);

      const implexCount = person ? ancestorOccurrences.get(person.id) ?? 1 : 0;
      const implexGroup = person && implexCount > 1 ? implexGroupByPersonId.get(person.id) ?? null : null;
      const completeness = getCompletenessScore(person);
      const style = resolveSegmentStyle({
        branch: 'ancestor',
        isGap,
        person,
        depth,
        maxDepth: ancestorMaxDepth,
        quadrant,
        implexGroup,
        completeness,
        scheme: options.colorScheme,
      });

      const codeText = `K ${kekule}`;
      const textLayout = computeTextLayout({
        person,
        isGap,
        startAngle: s,
        endAngle: e,
        innerR,
        outerR,
        textColor: style.textColor,
        codeText,
        labels: options.labels,
      });

      const pNames = getPartnerNames(person);
      segments.push({
        key: segKey,
        branch: 'ancestor',
        personId: person?.id ?? null,
        person,
        isGap,
        depth,
        kekule,
        henryCode: null,
        quadrant,
        implexGroup,
        implexCount,
        completeness,
        startAngle: s,
        endAngle: e,
        innerRadius: innerR,
        outerRadius: outerR,
        pathD: buildArcPath(innerR, outerR, s, e),
        fill: style.fill,
        stroke: style.stroke,
        strokeWidth: style.strokeWidth,
        strokeDasharray: style.strokeDasharray,
        textColor: style.textColor,
        parentKey,
        ancestorKeys,
        textLayout,
        partnerNames: pNames,
        partnerSummary: pNames.join(', '),
      });

      if (depth >= ancestorMaxDepth) return;
      if (!person) {
        if (options.showGaps) {
          const mid = (leftAngle + rightAngle) / 2;
          const nextAnc = [...ancestorKeys, segKey];
          visitAncestor(null, depth + 1, kekule * 2, leftAngle, mid, segKey, nextAnc, quadrant, pathIds);
          visitAncestor(null, depth + 1, kekule * 2 + 1, mid, rightAngle, segKey, nextAnc, quadrant, pathIds);
        }
        return;
      }

      const { father, mother } = resolveParents(person, personById);
      const mid = (leftAngle + rightAngle) / 2;
      const nextAnc = [...ancestorKeys, segKey];
      const nextQuadFather: AncestorQuadrant =
        depth === 1
          ? quadrant === 'maternal'
            ? 'maternal_paternal'
            : 'paternal_paternal'
          : quadrant ?? 'paternal';
      const nextQuadMother: AncestorQuadrant =
        depth === 1
          ? quadrant === 'maternal'
            ? 'maternal_maternal'
            : 'paternal_maternal'
          : quadrant ?? 'maternal';

      const safeFather = father && !pathIds.has(father.id) ? father : null;
      const safeMother = mother && !pathIds.has(mother.id) ? mother : null;

      const fPath = new Set(pathIds);
      if (safeFather) fPath.add(safeFather.id);
      const mPath = new Set(pathIds);
      if (safeMother) mPath.add(safeMother.id);

      // Father ALWAYS on the left sub-range, Mother ALWAYS on the right sub-range
      visitAncestor(safeFather, depth + 1, kekule * 2, leftAngle, mid, segKey, nextAnc, nextQuadFather, fPath);
      visitAncestor(safeMother, depth + 1, kekule * 2 + 1, mid, rightAngle, segKey, nextAnc, nextQuadMother, mPath);
    };

    const { father: rootFather, mother: rootMother } = resolveParents(rootPerson, personById);
    const ancMid = (ancLeftBound + ancRightBound) / 2;
    const fPath = new Set([rootPerson.id]);
    if (rootFather) fPath.add(rootFather.id);
    const mPath = new Set([rootPerson.id]);
    if (rootMother) mPath.add(rootMother.id);

    visitAncestor(rootFather, 1, 2, ancLeftBound, ancMid, 'core', ['core'], 'paternal', fPath);
    visitAncestor(rootMother, 1, 3, ancMid, ancRightBound, 'core', ['core'], 'maternal', mPath);
  }

  // =========================================================================
  // 2. DESCENDANTS (chronological left -> right, proportional leaf weights)
  // =========================================================================
  if (descendantMaxDepth > 0) {
    const spanRad = variant === 'horizon' ? Math.PI - HORIZON_GAP_RAD * 2 : (angle * Math.PI) / 180;
    const descStart = -spanRad / 2;
    const descEnd = spanRad / 2;
    const padRad = 0.004;

    const leafWeightCache = new Map<string, number>();
    const getLeafWeight = (person: Person, depth: number, pathIds: Set<string>): number => {
      if (depth >= descendantMaxDepth) return 1;
      const cacheKey = `${person.id}:${depth}`;
      if (leafWeightCache.has(cacheKey)) return leafWeightCache.get(cacheKey)!;
      const kids = (childrenByParent.get(person.id) ?? []).filter(k => !pathIds.has(k.id));
      if (kids.length === 0) return 1;
      let sum = 0;
      for (const kid of kids) {
        const nextPath = new Set(pathIds);
        nextPath.add(kid.id);
        sum += getLeafWeight(kid, depth + 1, nextPath);
      }
      const res = Math.max(1, sum);
      leafWeightCache.set(cacheKey, res);
      return res;
    };

    const visitDescendant = (
      person: Person,
      depth: number,
      relPath: string,
      a0: number,
      a1: number,
      parentKey: string,
      ancestorKeys: string[],
      pathIds: Set<string>
    ) => {
      const effPad = Math.min(padRad, (a1 - a0) * 0.08);
      const s = a0 + effPad;
      const e = a1 - effPad;
      if (e <= s) return;

      const innerR = descRadii[depth - 1];
      const outerR = descRadii[depth];
      const segKey = `desc-${relPath}`;
      visiblePersonIds.add(person.id);

      const storedHenry =
        options.activeProbandId && person.proband_data[options.activeProbandId]?.henry_code
          ? person.proband_data[options.activeProbandId].henry_code
          : null;
      const codeText = storedHenry ? `[${storedHenry}]` : relPath;
      const completeness = getCompletenessScore(person);
      const style = resolveSegmentStyle({
        branch: 'descendant',
        isGap: false,
        person,
        depth,
        maxDepth: descendantMaxDepth,
        implexGroup: null,
        completeness,
        scheme: options.colorScheme,
      });

      const textLayout = computeTextLayout({
        person,
        isGap: false,
        startAngle: s,
        endAngle: e,
        innerR,
        outerR,
        textColor: style.textColor,
        codeText,
        labels: options.labels,
      });

      const pNames = getPartnerNames(person);
      segments.push({
        key: segKey,
        branch: 'descendant',
        personId: person.id,
        person,
        isGap: false,
        depth,
        henryCode: storedHenry ?? relPath,
        implexGroup: null,
        implexCount: 1,
        completeness,
        startAngle: s,
        endAngle: e,
        innerRadius: innerR,
        outerRadius: outerR,
        pathD: buildArcPath(innerR, outerR, s, e),
        fill: style.fill,
        stroke: style.stroke,
        strokeWidth: style.strokeWidth,
        textColor: style.textColor,
        parentKey,
        ancestorKeys,
        textLayout,
        partnerNames: pNames,
        partnerSummary: pNames.join(', '),
      });

      // Optional thin partner companion arcs along the outer rim of this descendant
      if (options.showDescendantPartners && person.spouses?.length) {
        const spList = person.spouses
          .map(sp => ({ sp, partner: personById.get(sp.id) }))
          .filter((x): x is { sp: NonNullable<Person['spouses']>[number]; partner: Person } => Boolean(x.partner));
        if (spList.length > 0) {
          const arcSpan = e - s;
          const partSpan = arcSpan / spList.length;
          const cInner = outerR + COMPANION_ARC_GAP;
          const cOuter = cInner + COMPANION_ARC_THICKNESS;
          spList.forEach(({ sp, partner }, idx) => {
            const ps = s + idx * partSpan;
            const pe = s + (idx + 1) * partSpan;
            if (pe - ps <= 0.002) return;
            const sx = (partner.sex ?? '').toUpperCase();
            const isDiv = Boolean(sp.is_divorced || sp.divorce_date);
            const isUnm = Boolean(sp.is_unmarried);
            const fill =
              options.colorScheme === 'print'
                ? '#e2e8f0'
                : sx === 'M'
                  ? '#93c5fd'
                  : sx === 'F'
                    ? '#f9a8d4'
                    : '#c4b5fd';
            companionArcs.push({
              key: `comp-${segKey}-${partner.id}-${idx}`,
              ownerSegmentKey: segKey,
              ownerPersonId: person.id,
              partnerId: partner.id,
              partner,
              displayName: getPersonFullName(partner),
              yearsText: formatPersonYears(partner),
              startAngle: ps,
              endAngle: pe,
              innerRadius: cInner,
              outerRadius: cOuter,
              pathD: buildArcPath(cInner, cOuter, ps, pe),
              fill,
              stroke: isDiv ? '#94a3b8' : isUnm ? '#a855f7' : '#ffffff',
              isDivorced: isDiv,
              isUnmarried: isUnm,
            });
          });
        }
      }

      if (depth >= descendantMaxDepth) return;
      const kids = (childrenByParent.get(person.id) ?? []).filter(k => !pathIds.has(k.id));
      if (kids.length === 0) return;

      const weights = kids.map(k => {
        const nextPath = new Set(pathIds);
        nextPath.add(k.id);
        return getLeafWeight(k, depth + 1, nextPath);
      });
      const totalWeight = weights.reduce((acc, w) => acc + w, 0);
      let cursor = a0;
      const nextAnc = [...ancestorKeys, segKey];

      kids.forEach((kid, idx) => {
        const share = ((a1 - a0) * weights[idx]) / totalWeight;
        const kidStart = cursor;
        const kidEnd = cursor + share;
        cursor = kidEnd;
        const nextPath = new Set(pathIds);
        nextPath.add(kid.id);
        visitDescendant(kid, depth + 1, `${relPath}.${idx + 1}`, kidStart, kidEnd, segKey, nextAnc, nextPath);
      });
    };

    const rootKids = (childrenByParent.get(rootPerson.id) ?? []).filter(k => k.id !== rootPerson.id);
    if (rootKids.length > 0) {
      const weights = rootKids.map(k => {
        const pSet = new Set([rootPerson.id, k.id]);
        return getLeafWeight(k, 1, pSet);
      });
      const totalWeight = weights.reduce((acc, w) => acc + w, 0);
      let cursor = descStart;
      rootKids.forEach((kid, idx) => {
        const share = ((descEnd - descStart) * weights[idx]) / totalWeight;
        const kidStart = cursor;
        const kidEnd = cursor + share;
        cursor = kidEnd;
        visitDescendant(kid, 1, `${idx + 1}`, kidStart, kidEnd, 'core', ['core'], new Set([rootPerson.id, kid.id]));
      });
    }
  }

  // Compute tight bounding box for fit-to-screen and clean exports
  const pad = 34;
  let minX = -maxRadius - pad;
  let maxX = maxRadius + pad;
  let minY = -maxRadius - pad;
  let maxY = maxRadius + pad;

  if (variant !== 'horizon' && angle <= 180) {
    maxY = CORE_RADIUS + pad;
  } else if (variant !== 'horizon' && angle <= 240) {
    const extY = Math.max(CORE_RADIUS, Math.abs(Math.cos(((angle / 2) * Math.PI) / 180)) * maxRadius);
    maxY = extY + pad;
  } else if (variant !== 'horizon' && angle <= 270) {
    const extY = Math.max(CORE_RADIUS, Math.abs(Math.cos(((angle / 2) * Math.PI) / 180)) * maxRadius);
    maxY = extY + pad;
  }

  if (variant === 'horizon') {
    minX = -maxRadius - 125;
    maxX = maxRadius + 125;
    minY = -maxDescR - pad;
    maxY = maxAncR + pad;
  }

  for (const bp of centerPartners) {
    maxX = Math.max(maxX, bp.x + bp.width + 24);
  }

  return {
    rootPersonId: rootPerson.id,
    rootPerson,
    variant,
    angle,
    colorScheme: options.colorScheme,
    coreRadius: CORE_RADIUS,
    maxRadius,
    horizonGapRad: HORIZON_GAP_RAD,
    ancestorMaxDepth,
    descendantMaxDepth,
    segments,
    companionArcs,
    centerPartners,
    implexPersonIds,
    implexDuplicateCount,
    totalVisiblePersons: visiblePersonIds.size,
    bounds: {
      minX,
      minY,
      maxX,
      maxY,
      width: maxX - minX,
      height: maxY - minY,
    },
    legendItems: buildLegendItems(options.colorScheme, variant),
    coreTextLines: coreLines,
  };
}
