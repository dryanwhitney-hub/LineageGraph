import type { Person } from '../../composables/usePersons';
import type { SupportedLocale } from '../../locales/registry';
import {
  resolveGenealogyTree,
  type ResolvedLineageResult,
  type ResolvedPersonMeta,
} from '../design/lineageResolver';
import {
  createDefaultPlacementSettings,
  type DesignDocumentModel,
  type LineagePolicy,
} from '../design/sceneTypes';

export type BranchHeadingStyle = 'name_with_progenitor' | 'name_only';

export interface LineageBranch {
  id: string;
  root_person_id: string;
  anchor_person_id: string;
  name: string;
  short_code: string;
  color: string;
  notes: string;
  created_at: string;
  updated_at: string;
}

export interface LineageBranchInput {
  id?: string | null;
  root_person_id: string;
  anchor_person_id: string;
  name: string;
  short_code?: string;
  color?: string;
  notes?: string;
}

export interface ResolvedLineageBranch extends LineageBranch {
  henryCode: string;
  generation: number;
  depth: number;
  headingLevel: number;
  parentBranchId: string | null;
  ancestorBranchIds: string[];
  childBranchIds: string[];
  directEntryCount: number;
  totalDescendantCount: number;
  progenitorName: string;
  progenitorBirthYear: string;
  progenitorDeathYear: string;
  displayName: string;
}

export interface LineageBranchIndex {
  rootPersonId: string;
  lineagePolicy: LineagePolicy;
  branches: ResolvedLineageBranch[];
  rootBranches: ResolvedLineageBranch[];
  branchById: Map<string, ResolvedLineageBranch>;
  branchByAnchorId: Map<string, ResolvedLineageBranch>;
  personToBranchMap: Map<string, ResolvedLineageBranch>;
  candidateAnchorIds: Set<string>;
  detachedBranches: LineageBranch[];
  resolvedMeta: Map<string, ResolvedPersonMeta>;
}

/**
 * 12 high-contrast, well-separated colors for branches on light card surfaces
 * and dark badge pills (preserves core legacy hex codes for compatibility).
 */
export const LINEAGE_BRANCH_COLOR_PALETTE: readonly string[] = [
  '#1d4ed8', // Royal Blue
  '#0f766e', // Deep Teal
  '#7c3aed', // Violet
  '#b45309', // Amber / Ochre
  '#be123c', // Crimson
  '#15803d', // Forest Green
  '#d9480f', // Terracotta / Orange
  '#3730a3', // Deep Indigo
  '#a21caf', // Magenta / Plum
  '#4d7c0f', // Olive Green
  '#78350f', // Warm Brown
  '#334155', // Slate Charcoal
];

const BRANCH_TYPE_PREFIX_REGEX =
  /^(stamm|zweig|linie|unterstamm|hauptstamm|teilstamm|branch|sub-?branch|lineage|line|lignée|lignee|sous-?lignée|rameau|ramo|sub-?ramo|linha)\b/i;

export function hasBranchTypePrefix(name: string): boolean {
  return BRANCH_TYPE_PREFIX_REGEX.test((name || '').trim());
}

function getBranchWords(locale: SupportedLocale | string): {
  branchWord: string;
  subBranchWord: string;
} {
  const norm = String(locale || 'de').toLowerCase().slice(0, 2);
  if (norm === 'en') return { branchWord: 'Branch', subBranchWord: 'Sub-branch' };
  if (norm === 'fr') return { branchWord: 'Lignée', subBranchWord: 'Sous-lignée' };
  if (norm === 'pt') return { branchWord: 'Ramo', subBranchWord: 'Sub-ramo' };
  return { branchWord: 'Stamm', subBranchWord: 'Unterstamm' };
}

/**
 * Formats a compact branch label for prose references, cross-links, and badges
 * while preventing "Stamm Stamm ..." duplication.
 */
export function formatBranchRefLabel(
  code: string,
  customName: string,
  locale: SupportedLocale | string,
  headingStyle: BranchHeadingStyle = 'name_with_progenitor'
): string {
  const trimmedName = (customName || '').trim();
  const safeCode = (code || '').trim();
  const { branchWord } = getBranchWords(locale);

  if (trimmedName) {
    if (headingStyle === 'name_only') {
      return trimmedName;
    }
    return safeCode ? `${trimmedName} [${safeCode}]` : trimmedName;
  }

  return safeCode ? `${branchWord} [${safeCode}]` : branchWord;
}

