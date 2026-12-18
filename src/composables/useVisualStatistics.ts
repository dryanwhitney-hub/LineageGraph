import { computed, ref, type Ref } from 'vue';
import { readGedcomSub, type Person } from './usePersons';
import type { LineageBranchIndex } from '../domain/lineage/branchHierarchy';
import type { StatBucket, StatisticsFilterState } from './useStatistics';
import {
  computeAgeYears,
  getCentury,
  isDateUsable,
  type ParsedGedcomDate,
} from '../utils/gedcomDate';

export type SunburstMode = 'ancestors' | 'descendants';
export type SunburstColorMode = 'implex' | 'completeness' | 'lifespan' | 'branch' | 'generation';
export type ChordMode = 'surnames' | 'places';
export type SankeyMode = 'migration' | 'occupation';
export type CirclePackMode = 'place_surname' | 'surname_given';
export type StreamMode = 'surnames' | 'given_names' | 'birth_places';
export type ForceMode = 'auto' | 'surnames' | 'persons';

export interface SunburstNodeData {
  nodeKey: string;
  name: string;
  personId: string | null;
  isGap: boolean;
  depth: number;
  sex: 'M' | 'F' | 'X' | 'U';
  lifespan: number | null;
  completeness: number; // 0..4
  implexGroup: number | null; // >= 0 if person appears multiple times in ancestor tree
  implexCount: number;
  branchColor: string | null;
  branchName: string | null;
  value?: number;
  personIds: string[];
  children?: SunburstNodeData[];
}

export interface ChordData {
  labels: string[];
  matrix: number[][];
  pairPersonIds: string[][][];
  groupPersonIds: string[][];
  totalLinks: number;
}

export interface SankeyNodeData {
  id: string;
  label: string;
  isOther?: boolean;
  column: number; // 0, 1, 2
  value: number;
  personIds: string[];
}

export interface SankeyLinkData {
  source: string;
  target: string;
  sourceLabel: string;
  targetLabel: string;
  value: number;
  personIds: string[];
}

export interface SankeyData {
  columns: number;
  nodes: SankeyNodeData[];
  links: SankeyLinkData[];
  totalFlows: number;
}

export interface CirclePackNodeData {
  id: string;
  name: string;
  level: 0 | 1 | 2;
  value?: number;
  personIds: string[];
  children?: CirclePackNodeData[];
}

export interface HeatmapCell {
  rowKey: string;
  rowLabel: string;
  colKey: string;
  colLabel: string;
  count: number;
  pct: number;
  rowTotal: number;
  personIds: string[];
}

export interface HeatmapData {
  rows: { key: string; label: string; total: number }[];
  cols: { key: string; label: string }[];
  cells: HeatmapCell[];
  sampleSize: number;
}

export interface StreamgraphData {
  xKeys: string[];
  xLabels: string[];
  seriesKeys: string[];
  seriesLabels: Record<string, string>;
  rows: Record<string, number | string>[];
  cellPersonIds: Record<string, Record<string, string[]>>;
  totalPoints: number;
}

export interface ForceNodeData {
  id: string;
  label: string;
  count: number;
  group: string;
  color: string;
  personIds: string[];
}

export interface ForceLinkData {
  source: string;
  target: string;
  weight: number;
  kind: 'marriage' | 'parent' | 'mixed';
  personIds: string[];
}

export interface ForceNetworkData {
  effectiveMode: 'surnames' | 'persons';
  nodes: ForceNodeData[];
  links: ForceLinkData[];
  capped: boolean;
}

const OTHER_KEY = '__other__';

const AGE_CLASSES = [
  { key: '0-1', label: '0–1', min: 0, max: 1.9999 },
  { key: '2-5', label: '2–5', min: 2, max: 5.9999 },
  { key: '6-14', label: '6–14', min: 6, max: 14.9999 },
  { key: '15-29', label: '15–29', min: 15, max: 29.9999 },
  { key: '30-49', label: '30–49', min: 30, max: 49.9999 },
  { key: '50-69', label: '50–69', min: 50, max: 69.9999 },
  { key: '70-84', label: '70–84', min: 70, max: 84.9999 },
  { key: '85+', label: '85+', min: 85, max: 200 },
];

const CLUSTER_PALETTE = [
  '#2563eb',
  '#0f766e',
  '#7c3aed',
  '#d97706',
  '#e11d48',
  '#16a34a',
  '#0284c7',
  '#9333ea',
  '#ea580c',
  '#4f46e5',
  '#059669',
  '#be123c',
];

function normalizeSex(sex: string | null | undefined): 'M' | 'F' | 'X' | 'U' {
  const s = (sex ?? '').trim().toUpperCase();
  if (s === 'M' || s === 'MALE' || s === 'MÄNNLICH') return 'M';
  if (s === 'F' || s === 'W' || s === 'FEMALE' || s === 'WEIBLICH') return 'F';
  if (s === 'X' || s === 'DIVERS' || s === 'OTHER') return 'X';
  return 'U';
}

function formatPersonName(p: Person | undefined): string {
  if (!p) return '?';
  const name = [p.given_name, p.surname].filter(Boolean).join(' ').trim();
  return name || p.id;
}

function normalizePlaceCore(place: string | null | undefined): { key: string; display: string } | null {
  const raw = (place ?? '').trim();
  if (!raw) return null;
  const core = raw.split(',')[0].trim().replace(/\s+/g, ' ');
  if (!core) return null;
  return { key: core.toLowerCase(), display: core };
}

function readOccupation(p: Person): string {
  const val = readGedcomSub(p.gedcom_extra, 'OCCU', '_val');
  return (val || '').trim();
}

function personCompleteness(p: Person): number {
  let score = 0;
  if ((p.birth_date ?? '').trim()) score += 1;
  if ((p.birth_place ?? '').trim()) score += 1;
  if ((p.death_date ?? '').trim()) score += 1;
  if ((p.death_place ?? '').trim()) score += 1;
  return score;
}

