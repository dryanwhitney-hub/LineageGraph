import { computed, ref, watch, type Ref } from 'vue';
import { readGedcomSub, type Person, type RootAncestorConfig } from './usePersons';
import { useLineageBranches } from './useLineageBranches';
import {
  BRANCH_FILTER_UNASSIGNED,
  matchesLineageBranchFilter,
} from '../domain/lineage/branchHierarchy';
import {
  computeAgeYears,
  computeIntervalYears,
  computeSignedDiffYears,
  extractYearBounds,
  getCentury,
  isDateUsable,
  parseGedcomDate,
  type DatePrecision,
  type ParsedGedcomDate,
} from '../utils/gedcomDate';

export interface StatBucket {
  key: string;
  label: string;
  value: number;
  personIds: string[];
  extra?: Record<string, string | number>;
}

export interface GroupedSeriesBucket {
  groupKey: string;
  groupLabel: string;
  values: {
    seriesKey: string;
    seriesLabel: string;
    value: number;
    n: number;
    personIds: string[];
  }[];
}

export interface LineSeries {
  key: string;
  label: string;
  points: {
    xKey: string;
    xLabel: string;
    value: number;
    n: number;
    personIds: string[];
  }[];
}

export interface FamilySummary {
  key: string;
  label: string;
  parentIds: string[];
  childrenIds: string[];
  childCount: number;
}

export interface ImplexGenerationRow {
  generation: number;
  theoretical: number;
  theoreticalExact: string;
  occupiedSlots: number;
  uniqueCount: number;
  duplicateCount: number;
  lossPercent: number;
  completenessPercent: number;
  duplicatePersonIds: string[];
  uniquePersonIds: string[];
}

export interface ImplexSummary {
  maxGeneration: number;
  totalTheoretical: number;
  totalTheoreticalExact: string;
  totalOccupiedSlots: number;
  sumUniquePerGen: number;
  globalUniqueCount: number;
  crossGenDuplicates: number;
  totalDuplicateSlots: number;
  totalLossPercent: number;
  totalCompletenessPercent: number;
  globalDuplicatePersonIds: string[];
}

export interface DeathSpike {
  year: number;
  count: number;
  baseline: number;
  personIds: string[];
}

export interface OldestPersonEntry {
  personId: string;
  name: string;
  age: number;
  birthYear: number | null;
  deathYear: number | null;
}

export interface MarriageDurationEntry {
  key: string;
  label: string;
  duration: number;
  startYear: number | null;
  endYear: number | null;
  endedBy: 'death' | 'divorce';
  personIds: string[];
}

export interface ImplexCandidate {
  id: string;
  name: string;
  birthDate: string | null;
  deathDate: string | null;
}

export interface BranchComparisonRow {
  id: string;
  anchorPersonId: string;
  name: string;
  shortCode: string;
  henryCode: string;
  color: string;
  depth: number;
  directCount: number;
  directPersonIds: string[];
  totalCount: number;
  totalPersonIds: string[];
  coreCompletenessPct: number;
  avgLifespan: number | null;
  ageSampleSize: number;
}

export type LivingStepSize = 1 | 5 | 10 | 25;
export type LivingCountMode = 'strict' | 'estimated';
export type LivingStackMode = 'total' | 'sex' | 'age_group' | 'branch';
export type LivingPersonStatus = 'verified' | 'assumed_alive' | 'estimated' | 'excluded';
export type LivingEstSource = 'century' | 'overall' | 'fallback';

export type LivingEstimateReason =
  | { kind: 'est_death'; age: number; source: LivingEstSource }
  | { kind: 'est_birth'; age: number; source: LivingEstSource }
  | { kind: 'death_bef'; year: number }
  | { kind: 'death_aft'; year: number }
  | { kind: 'death_bet'; min: number; max: number }
  | { kind: 'birth_bef'; year: number }
  | { kind: 'birth_aft'; year: number }
  | { kind: 'birth_bet'; min: number; max: number }
  | { kind: 'both_bet'; bMin: number; bMax: number; dMin: number; dMax: number };

export interface LivingPersonEntry {
  personId: string;
  name: string;
  startYear: number | null;
  endYear: number | null;
  ageAtYear: number | null;
  status: LivingPersonStatus;
  reason?: LivingEstimateReason;
  degree: number | null;
  sex: 'M' | 'F' | 'X' | 'U';
  branchKey: string;
}

export interface LivingSeriesMeta {
  key: string;
  label: string;
  color: string;
  dashed?: boolean;
}

export interface LivingPoint {
  year: number;
  total: number;
  verified: number;
  estimated: number;
  segments: Record<string, number>;
}

export interface LivingFocusSummary {
  personId: string;
  name: string;
  birthYear: number | null;
  deathYear: number | null;
  duringLifeAvg: number | null;
  duringLifePeak: { year: number; count: number } | null;
  duringLifePersonIds: string[];
}

export interface LivingCandidate {
  id: string;
  name: string;
  birthDate: string | null;
  deathDate: string | null;
}

export interface LivingPopulationData {
  stepSize: LivingStepSize;
  countMode: LivingCountMode;
  stackMode: LivingStackMode;
  points: LivingPoint[];
  seriesMeta: LivingSeriesMeta[];
  peak: { year: number; count: number } | null;
  minYear: number | null;
  maxYear: number | null;
  counts: {
    verified: number;
    assumedAlive: number;
    estimated: number;
    excluded: number;
  };
  hasBranches: boolean;
  candidates: LivingCandidate[];
  focus: LivingFocusSummary | null;
  getPersonsAtYear: (
    year: number,
    segmentKey?: string
  ) => { personIds: string[]; entries: LivingPersonEntry[] };
  getStatusBucket: (
    status: LivingPersonStatus
  ) => { personIds: string[]; entries: LivingPersonEntry[] };
}

export interface StatisticsFilterState {
  probandId: string; // 'all' or person_id
  branchId: string; // 'all' | BRANCH_FILTER_UNASSIGNED | branch.id
  includeSubBranches: boolean;
  sex: 'all' | 'M' | 'F';
  yearFrom: number | null;
  yearTo: number | null;
  onlyExactDates: boolean;
  familyGrouping: 'couple' | 'person';
  birthDeathBinSize: 10 | 25 | 50;
  givenNameSex: 'all' | 'M' | 'F';
  implexPersonId: string | null;
  datePrecisionField: 'birth' | 'death';
  livingStepSize: LivingStepSize;
  livingCountMode: LivingCountMode;
  livingStackMode: LivingStackMode;
  livingFocusPersonId: string | null;
  livingMaxDegree: number | null;
  livingIncludeSpouses: boolean;
}

/**
 * Computes shortest kinship degree from rootId via BFS over an undirected adjacency map in O(V + E).
 * Always includes parent-child edges; when includeSpouses is true, also includes spouses and co-parents.
 */
export function computeDegreeMap(
  rootId: string,
  allPersons: Person[],
  includeSpouses: boolean,
  maxDepth: number
): Map<string, number> {
  const adj = new Map<string, Set<string>>();
  const addEdge = (a: string | null | undefined, b: string | null | undefined) => {
    if (!a || !b || a === b) return;
    let sa = adj.get(a);
    if (!sa) {
      sa = new Set();
      adj.set(a, sa);
    }
    sa.add(b);
    let sb = adj.get(b);
    if (!sb) {
      sb = new Set();
      adj.set(b, sb);
    }
    sb.add(a);
  };

  for (const p of allPersons) {
    addEdge(p.id, p.father_id);
    addEdge(p.id, p.mother_id);
    if (p.parent_ids) {
      for (const pid of p.parent_ids) addEdge(p.id, pid);
    }
    if (p.children_ids) {
      for (const cid of p.children_ids) addEdge(p.id, cid);
    }
    if (includeSpouses) {
      if (p.spouses) {
        for (const sp of p.spouses) addEdge(p.id, sp.id);
      }
      if (p.father_id && p.mother_id) {
        addEdge(p.father_id, p.mother_id);
      }
    }
  }

  const dist = new Map<string, number>();
  dist.set(rootId, 0);
  const queue: string[] = [rootId];
  let head = 0;

  while (head < queue.length) {
    const curr = queue[head++];
    const d = dist.get(curr)!;
    if (d >= maxDepth) continue;
    const neighbors = adj.get(curr);
    if (!neighbors) continue;
    for (const next of neighbors) {
      if (!dist.has(next)) {
        dist.set(next, d + 1);
        queue.push(next);
      }
    }
  }

  return dist;
}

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

function average(nums: number[]): number | null {
  if (nums.length === 0) return null;
  return nums.reduce((a, b) => a + b, 0) / nums.length;
}

function median(nums: number[]): number | null {
  if (nums.length === 0) return null;
  const sorted = [...nums].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  return sorted.length % 2 !== 0 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
}

function stdDev(nums: number[], mean: number): number {
  if (nums.length === 0) return 0;
  const variance = nums.reduce((acc, v) => acc + (v - mean) ** 2, 0) / nums.length;
  return Math.sqrt(variance);
}

function normalizePlaceCore(place: string | null | undefined): { key: string; display: string } | null {
  const raw = (place ?? '').trim();
  if (!raw) return null;
  const core = raw.split(',')[0].trim().replace(/\s+/g, ' ');
  if (!core) return null;
  return { key: core.toLowerCase(), display: core };
}

function hasGedcomTagValue(extra: Record<string, any> | undefined, tag: string): boolean {
  if (!extra || extra[tag] === undefined || extra[tag] === null) return false;
  const entry = extra[tag];
  if (typeof entry === 'string') return entry.trim() !== '';
  if (Array.isArray(entry)) {
    return entry.some((item) => {
      if (typeof item === 'string') return item.trim() !== '';
      if (item && typeof item === 'object') {
        return Object.values(item).some((v) => String(v ?? '').trim() !== '');
      }
      return false;
    });
  }
  if (typeof entry === 'object') {
    return Object.values(entry).some((v) => String(v ?? '').trim() !== '');
  }
  return Boolean(readGedcomSub(extra, tag, '_val'));
}

function compareParsedDates(a: ParsedGedcomDate, b: ParsedGedcomDate): number {
  const ya = a.year ?? 0;
  const yb = b.year ?? 0;
  if (ya !== yb) return ya - yb;
  const ma = a.month ?? 6;
  const mb = b.month ?? 6;
  if (ma !== mb) return ma - mb;
  return (a.day ?? 15) - (b.day ?? 15);
}