/**
 * Formats a chapter/section heading title according to `headingStyle`.
 * Falls back gracefully to "<BranchWord> [<code>] — <ProgenitorName>" when no custom name is defined.
 */
export function formatBranchHeadingTitle(
  code: string,
  customName: string,
  progenitorText: string,
  progenitorLifeSpan: string,
  locale: SupportedLocale | string,
  headingStyle: BranchHeadingStyle = 'name_only'
): string {
  const trimmedName = (customName || '').trim();
  const safeCode = (code || '').trim();
  const safeProgenitor = (progenitorText || '').trim();
  const safeLifeSpan = (progenitorLifeSpan || '').trim();
  const { branchWord } = getBranchWords(locale);

  if (trimmedName) {
    if (headingStyle === 'name_only') {
      return trimmedName;
    }
    const labelPart = safeCode ? `${trimmedName} [${safeCode}]` : trimmedName;
    if (!safeProgenitor) return labelPart;
    return safeLifeSpan
      ? `${labelPart} — ${safeProgenitor} (${safeLifeSpan})`
      : `${labelPart} — ${safeProgenitor}`;
  }

  const fallbackLabel = safeCode ? `${branchWord} [${safeCode}]` : branchWord;
  if (!safeProgenitor) return fallbackLabel;
  if (headingStyle === 'name_only') {
    return `${fallbackLabel} — ${safeProgenitor}`;
  }
  return safeLifeSpan
    ? `${fallbackLabel} — ${safeProgenitor} (${safeLifeSpan})`
    : `${fallbackLabel} — ${safeProgenitor}`;
}

export function adjustStartCode(
  code: string | null | undefined,
  startCode: string | null | undefined
): string {
  const safeCode = typeof code === 'string' ? code : String(code ?? '');
  const trimmed = (typeof startCode === 'string' ? startCode : String(startCode ?? '1')).trim();
  if (!trimmed || trimmed === '1') return safeCode;
  if (safeCode.startsWith('1')) {
    return trimmed + safeCode.slice(1);
  }
  return safeCode;
}

export function compareHenryCodes(a: string, b: string): number {
  if (a === b) return 0;
  if (!a) return -1;
  if (!b) return 1;

  if (a.includes('.') || b.includes('.')) {
    const segsA = a.split('.');
    const segsB = b.split('.');
    const len = Math.max(segsA.length, segsB.length);
    for (let i = 0; i < len; i++) {
      if (i >= segsA.length) return -1;
      if (i >= segsB.length) return 1;
      const numA = parseInt(segsA[i], 10);
      const numB = parseInt(segsB[i], 10);
      if (!Number.isNaN(numA) && !Number.isNaN(numB)) {
        if (numA !== numB) return numA - numB;
      } else {
        const cmp = segsA[i].localeCompare(segsB[i]);
        if (cmp !== 0) return cmp;
      }
    }
    return 0;
  }

  const parseTokens = (s: string): number[] => {
    const tokens: number[] = [];
    let i = 0;
    while (i < s.length) {
      const ch = s[i];
      if (ch >= '1' && ch <= '9') {
        tokens.push(parseInt(ch, 10));
        i++;
      } else if (ch >= 'A' && ch <= 'Z' && ch !== 'X') {
        tokens.push(ch.charCodeAt(0) - 'A'.charCodeAt(0) + 10);
        i++;
      } else if (ch === 'X') {
        i++;
        let numStr = '';
        while (i < s.length && s[i] >= '0' && s[i] <= '9') {
          numStr += s[i];
          i++;
        }
        tokens.push(numStr ? parseInt(numStr, 10) : 999);
      } else {
        tokens.push(ch.charCodeAt(0) + 1000);
        i++;
      }
    }
    return tokens;
  };

  const tA = parseTokens(a);
  const tB = parseTokens(b);
  const minLen = Math.min(tA.length, tB.length);
  for (let i = 0; i < minLen; i++) {
    if (tA[i] !== tB[i]) return tA[i] - tB[i];
  }
  return tA.length - tB.length;
}

function createSyntheticDoc(
  rootPersonId: string,
  lineagePolicy: LineagePolicy
): DesignDocumentModel {
  const now = new Date().toISOString();
  return {
    id: `branch_synth_${rootPersonId}`,
    name: 'Lineage Branches',
    rootPersonId,
    documentKind: 'master',
    growthDirection: 'top_down',
    lineagePolicy,
    routingStyle: 'orthogonal_bus',
    enableLineBridges: true,
    cardDensityProfile: 'standard',
    cardConfig: {} as DesignDocumentModel['cardConfig'],
    bgAssetId: null,
    bgConfig: {} as DesignDocumentModel['bgConfig'],
    placementSettings: createDefaultPlacementSettings(),
    knownPersonIds: [],
    targetZones: [],
    createdAt: now,
    updatedAt: now,
    personRules: {},
    groupRules: {},
    subtreeMounts: {},
    edgeWaypoints: {},
  };
}