export interface UseVisualStatisticsParams {
  filteredPersons: Ref<Person[]>;
  persons: Ref<Person[]>;
  personById: Ref<Map<string, Person>>;
  parsedDatesById: Ref<Map<string, { birth: ParsedGedcomDate; death: ParsedGedcomDate }>>;
  resolvedBranchIndex: Ref<LineageBranchIndex | null>;
  filters: Ref<StatisticsFilterState>;
  demographics: Ref<{
    birthMonths: StatBucket[];
    birthMonthN: number;
    deathMonths: StatBucket[];
    deathMonthN: number;
  }>;
  families: Ref<{
    marriageMonths: StatBucket[];
    marriageMonthN: number;
  }>;
  qualityStructure: Ref<{
    implexRootId: string | null;
    implexDefaultProbandId: string | null;
  }>;
  isActive: Ref<boolean>;
}

export function useVisualStatistics(params: UseVisualStatisticsParams) {
  const {
    filteredPersons,
    persons,
    personById,
    parsedDatesById,
    resolvedBranchIndex,
    filters,
    demographics,
    families,
    qualityStructure,
    isActive,
  } = params;

  // Interactive per-chart controls
  const sunburstMode = ref<SunburstMode>('ancestors');
  const sunburstDepth = ref<number>(5);
  const sunburstColorMode = ref<SunburstColorMode>('implex');
  const sunburstShowGaps = ref<boolean>(true);
  const sunburstHalfCircle = ref<boolean>(false);
  const sunburstFocusId = ref<string | null>(null);

  const chordMode = ref<ChordMode>('surnames');
  const chordTopN = ref<6 | 10 | 14>(10);

  const sankeyMode = ref<SankeyMode>('migration');
  const sankeyExcludeStayers = ref<boolean>(false);

  const circlePackMode = ref<CirclePackMode>('place_surname');

  const polarScaleMode = ref<'absolute' | 'relative'>('relative');
  const polarLayers = ref({ birth: true, marriage: true, death: true });

  const streamMode = ref<StreamMode>('surnames');
  const streamGivenSex = ref<'all' | 'M' | 'F'>('all');

  const forceMode = ref<ForceMode>('auto');

  const filteredIdSet = computed(() => new Set(filteredPersons.value.map((p) => p.id)));

  // =========================================================================
  // 1. SUNBURST (Ancestors / Descendants)
  // =========================================================================
  const effectiveSunburstRootId = computed<string | null>(() => {
    if (sunburstFocusId.value && personById.value.has(sunburstFocusId.value)) {
      return sunburstFocusId.value;
    }
    if (sunburstMode.value === 'ancestors') {
      return (
        qualityStructure.value.implexRootId ??
        qualityStructure.value.implexDefaultProbandId ??
        filteredPersons.value[0]?.id ??
        null
      );
    }
    if (filters.value.probandId !== 'all' && personById.value.has(filters.value.probandId)) {
      return filters.value.probandId;
    }
    return (
      qualityStructure.value.implexDefaultProbandId ??
      qualityStructure.value.implexRootId ??
      filteredPersons.value[0]?.id ??
      null
    );
  });

  const sunburstData = computed<{
    root: SunburstNodeData | null;
    rootPersonName: string | null;
    implexDuplicateCount: number;
  }>(() => {
    if (!isActive.value) {
      return { root: null, rootPersonName: null, implexDuplicateCount: 0 };
    }

    const rootId = effectiveSunburstRootId.value;
    if (!rootId) return { root: null, rootPersonName: null, implexDuplicateCount: 0 };
    const rootPerson = personById.value.get(rootId);
    if (!rootPerson) return { root: null, rootPersonName: null, implexDuplicateCount: 0 };

    const maxDepth = Math.min(8, Math.max(4, sunburstDepth.value));
    const onlyExact = filters.value.onlyExactDates;
    const branchMap = resolvedBranchIndex.value?.personToBranchMap ?? null;

    const getLifespan = (pid: string): number | null => {
      const dates = parsedDatesById.value.get(pid);
      if (!dates) return null;
      return computeAgeYears(dates.birth, dates.death, onlyExact);
    };

    const getBranchInfo = (pid: string) => {
      const br = branchMap?.get(pid);
      if (!br) return { color: null, name: null };
      return { color: br.color, name: br.displayName || br.name || br.progenitorName };
    };

    if (sunburstMode.value === 'ancestors') {
      // Pass 1: count occurrences for implex coloring (with cycle guard along current path)
      const occurrenceCounts = new Map<string, number>();
      const countOccurrences = (pid: string, depth: number, path: Set<string>) => {
        occurrenceCounts.set(pid, (occurrenceCounts.get(pid) ?? 0) + 1);
        if (depth >= maxDepth) return;
        const p = personById.value.get(pid);
        if (!p) return;
        const nextPath = new Set(path);
        nextPath.add(pid);
        const parents = getParentsOrdered(p);
        for (const parentId of parents) {
          if (parentId && !nextPath.has(parentId) && personById.value.has(parentId)) {
            countOccurrences(parentId, depth + 1, nextPath);
          }
        }
      };
      countOccurrences(rootId, 0, new Set());

      const implexGroupMap = new Map<string, number>();
      let groupIdx = 0;
      for (const [pid, cnt] of occurrenceCounts.entries()) {
        if (cnt > 1) {
          implexGroupMap.set(pid, groupIdx++);
        }
      }

      let seq = 0;
      const buildAncestorNode = (
        pid: string | null,
        depth: number,
        path: Set<string>
      ): SunburstNodeData => {
        seq += 1;
        if (!pid || !personById.value.has(pid)) {
          return {
            nodeKey: `gap-${depth}-${seq}`,
            name: '?',
            personId: null,
            isGap: true,
            depth,
            sex: 'U',
            lifespan: null,
            completeness: 0,
            implexGroup: null,
            implexCount: 0,
            branchColor: null,
            branchName: null,
            value: 1,
            personIds: [],
          };
        }

        const p = personById.value.get(pid)!;
        const br = getBranchInfo(pid);
        const node: SunburstNodeData = {
          nodeKey: `anc-${pid}-${depth}-${seq}`,
          name: formatPersonName(p),
          personId: pid,
          isGap: false,
          depth,
          sex: normalizeSex(p.sex),
          lifespan: getLifespan(pid),
          completeness: personCompleteness(p),
          implexGroup: implexGroupMap.get(pid) ?? null,
          implexCount: occurrenceCounts.get(pid) ?? 1,
          branchColor: br.color,
          branchName: br.name,
          personIds: [pid],
        };

        if (depth < maxDepth) {
          const nextPath = new Set(path);
          nextPath.add(pid);
          const [fatherId, motherId] = getParentsOrdered(p);
          const children: SunburstNodeData[] = [];

          const fValid = fatherId && !nextPath.has(fatherId) && personById.value.has(fatherId);
          const mValid = motherId && !nextPath.has(motherId) && personById.value.has(motherId);

          if (fValid) {
            children.push(buildAncestorNode(fatherId, depth + 1, nextPath));
          } else if (sunburstShowGaps.value) {
            children.push(buildAncestorNode(null, depth + 1, nextPath));
          }

          if (mValid) {
            children.push(buildAncestorNode(motherId, depth + 1, nextPath));
          } else if (sunburstShowGaps.value) {
            children.push(buildAncestorNode(null, depth + 1, nextPath));
          }

          if (children.length > 0) {
            node.children = children;
            const idSet = new Set<string>([pid]);
            for (const c of children) {
              for (const cid of c.personIds) idSet.add(cid);
            }
            node.personIds = Array.from(idSet);
          } else {
            node.value = 1;
          }
        } else {
          node.value = 1;
        }

        return node;
      };

      const root = buildAncestorNode(rootId, 0, new Set());
      return {
        root,
        rootPersonName: formatPersonName(rootPerson),
        implexDuplicateCount: implexGroupMap.size,
      };
    } else {
      // Descendants mode with cycle guard and node limit
      const childrenIndex = new Map<string, string[]>();
      for (const p of persons.value) {
        if (p.children_ids && p.children_ids.length > 0) {
          childrenIndex.set(p.id, [...p.children_ids]);
        }
      }
      // Fallback: ensure father_id / mother_id links are represented
      for (const p of persons.value) {
        for (const parentId of [p.father_id, p.mother_id]) {
          if (!parentId) continue;
          const list = childrenIndex.get(parentId) ?? [];
          if (!list.includes(p.id)) {
            list.push(p.id);
            childrenIndex.set(parentId, list);
          }
        }
      }

      let nodeCount = 0;
      const MAX_DESC_NODES = 650;
      const buildDescNode = (pid: string, depth: number, path: Set<string>): SunburstNodeData => {
        nodeCount += 1;
        const p = personById.value.get(pid)!;
        const br = getBranchInfo(pid);
        const node: SunburstNodeData = {
          nodeKey: `desc-${pid}-${depth}-${nodeCount}`,
          name: formatPersonName(p),
          personId: pid,
          isGap: false,
          depth,
          sex: normalizeSex(p.sex),
          lifespan: getLifespan(pid),
          completeness: personCompleteness(p),
          implexGroup: null,
          implexCount: 1,
          branchColor: br.color,
          branchName: br.name,
          personIds: [pid],
        };

        if (depth < maxDepth && nodeCount < MAX_DESC_NODES) {
          const nextPath = new Set(path);
          nextPath.add(pid);
          const rawChildren = childrenIndex.get(pid) ?? [];
          const childNodes: SunburstNodeData[] = [];
          for (const cid of rawChildren) {
            if (nodeCount >= MAX_DESC_NODES) break;
            if (!nextPath.has(cid) && personById.value.has(cid)) {
              childNodes.push(buildDescNode(cid, depth + 1, nextPath));
            }
          }
          if (childNodes.length > 0) {
            node.children = childNodes;
            const idSet = new Set<string>([pid]);
            for (const c of childNodes) {
              for (const cid of c.personIds) idSet.add(cid);
            }
            node.personIds = Array.from(idSet);
          } else {
            node.value = 1;
          }
        } else {
          node.value = 1;
        }
        return node;
      };

      const root = buildDescNode(rootId, 0, new Set());
      return {
        root,
        rootPersonName: formatPersonName(rootPerson),
        implexDuplicateCount: 0,
      };
    }
  });

  function getParentsOrdered(p: Person): [string | null, string | null] {
    let f = p.father_id ?? null;
    let m = p.mother_id ?? null;
    if (!f && !m && p.parent_ids && p.parent_ids.length > 0) {
      f = p.parent_ids[0] ?? null;
      m = p.parent_ids[1] ?? null;
    }
    return [f, m];
  }

  // =========================================================================
  // 2. CHORD DIAGRAM (Marriage Alliances: Surnames x Surnames / Places x Places)
  // =========================================================================
  const chordData = computed<ChordData>(() => {
    if (!isActive.value) {
      return { labels: [], matrix: [], pairPersonIds: [], groupPersonIds: [], totalLinks: 0 };
    }

    const mode = chordMode.value;
    const topN = chordTopN.value;
    const seenPairs = new Set<string>();
    const rawPairs: { aKey: string; aLabel: string; bKey: string; bLabel: string; ids: [string, string] }[] = [];
    const freqMap = new Map<string, { label: string; count: number }>();

    const extractCategory = (p: Person): { key: string; label: string } | null => {
      if (mode === 'surnames') {
        const sn = (p.surname ?? '').trim();
        if (!sn) return null;
        return { key: sn.toLowerCase(), label: sn };
      }
      const pl = normalizePlaceCore(p.birth_place);
      if (!pl) return null;
      return { key: pl.key, label: pl.display };
    };

    for (const p of filteredPersons.value) {
      for (const sp of p.spouses ?? []) {
        const pairKey = [p.id, sp.id].sort().join('__');
        if (seenPairs.has(pairKey)) continue;
        seenPairs.add(pairKey);

        const partner = personById.value.get(sp.id);
        if (!partner) continue;

        const catA = extractCategory(p);
        const catB = extractCategory(partner);
        if (!catA || !catB) continue;

        rawPairs.push({
          aKey: catA.key,
          aLabel: catA.label,
          bKey: catB.key,
          bLabel: catB.label,
          ids: [p.id, partner.id],
        });

        const eA = freqMap.get(catA.key) ?? { label: catA.label, count: 0 };
        eA.count += 1;
        freqMap.set(catA.key, eA);

        const eB = freqMap.get(catB.key) ?? { label: catB.label, count: 0 };
        eB.count += 1;
        freqMap.set(catB.key, eB);
      }
    }

    const topCats = Array.from(freqMap.entries())
      .sort((a, b) => b[1].count - a[1].count || a[1].label.localeCompare(b[1].label))
      .slice(0, topN);

    const n = topCats.length;
    if (n === 0) {
      return { labels: [], matrix: [], pairPersonIds: [], groupPersonIds: [], totalLinks: 0 };
    }

    const indexByKey = new Map<string, number>();
    const labels = topCats.map(([k, v], idx) => {
      indexByKey.set(k, idx);
      return v.label;
    });

    const matrix: number[][] = Array.from({ length: n }, () => Array(n).fill(0));
    const pairSet: Set<string>[][] = Array.from({ length: n }, () =>
      Array.from({ length: n }, () => new Set<string>())
    );
    const groupSet: Set<string>[] = Array.from({ length: n }, () => new Set<string>());

    let totalLinks = 0;
    for (const pair of rawPairs) {
      const i = indexByKey.get(pair.aKey);
      const j = indexByKey.get(pair.bKey);
      if (i === undefined || j === undefined) continue;

      totalLinks += 1;
      if (i === j) {
        matrix[i][i] += 1;
        pairSet[i][i].add(pair.ids[0]);
        pairSet[i][i].add(pair.ids[1]);
        groupSet[i].add(pair.ids[0]);
        groupSet[i].add(pair.ids[1]);
      } else {
        matrix[i][j] += 1;
        matrix[j][i] += 1;
        pairSet[i][j].add(pair.ids[0]);
        pairSet[i][j].add(pair.ids[1]);
        pairSet[j][i].add(pair.ids[0]);
        pairSet[j][i].add(pair.ids[1]);
        groupSet[i].add(pair.ids[0]);
        groupSet[i].add(pair.ids[1]);
        groupSet[j].add(pair.ids[0]);
        groupSet[j].add(pair.ids[1]);
      }
    }

    if (totalLinks === 0) {
      return { labels: [], matrix: [], pairPersonIds: [], groupPersonIds: [], totalLinks: 0 };
    }

    return {
      labels,
      matrix,
      pairPersonIds: pairSet.map((row) => row.map((s) => Array.from(s))),
      groupPersonIds: groupSet.map((s) => Array.from(s)),
      totalLinks,
    };
  });

  // =========================================================================
  // 3. SANKEY (Migration: Birth -> Marriage -> Death | Occupation: Parent -> Child)
  // =========================================================================
  const sankeyData = computed<SankeyData>(() => {
    if (!isActive.value) {
      return { columns: 3, nodes: [], links: [], totalFlows: 0 };
    }

    if (sankeyMode.value === 'migration') {
      const excludeStayers = sankeyExcludeStayers.value;
      const TOP_PER_COL = 8;

      const records: {
        personId: string;
        birth: { key: string; display: string } | null;
        marriage: { key: string; display: string } | null;
        death: { key: string; display: string } | null;
      }[] = [];

      const colCounts: Map<string, { display: string; count: number }>[] = [
        new Map(),
        new Map(),
        new Map(),
      ];

      for (const p of filteredPersons.value) {
        const b = normalizePlaceCore(p.birth_place);
        let m: { key: string; display: string } | null = null;
        for (const sp of p.spouses ?? []) {
          const mp = normalizePlaceCore(sp.place);
          if (mp) {
            m = mp;
            break;
          }
        }
        const d = normalizePlaceCore(p.death_place);

        const presentCount = (b ? 1 : 0) + (m ? 1 : 0) + (d ? 1 : 0);
        if (presentCount < 2) continue;

        records.push({ personId: p.id, birth: b, marriage: m, death: d });
        if (b) {
          const e = colCounts[0].get(b.key) ?? { display: b.display, count: 0 };
          e.count += 1;
          colCounts[0].set(b.key, e);
        }
        if (m) {
          const e = colCounts[1].get(m.key) ?? { display: m.display, count: 0 };
          e.count += 1;
          colCounts[1].set(m.key, e);
        }
        if (d) {
          const e = colCounts[2].get(d.key) ?? { display: d.display, count: 0 };
          e.count += 1;
          colCounts[2].set(d.key, e);
        }
      }

      const topKeysPerCol = colCounts.map(
        (m) =>
          new Set(
            Array.from(m.entries())
              .sort((a, b) => b[1].count - a[1].count || a[1].display.localeCompare(b[1].display))
              .slice(0, TOP_PER_COL)
              .map(([k]) => k)
          )
      );

      const mapToBucket = (col: number, place: { key: string; display: string }) => {
        if (topKeysPerCol[col].has(place.key)) {
          return { key: place.key, display: place.display, isOther: false };
        }
        return { key: OTHER_KEY, display: OTHER_KEY, isOther: true };
      };

      const linkMap = new Map<
        string,
        {
          source: string;
          target: string;
          sourceCol: number;
          targetCol: number;
          sourceLabel: string;
          targetLabel: string;
          sourceOther: boolean;
          targetOther: boolean;
          personIds: Set<string>;
        }
      >();

      const addEdge = (
        srcCol: number,
        srcPlace: { key: string; display: string },
        tgtCol: number,
        tgtPlace: { key: string; display: string },
        personId: string
      ) => {
        if (excludeStayers && srcPlace.key === tgtPlace.key) return;
        const sB = mapToBucket(srcCol, srcPlace);
        const tB = mapToBucket(tgtCol, tgtPlace);
        const sId = `c${srcCol}:${sB.key}`;
        const tId = `c${tgtCol}:${tB.key}`;
        const lKey = `${sId}=>${tId}`;
        let entry = linkMap.get(lKey);
        if (!entry) {
          entry = {
            source: sId,
            target: tId,
            sourceCol: srcCol,
            targetCol: tgtCol,
            sourceLabel: sB.display,
            targetLabel: tB.display,
            sourceOther: sB.isOther,
            targetOther: tB.isOther,
            personIds: new Set(),
          };
          linkMap.set(lKey, entry);
        }
        entry.personIds.add(personId);
      };

      for (const rec of records) {
        if (rec.birth && rec.marriage) {
          addEdge(0, rec.birth, 1, rec.marriage, rec.personId);
        }
        if (rec.marriage && rec.death) {
          addEdge(1, rec.marriage, 2, rec.death, rec.personId);
        }
        if (rec.birth && !rec.marriage && rec.death) {
          addEdge(0, rec.birth, 2, rec.death, rec.personId);
        }
      }

      return finalizeSankey(3, linkMap);
    } else {
      // Occupation inheritance: 2 columns (Parent OCCU -> Child OCCU)
      const TOP_PER_COL = 8;
      const rawPairs: { parentOccu: string; childOccu: string; personId: string }[] = [];
      const colCounts: Map<string, { display: string; count: number }>[] = [new Map(), new Map()];

      for (const p of filteredPersons.value) {
        const childOccu = readOccupation(p);
        if (!childOccu) continue;
        const [fId, mId] = getParentsOrdered(p);
        const parentIds = [fId, mId].filter((id): id is string => !!id);
        for (const pid of parentIds) {
          const parent = personById.value.get(pid);
          if (!parent) continue;
          const parentOccu = readOccupation(parent);
          if (!parentOccu) continue;
          rawPairs.push({ parentOccu, childOccu, personId: p.id });

          const pk = parentOccu.toLowerCase();
          const ck = childOccu.toLowerCase();
          const e0 = colCounts[0].get(pk) ?? { display: parentOccu, count: 0 };
          e0.count += 1;
          colCounts[0].set(pk, e0);
          const e1 = colCounts[1].get(ck) ?? { display: childOccu, count: 0 };
          e1.count += 1;
          colCounts[1].set(ck, e1);
        }
      }

      const topKeysPerCol = colCounts.map(
        (m) =>
          new Set(
            Array.from(m.entries())
              .sort((a, b) => b[1].count - a[1].count || a[1].display.localeCompare(b[1].display))
              .slice(0, TOP_PER_COL)
              .map(([k]) => k)
          )
      );

      const linkMap = new Map<
        string,
        {
          source: string;
          target: string;
          sourceCol: number;
          targetCol: number;
          sourceLabel: string;
          targetLabel: string;
          sourceOther: boolean;
          targetOther: boolean;
          personIds: Set<string>;
        }
      >();

      for (const item of rawPairs) {
        const pk = item.parentOccu.toLowerCase();
        const ck = item.childOccu.toLowerCase();
        const sOther = !topKeysPerCol[0].has(pk);
        const tOther = !topKeysPerCol[1].has(ck);
        const sId = `c0:${sOther ? OTHER_KEY : pk}`;
        const tId = `c1:${tOther ? OTHER_KEY : ck}`;
        const lKey = `${sId}=>${tId}`;
        let entry = linkMap.get(lKey);
        if (!entry) {
          entry = {
            source: sId,
            target: tId,
            sourceCol: 0,
            targetCol: 1,
            sourceLabel: sOther ? OTHER_KEY : item.parentOccu,
            targetLabel: tOther ? OTHER_KEY : item.childOccu,
            sourceOther: sOther,
            targetOther: tOther,
            personIds: new Set(),
          };
          linkMap.set(lKey, entry);
        }
        entry.personIds.add(item.personId);
      }

      return finalizeSankey(2, linkMap);
    }
  });

  function finalizeSankey(
    columns: number,
    linkMap: Map<
      string,
      {
        source: string;
        target: string;
        sourceCol: number;
        targetCol: number;
        sourceLabel: string;
        targetLabel: string;
        sourceOther: boolean;
        targetOther: boolean;
        personIds: Set<string>;
      }
    >
  ): SankeyData {
    const nodeMap = new Map<
      string,
      {
        id: string;
        label: string;
        isOther: boolean;
        column: number;
        inSum: number;
        outSum: number;
        personIds: Set<string>;
      }
    >();

    const links: SankeyLinkData[] = [];
    let totalFlows = 0;

    for (const l of linkMap.values()) {
      const val = l.personIds.size;
      if (val <= 0) continue;
      totalFlows += val;

      links.push({
        source: l.source,
        target: l.target,
        sourceLabel: l.sourceLabel,
        targetLabel: l.targetLabel,
        value: val,
        personIds: Array.from(l.personIds),
      });

      let sn = nodeMap.get(l.source);
      if (!sn) {
        sn = {
          id: l.source,
          label: l.sourceLabel,
          isOther: l.sourceOther,
          column: l.sourceCol,
          inSum: 0,
          outSum: 0,
          personIds: new Set(),
        };
        nodeMap.set(l.source, sn);
      }
      sn.outSum += val;
      for (const pid of l.personIds) sn.personIds.add(pid);

      let tn = nodeMap.get(l.target);
      if (!tn) {
        tn = {
          id: l.target,
          label: l.targetLabel,
          isOther: l.targetOther,
          column: l.targetCol,
          inSum: 0,
          outSum: 0,
          personIds: new Set(),
        };
        nodeMap.set(l.target, tn);
      }
      tn.inSum += val;
      for (const pid of l.personIds) tn.personIds.add(pid);
    }

    const nodes: SankeyNodeData[] = Array.from(nodeMap.values())
      .map((n) => ({
        id: n.id,
        label: n.label,
        isOther: n.isOther,
        column: n.column,
        value: Math.max(n.inSum, n.outSum),
        personIds: Array.from(n.personIds),
      }))
      .sort((a, b) => {
        if (a.column !== b.column) return a.column - b.column;
        if (a.isOther !== b.isOther) return a.isOther ? 1 : -1;
        return b.value - a.value || a.label.localeCompare(b.label);
      });

    links.sort((a, b) => b.value - a.value);

    return { columns, nodes, links, totalFlows };
  }

  // =========================================================================
  // 4. CIRCLE PACKING (Place -> Surname | Surname -> Given Name)
  // =========================================================================
  const circlePackData = computed<CirclePackNodeData | null>(() => {
    if (!isActive.value) return null;

    const mode = circlePackMode.value;
    const outerMap = new Map<
      string,
      { label: string; personIds: Set<string>; inner: Map<string, { label: string; personIds: Set<string> }> }
    >();

    for (const p of filteredPersons.value) {
      let outerKey: string | null = null;
      let outerLabel: string | null = null;
      let innerKey: string | null = null;
      let innerLabel: string | null = null;

      if (mode === 'place_surname') {
        const pl = normalizePlaceCore(p.birth_place);
        const sn = (p.surname ?? '').trim();
        if (!pl || !sn) continue;
        outerKey = pl.key;
        outerLabel = pl.display;
        innerKey = sn.toLowerCase();
        innerLabel = sn;
      } else {
        const sn = (p.surname ?? '').trim();
        const gnRaw = (p.given_name ?? '').trim();
        const firstGiven = gnRaw ? gnRaw.split(/\s+/)[0] : '';
        if (!sn || !firstGiven) continue;
        outerKey = sn.toLowerCase();
        outerLabel = sn;
        innerKey = firstGiven.toLowerCase();
        innerLabel = firstGiven;
      }

      let oEntry = outerMap.get(outerKey);
      if (!oEntry) {
        oEntry = { label: outerLabel, personIds: new Set(), inner: new Map() };
        outerMap.set(outerKey, oEntry);
      }
      oEntry.personIds.add(p.id);

      let iEntry = oEntry.inner.get(innerKey);
      if (!iEntry) {
        iEntry = { label: innerLabel, personIds: new Set() };
        oEntry.inner.set(innerKey, iEntry);
      }
      iEntry.personIds.add(p.id);
    }

    const topOuter = Array.from(outerMap.entries())
      .sort((a, b) => b[1].personIds.size - a[1].personIds.size || a[1].label.localeCompare(b[1].label))
      .slice(0, 16);

    if (topOuter.length === 0) return null;

    const rootIds = new Set<string>();
    const children: CirclePackNodeData[] = topOuter.map(([oKey, oVal]) => {
      const innerNodes: CirclePackNodeData[] = Array.from(oVal.inner.entries())
        .sort((a, b) => b[1].personIds.size - a[1].personIds.size || a[1].label.localeCompare(b[1].label))
        .slice(0, 12)
        .map(([iKey, iVal]) => {
          for (const pid of iVal.personIds) rootIds.add(pid);
          return {
            id: `${oKey}::${iKey}`,
            name: iVal.label,
            level: 2,
            value: iVal.personIds.size,
            personIds: Array.from(iVal.personIds),
          };
        });

      const outerPersonIds = Array.from(
        new Set(innerNodes.flatMap((n) => n.personIds))
      );

      return {
        id: oKey,
        name: oVal.label,
        level: 1,
        personIds: outerPersonIds,
        children: innerNodes,
      };
    });

    return {
      id: 'root',
      name: 'root',
      level: 0,
      personIds: Array.from(rootIds),
      children,
    };
  });

  // =========================================================================
  // 5. POLAR ROSE (Seasonality: Births / Marriages / Deaths)
  // =========================================================================
  const polarRoseData = computed(() => {
    if (!isActive.value) {
      return {
        birth: [] as StatBucket[],
        birthN: 0,
        marriage: [] as StatBucket[],
        marriageN: 0,
        death: [] as StatBucket[],
        deathN: 0,
      };
    }
    return {
      birth: demographics.value.birthMonths,
      birthN: demographics.value.birthMonthN,
      marriage: families.value.marriageMonths,
      marriageN: families.value.marriageMonthN,
      death: demographics.value.deathMonths,
      deathN: demographics.value.deathMonthN,
    };
  });

  // =========================================================================
  // 6. HEATMAP (Birth Century x Age Class)
  // =========================================================================
  const heatmapData = computed<HeatmapData>(() => {
    if (!isActive.value) {
      return { rows: [], cols: [], cells: [], sampleSize: 0 };
    }

    const onlyExact = filters.value.onlyExactDates;
    const centuryBuckets = new Map<number, { total: number; byClass: string[][] }>();
    let sampleSize = 0;

    for (const p of filteredPersons.value) {
      const dates = parsedDatesById.value.get(p.id);
      if (!dates) continue;
      const age = computeAgeYears(dates.birth, dates.death, onlyExact);
      if (age === null || dates.birth.year === null) continue;

      const c = getCentury(dates.birth.year);
      const classIdx = AGE_CLASSES.findIndex((b) => age >= b.min && age <= b.max);
      if (classIdx < 0) continue;

      sampleSize += 1;
      let entry = centuryBuckets.get(c);
      if (!entry) {
        entry = { total: 0, byClass: Array.from({ length: AGE_CLASSES.length }, () => []) };
        centuryBuckets.set(c, entry);
      }
      entry.total += 1;
      entry.byClass[classIdx].push(p.id);
    }

    const sortedCenturies = Array.from(centuryBuckets.keys()).sort((a, b) => a - b);
    const rows = sortedCenturies.map((c) => ({
      key: String(c),
      label: `${c}.`,
      total: centuryBuckets.get(c)!.total,
    }));
    const cols = AGE_CLASSES.map((b) => ({ key: b.key, label: b.label }));

    const cells: HeatmapCell[] = [];
    for (const c of sortedCenturies) {
      const entry = centuryBuckets.get(c)!;
      AGE_CLASSES.forEach((cls, idx) => {
        const ids = entry.byClass[idx];
        const count = ids.length;
        const pct = entry.total > 0 ? (count / entry.total) * 100 : 0;
        cells.push({
          rowKey: String(c),
          rowLabel: `${c}.`,
          colKey: cls.key,
          colLabel: cls.label,
          count,
          pct,
          rowTotal: entry.total,
          personIds: ids,
        });
      });
    }

    return { rows, cols, cells, sampleSize };
  });

  // =========================================================================
  // 7. STREAMGRAPH (Surnames / Given Names / Birth Places over Centuries)
  // =========================================================================
  const streamgraphData = computed<StreamgraphData>(() => {
    if (!isActive.value) {
      return {
        xKeys: [],
        xLabels: [],
        seriesKeys: [],
        seriesLabels: {},
        rows: [],
        cellPersonIds: {},
        totalPoints: 0,
      };
    }

    const mode = streamMode.value;
    const givenSex = streamGivenSex.value;
    const onlyExact = filters.value.onlyExactDates;

    const totalByCat = new Map<string, { label: string; count: number }>();
    const byCatCentury = new Map<string, Map<number, string[]>>();
    const centuries = new Set<number>();

    for (const p of filteredPersons.value) {
      const dates = parsedDatesById.value.get(p.id);
      if (!dates || !isDateUsable(dates.birth, onlyExact) || dates.birth.year === null) continue;
      const c = getCentury(dates.birth.year);

      let catKey: string | null = null;
      let catLabel: string | null = null;

      if (mode === 'surnames') {
        const sn = (p.surname ?? '').trim();
        if (!sn) continue;
        catKey = sn.toLowerCase();
        catLabel = sn;
      } else if (mode === 'given_names') {
        if (givenSex !== 'all' && normalizeSex(p.sex) !== givenSex) continue;
        const gnRaw = (p.given_name ?? '').trim();
        const firstGiven = gnRaw ? gnRaw.split(/\s+/)[0] : '';
        if (!firstGiven) continue;
        catKey = firstGiven.toLowerCase();
        catLabel = firstGiven;
      } else {
        const pl = normalizePlaceCore(p.birth_place);
        if (!pl) continue;
        catKey = pl.key;
        catLabel = pl.display;
      }

      centuries.add(c);
      const tEntry = totalByCat.get(catKey) ?? { label: catLabel, count: 0 };
      tEntry.count += 1;
      totalByCat.set(catKey, tEntry);

      let cMap = byCatCentury.get(catKey);
      if (!cMap) {
        cMap = new Map();
        byCatCentury.set(catKey, cMap);
      }
      const list = cMap.get(c) ?? [];
      list.push(p.id);
      cMap.set(c, list);
    }

    const sortedCenturies = Array.from(centuries).sort((a, b) => a - b);
    const topCats = Array.from(totalByCat.entries())
      .sort((a, b) => b[1].count - a[1].count || a[1].label.localeCompare(b[1].label))
      .slice(0, 8);

    if (sortedCenturies.length < 2 || topCats.length === 0) {
      return {
        xKeys: [],
        xLabels: [],
        seriesKeys: [],
        seriesLabels: {},
        rows: [],
        cellPersonIds: {},
        totalPoints: 0,
      };
    }

    const xKeys = sortedCenturies.map((c) => String(c));
    const xLabels = sortedCenturies.map((c) => `${c}.`);
    const seriesKeys = topCats.map(([k]) => k);
    const seriesLabels: Record<string, string> = {};
    for (const [k, v] of topCats) seriesLabels[k] = v.label;

    const cellPersonIds: Record<string, Record<string, string[]>> = {};
    let totalPoints = 0;

    const rows: Record<string, number | string>[] = sortedCenturies.map((c) => {
      const xKey = String(c);
      const row: Record<string, number | string> = { xKey };
      cellPersonIds[xKey] = {};
      for (const sKey of seriesKeys) {
        const ids = byCatCentury.get(sKey)?.get(c) ?? [];
        row[sKey] = ids.length;
        cellPersonIds[xKey][sKey] = ids;
        totalPoints += ids.length;
      }
      return row;
    });

    return {
      xKeys,
      xLabels,
      seriesKeys,
      seriesLabels,
      rows,
      cellPersonIds,
      totalPoints,
    };
  });

  // =========================================================================
  // 8. FORCE NETWORK (Family Cluster Network: Surnames or Persons <= 120)
  // =========================================================================
  const forceNetworkData = computed<ForceNetworkData>(() => {
    if (!isActive.value) {
      return { effectiveMode: 'surnames', nodes: [], links: [], capped: false };
    }

    const MAX_PERSON_NODES = 120;
    const MAX_SURNAME_NODES = 35;
    const branchMap = resolvedBranchIndex.value?.personToBranchMap ?? null;

    const wantPersons =
      forceMode.value === 'persons' ||
      (forceMode.value === 'auto' && filteredPersons.value.length > 0 && filteredPersons.value.length <= MAX_PERSON_NODES);

    if (wantPersons && filteredPersons.value.length > 0) {
      const capped = filteredPersons.value.length > MAX_PERSON_NODES;
      const slice = filteredPersons.value.slice(0, MAX_PERSON_NODES);
      const includedIds = new Set(slice.map((p) => p.id));

      const surnameColorMap = new Map<string, string>();
      const getSurnameColor = (sn: string): string => {
        const k = sn.toLowerCase();
        if (!surnameColorMap.has(k)) {
          surnameColorMap.set(k, CLUSTER_PALETTE[surnameColorMap.size % CLUSTER_PALETTE.length]);
        }
        return surnameColorMap.get(k)!;
      };

      const nodes: ForceNodeData[] = slice.map((p) => {
        const br = branchMap?.get(p.id);
        const sn = (p.surname ?? '').trim() || '?';
        return {
          id: p.id,
          label: formatPersonName(p),
          count: 1,
          group: br?.displayName || br?.name || sn,
          color: br?.color || getSurnameColor(sn),
          personIds: [p.id],
        };
      });

      const linkMap = new Map<string, ForceLinkData>();
      for (const p of slice) {
        for (const sp of p.spouses ?? []) {
          if (!includedIds.has(sp.id)) continue;
          const [a, b] = [p.id, sp.id].sort();
          const key = `m:${a}__${b}`;
          if (!linkMap.has(key)) {
            linkMap.set(key, {
              source: a,
              target: b,
              weight: 2,
              kind: 'marriage',
              personIds: [a, b],
            });
          }
        }
        const [fId, mId] = getParentsOrdered(p);
        for (const parentId of [fId, mId]) {
          if (!parentId || !includedIds.has(parentId)) continue;
          const [a, b] = [parentId, p.id].sort();
          const key = `p:${a}__${b}`;
          if (!linkMap.has(key)) {
            linkMap.set(key, {
              source: a,
              target: b,
              weight: 1,
              kind: 'parent',
              personIds: [parentId, p.id],
            });
          }
        }
      }

      return {
        effectiveMode: 'persons',
        nodes,
        links: Array.from(linkMap.values()),
        capped,
      };
    }

    // Surnames cluster mode
    const surnameGroups = new Map<
      string,
      { label: string; personIds: string[]; branchCounts: Map<string, { color: string; name: string; count: number }> }
    >();

    for (const p of filteredPersons.value) {
      const sn = (p.surname ?? '').trim();
      if (!sn) continue;
      const key = sn.toLowerCase();
      let entry = surnameGroups.get(key);
      if (!entry) {
        entry = { label: sn, personIds: [], branchCounts: new Map() };
        surnameGroups.set(key, entry);
      }
      entry.personIds.push(p.id);
      const br = branchMap?.get(p.id);
      if (br) {
        const bEntry = entry.branchCounts.get(br.id) ?? {
          color: br.color,
          name: br.displayName || br.name || br.progenitorName,
          count: 0,
        };
        bEntry.count += 1;
        entry.branchCounts.set(br.id, bEntry);
      }
    }

    const sortedSurnames = Array.from(surnameGroups.entries())
      .sort((a, b) => b[1].personIds.length - a[1].personIds.length || a[1].label.localeCompare(b[1].label));
    const capped = sortedSurnames.length > MAX_SURNAME_NODES;
    const topSurnames = sortedSurnames.slice(0, MAX_SURNAME_NODES);
    const includedKeys = new Set(topSurnames.map(([k]) => k));

    const nodes: ForceNodeData[] = topSurnames.map(([k, val], idx) => {
      let dominantBranch: { color: string; name: string; count: number } | null = null;
      for (const b of val.branchCounts.values()) {
        if (!dominantBranch || b.count > dominantBranch.count) dominantBranch = b;
      }
      return {
        id: k,
        label: val.label,
        count: val.personIds.length,
        group: dominantBranch?.name || val.label,
        color: dominantBranch?.color || CLUSTER_PALETTE[idx % CLUSTER_PALETTE.length],
        personIds: val.personIds,
      };
    });

    const seenMarriagePairs = new Set<string>();
    const edgeMap = new Map<
      string,
      { source: string; target: string; weight: number; hasMarriage: boolean; hasParent: boolean; personIds: Set<string> }
    >();

    const addSurnameEdge = (
      snA: string,
      snB: string,
      idA: string,
      idB: string,
      kind: 'marriage' | 'parent'
    ) => {
      if (snA === snB) return;
      if (!includedKeys.has(snA) || !includedKeys.has(snB)) return;
      const [s, t] = [snA, snB].sort();
      const key = `${s}__${t}`;
      let edge = edgeMap.get(key);
      if (!edge) {
        edge = {
          source: s,
          target: t,
          weight: 0,
          hasMarriage: false,
          hasParent: false,
          personIds: new Set(),
        };
        edgeMap.set(key, edge);
      }
      edge.weight += 1;
      if (kind === 'marriage') edge.hasMarriage = true;
      if (kind === 'parent') edge.hasParent = true;
      edge.personIds.add(idA);
      edge.personIds.add(idB);
    };

    for (const p of filteredPersons.value) {
      const snA = (p.surname ?? '').trim().toLowerCase();
      if (!snA || !includedKeys.has(snA)) continue;

      for (const sp of p.spouses ?? []) {
        const pairKey = [p.id, sp.id].sort().join('__');
        if (seenMarriagePairs.has(pairKey)) continue;
        seenMarriagePairs.add(pairKey);
        const partner = personById.value.get(sp.id);
        if (!partner) continue;
        const snB = (partner.surname ?? '').trim().toLowerCase();
        if (snB) addSurnameEdge(snA, snB, p.id, partner.id, 'marriage');
      }

      const [fId, mId] = getParentsOrdered(p);
      for (const parentId of [fId, mId]) {
        if (!parentId || !filteredIdSet.value.has(parentId)) continue;
        const parent = personById.value.get(parentId);
        if (!parent) continue;
        const snB = (parent.surname ?? '').trim().toLowerCase();
        if (snB) addSurnameEdge(snA, snB, p.id, parent.id, 'parent');
      }
    }

    const links: ForceLinkData[] = Array.from(edgeMap.values()).map((e) => ({
      source: e.source,
      target: e.target,
      weight: e.weight,
      kind: e.hasMarriage && e.hasParent ? 'mixed' : e.hasMarriage ? 'marriage' : 'parent',
      personIds: Array.from(e.personIds),
    }));

    return {
      effectiveMode: 'surnames',
      nodes,
      links,
      capped,
    };
  });

  return {
    // Controls
    sunburstMode,
    sunburstDepth,
    sunburstColorMode,
    sunburstShowGaps,
    sunburstHalfCircle,
    sunburstFocusId,
    chordMode,
    chordTopN,
    sankeyMode,
    sankeyExcludeStayers,
    circlePackMode,
    polarScaleMode,
    polarLayers,
    streamMode,
    streamGivenSex,
    forceMode,

    // Computed data
    sunburstData,
    chordData,
    sankeyData,
    circlePackData,
    polarRoseData,
    heatmapData,
    streamgraphData,
    forceNetworkData,
  };
}
