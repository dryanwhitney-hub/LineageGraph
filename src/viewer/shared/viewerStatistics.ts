import type {
  ExportBranchSummary,
  ExportTreeNode,
} from '../../utils/exportTreeBuilder';
import type { PrivacyLevel } from './privacyFilter';

export interface ViewerOldestPersonStat {
  name: string;
  henryCode: string;
  age: number;
  birthYear: number;
  deathYear?: number;
  isDeceased: boolean;
}

export interface ViewerLargestFamilyStat {
  label: string;
  henryCode: string;
  childCount: number;
}

export interface ViewerBranchSizeStat {
  id: string;
  name: string;
  shortCode: string;
  color: string;
  count: number;
  henryCode: string;
}

export interface ViewerNamedCountStat {
  label: string;
  count: number;
}

export interface ViewerLivingTimelinePoint {
  year: number;
  count: number;
}

export interface LgviewStatistics {
  totalPersons: number;
  descendantCount: number;
  totalFamilies: number;
  maxGenerations: number;
  knownDatesCount: number;
  oldestPersons: ViewerOldestPersonStat[];
  largestFamilies: ViewerLargestFamilyStat[];
  branchSizes: ViewerBranchSizeStat[];
  topGivenNames: ViewerNamedCountStat[];
  topSurnames: ViewerNamedCountStat[];
  topPlaces: ViewerNamedCountStat[];
  livingTimeline: ViewerLivingTimelinePoint[];
  livingTimelinePeak: ViewerLivingTimelinePoint | null;
  privacyLevel: PrivacyLevel;
}

const REDACTED_NAMES = new Set([
  'lebende person',
  'living person',
  'personne vivante',
  'pessoa viva',
]);

const IGNORED_NAME_TOKENS = new Set([
  '',
  '?',
  'n.n.',
  'nn',
  'unbekannt',
  'unknown',
  'inconnu',
  'desconhecido',
  '-',
  '—',
]);

const FALLBACK_BRANCH_COLORS = [
  '#2563eb',
  '#059669',
  '#d97706',
  '#7c3aed',
  '#dc2626',
  '#0891b2',
  '#db2777',
  '#4f46e5',
];

function extractYear(raw: string | null | undefined): number | null {
  if (!raw) return null;
  const match = String(raw).match(/\b(1[4-9]\d{2}|20\d{2})\b/);
  return match ? Number(match[1]) : null;
}

function isCleanLabel(raw: string | null | undefined): string | null {
  const trimmed = (raw || '').trim();
  if (!trimmed) return null;
  const lower = trimmed.toLowerCase();
  if (REDACTED_NAMES.has(lower) || IGNORED_NAME_TOKENS.has(lower)) return null;
  return trimmed;
}

function normalizePlaceLabel(raw: string | null | undefined): string | null {
  const trimmed = (raw || '').trim().replace(/\s+/g, ' ');
  if (!trimmed) return null;
  const lower = trimmed.toLowerCase();
  if (IGNORED_NAME_TOKENS.has(lower)) return null;
  return trimmed;
}

function incrementCount(map: Map<string, number>, key: string | null) {
  if (!key) return;
  map.set(key, (map.get(key) || 0) + 1);
}

function toTopList(map: Map<string, number>, limit: number): ViewerNamedCountStat[] {
  return Array.from(map.entries())
    .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
    .slice(0, limit)
    .map(([label, count]) => ({ label, count }));
}

function countSubtreeNodes(node: ExportTreeNode): number {
  let count = 1;
  for (const child of node.children || []) {
    count += countSubtreeNodes(child);
  }
  return count;
}

/**
 * Computes compact, privacy-safe statistics strictly from the already privacy-filtered
 * `rootNode`. Under `living_minimal` or `living_redacted`, living relatives have their
 * vital dates, places, and (for redacted) names already stripped before entering this function,
 * guaranteeing zero data leakage into records, top lists, or living timelines.
 */