function extractYearFromDate(dateStr?: string | null): string {
  const m = (dateStr || '').match(/\b(\d{4})\b/);
  return m ? m[1] : '';
}

function buildPersonDisplayName(person?: Person): string {
  if (!person) return '';
  const name = `${person.given_name || ''} ${person.surname || ''}`.trim();
  return name || person.id;
}

export function resolveLineageBranchIndex(options: {
  rootPersonId: string;
  lineagePolicy?: LineagePolicy;
  persons: Person[];
  branches: LineageBranch[];
  startCode?: string | null;
  locale?: SupportedLocale | string;
}): LineageBranchIndex {
  const rootPersonId = (options.rootPersonId || '').trim();
  const lineagePolicy: LineagePolicy = options.lineagePolicy || 'patrilinear';
  const locale = options.locale || 'de';
  const relevantBranches = (options.branches || []).filter(
    b => b.root_person_id === rootPersonId
  );

  if (!rootPersonId || options.persons.length === 0) {
    return {
      rootPersonId,
      lineagePolicy,
      branches: [],
      rootBranches: [],
      branchById: new Map(),
      branchByAnchorId: new Map(),
      personToBranchMap: new Map(),
      candidateAnchorIds: new Set(),
      detachedBranches: relevantBranches,
      resolvedMeta: new Map(),
    };
  }

  const personMap = new Map(options.persons.map(p => [p.id, p]));
  if (!personMap.has(rootPersonId)) {
    return {
      rootPersonId,
      lineagePolicy,
      branches: [],
      rootBranches: [],
      branchById: new Map(),
      branchByAnchorId: new Map(),
      personToBranchMap: new Map(),
      candidateAnchorIds: new Set(),
      detachedBranches: relevantBranches,
      resolvedMeta: new Map(),
    };
  }

  const synthDoc = createSyntheticDoc(rootPersonId, lineagePolicy);
  const resolved: ResolvedLineageResult = resolveGenealogyTree(
    synthDoc,
    options.persons,
    locale,
    rootPersonId,
    synthDoc
  );

  const candidateAnchorIds = new Set<string>();
  for (const [pid, meta] of resolved.resolvedMeta.entries()) {
    if (pid !== rootPersonId && meta.generation >= 2 && meta.childrenIds.length >= 1) {
      candidateAnchorIds.add(pid);
    }
  }

  const activeBranchesRaw: LineageBranch[] = [];
  const detachedBranches: LineageBranch[] = [];
  for (const br of relevantBranches) {
    if (br.anchor_person_id === rootPersonId || !resolved.resolvedMeta.has(br.anchor_person_id)) {
      detachedBranches.push(br);
    } else {
      activeBranchesRaw.push(br);
    }
  }

  const rawByAnchorId = new Map<string, LineageBranch>();
  for (const br of activeBranchesRaw) {
    if (!rawByAnchorId.has(br.anchor_person_id)) {
      rawByAnchorId.set(br.anchor_person_id, br);
    }
  }

  const resolvedBranches: ResolvedLineageBranch[] = [];
  const branchById = new Map<string, ResolvedLineageBranch>();
  const branchByAnchorId = new Map<string, ResolvedLineageBranch>();

  for (const br of rawByAnchorId.values()) {
    const meta = resolved.resolvedMeta.get(br.anchor_person_id);
    if (!meta) continue;
    const henryCode = adjustStartCode(meta.henryCode, options.startCode);
    const person = personMap.get(br.anchor_person_id) || meta.person;
    const progenitorName = buildPersonDisplayName(person);

    const rb: ResolvedLineageBranch = {
      ...br,
      henryCode,
      generation: meta.generation,
      depth: 0,
      headingLevel: 2,
      parentBranchId: null,
      ancestorBranchIds: [],
      childBranchIds: [],
      directEntryCount: 0,
      totalDescendantCount: 0,
      progenitorName,
      progenitorBirthYear: extractYearFromDate(person?.birth_date),
      progenitorDeathYear: extractYearFromDate(person?.death_date),
      displayName: formatBranchRefLabel(henryCode, br.name, locale, 'name_with_progenitor'),
    };
    resolvedBranches.push(rb);
    branchById.set(rb.id, rb);
    branchByAnchorId.set(rb.anchor_person_id, rb);
  }

  // Sort deterministically by Henry code so parent branches always precede children
  resolvedBranches.sort((a, b) => compareHenryCodes(a.henryCode, b.henryCode));

  // Resolve parentBranchId, ancestorBranchIds, depth & headingLevel via resolvedMeta chain
  for (const rb of resolvedBranches) {
    const ancestorsTopDown: string[] = [];
    const seen = new Set<string>([rb.anchor_person_id]);
    let cursor: string | null =
      resolved.resolvedMeta.get(rb.anchor_person_id)?.resolvedParentId ?? null;

    while (cursor && !seen.has(cursor)) {
      seen.add(cursor);
      const ancBranch = branchByAnchorId.get(cursor);
      if (ancBranch) {
        ancestorsTopDown.unshift(ancBranch.id);
      }
      cursor = resolved.resolvedMeta.get(cursor)?.resolvedParentId ?? null;
    }

    rb.ancestorBranchIds = ancestorsTopDown;
    rb.parentBranchId =
      ancestorsTopDown.length > 0 ? ancestorsTopDown[ancestorsTopDown.length - 1] : null;
    rb.depth = ancestorsTopDown.length;
    rb.headingLevel = rb.depth + 2;

    if (rb.parentBranchId) {
      branchById.get(rb.parentBranchId)?.childBranchIds.push(rb.id);
    }
  }

  const personToBranchMap = new Map<string, ResolvedLineageBranch>();
  const visitedTree = new Set<string>();

  const traverse = (personId: string, activeBranch: ResolvedLineageBranch | null) => {
    if (visitedTree.has(personId)) return;
    visitedTree.add(personId);
    const meta = resolved.resolvedMeta.get(personId);
    if (!meta) return;

    const effectiveBranch = branchByAnchorId.get(personId) || activeBranch;
    if (effectiveBranch) {
      personToBranchMap.set(personId, effectiveBranch);
      effectiveBranch.directEntryCount += 1;
      effectiveBranch.totalDescendantCount += 1;
      for (const ancId of effectiveBranch.ancestorBranchIds) {
        const anc = branchById.get(ancId);
        if (anc) anc.totalDescendantCount += 1;
      }
    }

    for (const childId of meta.childrenIds) {
      traverse(childId, effectiveBranch);
    }
  };

  traverse(rootPersonId, null);

  const rootBranches = resolvedBranches.filter(b => b.parentBranchId === null);

  return {
    rootPersonId,
    lineagePolicy,
    branches: resolvedBranches,
    rootBranches,
    branchById,
    branchByAnchorId,
    personToBranchMap,
    candidateAnchorIds,
    detachedBranches,
    resolvedMeta: resolved.resolvedMeta,
  };
}