export function useStatistics(
  persons: Ref<Person[]>,
  rootAncestors: Ref<RootAncestorConfig[]>,
  activeProbandTab: Ref<string | null>
) {
  const filters = ref<StatisticsFilterState>({
    probandId: 'all',
    branchId: 'all',
    includeSubBranches: true,
    sex: 'all',
    yearFrom: null,
    yearTo: null,
    onlyExactDates: false,
    familyGrouping: 'couple',
    birthDeathBinSize: 10,
    givenNameSex: 'all',
    implexPersonId: null,
    datePrecisionField: 'birth',
    livingStepSize: 10,
    livingCountMode: 'strict',
    livingStackMode: 'total',
    livingFocusPersonId: null,
    livingMaxDegree: null,
    livingIncludeSpouses: true,
  });

  const { useResolvedBranchIndex } = useLineageBranches();

  const resolvedBranchIndex = useResolvedBranchIndex(() => {
    const pid = filters.value.probandId !== 'all' ? filters.value.probandId : null;
    const rootCfg = pid ? rootAncestors.value.find(r => r.person_id === pid) : null;
    return {
      rootPersonId: pid,
      persons: persons.value,
      startCode: rootCfg?.starting_code || '1',
    };
  });

  const comparisonTargetProbandId = computed<string | null>(() => {
    if (filters.value.probandId !== 'all') return filters.value.probandId;
    return activeProbandTab.value ?? null;
  });

  const comparisonBranchIndex = useResolvedBranchIndex(() => {
    const pid = comparisonTargetProbandId.value;
    const rootCfg = pid ? rootAncestors.value.find(r => r.person_id === pid) : null;
    return {
      rootPersonId: pid,
      persons: persons.value,
      startCode: rootCfg?.starting_code || '1',
    };
  });

  watch(
    () => filters.value.probandId,
    () => {
      filters.value.branchId = 'all';
      filters.value.includeSubBranches = true;
    }
  );

  watch(resolvedBranchIndex, idx => {
    if (
      filters.value.branchId !== 'all' &&
      filters.value.branchId !== BRANCH_FILTER_UNASSIGNED &&
      !idx?.branchById.has(filters.value.branchId)
    ) {
      filters.value.branchId = 'all';
    }
  });

  const personById = computed(() => {
    const map = new Map<string, Person>();
    for (const p of persons.value) {
      map.set(p.id, p);
    }
    return map;
  });

  const parsedDatesById = computed(() => {
    const map = new Map<string, { birth: ParsedGedcomDate; death: ParsedGedcomDate }>();
    for (const p of persons.value) {
      map.set(p.id, {
        birth: parseGedcomDate(p.birth_date),
        death: parseGedcomDate(p.death_date),
      });
    }
    return map;
  });

  function matchesBaseFilters(p: Person, overrideProbandId?: string | null): boolean {
    const { probandId, sex, yearFrom, yearTo, onlyExactDates } = filters.value;
    const effectiveProband = overrideProbandId !== undefined ? overrideProbandId : probandId;
    if (effectiveProband && effectiveProband !== 'all') {
      if (!p.proband_data || !p.proband_data[effectiveProband]) {
        return false;
      }
    }
    if (sex !== 'all') {
      if (normalizeSex(p.sex) !== sex) return false;
    }
    if (yearFrom !== null || yearTo !== null) {
      const dates = parsedDatesById.value.get(p.id);
      const refDate =
        dates && isDateUsable(dates.birth, onlyExactDates)
          ? dates.birth
          : dates && isDateUsable(dates.death, onlyExactDates)
            ? dates.death
            : null;
      if (!refDate || refDate.year === null) return false;
      if (yearFrom !== null && refDate.year < yearFrom) return false;
      if (yearTo !== null && refDate.year > yearTo) return false;
    }
    return true;
  }

  const filteredPersons = computed(() => {
    const { probandId, branchId, includeSubBranches } = filters.value;
    const branchIdx = resolvedBranchIndex.value;
    return persons.value.filter((p) => {
      if (!matchesBaseFilters(p)) return false;
      if (probandId !== 'all' && branchId !== 'all' && branchIdx) {
        if (!matchesLineageBranchFilter(p.id, branchIdx, branchId, includeSubBranches)) {
          return false;
        }
      }
      return true;
    });
  });

  const filteredPersonIdSet = computed(() => new Set(filteredPersons.value.map((p) => p.id)));

  // =========================================================================
  // 1. DEMOGRAFIE & LEBENSZEIT
  // =========================================================================
  const demographics = computed(() => {
    const onlyExact = filters.value.onlyExactDates;
    const binSize = filters.value.birthDeathBinSize;
    const ages: { personId: string; age: number; sex: 'M' | 'F' | 'X' | 'U'; birthCentury: number | null }[] = [];

    const ageBucketsDef = [
      { key: '0-1', label: '0–1', min: 0, max: 1.9999 },
      { key: '2-5', label: '2–5', min: 2, max: 5.9999 },
      { key: '6-14', label: '6–14', min: 6, max: 14.9999 },
      { key: '15-29', label: '15–29', min: 15, max: 29.9999 },
      { key: '30-49', label: '30–49', min: 30, max: 49.9999 },
      { key: '50-69', label: '50–69', min: 50, max: 69.9999 },
      { key: '70-84', label: '70–84', min: 70, max: 84.9999 },
      { key: '85+', label: '85+', min: 85, max: 200 },
    ];
    const ageBuckets: StatBucket[] = ageBucketsDef.map((b) => ({
      key: b.key,
      label: b.label,
      value: 0,
      personIds: [],
    }));

    const sexCounts: Record<'M' | 'F' | 'X' | 'U', string[]> = { M: [], F: [], X: [], U: [] };
    const birthMonths: string[][] = Array.from({ length: 12 }, () => []);
    const deathMonths: string[][] = Array.from({ length: 12 }, () => []);
    const birthYearsMap = new Map<number, string[]>();
    const deathYearsMap = new Map<number, string[]>();

    const centuryMap = new Map<
      number,
      { M: { age: number; id: string }[]; F: { age: number; id: string }[]; all: { age: number; id: string }[]; infantIds: string[]; childIds: string[] }
    >();

    for (const p of filteredPersons.value) {
      const s = normalizeSex(p.sex);
      sexCounts[s].push(p.id);

      const dates = parsedDatesById.value.get(p.id);
      if (!dates) continue;

      if (dates.birth.month && dates.birth.precision !== 'excluded' && (!onlyExact || dates.birth.precision === 'exact')) {
        birthMonths[dates.birth.month - 1].push(p.id);
      }
      if (dates.death.month && dates.death.precision !== 'excluded' && (!onlyExact || dates.death.precision === 'exact')) {
        deathMonths[dates.death.month - 1].push(p.id);
      }

      if (isDateUsable(dates.birth, onlyExact) && dates.birth.year !== null) {
        const by = dates.birth.year;
        if (!birthYearsMap.has(by)) birthYearsMap.set(by, []);
        birthYearsMap.get(by)!.push(p.id);
      }
      if (isDateUsable(dates.death, onlyExact) && dates.death.year !== null) {
        const dy = dates.death.year;
        if (!deathYearsMap.has(dy)) deathYearsMap.set(dy, []);
        deathYearsMap.get(dy)!.push(p.id);
      }

      const age = computeAgeYears(dates.birth, dates.death, onlyExact);
      if (age !== null) {
        const birthCentury = dates.birth.year ? getCentury(dates.birth.year) : null;
        ages.push({ personId: p.id, age, sex: s, birthCentury });

        const bucketIdx = ageBucketsDef.findIndex((b) => age >= b.min && age <= b.max);
        if (bucketIdx >= 0) {
          ageBuckets[bucketIdx].value += 1;
          ageBuckets[bucketIdx].personIds.push(p.id);
        }

        if (birthCentury !== null) {
          if (!centuryMap.has(birthCentury)) {
            centuryMap.set(birthCentury, { M: [], F: [], all: [], infantIds: [], childIds: [] });
          }
          const cEntry = centuryMap.get(birthCentury)!;
          cEntry.all.push({ age, id: p.id });
          if (s === 'M') cEntry.M.push({ age, id: p.id });
          if (s === 'F') cEntry.F.push({ age, id: p.id });
          if (age < 1) cEntry.infantIds.push(p.id);
          if (age < 15) cEntry.childIds.push(p.id);
        }
      }
    }

    // Geburts- & Sterbejahre Zeitreihe
    const birthBucketsMap = new Map<number, string[]>();
    for (const [yr, ids] of birthYearsMap.entries()) {
      const b = Math.floor(yr / binSize) * binSize;
      if (!birthBucketsMap.has(b)) birthBucketsMap.set(b, []);
      birthBucketsMap.get(b)!.push(...ids);
    }
    const deathBucketsMap = new Map<number, string[]>();
    for (const [yr, ids] of deathYearsMap.entries()) {
      const b = Math.floor(yr / binSize) * binSize;
      if (!deathBucketsMap.has(b)) deathBucketsMap.set(b, []);
      deathBucketsMap.get(b)!.push(...ids);
    }

    const populatedBins = Array.from(new Set([...birthBucketsMap.keys(), ...deathBucketsMap.keys()])).sort(
      (a, b) => a - b
    );
    let timelineBins: number[] = [];
    if (populatedBins.length > 0) {
      const minB = populatedBins[0];
      const maxB = populatedBins[populatedBins.length - 1];
      if ((maxB - minB) / binSize <= 80) {
        for (let b = minB; b <= maxB; b += binSize) {
          timelineBins.push(b);
        }
      } else {
        timelineBins = populatedBins;
      }
    }

    const formatBinLabel = (b: number) => (binSize === 10 ? `${b}` : `${b}–${b + binSize - 1}`);
    const birthTimelineSeries: LineSeries = {
      key: 'births',
      label: 'births',
      points: timelineBins.map((b) => {
        const ids = birthBucketsMap.get(b) ?? [];
        return {
          xKey: String(b),
          xLabel: formatBinLabel(b),
          value: ids.length,
          n: ids.length,
          personIds: ids,
        };
      }),
    };
    const deathTimelineSeries: LineSeries = {
      key: 'deaths',
      label: 'deaths',
      points: timelineBins.map((b) => {
        const ids = deathBucketsMap.get(b) ?? [];
        return {
          xKey: String(b),
          xLabel: formatBinLabel(b),
          value: ids.length,
          n: ids.length,
          personIds: ids,
        };
      }),
    };

    // Auffällige Sterbespitzen (Krisenjahre)
    const activeDeathCounts = Array.from(deathYearsMap.values()).map((ids) => ids.length);
    const deathYearMean = average(activeDeathCounts) ?? 0;
    const deathYearStd = stdDev(activeDeathCounts, deathYearMean);
    const deathSpikes: DeathSpike[] = [];

    for (const [yr, ids] of deathYearsMap.entries()) {
      if (ids.length < 3) continue;
      const nearbyCounts: number[] = [];
      for (const [otherYr, otherIds] of deathYearsMap.entries()) {
        if (otherYr !== yr && Math.abs(otherYr - yr) <= 15) {
          nearbyCounts.push(otherIds.length);
        }
      }
      const localBaseline = nearbyCounts.length >= 2 ? (average(nearbyCounts) ?? deathYearMean) : deathYearMean;
      const threshold = Math.max(3, deathYearMean + 1.5 * deathYearStd, localBaseline * 1.8);
      if (ids.length >= threshold) {
        deathSpikes.push({
          year: yr,
          count: ids.length,
          baseline: localBaseline,
          personIds: ids,
        });
      }
    }
    deathSpikes.sort((a, b) => b.count - b.baseline - (a.count - a.baseline) || b.count - a.count);

    const allAgeNums = ages.map((a) => a.age);
    const maleAgeNums = ages.filter((a) => a.sex === 'M').map((a) => a.age);
    const femaleAgeNums = ages.filter((a) => a.sex === 'F').map((a) => a.age);

    const adultAges = ages.filter((a) => a.age >= 15);
    const adultAllNums = adultAges.map((a) => a.age);
    const adultMaleNums = adultAges.filter((a) => a.sex === 'M').map((a) => a.age);
    const adultFemaleNums = adultAges.filter((a) => a.sex === 'F').map((a) => a.age);

    const oldestPersons: OldestPersonEntry[] = [...ages]
      .sort((a, b) => b.age - a.age)
      .slice(0, 10)
      .map((entry) => {
        const p = personById.value.get(entry.personId);
        const dates = parsedDatesById.value.get(entry.personId);
        return {
          personId: entry.personId,
          name: formatPersonName(p),
          age: entry.age,
          birthYear: dates?.birth.year ?? null,
          deathYear: dates?.death.year ?? null,
        };
      });

    const sortedCenturies = Array.from(centuryMap.keys()).sort((a, b) => a - b);
    const lifeExpectancyByCentury: GroupedSeriesBucket[] = sortedCenturies.map((c) => {
      const entry = centuryMap.get(c)!;
      return {
        groupKey: String(c),
        groupLabel: `${c}.`,
        values: [
          {
            seriesKey: 'M',
            seriesLabel: 'M',
            value: average(entry.M.map((x) => x.age)) ?? 0,
            n: entry.M.length,
            personIds: entry.M.map((x) => x.id),
          },
          {
            seriesKey: 'F',
            seriesLabel: 'F',
            value: average(entry.F.map((x) => x.age)) ?? 0,
            n: entry.F.length,
            personIds: entry.F.map((x) => x.id),
          },
        ],
      };
    });

    const infantMortalityLine: LineSeries = {
      key: 'infant',
      label: '< 1',
      points: sortedCenturies.map((c) => {
        const entry = centuryMap.get(c)!;
        const pct = entry.all.length > 0 ? (entry.infantIds.length / entry.all.length) * 100 : 0;
        return {
          xKey: String(c),
          xLabel: `${c}.`,
          value: pct,
          n: entry.all.length,
          personIds: entry.infantIds,
        };
      }),
    };

    const childMortalityLine: LineSeries = {
      key: 'child',
      label: '< 15',
      points: sortedCenturies.map((c) => {
        const entry = centuryMap.get(c)!;
        const pct = entry.all.length > 0 ? (entry.childIds.length / entry.all.length) * 100 : 0;
        return {
          xKey: String(c),
          xLabel: `${c}.`,
          value: pct,
          n: entry.all.length,
          personIds: entry.childIds,
        };
      }),
    };

    const infantTotalIds = ages.filter((a) => a.age < 1).map((a) => a.personId);
    const childTotalIds = ages.filter((a) => a.age < 15).map((a) => a.personId);

    return {
      ageSampleSize: ages.length,
      avgAge: average(allAgeNums),
      medianAge: median(allAgeNums),
      avgAgeMale: average(maleAgeNums),
      maleAgeN: maleAgeNums.length,
      avgAgeFemale: average(femaleAgeNums),
      femaleAgeN: femaleAgeNums.length,
      adultAgeSampleSize: adultAges.length,
      avgAdultAge: average(adultAllNums),
      medianAdultAge: median(adultAllNums),
      avgAdultAgeMale: average(adultMaleNums),
      adultMaleAgeN: adultMaleNums.length,
      avgAdultAgeFemale: average(adultFemaleNums),
      adultFemaleAgeN: adultFemaleNums.length,
      oldestPersons,
      birthDeathSeries: timelineBins.length > 0 ? [birthTimelineSeries, deathTimelineSeries] : [],
      birthYearN: Array.from(birthYearsMap.values()).reduce((acc, arr) => acc + arr.length, 0),
      deathYearN: Array.from(deathYearsMap.values()).reduce((acc, arr) => acc + arr.length, 0),
      deathSpikes: deathSpikes.slice(0, 8),
      ageBuckets,
      lifeExpectancyByCentury,
      infantMortalityRate: ages.length > 0 ? (infantTotalIds.length / ages.length) * 100 : null,
      infantTotalIds,
      childMortalityRate: ages.length > 0 ? (childTotalIds.length / ages.length) * 100 : null,
      childTotalIds,
      mortalitySeries: [infantMortalityLine, childMortalityLine],
      sexBuckets: [
        { key: 'M', label: 'M', value: sexCounts.M.length, personIds: sexCounts.M },
        { key: 'F', label: 'F', value: sexCounts.F.length, personIds: sexCounts.F },
        ...(sexCounts.X.length > 0
          ? [{ key: 'X', label: 'X', value: sexCounts.X.length, personIds: sexCounts.X }]
          : []),
        { key: 'U', label: 'U', value: sexCounts.U.length, personIds: sexCounts.U },
      ] as StatBucket[],
      birthMonths: birthMonths.map((ids, idx) => ({
        key: String(idx + 1),
        label: String(idx + 1),
        value: ids.length,
        personIds: ids,
      })),
      birthMonthN: birthMonths.reduce((acc, arr) => acc + arr.length, 0),
      deathMonths: deathMonths.map((ids, idx) => ({
        key: String(idx + 1),
        label: String(idx + 1),
        value: ids.length,
        personIds: ids,
      })),
      deathMonthN: deathMonths.reduce((acc, arr) => acc + arr.length, 0),
    };
  });

  // =========================================================================
  // 2. FAMILIEN (Familiengrößen, Heiratsalter, Geburtenabstände, Heiratssaisonalität)
  // =========================================================================
  const families = computed(() => {
    const onlyExact = filters.value.onlyExactDates;
    const grouping = filters.value.familyGrouping;
    const filteredIds = filteredPersonIdSet.value;

    // Build couple families across the whole tree, keeping those relevant to filteredPersons
    const coupleMap = new Map<string, { parentIds: string[]; childrenIds: Set<string> }>();

    // Seed with married couples where at least one partner is in filteredPersons
    for (const p of filteredPersons.value) {
      for (const sp of p.spouses ?? []) {
        const pair = [p.id, sp.id].sort();
        const key = `couple:${pair[0]}__${pair[1]}`;
        if (!coupleMap.has(key)) {
          coupleMap.set(key, { parentIds: pair, childrenIds: new Set() });
        }
      }
    }

    // Attach children (from all persons so parent couples in filter get accurate child counts)
    for (const child of persons.value) {
      const fId = child.father_id ?? null;
      const mId = child.mother_id ?? null;
      if (!fId && !mId) continue;

      // Only include if at least one parent (or the child) is in filteredPersons
      const relevant =
        (fId && filteredIds.has(fId)) ||
        (mId && filteredIds.has(mId)) ||
        filteredIds.has(child.id);
      if (!relevant) continue;

      let key: string;
      let parentIds: string[];
      if (fId && mId) {
        const pair = [fId, mId].sort();
        key = `couple:${pair[0]}__${pair[1]}`;
        parentIds = pair;
      } else {
        const singleId = (fId || mId)!;
        key = `single:${singleId}`;
        parentIds = [singleId];
      }

      if (!coupleMap.has(key)) {
        coupleMap.set(key, { parentIds, childrenIds: new Set() });
      }
      coupleMap.get(key)!.childrenIds.add(child.id);
    }

    const familyList: FamilySummary[] = [];
    if (grouping === 'couple') {
      for (const [key, val] of coupleMap.entries()) {
        const parentNames = val.parentIds.map((id) => formatPersonName(personById.value.get(id)));
        familyList.push({
          key,
          label: parentNames.join(' & '),
          parentIds: val.parentIds,
          childrenIds: Array.from(val.childrenIds),
          childCount: val.childrenIds.size,
        });
      }
    } else {
      // Per-person child count
      for (const p of filteredPersons.value) {
        const kids = p.children_ids ?? [];
        const hasSpouse = (p.spouses?.length ?? 0) > 0;
        if (kids.length > 0 || hasSpouse) {
          familyList.push({
            key: `person:${p.id}`,
            label: formatPersonName(p),
            parentIds: [p.id],
            childrenIds: [...kids],
            childCount: kids.length,
          });
        }
      }
    }

    // Child count distribution (0, 1, 2, 3, 4, 5, 6+)
    const sizeLabels = ['0', '1', '2', '3', '4', '5', '6+'];
    const sizeBuckets: StatBucket[] = sizeLabels.map((lbl) => ({
      key: lbl,
      label: lbl,
      value: 0,
      personIds: [],
    }));
    const childCounts: number[] = [];
    for (const fam of familyList) {
      childCounts.push(fam.childCount);
      const idx = Math.min(fam.childCount, 6);
      sizeBuckets[idx].value += 1;
      for (const pid of fam.parentIds) {
        if (!sizeBuckets[idx].personIds.includes(pid)) {
          sizeBuckets[idx].personIds.push(pid);
        }
      }
    }

    const largestFamilies = [...familyList]
      .filter((f) => f.childCount > 0)
      .sort((a, b) => b.childCount - a.childCount)
      .slice(0, 10);

    // Marriage ages, marriage seasonality, spouse age diff & marriage duration (deduplicated per spouse pair)
    const seenMarriages = new Set<string>();
    const marriageAgesMale: { age: number; id: string; century: number | null }[] = [];
    const marriageAgesFemale: { age: number; id: string; century: number | null }[] = [];
    const marriageMonths: string[][] = Array.from({ length: 12 }, () => []);

    const spouseAgeDiffs: number[] = [];
    const ageDiffBucketsDef = [
      { key: 'f_5plus', label: 'f_5plus' },
      { key: 'f_2_4', label: 'f_2_4' },
      { key: 'equal', label: 'equal' },
      { key: 'm_2_4', label: 'm_2_4' },
      { key: 'm_5_9', label: 'm_5_9' },
      { key: 'm_10plus', label: 'm_10plus' },
    ];
    const spouseAgeDiffBuckets: StatBucket[] = ageDiffBucketsDef.map((b) => ({
      key: b.key,
      label: b.label,
      value: 0,
      personIds: [],
    }));

    const marriageDurations: number[] = [];
    const marriageDurationEntries: MarriageDurationEntry[] = [];

    for (const p of filteredPersons.value) {
      for (const sp of p.spouses ?? []) {
        if (sp.is_unmarried) continue;
        const pairKey = [p.id, sp.id].sort().join('__');
        const marriageDate = parseGedcomDate(sp.date);

        if (!seenMarriages.has(pairKey)) {
          seenMarriages.add(pairKey);
          if (
            marriageDate.month &&
            marriageDate.precision !== 'excluded' &&
            (!onlyExact || marriageDate.precision === 'exact')
          ) {
            marriageMonths[marriageDate.month - 1].push(p.id);
          }

          const partner = personById.value.get(sp.id);
          if (partner) {
            // Spouse age difference (male age - female age)
            const s1 = normalizeSex(p.sex);
            const s2 = normalizeSex(partner.sex);
            if ((s1 === 'M' && s2 === 'F') || (s1 === 'F' && s2 === 'M')) {
              const maleId = s1 === 'M' ? p.id : partner.id;
              const femaleId = s1 === 'F' ? p.id : partner.id;
              const mBirth = parsedDatesById.value.get(maleId)?.birth;
              const fBirth = parsedDatesById.value.get(femaleId)?.birth;
              if (mBirth && fBirth) {
                const diff = computeSignedDiffYears(mBirth, fBirth, onlyExact, -60, 60);
                if (diff !== null) {
                  spouseAgeDiffs.push(diff);
                  const bIdx =
                    diff <= -5
                      ? 0
                      : diff <= -1.5
                        ? 1
                        : diff < 1.5
                          ? 2
                          : diff < 5
                            ? 3
                            : diff < 10
                              ? 4
                              : 5;
                  spouseAgeDiffBuckets[bIdx].value += 1;
                  if (!spouseAgeDiffBuckets[bIdx].personIds.includes(maleId)) {
                    spouseAgeDiffBuckets[bIdx].personIds.push(maleId);
                  }
                  if (!spouseAgeDiffBuckets[bIdx].personIds.includes(femaleId)) {
                    spouseAgeDiffBuckets[bIdx].personIds.push(femaleId);
                  }
                }
              }
            }

            // Marriage duration (ended by divorce date or earlier of both partners' death dates)
            if (isDateUsable(marriageDate, onlyExact)) {
              let endDate: ParsedGedcomDate | null = null;
              let endedBy: 'death' | 'divorce' = 'death';

              if (sp.is_divorced && sp.divorce_date) {
                const divParsed = parseGedcomDate(sp.divorce_date);
                if (isDateUsable(divParsed, onlyExact)) {
                  endDate = divParsed;
                  endedBy = 'divorce';
                }
              } else {
                const d1 = parsedDatesById.value.get(p.id)?.death;
                const d2 = parsedDatesById.value.get(partner.id)?.death;
                if (d1 && isDateUsable(d1, onlyExact) && d2 && isDateUsable(d2, onlyExact)) {
                  endDate = compareParsedDates(d1, d2) <= 0 ? d1 : d2;
                  endedBy = 'death';
                }
              }

              if (endDate) {
                const dur = computeSignedDiffYears(marriageDate, endDate, onlyExact, 0, 85);
                if (dur !== null) {
                  marriageDurations.push(dur);
                  marriageDurationEntries.push({
                    key: pairKey,
                    label: `${formatPersonName(p)} & ${formatPersonName(partner)}`,
                    duration: dur,
                    startYear: marriageDate.year,
                    endYear: endDate.year,
                    endedBy,
                    personIds: [p.id, partner.id],
                  });
                }
              }
            }
          }
        }

        const pBirth = parsedDatesById.value.get(p.id)?.birth;
        if (pBirth) {
          const mAge = computeAgeYears(pBirth, marriageDate, onlyExact);
          if (mAge !== null && mAge >= 12 && mAge <= 95) {
            const s = normalizeSex(p.sex);
            const cent = marriageDate.year ? getCentury(marriageDate.year) : null;
            if (s === 'M') marriageAgesMale.push({ age: mAge, id: p.id, century: cent });
            if (s === 'F') marriageAgesFemale.push({ age: mAge, id: p.id, century: cent });
          }
        }
      }
    }

    const longestMarriages = [...marriageDurationEntries]
      .sort((a, b) => b.duration - a.duration)
      .slice(0, 10);

    const marriageAgeCenturySet = new Set<number>([
      ...marriageAgesMale.map((x) => x.century).filter((c): c is number => c !== null),
      ...marriageAgesFemale.map((x) => x.century).filter((c): c is number => c !== null),
    ]);
    const marriageAgeByCentury: GroupedSeriesBucket[] = Array.from(marriageAgeCenturySet)
      .sort((a, b) => a - b)
      .map((c) => {
        const mList = marriageAgesMale.filter((x) => x.century === c);
        const fList = marriageAgesFemale.filter((x) => x.century === c);
        return {
          groupKey: String(c),
          groupLabel: `${c}.`,
          values: [
            {
              seriesKey: 'M',
              seriesLabel: 'M',
              value: average(mList.map((x) => x.age)) ?? 0,
              n: mList.length,
              personIds: mList.map((x) => x.id),
            },
            {
              seriesKey: 'F',
              seriesLabel: 'F',
              value: average(fList.map((x) => x.age)) ?? 0,
              n: fList.length,
              personIds: fList.map((x) => x.id),
            },
          ],
        };
      });

    // Parenthood ages (first & last child) and sibling birth intervals (always per couple family)
    const motherFirstAges: number[] = [];
    const motherLastAges: number[] = [];
    const fatherFirstAges: number[] = [];
    const fatherLastAges: number[] = [];
    const siblingIntervalsYears: number[] = [];

    for (const fam of coupleMap.values()) {
      const datedChildren = Array.from(fam.childrenIds)
        .map((cid) => ({ id: cid, birth: parsedDatesById.value.get(cid)?.birth }))
        .filter((c): c is { id: string; birth: ParsedGedcomDate } => !!c.birth && isDateUsable(c.birth, onlyExact))
        .sort((a, b) => {
          const ya = a.birth.year ?? 0;
          const yb = b.birth.year ?? 0;
          if (ya !== yb) return ya - yb;
          const ma = a.birth.month ?? 6;
          const mb = b.birth.month ?? 6;
          if (ma !== mb) return ma - mb;
          return (a.birth.day ?? 15) - (b.birth.day ?? 15);
        });

      if (datedChildren.length >= 2) {
        for (let i = 0; i < datedChildren.length - 1; i++) {
          const diff = computeIntervalYears(datedChildren[i].birth, datedChildren[i + 1].birth, onlyExact);
          if (diff !== null) siblingIntervalsYears.push(diff);
        }
      }

      if (datedChildren.length >= 1) {
        const firstBirth = datedChildren[0].birth;
        const lastBirth = datedChildren[datedChildren.length - 1].birth;

        for (const pid of fam.parentIds) {
          const parent = personById.value.get(pid);
          const parentBirth = parsedDatesById.value.get(pid)?.birth;
          if (!parent || !parentBirth) continue;

          const firstAge = computeAgeYears(parentBirth, firstBirth, onlyExact);
          const lastAge = computeAgeYears(parentBirth, lastBirth, onlyExact);
          const pSex = normalizeSex(parent.sex);

          if (firstAge !== null && firstAge >= 12 && firstAge <= 80) {
            if (pSex === 'F') motherFirstAges.push(firstAge);
            if (pSex === 'M') fatherFirstAges.push(firstAge);
          }
          if (lastAge !== null && lastAge >= 12 && lastAge <= 85) {
            if (pSex === 'F') motherLastAges.push(lastAge);
            if (pSex === 'M') fatherLastAges.push(lastAge);
          }
        }
      }
    }

    // Generationsabstand (Eltern-Kind-Alter nach Jahrhundert)
    const genGapMap = new Map<
      number,
      { M: { age: number; id: string }[]; F: { age: number; id: string }[] }
    >();
    for (const child of persons.value) {
      const childBirth = parsedDatesById.value.get(child.id)?.birth;
      if (!childBirth || !isDateUsable(childBirth, onlyExact) || childBirth.year === null) continue;
      const cent = getCentury(childBirth.year);

      const checkParent = (parentId: string | null | undefined, expectedSex: 'M' | 'F', maxAge: number) => {
        if (!parentId) return;
        if (!filteredIds.has(parentId) && !filteredIds.has(child.id)) return;
        const parent = personById.value.get(parentId);
        const pBirth = parsedDatesById.value.get(parentId)?.birth;
        if (!parent || !pBirth) return;
        if (filters.value.sex !== 'all' && !filteredIds.has(parentId)) return;
        const pSex = normalizeSex(parent.sex);
        const targetSex = pSex === 'M' || pSex === 'F' ? pSex : expectedSex;
        const age = computeAgeYears(pBirth, childBirth, onlyExact);
        if (age !== null && age >= 12 && age <= maxAge) {
          if (!genGapMap.has(cent)) genGapMap.set(cent, { M: [], F: [] });
          genGapMap.get(cent)![targetSex].push({ age, id: parent.id });
        }
      };

      checkParent(child.father_id, 'M', 85);
      checkParent(child.mother_id, 'F', 65);
    }

    const sortedGenGapCenturies = Array.from(genGapMap.keys()).sort((a, b) => a - b);
    const buildGenGapSeries = (sexKey: 'F' | 'M'): LineSeries => ({
      key: sexKey,
      label: sexKey,
      points: sortedGenGapCenturies
        .filter((c) => (genGapMap.get(c)?.[sexKey].length ?? 0) > 0)
        .map((c) => {
          const list = genGapMap.get(c)![sexKey];
          const uniqueIds = Array.from(new Set(list.map((x) => x.id)));
          return {
            xKey: String(c),
            xLabel: `${c}.`,
            value: average(list.map((x) => x.age)) ?? 0,
            n: list.length,
            personIds: uniqueIds,
          };
        }),
    });
    const generationGapByCentury: LineSeries[] = [
      buildGenGapSeries('F'),
      buildGenGapSeries('M'),
    ].filter((s) => s.points.length > 0);

    return {
      totalFamilies: familyList.length,
      avgChildren: average(childCounts),
      medianChildren: median(childCounts),
      sizeBuckets,
      largestFamilies,
      marriageAgeMaleAvg: average(marriageAgesMale.map((x) => x.age)),
      marriageAgeMaleN: marriageAgesMale.length,
      marriageAgeFemaleAvg: average(marriageAgesFemale.map((x) => x.age)),
      marriageAgeFemaleN: marriageAgesFemale.length,
      marriageAgeByCentury,
      marriageMonths: marriageMonths.map((ids, idx) => ({
        key: String(idx + 1),
        label: String(idx + 1),
        value: ids.length,
        personIds: ids,
      })),
      marriageMonthN: marriageMonths.reduce((acc, arr) => acc + arr.length, 0),
      motherFirstAvg: average(motherFirstAges),
      motherFirstN: motherFirstAges.length,
      motherLastAvg: average(motherLastAges),
      motherLastN: motherLastAges.length,
      fatherFirstAvg: average(fatherFirstAges),
      fatherFirstN: fatherFirstAges.length,
      fatherLastAvg: average(fatherLastAges),
      fatherLastN: fatherLastAges.length,
      avgSiblingIntervalYears: average(siblingIntervalsYears),
      medianSiblingIntervalYears: median(siblingIntervalsYears),
      siblingIntervalN: siblingIntervalsYears.length,
      spouseAgeDiffAvg: average(spouseAgeDiffs),
      spouseAgeDiffMedian: median(spouseAgeDiffs),
      spouseAgeDiffN: spouseAgeDiffs.length,
      spouseAgeDiffBuckets,
      marriageDurationAvg: average(marriageDurations),
      marriageDurationMedian: median(marriageDurations),
      marriageDurationN: marriageDurations.length,
      longestMarriages,
      generationGapByCentury,
    };
  });

  // =========================================================================
  // 3. NAMEN, ORTE & BERUFE
  // =========================================================================
  const namesPlaces = computed(() => {
    const onlyExact = filters.value.onlyExactDates;
    const givenSexFilter = filters.value.givenNameSex;
    const surnameMap = new Map<string, string[]>();
    const givenMapAll = new Map<string, string[]>();
    const givenMapFiltered = new Map<string, string[]>();
    const birthPlaceMap = new Map<string, string[]>();
    const deathPlaceMap = new Map<string, string[]>();
    const marriagePlaceMap = new Map<string, string[]>();
    const occuMap = new Map<string, string[]>();

    const stayedIds: string[] = [];
    const movedIds: string[] = [];
    const migrationRouteMap = new Map<string, { label: string; personIds: string[] }>();

    const surnameByCentury = new Map<string, Map<number, string[]>>();
    const givenByCentury = new Map<string, Map<number, string[]>>();
    const allCenturies = new Set<number>();

    const seenMarriagePlaces = new Set<string>();

    for (const p of filteredPersons.value) {
      const dates = parsedDatesById.value.get(p.id);
      const birthCent =
        dates && isDateUsable(dates.birth, onlyExact) && dates.birth.year !== null
          ? getCentury(dates.birth.year)
          : null;
      if (birthCent !== null) allCenturies.add(birthCent);

      const sn = (p.surname ?? '').trim();
      if (sn) {
        if (!surnameMap.has(sn)) surnameMap.set(sn, []);
        surnameMap.get(sn)!.push(p.id);
        if (birthCent !== null) {
          if (!surnameByCentury.has(sn)) surnameByCentury.set(sn, new Map());
          const cMap = surnameByCentury.get(sn)!;
          if (!cMap.has(birthCent)) cMap.set(birthCent, []);
          cMap.get(birthCent)!.push(p.id);
        }
      }

      const gnRaw = (p.given_name ?? '').trim();
      if (gnRaw) {
        // Count first given name as primary given name for cleaner genealogy trends
        const firstGiven = gnRaw.split(/\s+/)[0];
        if (firstGiven) {
          if (!givenMapAll.has(firstGiven)) givenMapAll.set(firstGiven, []);
          givenMapAll.get(firstGiven)!.push(p.id);

          const pSex = normalizeSex(p.sex);
          if (givenSexFilter === 'all' || pSex === givenSexFilter) {
            if (!givenMapFiltered.has(firstGiven)) givenMapFiltered.set(firstGiven, []);
            givenMapFiltered.get(firstGiven)!.push(p.id);
          }

          if (birthCent !== null) {
            if (!givenByCentury.has(firstGiven)) givenByCentury.set(firstGiven, new Map());
            const cMap = givenByCentury.get(firstGiven)!;
            if (!cMap.has(birthCent)) cMap.set(birthCent, []);
            cMap.get(birthCent)!.push(p.id);
          }
        }
      }

      const bp = (p.birth_place ?? '').trim();
      if (bp) {
        if (!birthPlaceMap.has(bp)) birthPlaceMap.set(bp, []);
        birthPlaceMap.get(bp)!.push(p.id);
      }

      const dp = (p.death_place ?? '').trim();
      if (dp) {
        if (!deathPlaceMap.has(dp)) deathPlaceMap.set(dp, []);
        deathPlaceMap.get(dp)!.push(p.id);
      }

      const bpCore = normalizePlaceCore(p.birth_place);
      const dpCore = normalizePlaceCore(p.death_place);
      if (bpCore && dpCore) {
        if (bpCore.key === dpCore.key) {
          stayedIds.push(p.id);
        } else {
          movedIds.push(p.id);
          const routeKey = `${bpCore.key}__${dpCore.key}`;
          if (!migrationRouteMap.has(routeKey)) {
            migrationRouteMap.set(routeKey, {
              label: `${bpCore.display} → ${dpCore.display}`,
              personIds: [],
            });
          }
          migrationRouteMap.get(routeKey)!.personIds.push(p.id);
        }
      }

      for (const sp of p.spouses ?? []) {
        if (sp.is_unmarried) continue;
        const pairKey = [p.id, sp.id].sort().join('__');
        if (!seenMarriagePlaces.has(pairKey)) {
          seenMarriagePlaces.add(pairKey);
          const mp = (sp.place ?? '').trim();
          if (mp) {
            if (!marriagePlaceMap.has(mp)) marriagePlaceMap.set(mp, []);
            marriagePlaceMap.get(mp)!.push(p.id);
          }
        }
      }

      const occu = String(p.gedcom_extra?.OCCU?._val ?? '').trim();
      if (occu) {
        if (!occuMap.has(occu)) occuMap.set(occu, []);
        occuMap.get(occu)!.push(p.id);
      }
    }

    const toTopBuckets = (map: Map<string, string[]>, limit = 12): StatBucket[] =>
      Array.from(map.entries())
        .sort((a, b) => b[1].length - a[1].length || a[0].localeCompare(b[0]))
        .slice(0, limit)
        .map(([label, ids]) => ({
          key: label,
          label,
          value: ids.length,
          personIds: ids,
        }));

    const sortedCenturies = Array.from(allCenturies).sort((a, b) => a - b);

    const buildTrendSeries = (
      topBuckets: StatBucket[],
      byCentury: Map<string, Map<number, string[]>>
    ): LineSeries[] =>
      topBuckets.slice(0, 5).map((b) => {
        const cMap = byCentury.get(b.label) ?? new Map<number, string[]>();
        return {
          key: b.key,
          label: b.label,
          points: sortedCenturies.map((c) => {
            const ids = cMap.get(c) ?? [];
            return {
              xKey: String(c),
              xLabel: `${c}.`,
              value: ids.length,
              n: ids.length,
              personIds: ids,
            };
          }),
        };
      });

    const topSurnames = toTopBuckets(surnameMap, 12);
    const topGivenNamesAll = toTopBuckets(givenMapAll, 12);
    const topGivenNames = toTopBuckets(givenMapFiltered, 12);

    const mobilitySampleSize = stayedIds.length + movedIds.length;
    const topMigrationRoutes: StatBucket[] = Array.from(migrationRouteMap.entries())
      .sort((a, b) => b[1].personIds.length - a[1].personIds.length || a[1].label.localeCompare(b[1].label))
      .slice(0, 10)
      .map(([key, val]) => ({
        key,
        label: val.label,
        value: val.personIds.length,
        personIds: val.personIds,
      }));

    return {
      uniqueSurnames: surnameMap.size,
      uniqueGivenNames: givenMapFiltered.size,
      topSurnames,
      topGivenNames,
      surnameTrends: buildTrendSeries(topSurnames, surnameByCentury),
      givenNameTrends: buildTrendSeries(topGivenNamesAll, givenByCentury),
      topBirthPlaces: toTopBuckets(birthPlaceMap, 10),
      topDeathPlaces: toTopBuckets(deathPlaceMap, 10),
      topMarriagePlaces: toTopBuckets(marriagePlaceMap, 10),
      topOccupations: toTopBuckets(occuMap, 12),
      occupationN: Array.from(occuMap.values()).reduce((a, b) => a + b.length, 0),
      mobility: {
        sampleSize: mobilitySampleSize,
        stayedCount: stayedIds.length,
        movedCount: movedIds.length,
        stayedPct: mobilitySampleSize > 0 ? (stayedIds.length / mobilitySampleSize) * 100 : null,
        movedPct: mobilitySampleSize > 0 ? (movedIds.length / mobilitySampleSize) * 100 : null,
        stayedIds,
        movedIds,
        topRoutes: topMigrationRoutes,
      },
    };
  });

  // =========================================================================
  // 4. STRUKTUR & DATENQUALITÄT
  // =========================================================================
  const qualityStructure = computed(() => {
    const onlyExact = filters.value.onlyExactDates;
    const total = filteredPersons.value.length;

    const missingBirthDate: string[] = [];
    const missingBirthPlace: string[] = [];
    const missingDeathDate: string[] = [];
    const missingDeathPlace: string[] = [];
    const missingSex: string[] = [];
    const missingParents: string[] = [];

    const centuryCounts = new Map<number, string[]>();
    let earliest: { year: number; person: Person } | null = null;
    let latest: { year: number; person: Person } | null = null;

    const targetProbandId =
      filters.value.probandId !== 'all'
        ? filters.value.probandId
        : activeProbandTab.value ?? rootAncestors.value[0]?.person_id ?? null;

    const generationBucketsMap = new Map<number, string[]>();

    const precisionOrder: DatePrecision[] = ['exact', 'month_year', 'year_only', 'approx', 'excluded', 'empty'];
    const birthPrecisionMap = new Map<DatePrecision, string[]>(precisionOrder.map((k) => [k, []]));
    const deathPrecisionMap = new Map<DatePrecision, string[]>(precisionOrder.map((k) => [k, []]));

    const sourceTagIds: Record<'SOUR' | 'NOTE' | 'CHR' | 'BURI' | 'OCCU' | 'RELI', string[]> = {
      SOUR: [],
      NOTE: [],
      CHR: [],
      BURI: [],
      OCCU: [],
      RELI: [],
    };

    const getRawParentCount = (person: Person): number => {
      if (person.father_id || person.mother_id) {
        return (person.father_id ? 1 : 0) + (person.mother_id ? 1 : 0);
      }
      return Math.min(2, person.parent_ids?.length ?? 0);
    };

    const centuryBrickWallsMap = new Map<number, { both: string[]; one: string[] }>();

    for (const p of filteredPersons.value) {
      if (!(p.birth_date ?? '').trim()) missingBirthDate.push(p.id);
      if (!(p.birth_place ?? '').trim()) missingBirthPlace.push(p.id);
      if (!(p.death_date ?? '').trim()) missingDeathDate.push(p.id);
      if (!(p.death_place ?? '').trim()) missingDeathPlace.push(p.id);
      if (normalizeSex(p.sex) === 'U') missingSex.push(p.id);
      const rawParents = getRawParentCount(p);
      if (rawParents === 0) {
        missingParents.push(p.id);
      }

      if (hasGedcomTagValue(p.gedcom_extra, 'SOUR')) sourceTagIds.SOUR.push(p.id);
      if (hasGedcomTagValue(p.gedcom_extra, 'NOTE')) sourceTagIds.NOTE.push(p.id);
      if (hasGedcomTagValue(p.gedcom_extra, 'CHR') || hasGedcomTagValue(p.gedcom_extra, 'BAPM')) {
        sourceTagIds.CHR.push(p.id);
      }
      if (hasGedcomTagValue(p.gedcom_extra, 'BURI')) sourceTagIds.BURI.push(p.id);
      if (hasGedcomTagValue(p.gedcom_extra, 'OCCU')) sourceTagIds.OCCU.push(p.id);
      if (hasGedcomTagValue(p.gedcom_extra, 'RELI')) sourceTagIds.RELI.push(p.id);

      const dates = parsedDatesById.value.get(p.id);
      if (dates) {
        birthPrecisionMap.get(dates.birth.precision)?.push(p.id);
        deathPrecisionMap.get(dates.death.precision)?.push(p.id);
      }

      const bYear = dates && isDateUsable(dates.birth, onlyExact) ? dates.birth.year : null;
      const dYear = dates && isDateUsable(dates.death, onlyExact) ? dates.death.year : null;
      const refYear = bYear ?? dYear;

      if (refYear !== null) {
        const c = getCentury(refYear);
        if (!centuryCounts.has(c)) centuryCounts.set(c, []);
        centuryCounts.get(c)!.push(p.id);

        if (rawParents < 2) {
          if (!centuryBrickWallsMap.has(c)) centuryBrickWallsMap.set(c, { both: [], one: [] });
          if (rawParents === 0) centuryBrickWallsMap.get(c)!.both.push(p.id);
          else centuryBrickWallsMap.get(c)!.one.push(p.id);
        }

        if (!earliest || refYear < earliest.year) earliest = { year: refYear, person: p };
        if (!latest || refYear > latest.year) latest = { year: refYear, person: p };
      }

      if (targetProbandId && p.proband_data?.[targetProbandId]) {
        const gen = p.proband_data[targetProbandId].generation;
        if (!generationBucketsMap.has(gen)) generationBucketsMap.set(gen, []);
        generationBucketsMap.get(gen)!.push(p.id);
      }
    }

    const toPrecisionBuckets = (map: Map<DatePrecision, string[]>): StatBucket[] =>
      precisionOrder.map((key) => {
        const ids = map.get(key) ?? [];
        return {
          key,
          label: key,
          value: total > 0 ? (ids.length / total) * 100 : 0,
          personIds: ids,
          extra: { count: ids.length, total },
        };
      });

    const datePrecision = {
      birth: toPrecisionBuckets(birthPrecisionMap),
      death: toPrecisionBuckets(deathPrecisionMap),
    };

    const sourceCoverageBuckets: StatBucket[] = (['SOUR', 'NOTE', 'CHR', 'BURI', 'OCCU', 'RELI'] as const).map(
      (tag) => {
        const ids = sourceTagIds[tag];
        return {
          key: tag,
          label: tag,
          value: total > 0 ? (ids.length / total) * 100 : 0,
          personIds: ids,
          extra: { present: ids.length, total },
        };
      }
    );

    const completenessBuckets: StatBucket[] = [
      {
        key: 'birth_date',
        label: 'birth_date',
        value: total > 0 ? ((total - missingBirthDate.length) / total) * 100 : 0,
        personIds: missingBirthDate,
        extra: { present: total - missingBirthDate.length, missing: missingBirthDate.length },
      },
      {
        key: 'birth_place',
        label: 'birth_place',
        value: total > 0 ? ((total - missingBirthPlace.length) / total) * 100 : 0,
        personIds: missingBirthPlace,
        extra: { present: total - missingBirthPlace.length, missing: missingBirthPlace.length },
      },
      {
        key: 'death_date',
        label: 'death_date',
        value: total > 0 ? ((total - missingDeathDate.length) / total) * 100 : 0,
        personIds: missingDeathDate,
        extra: { present: total - missingDeathDate.length, missing: missingDeathDate.length },
      },
      {
        key: 'death_place',
        label: 'death_place',
        value: total > 0 ? ((total - missingDeathPlace.length) / total) * 100 : 0,
        personIds: missingDeathPlace,
        extra: { present: total - missingDeathPlace.length, missing: missingDeathPlace.length },
      },
      {
        key: 'sex',
        label: 'sex',
        value: total > 0 ? ((total - missingSex.length) / total) * 100 : 0,
        personIds: missingSex,
        extra: { present: total - missingSex.length, missing: missingSex.length },
      },
      {
        key: 'parents',
        label: 'parents',
        value: total > 0 ? ((total - missingParents.length) / total) * 100 : 0,
        personIds: missingParents,
        extra: { present: total - missingParents.length, missing: missingParents.length },
      },
    ];

    const generationBuckets: StatBucket[] = Array.from(generationBucketsMap.entries())
      .sort((a, b) => a[0] - b[0])
      .map(([gen, ids]) => ({
        key: String(gen),
        label: `Gen. ${gen}`,
        value: ids.length,
        personIds: ids,
      }));

    const personsByCentury: StatBucket[] = Array.from(centuryCounts.entries())
      .sort((a, b) => a[0] - b[0])
      .map(([c, ids]) => ({
        key: String(c),
        label: `${c}.`,
        value: ids.length,
        personIds: ids,
      }));

    // Helper for cycle-safe ancestor traversal
    const getOrderedParentIds = (person: Person): string[] => {
      const result: string[] = [];
      if (person.father_id && personById.value.has(person.father_id)) {
        result.push(person.father_id);
      }
      if (person.mother_id && personById.value.has(person.mother_id) && person.mother_id !== person.father_id) {
        result.push(person.mother_id);
      }
      if (result.length === 0 && person.parent_ids?.length) {
        for (const pid of person.parent_ids.slice(0, 2)) {
          if (personById.value.has(pid) && !result.includes(pid)) {
            result.push(pid);
          }
        }
      }
      return result;
    };

    // Implex (Ahnenverlust) calculation over ALL generations (frequency-map + iterative 3-color cycle guard)
    const implexRootId =
      filters.value.implexPersonId && personById.value.has(filters.value.implexPersonId)
        ? filters.value.implexPersonId
        : targetProbandId;

    const implexRows: ImplexGenerationRow[] = [];
    const safeParents = new Map<string, string[]>();
    const globalAncestorCounts = new Map<string, number>();

    if (implexRootId && personById.value.has(implexRootId)) {
      const dfsState = new Map<string, 1 | 2>();
      const rootPerson = personById.value.get(implexRootId)!;
      dfsState.set(implexRootId, 1);
      const dfsStack: { id: string; idx: number; parents: string[] }[] = [
        { id: implexRootId, idx: 0, parents: getOrderedParentIds(rootPerson) },
      ];

      while (dfsStack.length > 0) {
        const top = dfsStack[dfsStack.length - 1];
        if (top.idx < top.parents.length) {
          const parentId = top.parents[top.idx++];
          const st = dfsState.get(parentId);
          if (st === 1) continue; // skip back-edge to guarantee cycle-free DAG
          const list = safeParents.get(top.id) ?? [];
          list.push(parentId);
          safeParents.set(top.id, list);
          if (!st) {
            const parentObj = personById.value.get(parentId);
            if (parentObj) {
              dfsState.set(parentId, 1);
              dfsStack.push({ id: parentId, idx: 0, parents: getOrderedParentIds(parentObj) });
            }
          }
        } else {
          dfsState.set(top.id, 2);
          dfsStack.pop();
        }
      }

      let currentGenCounts = new Map<string, number>([[implexRootId, 1]]);
      for (let g = 1; g <= 100; g++) {
        const nextGenCounts = new Map<string, number>();
        for (const [pid, slotCount] of currentGenCounts.entries()) {
          const parents = safeParents.get(pid);
          if (!parents) continue;
          for (const parentId of parents) {
            nextGenCounts.set(parentId, (nextGenCounts.get(parentId) ?? 0) + slotCount);
          }
        }
        if (nextGenCounts.size === 0) break;

        let occupiedSlots = 0;
        const duplicateIds: string[] = [];
        const uniqueIds: string[] = [];
        for (const [aid, cnt] of nextGenCounts.entries()) {
          occupiedSlots += cnt;
          uniqueIds.push(aid);
          if (cnt > 1) duplicateIds.push(aid);
          globalAncestorCounts.set(aid, (globalAncestorCounts.get(aid) ?? 0) + cnt);
        }

        const theoretical = Math.pow(2, g);
        const theoreticalExact = (1n << BigInt(g)).toString();
        const uniqueCount = nextGenCounts.size;
        const duplicateCount = occupiedSlots - uniqueCount;
        const lossPercent = occupiedSlots > 0 ? (duplicateCount / occupiedSlots) * 100 : 0;
        const completenessPercent = theoretical > 0 ? (occupiedSlots / theoretical) * 100 : 0;

        implexRows.push({
          generation: g,
          theoretical,
          theoreticalExact,
          occupiedSlots,
          uniqueCount,
          duplicateCount,
          lossPercent,
          completenessPercent,
          duplicatePersonIds: duplicateIds,
          uniquePersonIds: uniqueIds,
        });

        currentGenCounts = nextGenCounts;
      }
    }

    const totalOccupiedSlots = implexRows.reduce((acc, r) => acc + r.occupiedSlots, 0);
    const sumUniquePerGen = implexRows.reduce((acc, r) => acc + r.uniqueCount, 0);
    const globalUniqueCount = globalAncestorCounts.size;
    const crossGenDuplicates = Math.max(0, sumUniquePerGen - globalUniqueCount);
    const totalDuplicateSlots = Math.max(0, totalOccupiedSlots - globalUniqueCount);
    const maxImplexGen = implexRows.length;
    const totalTheoretical = implexRows.reduce((acc, r) => acc + r.theoretical, 0);
    const totalTheoreticalExact =
      maxImplexGen > 0 ? ((1n << BigInt(maxImplexGen + 1)) - 2n).toString() : '0';
    const globalDuplicatePersonIds = Array.from(globalAncestorCounts.entries())
      .filter(([, cnt]) => cnt > 1)
      .map(([aid]) => aid);

    const implexSummary: ImplexSummary = {
      maxGeneration: maxImplexGen,
      totalTheoretical,
      totalTheoreticalExact,
      totalOccupiedSlots,
      sumUniquePerGen,
      globalUniqueCount,
      crossGenDuplicates,
      totalDuplicateSlots,
      totalLossPercent: totalOccupiedSlots > 0 ? (totalDuplicateSlots / totalOccupiedSlots) * 100 : 0,
      totalCompletenessPercent: totalTheoretical > 0 ? (totalOccupiedSlots / totalTheoretical) * 100 : 0,
      globalDuplicatePersonIds,
    };

    const implexSeries: LineSeries[] =
      implexRows.length > 0
        ? [
            {
              key: 'loss',
              label: 'loss',
              points: implexRows.map((r) => ({
                xKey: String(r.generation),
                xLabel: `G${r.generation}`,
                value: r.lossPercent,
                n: r.occupiedSlots,
                personIds: r.duplicatePersonIds.length > 0 ? r.duplicatePersonIds : r.uniquePersonIds,
              })),
            },
            {
              key: 'completeness',
              label: 'completeness',
              points: implexRows.map((r) => ({
                xKey: String(r.generation),
                xLabel: `G${r.generation}`,
                value: r.completenessPercent,
                n: r.occupiedSlots,
                personIds: r.uniquePersonIds,
              })),
            },
          ]
        : [];

    // Brick walls (Tote Punkte / Spitzenahnen)
    const brickWallBothTotal = new Set<string>();
    const brickWallOneTotal = new Set<string>();
    const brickWallSeries: GroupedSeriesBucket[] = [];
    let brickWallMode: 'generations' | 'centuries' = 'generations';

    if (implexRootId && personById.value.has(implexRootId) && implexRows.length > 0) {
      brickWallMode = 'generations';
      let currentGenIds = new Set<string>([implexRootId]);
      for (let g = 0; g <= implexRows.length; g++) {
        if (currentGenIds.size === 0) break;
        const bothIds: string[] = [];
        const oneIds: string[] = [];
        const nextGenIds = new Set<string>();

        for (const pid of currentGenIds) {
          const person = personById.value.get(pid);
          if (!person) continue;
          const pCount = getRawParentCount(person);
          if (pCount === 0) {
            bothIds.push(pid);
            brickWallBothTotal.add(pid);
          } else if (pCount === 1) {
            oneIds.push(pid);
            brickWallOneTotal.add(pid);
          }
          const parents = safeParents.get(pid);
          if (parents) {
            for (const parentId of parents) nextGenIds.add(parentId);
          }
        }

        if (bothIds.length > 0 || oneIds.length > 0) {
          brickWallSeries.push({
            groupKey: String(g),
            groupLabel: `G${g}`,
            values: [
              {
                seriesKey: 'both',
                seriesLabel: 'both',
                value: bothIds.length,
                n: bothIds.length,
                personIds: bothIds,
              },
              {
                seriesKey: 'one',
                seriesLabel: 'one',
                value: oneIds.length,
                n: oneIds.length,
                personIds: oneIds,
              },
            ],
          });
        }
        currentGenIds = nextGenIds;
      }
    } else {
      brickWallMode = 'centuries';
      const sortedBrickCenturies = Array.from(centuryBrickWallsMap.keys()).sort((a, b) => a - b);
      for (const c of sortedBrickCenturies) {
        const entry = centuryBrickWallsMap.get(c)!;
        for (const id of entry.both) brickWallBothTotal.add(id);
        for (const id of entry.one) brickWallOneTotal.add(id);
        brickWallSeries.push({
          groupKey: String(c),
          groupLabel: `${c}.`,
          values: [
            {
              seriesKey: 'both',
              seriesLabel: 'both',
              value: entry.both.length,
              n: entry.both.length,
              personIds: entry.both,
            },
            {
              seriesKey: 'one',
              seriesLabel: 'one',
              value: entry.one.length,
              n: entry.one.length,
              personIds: entry.one,
            },
          ],
        });
      }
    }

    const implexCandidates: ImplexCandidate[] = [...persons.value]
      .sort((a, b) => formatPersonName(a).localeCompare(formatPersonName(b)))
      .map((p) => ({
        id: p.id,
        name: formatPersonName(p),
        birthDate: p.birth_date,
        deathDate: p.death_date,
      }));

    const totalCoreFields = total * 2;
    const presentCoreFields =
      totalCoreFields - missingBirthDate.length - missingDeathDate.length;
    const coreCompletenessPct =
      totalCoreFields > 0 ? (presentCoreFields / totalCoreFields) * 100 : 0;

    // Stamm-Vergleich für den gewählten bzw. aktiven Stammahn (wenn Stämme definiert sind)
    const branchComparison: BranchComparisonRow[] = [];
    const cmpIdx = comparisonBranchIndex.value;
    const cmpProbandId = comparisonTargetProbandId.value;
    if (cmpIdx && cmpIdx.branches.length > 0 && cmpProbandId) {
      const cmpPool = persons.value.filter(p => matchesBaseFilters(p, cmpProbandId));
      for (const br of cmpIdx.branches) {
        const directIds: string[] = [];
        const totalIds: string[] = [];
        let presentCore = 0;
        const ages: number[] = [];

        for (const p of cmpPool) {
          const assigned = cmpIdx.personToBranchMap.get(p.id);
          if (!assigned) continue;
          const isDirect = assigned.id === br.id;
          const isTotal = isDirect || assigned.ancestorBranchIds.includes(br.id);
          if (!isTotal) continue;
          if (isDirect) directIds.push(p.id);
          totalIds.push(p.id);

          if ((p.birth_date ?? '').trim()) presentCore++;
          if ((p.death_date ?? '').trim()) presentCore++;

          const dInfo = parsedDatesById.value.get(p.id);
          if (dInfo) {
            const age = computeAgeYears(dInfo.birth, dInfo.death, onlyExact);
            if (age !== null && age >= 0 && age <= 120) {
              ages.push(age);
            }
          }
        }

        branchComparison.push({
          id: br.id,
          anchorPersonId: br.anchor_person_id,
          name: br.name?.trim() || br.progenitorName || `[${br.henryCode}]`,
          shortCode: br.short_code,
          henryCode: br.henryCode,
          color: br.color || '#64748b',
          depth: br.depth,
          directCount: directIds.length,
          directPersonIds: directIds,
          totalCount: totalIds.length,
          totalPersonIds: totalIds,
          coreCompletenessPct: totalIds.length > 0 ? (presentCore / (totalIds.length * 2)) * 100 : 0,
          avgLifespan: average(ages),
          ageSampleSize: ages.length,
        });
      }
    }

    return {
      total,
      coreCompletenessPct,
      completenessBuckets,
      datePrecision,
      sourceCoverageBuckets,
      generationBuckets,
      maxGeneration: generationBuckets.length > 0 ? Math.max(...generationBucketsMap.keys()) : 0,
      personsByCentury,
      earliest,
      latest,
      implexRootId,
      implexDefaultProbandId: targetProbandId,
      implexProbandName: implexRootId ? formatPersonName(personById.value.get(implexRootId)) : null,
      implexRows,
      implexSummary,
      implexSeries,
      implexCandidates,
      branchComparison,
      brickWalls: {
        mode: brickWallMode,
        probandName: implexRootId ? formatPersonName(personById.value.get(implexRootId)) : null,
        bothMissingTotalIds: Array.from(brickWallBothTotal),
        oneMissingTotalIds: Array.from(brickWallOneTotal),
        series: brickWallSeries,
      },
    };
  });

  // =========================================================================
  // 5. LEBENDE VERWANDTSCHAFT IM ZEITVERLAUF (Living Population Timeline)
  // =========================================================================
  const livingPopulation = computed<LivingPopulationData>(() => {
    const stepSize = filters.value.livingStepSize;
    const countMode = filters.value.livingCountMode;
    const requestedStackMode = filters.value.livingStackMode;
    const onlyExact = filters.value.onlyExactDates;
    const focusPersonId =
      filters.value.livingFocusPersonId && personById.value.has(filters.value.livingFocusPersonId)
        ? filters.value.livingFocusPersonId
        : null;
    const maxDegree = focusPersonId ? filters.value.livingMaxDegree : null;
    const includeSpouses = filters.value.livingIncludeSpouses;

    const currentYear = new Date().getFullYear();
    const branchIdx = resolvedBranchIndex.value;
    const hasBranches = Boolean(branchIdx && branchIdx.branches.length > 0);
    const stackMode: LivingStackMode =
      requestedStackMode === 'branch' && !hasBranches ? 'total' : requestedStackMode;

    // Searchable candidates from filteredPersons (sorted by name)
    const candidates: LivingCandidate[] = filteredPersons.value
      .map((p) => ({
        id: p.id,
        name: formatPersonName(p),
        birthDate: p.birth_date,
        deathDate: p.death_date,
      }))
      .sort((a, b) => a.name.localeCompare(b.name));

    // Degree map via BFS when focus person is selected
    const degreeMap = focusPersonId
      ? computeDegreeMap(
          focusPersonId,
          persons.value,
          includeSpouses,
          maxDegree !== null ? maxDegree : 20
        )
      : null;

    // Apply degree filter if focus person + maxDegree are active
    const scopedPersons =
      focusPersonId && maxDegree !== null && degreeMap
        ? filteredPersons.value.filter((p) => {
            const deg = degreeMap.get(p.id);
            return deg !== undefined && deg <= maxDegree;
          })
        : filteredPersons.value;

    // Precompute adult lifespan averages per birth century (age >= 15) for estimated mode
    const centuryAdultAges = new Map<number, number[]>();
    if (countMode === 'estimated') {
      for (const p of filteredPersons.value) {
        const d = parsedDatesById.value.get(p.id);
        if (!d) continue;
        const age = computeAgeYears(d.birth, d.death, onlyExact);
        if (age !== null && age >= 15 && d.birth.year !== null) {
          const c = getCentury(d.birth.year);
          const list = centuryAdultAges.get(c) ?? [];
          list.push(age);
          centuryAdultAges.set(c, list);
        }
      }
    }

    const overallAdultAvg =
      demographics.value.avgAdultAge !== null && demographics.value.adultAgeSampleSize >= 10
        ? demographics.value.avgAdultAge
        : null;

    const getRefEstAge = (refYear: number): { age: number; source: LivingEstSource } => {
      const c = getCentury(refYear);
      const cList = centuryAdultAges.get(c);
      if (cList && cList.length >= 10) {
        const avg = average(cList)!;
        return { age: Math.round(Math.min(85, Math.max(45, avg))), source: 'century' };
      }
      if (overallAdultAvg !== null) {
        return { age: Math.round(Math.min(85, Math.max(45, overallAdultAvg))), source: 'overall' };
      }
      return { age: 68, source: 'fallback' };
    };

    // Build children-birth-year lookup for event brackets (only needed in estimated mode)
    const childBirthYearsByParent = new Map<string, number[]>();
    if (countMode === 'estimated') {
      for (const child of persons.value) {
        const cd = parsedDatesById.value.get(child.id);
        let childYear: number | null = null;
        if (cd && isDateUsable(cd.birth, onlyExact) && cd.birth.year !== null) {
          childYear = cd.birth.year;
        } else if (!onlyExact) {
          const cb = extractYearBounds(child.birth_date);
          if (cb.mid !== null) childYear = cb.mid;
        }
        if (childYear === null) continue;
        const parentIds = new Set<string>();
        if (child.father_id) parentIds.add(child.father_id);
        if (child.mother_id) parentIds.add(child.mother_id);
        for (const pid of parentIds) {
          const arr = childBirthYearsByParent.get(pid) ?? [];
          arr.push(childYear);
          childBirthYearsByParent.set(pid, arr);
        }
      }
    }

    const getEventYears = (p: Person): { earliest: number | null; latest: number | null } => {
      const evYears: number[] = [];
      for (const sp of p.spouses ?? []) {
        const pd = parseGedcomDate(sp.date);
        if (isDateUsable(pd, onlyExact) && pd.year !== null) {
          evYears.push(pd.year);
        } else if (!onlyExact) {
          const b = extractYearBounds(sp.date);
          if (b.mid !== null) evYears.push(b.mid);
        }
      }
      const cYears = childBirthYearsByParent.get(p.id);
      if (cYears) {
        for (const cy of cYears) evYears.push(cy);
      }
      if (evYears.length === 0) return { earliest: null, latest: null };
      let earliest = evYears[0];
      let latest = evYears[0];
      for (const y of evYears) {
        if (y < earliest) earliest = y;
        if (y > latest) latest = y;
      }
      return { earliest, latest };
    };

    interface ResolvedInterval {
      personId: string;
      name: string;
      startYear: number;
      endYear: number;
      status: 'verified' | 'assumed_alive' | 'estimated';
      reason?: LivingEstimateReason;
      sex: 'M' | 'F' | 'X' | 'U';
      branchKey: string;
      degree: number | null;
    }

    const resolvePersonInterval = (
      p: Person
    ): { interval: ResolvedInterval | null; excludedEntry: LivingPersonEntry | null } => {
      const d = parsedDatesById.value.get(p.id);
      const bUsable = Boolean(d && isDateUsable(d.birth, onlyExact) && d.birth.year !== null);
      const dUsable = Boolean(d && isDateUsable(d.death, onlyExact) && d.death.year !== null);
      const bYear = bUsable ? d!.birth.year! : null;
      const dYear = dUsable ? d!.death.year! : null;
      const sex = normalizeSex(p.sex);
      const br = branchIdx?.personToBranchMap.get(p.id);
      const branchKey = br ? br.id : '__unassigned__';
      const degree = degreeMap ? (degreeMap.get(p.id) ?? null) : null;
      const name = formatPersonName(p);

      const makeExcluded = (): { interval: null; excludedEntry: LivingPersonEntry } => ({
        interval: null,
        excludedEntry: {
          personId: p.id,
          name,
          startYear: null,
          endYear: null,
          ageAtYear: null,
          status: 'excluded',
          degree,
          sex,
          branchKey,
        },
      });

      // 1. Both usable -> verified
      if (bYear !== null && dYear !== null) {
        if (dYear < bYear || dYear - bYear > 115) return makeExcluded();
        return {
          interval: {
            personId: p.id,
            name,
            startYear: bYear,
            endYear: dYear,
            status: 'verified',
            sex,
            branchKey,
            degree,
          },
          excludedEntry: null,
        };
      }

      // 2. Only birthYear and recent (>= currentYear - 100) and no death date string -> assumed_alive
      const hasDeathRaw = (p.death_date ?? '').trim().length > 0;
      if (bYear !== null && !hasDeathRaw && bYear >= currentYear - 100 && bYear <= currentYear) {
        return {
          interval: {
            personId: p.id,
            name,
            startYear: bYear,
            endYear: currentYear,
            status: 'assumed_alive',
            sex,
            branchKey,
            degree,
          },
          excludedEntry: null,
        };
      }

      // In strict mode, everything else is excluded
      if (countMode === 'strict') {
        return makeExcluded();
      }

      // 3. Estimated mode
      const bBounds = !onlyExact ? extractYearBounds(p.birth_date) : { min: null, max: null, mid: null, kind: 'none' as const };
      const dBounds = !onlyExact ? extractYearBounds(p.death_date) : { min: null, max: null, mid: null, kind: 'none' as const };
      const ev = getEventYears(p);

      // Determine birth anchor (usable or BET mid)
      const birthAnchor = bYear !== null ? bYear : bBounds.kind === 'bet' ? bBounds.mid : null;
      const deathAnchor = dYear !== null ? dYear : dBounds.kind === 'bet' ? dBounds.mid : null;

      // Case A: Both anchors exist (at least one was BET)
      if (birthAnchor !== null && deathAnchor !== null) {
        if (deathAnchor < birthAnchor || deathAnchor - birthAnchor > 115) return makeExcluded();
        let reason: LivingEstimateReason;
        if (bBounds.kind === 'bet' && dBounds.kind === 'bet') {
          reason = {
            kind: 'both_bet',
            bMin: bBounds.min!,
            bMax: bBounds.max!,
            dMin: dBounds.min!,
            dMax: dBounds.max!,
          };
        } else if (dBounds.kind === 'bet') {
          reason = { kind: 'death_bet', min: dBounds.min!, max: dBounds.max! };
        } else {
          reason = { kind: 'birth_bet', min: bBounds.min!, max: bBounds.max! };
        }
        return {
          interval: {
            personId: p.id,
            name,
            startYear: birthAnchor,
            endYear: Math.min(currentYear, deathAnchor),
            status: 'estimated',
            reason,
            sex,
            branchKey,
            degree,
          },
          excludedEntry: null,
        };
      }

      // Case B: Birth anchor exists, death missing or one-sided bound (BEF / AFT)
      if (birthAnchor !== null) {
        const ref = getRefEstAge(birthAnchor);
        let estEnd = birthAnchor + ref.age;
        if (ev.latest !== null) {
          estEnd = Math.max(estEnd, ev.latest);
        }
        let reason: LivingEstimateReason = {
          kind: 'est_death',
          age: ref.age,
          source: ref.source,
        };

        if (dBounds.kind === 'bef' && dBounds.max !== null) {
          estEnd = Math.min(dBounds.max, estEnd);
          reason = { kind: 'death_bef', year: dBounds.max };
        } else if (dBounds.kind === 'aft' && dBounds.min !== null) {
          estEnd = Math.max(dBounds.min, estEnd);
          reason = { kind: 'death_aft', year: dBounds.min };
        }

        const endYear = Math.min(currentYear, Math.round(estEnd));
        if (endYear < birthAnchor || endYear - birthAnchor > 115) return makeExcluded();
        return {
          interval: {
            personId: p.id,
            name,
            startYear: birthAnchor,
            endYear,
            status: 'estimated',
            reason,
            sex,
            branchKey,
            degree,
          },
          excludedEntry: null,
        };
      }

      // Case C: Death anchor exists, birth missing or one-sided bound (BEF / AFT)
      if (deathAnchor !== null) {
        const ref = getRefEstAge(deathAnchor - 68);
        let estStart = deathAnchor - ref.age;
        if (ev.earliest !== null) {
          estStart = Math.min(estStart, ev.earliest - 15);
        }
        let reason: LivingEstimateReason = {
          kind: 'est_birth',
          age: ref.age,
          source: ref.source,
        };

        if (bBounds.kind === 'bef' && bBounds.max !== null) {
          estStart = Math.min(bBounds.max, estStart);
          reason = { kind: 'birth_bef', year: bBounds.max };
        } else if (bBounds.kind === 'aft' && bBounds.min !== null) {
          estStart = Math.max(bBounds.min, estStart);
          reason = { kind: 'birth_aft', year: bBounds.min };
        }

        const startYear = Math.round(estStart);
        if (startYear > deathAnchor || deathAnchor - startYear > 115) return makeExcluded();
        return {
          interval: {
            personId: p.id,
            name,
            startYear,
            endYear: Math.min(currentYear, deathAnchor),
            status: 'estimated',
            reason,
            sex,
            branchKey,
            degree,
          },
          excludedEntry: null,
        };
      }

      // Safety rule: neither birth nor death anchor (or only one-sided bound without second anchor) -> excluded
      return makeExcluded();
    };

    const intervals: ResolvedInterval[] = [];
    const excludedEntries: LivingPersonEntry[] = [];
    let verifiedCount = 0;
    let assumedAliveCount = 0;
    let estimatedCount = 0;

    for (const p of scopedPersons) {
      const res = resolvePersonInterval(p);
      if (res.interval) {
        intervals.push(res.interval);
        if (res.interval.status === 'verified') verifiedCount += 1;
        else if (res.interval.status === 'assumed_alive') assumedAliveCount += 1;
        else estimatedCount += 1;
      } else if (res.excludedEntry) {
        excludedEntries.push(res.excludedEntry);
      }
    }

    // Build series metadata according to stackMode
    const seriesMeta: LivingSeriesMeta[] = [];
    if (stackMode === 'total') {
      seriesMeta.push({ key: 'verified', label: 'verified', color: '#2563eb' });
      if (countMode === 'estimated') {
        seriesMeta.push({ key: 'estimated', label: 'estimated', color: '#93c5fd', dashed: true });
      }
    } else if (stackMode === 'sex') {
      seriesMeta.push(
        { key: 'M', label: 'M', color: '#2563eb' },
        { key: 'F', label: 'F', color: '#ec4899' },
        { key: 'X', label: 'X', color: '#8b5cf6' },
        { key: 'U', label: 'U', color: '#94a3b8' }
      );
    } else if (stackMode === 'age_group') {
      seriesMeta.push(
        { key: 'child', label: 'child', color: '#38bdf8' },
        { key: 'adult', label: 'adult', color: '#2563eb' },
        { key: 'senior', label: 'senior', color: '#1e3a8a' }
      );
    } else if (stackMode === 'branch' && branchIdx) {
      for (const br of branchIdx.branches) {
        seriesMeta.push({
          key: br.id,
          label: br.displayName || br.name || br.progenitorName,
          color: br.color,
        });
      }
      seriesMeta.push({ key: '__unassigned__', label: '__unassigned__', color: '#94a3b8' });
    }

    const emptyGetters = {
      getPersonsAtYear: () => ({ personIds: [] as string[], entries: [] as LivingPersonEntry[] }),
      getStatusBucket: (status: LivingPersonStatus) => {
        if (status === 'excluded') {
          return {
            personIds: excludedEntries.map((e) => e.personId),
            entries: excludedEntries,
          };
        }
        return { personIds: [] as string[], entries: [] as LivingPersonEntry[] };
      },
    };

    if (intervals.length === 0) {
      return {
        stepSize,
        countMode,
        stackMode,
        points: [],
        seriesMeta,
        peak: null,
        minYear: null,
        maxYear: null,
        counts: {
          verified: verifiedCount,
          assumedAlive: assumedAliveCount,
          estimated: estimatedCount,
          excluded: excludedEntries.length,
        },
        hasBranches,
        candidates,
        focus: null,
        ...emptyGetters,
      };
    }

    let minYear = intervals[0].startYear;
    let maxYear = intervals[0].endYear;
    for (const iv of intervals) {
      if (iv.startYear < minYear) minYear = iv.startYear;
      if (iv.endYear > maxYear) maxYear = iv.endYear;
    }

    const span = maxYear - minYear + 1;
    const verifiedDiff = new Int32Array(span + 2);
    const estimatedDiff = new Int32Array(span + 2);
    const segDiffs = new Map<string, Int32Array>();
    for (const sm of seriesMeta) {
      segDiffs.set(sm.key, new Int32Array(span + 2));
    }

    const addRange = (arr: Int32Array | undefined, s: number, e: number) => {
      if (!arr || e < s) return;
      const si = Math.max(0, s - minYear);
      const ei = Math.min(span - 1, e - minYear);
      if (ei < si) return;
      arr[si] += 1;
      arr[ei + 1] -= 1;
    };

    for (const iv of intervals) {
      if (iv.status === 'estimated') {
        addRange(estimatedDiff, iv.startYear, iv.endYear);
      } else {
        addRange(verifiedDiff, iv.startYear, iv.endYear);
      }

      if (stackMode === 'total') {
        addRange(
          segDiffs.get(iv.status === 'estimated' ? 'estimated' : 'verified'),
          iv.startYear,
          iv.endYear
        );
      } else if (stackMode === 'sex') {
        addRange(segDiffs.get(iv.sex), iv.startYear, iv.endYear);
      } else if (stackMode === 'age_group') {
        addRange(segDiffs.get('child'), iv.startYear, Math.min(iv.endYear, iv.startYear + 14));
        if (iv.endYear >= iv.startYear + 15) {
          addRange(
            segDiffs.get('adult'),
            iv.startYear + 15,
            Math.min(iv.endYear, iv.startYear + 64)
          );
        }
        if (iv.endYear >= iv.startYear + 65) {
          addRange(segDiffs.get('senior'), iv.startYear + 65, iv.endYear);
        }
      } else if (stackMode === 'branch') {
        addRange(segDiffs.get(iv.branchKey) ?? segDiffs.get('__unassigned__'), iv.startYear, iv.endYear);
      }
    }

    // Prefix sums in O(Y)
    const verifiedAt = new Int32Array(span);
    const estimatedAt = new Int32Array(span);
    const segAt = new Map<string, Int32Array>();
    for (const sm of seriesMeta) {
      segAt.set(sm.key, new Int32Array(span));
    }

    let vRun = 0;
    let eRun = 0;
    for (let i = 0; i < span; i++) {
      vRun += verifiedDiff[i];
      eRun += estimatedDiff[i];
      verifiedAt[i] = vRun;
      estimatedAt[i] = eRun;
    }

    for (const [k, diffArr] of segDiffs.entries()) {
      const out = segAt.get(k)!;
      let run = 0;
      for (let i = 0; i < span; i++) {
        run += diffArr[i];
        out[i] = run;
      }
    }

    // Sample years according to stepSize
    const sampleYears: number[] = [];
    if (stepSize === 1) {
      for (let y = minYear; y <= maxYear; y++) sampleYears.push(y);
    } else {
      const firstAligned = Math.ceil(minYear / stepSize) * stepSize;
      for (let y = firstAligned; y <= maxYear; y += stepSize) {
        sampleYears.push(y);
      }
      if (sampleYears.length === 0) {
        sampleYears.push(minYear);
      }
    }

    let peak: { year: number; count: number } | null = null;
    const points: LivingPoint[] = sampleYears.map((y) => {
      const idx = y - minYear;
      const v = verifiedAt[idx];
      const e = estimatedAt[idx];
      const total = v + e;
      const segments: Record<string, number> = {};
      for (const sm of seriesMeta) {
        segments[sm.key] = segAt.get(sm.key)![idx];
      }
      if (!peak || total > peak.count) {
        peak = { year: y, count: total };
      }
      return { year: y, total, verified: v, estimated: e, segments };
    });

    // Drop empty optional series (e.g. X/U or unused branches) from legend
    const activeSeriesMeta = seriesMeta.filter((sm) => {
      if (stackMode === 'total') return true;
      const arr = segAt.get(sm.key)!;
      for (let i = 0; i < span; i++) {
        if (arr[i] > 0) return true;
      }
      return false;
    });

    // Focus person summary
    let focus: LivingFocusSummary | null = null;
    if (focusPersonId) {
      const fp = personById.value.get(focusPersonId);
      if (fp) {
        const focusRes = resolvePersonInterval(fp);
        const fBirth = focusRes.interval?.startYear ?? parsedDatesById.value.get(focusPersonId)?.birth.year ?? null;
        const fDeath =
          focusRes.interval?.endYear ??
          parsedDatesById.value.get(focusPersonId)?.death.year ??
          (fBirth !== null && fBirth >= currentYear - 100 ? currentYear : null);

        let duringLifeAvg: number | null = null;
        let duringLifePeak: { year: number; count: number } | null = null;
        const duringLifePersonIds: string[] = [];

        if (fBirth !== null && fDeath !== null && fDeath >= fBirth) {
          const focusIntervalIncluded = intervals.some((iv) => iv.personId === focusPersonId);
          let sum = 0;
          let yearsCounted = 0;
          for (let y = fBirth; y <= fDeath; y++) {
            if (y < minYear || y > maxYear) continue;
            const idx = y - minYear;
            const focusAliveHere = focusIntervalIncluded ? 1 : 0;
            const othersAlive = Math.max(0, verifiedAt[idx] + estimatedAt[idx] - focusAliveHere);
            sum += othersAlive;
            yearsCounted += 1;
            if (!duringLifePeak || othersAlive > duringLifePeak.count) {
              duringLifePeak = { year: y, count: othersAlive };
            }
          }
          if (yearsCounted > 0) {
            duringLifeAvg = sum / yearsCounted;
          }
          for (const iv of intervals) {
            if (iv.personId === focusPersonId) continue;
            if (iv.startYear <= fDeath && iv.endYear >= fBirth) {
              duringLifePersonIds.push(iv.personId);
            }
          }
        }

        focus = {
          personId: focusPersonId,
          name: formatPersonName(fp),
          birthYear: fBirth,
          deathYear: fDeath,
          duringLifeAvg,
          duringLifePeak,
          duringLifePersonIds,
        };
      }
    }

    const toEntry = (iv: ResolvedInterval, refYear: number | null): LivingPersonEntry => ({
      personId: iv.personId,
      name: iv.name,
      startYear: iv.startYear,
      endYear: iv.endYear,
      ageAtYear: refYear !== null ? Math.max(0, refYear - iv.startYear) : null,
      status: iv.status,
      reason: iv.reason,
      degree: iv.degree,
      sex: iv.sex,
      branchKey: iv.branchKey,
    });

    const getPersonsAtYear = (year: number, segmentKey?: string) => {
      const entries: LivingPersonEntry[] = [];
      for (const iv of intervals) {
        if (year < iv.startYear || year > iv.endYear) continue;
        if (segmentKey) {
          if (stackMode === 'total') {
            const k = iv.status === 'estimated' ? 'estimated' : 'verified';
            if (k !== segmentKey) continue;
          } else if (stackMode === 'sex') {
            if (iv.sex !== segmentKey) continue;
          } else if (stackMode === 'age_group') {
            const age = year - iv.startYear;
            const grp = age < 15 ? 'child' : age < 65 ? 'adult' : 'senior';
            if (grp !== segmentKey) continue;
          } else if (stackMode === 'branch') {
            if (iv.branchKey !== segmentKey) continue;
          }
        }
        entries.push(toEntry(iv, year));
      }
      entries.sort((a, b) => (b.ageAtYear ?? -1) - (a.ageAtYear ?? -1) || a.name.localeCompare(b.name));
      return {
        personIds: entries.map((e) => e.personId),
        entries,
      };
    };

    const getStatusBucket = (status: LivingPersonStatus) => {
      if (status === 'excluded') {
        const sorted = [...excludedEntries].sort((a, b) => a.name.localeCompare(b.name));
        return { personIds: sorted.map((e) => e.personId), entries: sorted };
      }
      const entries = intervals
        .filter((iv) => iv.status === status)
        .map((iv) => toEntry(iv, null))
        .sort((a, b) => (a.startYear ?? 9999) - (b.startYear ?? 9999) || a.name.localeCompare(b.name));
      return { personIds: entries.map((e) => e.personId), entries };
    };

    return {
      stepSize,
      countMode,
      stackMode,
      points,
      seriesMeta: activeSeriesMeta,
      peak,
      minYear,
      maxYear,
      counts: {
        verified: verifiedCount,
        assumedAlive: assumedAliveCount,
        estimated: estimatedCount,
        excluded: excludedEntries.length,
      },
      hasBranches,
      candidates,
      focus,
      getPersonsAtYear,
      getStatusBucket,
    };
  });

  function resetFilters() {
    filters.value = {
      probandId: 'all',
      branchId: 'all',
      includeSubBranches: true,
      sex: 'all',
      yearFrom: null,
      yearTo: null,
      onlyExactDates: false,
      familyGrouping: 'couple',
      birthDeathBinSize: 10,
      givenNameSex: 'all',
      implexPersonId: null,
      datePrecisionField: 'birth',
      livingStepSize: 10,
      livingCountMode: 'strict',
      livingStackMode: 'total',
      livingFocusPersonId: null,
      livingMaxDegree: null,
      livingIncludeSpouses: true,
    };
  }

  return {
    filters,
    resolvedBranchIndex,
    resetFilters,
    personById,
    parsedDatesById,
    filteredPersons,
    demographics,
    families,
    namesPlaces,
    qualityStructure,
    livingPopulation,
  };
}