export function computeViewerStatistics(
  rootNode: ExportTreeNode,
  branches: ExportBranchSummary[] = [],
  privacyLevel: PrivacyLevel = 'living_minimal',
  referenceYear: number = new Date().getFullYear()
): LgviewStatistics {
  const seenPersonKeys = new Set<string>();
  const seenFamilyKeys = new Set<string>();
  const lifeIntervals: Array<{ start: number; end: number }> = [];
  const oldestCandidates: ViewerOldestPersonStat[] = [];
  const familyCandidates: ViewerLargestFamilyStat[] = [];
  const givenCounts = new Map<string, number>();
  const surnameCounts = new Map<string, number>();
  const placeCounts = new Map<string, number>();

  let descendantCount = 0;
  let maxGenerations = 0;
  let knownDatesCount = 0;

function isRedactedLabel(raw: string | null | undefined): boolean {
  const lower = (raw || '').trim().toLowerCase();
  return REDACTED_NAMES.has(lower);
}

function recordPersonData(opts: {
    dedupeKey: string;
    name: string;
    firstName?: string;
    lastName?: string;
    henryCode: string;
    birthDate?: string;
    baptismDate?: string;
    deathDate?: string;
    birthPlace?: string;
    deathPlace?: string;
    residence?: string;
  }) {
    if (seenPersonKeys.has(opts.dedupeKey)) return;
    seenPersonKeys.add(opts.dedupeKey);

    const redacted = isRedactedLabel(opts.name) || isRedactedLabel(opts.firstName);
    const cleanName = redacted ? null : isCleanLabel(opts.name);
    if (!redacted) {
      const firstToken = isCleanLabel((opts.firstName || '').trim().split(/\s+/)[0]);
      const surname = isCleanLabel(opts.lastName);
      if (firstToken) incrementCount(givenCounts, firstToken);
      if (surname) incrementCount(surnameCounts, surname);
    }

    incrementCount(placeCounts, normalizePlaceLabel(opts.birthPlace));
    incrementCount(placeCounts, normalizePlaceLabel(opts.deathPlace));
    incrementCount(placeCounts, normalizePlaceLabel(opts.residence));

    const birthYear = extractYear(opts.birthDate) ?? extractYear(opts.baptismDate);
    const deathYear = extractYear(opts.deathDate);
    const isDeceased = deathYear !== null || Boolean((opts.deathPlace || '').trim());

    if (birthYear !== null || deathYear !== null) {
      knownDatesCount++;
    }

    if (birthYear !== null && birthYear <= referenceYear) {
      if (deathYear !== null && deathYear >= birthYear) {
        const age = deathYear - birthYear;
        if (age >= 0 && age <= 120) {
          lifeIntervals.push({ start: birthYear, end: Math.min(deathYear, referenceYear) });
          if (cleanName) {
            oldestCandidates.push({
              name: cleanName,
              henryCode: opts.henryCode,
              age,
              birthYear,
              deathYear,
              isDeceased: true,
            });
          }
        }
      } else if (!isDeceased && referenceYear - birthYear < 100) {
        const age = referenceYear - birthYear;
        lifeIntervals.push({ start: birthYear, end: referenceYear });
        if (cleanName && age >= 0 && age <= 120) {
          oldestCandidates.push({
            name: cleanName,
            henryCode: opts.henryCode,
            age,
            birthYear,
            isDeceased: false,
          });
        }
      } else {
        // Historical entry without recorded death date: conservative 65-year lifespan window
        lifeIntervals.push({ start: birthYear, end: Math.min(birthYear + 65, referenceYear) });
      }
    }
  }

  function walk(node: ExportTreeNode) {
    descendantCount++;
    if (node.generation > maxGenerations) {
      maxGenerations = node.generation;
    }

    const nodeKey = node.id ? `id:${node.id}` : `code:${node.henry_code}`;
    recordPersonData({
      dedupeKey: nodeKey,
      name: node.name,
      firstName: node.first_name,
      lastName: node.last_name,
      henryCode: node.henry_code,
      birthDate: node.birth_date,
      baptismDate: node.baptism_date,
      deathDate: node.death_date,
      birthPlace: node.birth_place,
      deathPlace: node.death_place,
      residence: node.residence,
    });

    const uniqueChildCodes = new Set<string>();
    for (const ch of node.children || []) {
      uniqueChildCodes.add(ch.henry_code);
    }
    for (const lc of node.linked_children || []) {
      uniqueChildCodes.add(lc.henry_code);
    }

    if (node.spouses && node.spouses.length > 0) {
      node.spouses.forEach((sp, idx) => {
        const partnerCode = (sp.partner_code || '').trim() || `${node.henry_code}-${sp.order || idx + 1}`;
        const spKey = sp.person_id
          ? `id:${sp.person_id}`
          : sp.implex_code
            ? `code:${sp.implex_code}`
            : `sp:${partnerCode}`;

        recordPersonData({
          dedupeKey: spKey,
          name: sp.name,
          firstName: sp.first_name,
          lastName: sp.last_name,
          henryCode: sp.implex_code || partnerCode,
          birthDate: sp.birth_date,
          baptismDate: sp.baptism_date,
          deathDate: sp.death_date,
          birthPlace: sp.birth_place,
          deathPlace: sp.death_place,
          residence: sp.residence,
        });

        incrementCount(placeCounts, normalizePlaceLabel(sp.marriage_place));

        const famKey = [nodeKey, spKey].sort().join('||');
        if (!seenFamilyKeys.has(famKey)) {
          seenFamilyKeys.add(famKey);
        }
      });
    } else if (uniqueChildCodes.size > 0) {
      seenFamilyKeys.add(`single:${nodeKey}`);
    }

    if (uniqueChildCodes.size > 0) {
      const cleanName = isCleanLabel(node.name);
      if (cleanName) {
        familyCandidates.push({
          label: cleanName,
          henryCode: node.henry_code,
          childCount: uniqueChildCodes.size,
        });
      }
    }

    for (const child of node.children || []) {
      walk(child);
    }
  }

  walk(rootNode);

  // Branch sizes: prefer central branches, fallback to direct generation-2 subtrees
  let branchSizes: ViewerBranchSizeStat[];
  if (branches && branches.length > 0) {
    branchSizes = branches
      .filter(br => br.total_count > 0)
      .map((br, idx) => ({
        id: br.id,
        name: br.name,
        shortCode: br.short_code,
        color: br.color || FALLBACK_BRANCH_COLORS[idx % FALLBACK_BRANCH_COLORS.length],
        count: br.total_count,
        henryCode: br.anchor_henry_code,
      }))
      .sort((a, b) => b.count - a.count || a.name.localeCompare(b.name));
  } else {
    branchSizes = (rootNode.children || [])
      .map((child, idx) => ({
        id: child.id || child.henry_code,
        name: isCleanLabel(child.name) || child.henry_code,
        shortCode: '',
        color: child.lineage_branch_color || FALLBACK_BRANCH_COLORS[idx % FALLBACK_BRANCH_COLORS.length],
        count: countSubtreeNodes(child),
        henryCode: child.henry_code,
      }))
      .sort((a, b) => b.count - a.count || a.name.localeCompare(b.name));
  }

  // Build 5-year living relatives timeline
  const livingTimeline: ViewerLivingTimelinePoint[] = [];
  let livingTimelinePeak: ViewerLivingTimelinePoint | null = null;
  if (lifeIntervals.length > 0) {
    const earliest = Math.max(
      1400,
      Math.floor(Math.min(...lifeIntervals.map(iv => iv.start)) / 5) * 5
    );
    const step = referenceYear - earliest > 400 ? 10 : 5;
    for (let yr = earliest; yr <= referenceYear; yr += step) {
      let count = 0;
      for (const iv of lifeIntervals) {
        if (yr >= iv.start && yr <= iv.end) count++;
      }
      const pt = { year: yr, count };
      livingTimeline.push(pt);
      if (!livingTimelinePeak || count > livingTimelinePeak.count) {
        livingTimelinePeak = pt;
      }
    }
    if (livingTimeline.length > 0 && livingTimeline[livingTimeline.length - 1].year < referenceYear) {
      let count = 0;
      for (const iv of lifeIntervals) {
        if (referenceYear >= iv.start && referenceYear <= iv.end) count++;
      }
      const pt = { year: referenceYear, count };
      livingTimeline.push(pt);
      if (!livingTimelinePeak || count > livingTimelinePeak.count) {
        livingTimelinePeak = pt;
      }
    }
  }

  const oldestPersons = oldestCandidates
    .sort((a, b) => b.age - a.age || a.birthYear - b.birthYear)
    .slice(0, 5);

  const largestFamilies = familyCandidates
    .sort((a, b) => b.childCount - a.childCount || a.label.localeCompare(b.label))
    .slice(0, 5);

  return {
    totalPersons: seenPersonKeys.size,
    descendantCount,
    totalFamilies: seenFamilyKeys.size,
    maxGenerations,
    knownDatesCount,
    oldestPersons,
    largestFamilies,
    branchSizes,
    topGivenNames: toTopList(givenCounts, 10),
    topSurnames: toTopList(surnameCounts, 10),
    topPlaces: toTopList(placeCounts, 10),
    livingTimeline,
    livingTimelinePeak,
    privacyLevel,
  };
}