export const BRANCH_FILTER_UNASSIGNED = '__unassigned__';

/**
 * Checks whether a person belongs to a selected branch filter (with optional sub-branches)
 * or is unassigned ("Vorlauf") within a resolved `LineageBranchIndex`.
 */
export function matchesLineageBranchFilter(
  personId: string,
  branchIndex: LineageBranchIndex | null,
  branchFilterId: string,
  includeSubBranches = true
): boolean {
  if (!branchFilterId || !branchIndex) return true;
  const assigned = branchIndex.personToBranchMap.get(personId);
  if (branchFilterId === BRANCH_FILTER_UNASSIGNED) {
    return !assigned;
  }
  if (!assigned) return false;
  if (assigned.id === branchFilterId) return true;
  return includeSubBranches ? assigned.ancestorBranchIds.includes(branchFilterId) : false;
}

/**
 * Formats a concise hierarchy tooltip label (ancestor chain + branch name + code).
 */
export function formatBranchHierarchyTooltip(
  branch: ResolvedLineageBranch,
  branchById?: Map<string, ResolvedLineageBranch>,
  locale: SupportedLocale | string = 'de'
): string {
  const parts: string[] = [];
  if (branchById && branch.ancestorBranchIds.length > 0) {
    for (const ancId of branch.ancestorBranchIds) {
      const anc = branchById.get(ancId);
      if (anc) {
        parts.push(formatBranchRefLabel(anc.henryCode, anc.name, locale, 'name_with_progenitor'));
      }
    }
  }
  const ownLabel = formatBranchRefLabel(branch.henryCode, branch.name, locale, 'name_with_progenitor');
  const ownFull = branch.short_code ? `${ownLabel} (${branch.short_code})` : ownLabel;
  parts.push(ownFull);
  return parts.join(' › ');
}
