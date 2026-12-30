import { ref, computed, watch } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import { DEFAULT_CARD_CONFIG, type DesignCardConfig } from '../types/design';
import type { AddPersonPayload } from '../components/modals/AddPersonModal.vue';
import { useLineageBranches } from './useLineageBranches';
import {
  BRANCH_FILTER_UNASSIGNED,
  matchesLineageBranchFilter,
  type ResolvedLineageBranch,
} from '../domain/lineage/branchHierarchy';
import {
  buildDesktopPartnerCodeMap,
  getPrimaryPartnerCodes,
  matchesPersonCodeQuery,
  type PartnerCodeIndex,
} from '../domain/lineage/partnerCodes';

export interface ProbandData {
  henry_code: string;
  generation: number;
}

export interface SpouseConnection {
  id: string;
  date: string | null;
  place: string | null;
  marriage_type?: string | null;
  divorce_date: string | null;
  is_divorced: boolean;
  is_unmarried?: boolean;
  is_separated?: boolean;
  separation_date?: string | null;
  family_id?: string | null;
}

export interface RelationInfo {
  type: 'spouse' | 'parent';
  date?: string | null;
  place?: string | null;
  is_divorced?: boolean;
  divorce_date?: string | null;
  is_unmarried?: boolean;
  is_separated?: boolean;
  separation_date?: string | null;
  partner_id?: string | null;
}

export interface Person {
  id: string;
  given_name: string | null;
  surname: string | null;
  sex: string | null;
  birth_date: string | null;
  birth_place: string | null;
  death_date: string | null;
  death_place: string | null;
  proband_data: Record<string, ProbandData>;
  gedcom_extra: Record<string, any>;
  spouses: SpouseConnection[];
  parent_ids: string[];
  father_id?: string | null;
  mother_id?: string | null;
  children_ids?: string[];
  restriction?: string | null;
  alt_names_summary?: string | null;
  alt_names?: PersonNameDto[];
  events_count?: number;
  primary_pedigree?: string | null;
}

export interface PersonNameDto {
  id: string;
  is_primary: boolean;
  full_value?: string | null;
  name_type?: string | null;
  type_phrase?: string | null;
  given_name?: string | null;
  surname?: string | null;
  prefix?: string | null;
  nickname?: string | null;
  surname_prefix?: string | null;
  suffix?: string | null;
  lang?: string | null;
}

export interface StructuredEventDto {
  id: string;
  owner_id: string;
  owner_type: string;
  tag: string;
  event_kind: 'event' | 'attribute' | 'non_event' | string;
  event_type?: string | null;
  value_text?: string | null;
  date_str?: string | null;
  sort_date?: string | null;
  date_time?: string | null;
  place?: string | null;
  place_lat?: number | null;
  place_lng?: number | null;
  cause?: string | null;
  age?: string | null;
  agency?: string | null;
  restriction?: string | null;
  notes?: string | null;
}

export interface AssociationDto {
  id: string;
  event_id?: string | null;
  event_tag?: string | null;
  target_person_id?: string | null;
  target_person_name?: string | null;
  target_phrase?: string | null;
  role?: string | null;
  role_phrase?: string | null;
  notes?: string | null;
}

export interface ExternalIdDto {
  id: string;
  kind: string;
  value: string;
  type_uri?: string | null;
}

export interface ParentLinkDto {
  family_id: string;
  parent_id: string;
  pedigree: string;
  pedigree_phrase?: string | null;
  status?: string | null;
}

export interface TreeNodeData {
  person: Person;
  active_henry: string;
  active_gen: number;
  children: TreeNodeData[];
  spouse_nodes: TreeNodeData[];
  parent_nodes: TreeNodeData[];
  is_side_branch: boolean;
  side_branch_type: 'spouse' | 'parent' | null;
  relation_info: RelationInfo | null;
}

export interface RelativePerson {
  id: string;
  given_name: string | null;
  surname: string | null;
  henry_code: string | null;
  birth_date: string | null;
  death_date: string | null;
}

export interface SpouseInfo {
  family_id: string;
  partner_id: string | null;
  partner_name: string | null;
  partner_henry: string | null;
  partner_birth: string | null;
  partner_death: string | null;
  marriage_date: string | null;
  marriage_place?: string | null;
  marriage_type?: string | null;
  divorce_date: string | null;
  is_divorced: boolean;
  is_unmarried?: boolean;
  is_separated?: boolean;
  separation_date?: string | null;
  restriction?: string | null;
}

export interface EditableSpouseData {
  family_id: string;
  marriage_date: string;
  marriage_place: string;
  marriage_type: string;
  divorce_date: string;
  is_divorced: boolean;
  is_unmarried: boolean;
  is_separated: boolean;
  separation_date: string;
}

export interface PersonDetails {
  parents: RelativePerson[];
  siblings: RelativePerson[];
  spouses: SpouseInfo[];
  children: RelativePerson[];
  notes: string[];
  gedcom_tags: Record<string, string>;
  names?: PersonNameDto[];
  events?: StructuredEventDto[];
  associations?: AssociationDto[];
  external_ids?: ExternalIdDto[];
  parent_links?: ParentLinkDto[];
  restriction?: string | null;
  note_mime?: string | null;
  note_lang?: string | null;
}

export interface ColumnConfig {
  key: string;
  labelKey: string;
  visible: boolean;
  detailVisible: boolean;
  editable: boolean;
  isDate?: boolean;
  customLabel?: string;
}

export interface RootAncestorConfig {
  person_id: string;
  starting_code: string;
  given_name: string | null;
  surname: string | null;
  name?: string;
  short_code?: string;
  color?: string;
  notes?: string;
}

export interface SpouseResolution {
  partner_id: string;
  resolution: 'merge' | 'keep_separate' | 'target_only' | 'source_only';
  marriage_date?: string | null;
}

export interface PersonMergeFieldsDto {
  given_name?: string | null;
  surname?: string | null;
  sex?: string | null;
  birth_date?: string | null;
  birth_place?: string | null;
  death_date?: string | null;
  death_place?: string | null;
  parent_family_source: 'target' | 'source' | 'none';
  spouse_resolutions: SpouseResolution[];
  selected_event_ids: string[];
  audit_note?: string | null;
}

export interface PersonEventDto {
  id: string;
  owner_id: string;
  tag: string;
  date_str?: string | null;
  place?: string | null;
  description?: string | null;
}

export interface ColumnFilter {
  text: string;
  dateOp: 'before' | 'after' | 'between';
  date1: string;
  date2: string;
  selectedValues: string[];
}

export const KNOWN_GEDCOM_TAGS = new Set([
  'NAME',
  'SEX',
  'BIRT',
  'DEAT',
  'CHR',
  'BURI',
  'OCCU',
  'RELI',
  'TITL',
  'RESI',
  'NOTE',
  'SOUR',
  'CHAN',
  'FAMC',
  'FAMS',
]);

export function isValidGedcomXref(val: string | null | undefined): boolean {
  if (!val) return false;
  const s = val.trim();
  if (!s) return false;
  // GEDCOM XREF: 1-20 Zeichen (Buchstaben, Ziffern, Unterstrich, Bindestrich, Punkt, Doppelpunkt)
  // Optional in @...@ eingefasst (3-22 Zeichen)
  // Erstes Zeichen nach @ bzw. am Anfang: [A-Za-z0-9_] (darf nicht mit # oder Symbolen beginnen)
  const regex = /^(?:@[A-Za-z0-9_][A-Za-z0-9_.:-]{0,19}@|[A-Za-z0-9_][A-Za-z0-9_.:-]{0,19})$/;
  return regex.test(s);
}

export function normalizeGedcomXref(val: string | null | undefined): string {
  if (!val) return '';
  const s = val.trim();
  if (s.startsWith('@') && s.endsWith('@') && s.length >= 3) {
    return s.slice(1, -1);
  }
  return s;
}

export function clonePerson(p: Person): Person {
  return {
    ...p,
    proband_data: p.proband_data ? { ...p.proband_data } : {},
    gedcom_extra: p.gedcom_extra ? { ...p.gedcom_extra } : {},
    spouses: p.spouses ? [...p.spouses] : [],
    parent_ids: p.parent_ids ? [...p.parent_ids] : [],
    children_ids: p.children_ids ? [...p.children_ids] : [],
  };
}

function isPersonModified(a: Person, b: Person): boolean {
  return (
    a.id !== b.id ||
    a.given_name !== b.given_name ||
    a.surname !== b.surname ||
    a.sex !== b.sex ||
    a.birth_date !== b.birth_date ||
    a.birth_place !== b.birth_place ||
    a.death_date !== b.death_date ||
    a.death_place !== b.death_place ||
    (a.father_id || null) !== (b.father_id || null) ||
    (a.mother_id || null) !== (b.mother_id || null) ||
    JSON.stringify(a.gedcom_extra || {}) !== JSON.stringify(b.gedcom_extra || {})
  );
}

function cloneExtraValue<T>(val: T): T {
  if (val && typeof val === 'object') {
    return JSON.parse(JSON.stringify(val));
  }
  return val;
}

function mergePersonFieldsThreeWay(
  baseP: Person,
  localP: Person,
  remoteP: Person,
  drawerFatherId?: string | null,
  drawerMotherId?: string | null
): {
  merged: Person;
  hasConflict: boolean;
  updatedFatherId: string | null;
  updatedMotherId: string | null;
} {
  const merged = clonePerson(remoteP);
  let hasConflict = false;

  const norm = (val: string | null | undefined) =>
    val === undefined || val === null ? '' : String(val);

  const mergeScalar = (
    baseVal: string | null | undefined,
    localVal: string | null | undefined,
    remoteVal: string | null | undefined
  ): string | null => {
    const b = norm(baseVal);
    const l = norm(localVal);
    const r = norm(remoteVal);
    if (l === b) return remoteVal ?? null;
    if (r === b || l === r) return localVal ?? null;
    hasConflict = true;
    return localVal ?? null;
  };

  merged.id = mergeScalar(baseP.id, localP.id, remoteP.id) || localP.id;
  merged.given_name = mergeScalar(baseP.given_name, localP.given_name, remoteP.given_name);
  merged.surname = mergeScalar(baseP.surname, localP.surname, remoteP.surname);
  merged.sex = mergeScalar(baseP.sex, localP.sex, remoteP.sex);
  merged.birth_date = mergeScalar(baseP.birth_date, localP.birth_date, remoteP.birth_date);
  merged.birth_place = mergeScalar(baseP.birth_place, localP.birth_place, remoteP.birth_place);
  merged.death_date = mergeScalar(baseP.death_date, localP.death_date, remoteP.death_date);
  merged.death_place = mergeScalar(baseP.death_place, localP.death_place, remoteP.death_place);

  const effectiveLocalFather =
    drawerFatherId !== undefined && norm(drawerFatherId) !== norm(baseP.father_id)
      ? drawerFatherId || null
      : localP.father_id || null;
  const effectiveLocalMother =
    drawerMotherId !== undefined && norm(drawerMotherId) !== norm(baseP.mother_id)
      ? drawerMotherId || null
      : localP.mother_id || null;

  merged.father_id = mergeScalar(baseP.father_id, effectiveLocalFather, remoteP.father_id);
  merged.mother_id = mergeScalar(baseP.mother_id, effectiveLocalMother, remoteP.mother_id);

  const baseExtra = baseP.gedcom_extra || {};
  const localExtra = localP.gedcom_extra || {};
  const remoteExtra = remoteP.gedcom_extra || {};
  const mergedExtra: Record<string, any> = {};
  const allExtraKeys = new Set([
    ...Object.keys(baseExtra),
    ...Object.keys(localExtra),
    ...Object.keys(remoteExtra),
  ]);

  for (const k of allExtraKeys) {
    if (k === 'CHAN' || k === '_UID') {
      if (Object.prototype.hasOwnProperty.call(remoteExtra, k)) {
        mergedExtra[k] = cloneExtraValue(remoteExtra[k]);
      }
      continue;
    }
    const bHas = Object.prototype.hasOwnProperty.call(baseExtra, k);
    const lHas = Object.prototype.hasOwnProperty.call(localExtra, k);
    const rHas = Object.prototype.hasOwnProperty.call(remoteExtra, k);
    const bStr = bHas ? JSON.stringify(baseExtra[k]) : '__MISSING__';
    const lStr = lHas ? JSON.stringify(localExtra[k]) : '__MISSING__';
    const rStr = rHas ? JSON.stringify(remoteExtra[k]) : '__MISSING__';

    if (lStr === bStr) {
      if (rHas) mergedExtra[k] = cloneExtraValue(remoteExtra[k]);
    } else if (rStr === bStr || lStr === rStr) {
      if (lHas) mergedExtra[k] = cloneExtraValue(localExtra[k]);
    } else {
      hasConflict = true;
      if (lHas) mergedExtra[k] = cloneExtraValue(localExtra[k]);
    }
  }
  merged.gedcom_extra = mergedExtra;

  return {
    merged,
    hasConflict,
    updatedFatherId: merged.father_id || null,
    updatedMotherId: merged.mother_id || null,
  };
}

export function extractYear(val: any): number {
  if (!val) return 0;
  const match = String(val).match(/\d{4}/);
  return match ? parseInt(match[0], 10) : 0;
}

export function formatCurrentGedcomChan(): { DATE: string; TIME: string } {
  const now = new Date();
  const months = ['JAN', 'FEB', 'MAR', 'APR', 'MAY', 'JUN', 'JUL', 'AUG', 'SEP', 'OCT', 'NOV', 'DEC'];
  const day = String(now.getDate()).padStart(2, '0');
  const month = months[now.getMonth()];
  const year = now.getFullYear();
  const hours = String(now.getHours()).padStart(2, '0');
  const minutes = String(now.getMinutes()).padStart(2, '0');
  const seconds = String(now.getSeconds()).padStart(2, '0');
  return {
    DATE: `${day} ${month} ${year}`,
    TIME: `${hours}:${minutes}:${seconds}`,
  };
}

export function readGedcomSub(
  extra: Record<string, any> | undefined,
  tag: string,
  subKey: string
): string | null {
  if (!extra || !extra[tag]) return null;
  const entry = extra[tag];
  if (typeof entry === 'object' && entry !== null) {
    if (
      entry[subKey] !== undefined &&
      entry[subKey] !== null &&
      String(entry[subKey]).trim() !== ''
    ) {
      return String(entry[subKey]);
    }
    if (subKey === '_val') {
      const parts = Object.entries(entry).map(([k, v]) =>
        k === '_val' ? String(v) : `${k}: ${v}`
      );
      return parts.join(', ') || null;
    }
    return null;
  }
  return subKey === '_val' ? String(entry) : null;
}

export function writeGedcomSub(person: Person, tag: string, subKey: string, value: string) {
  if (!person.gedcom_extra || typeof person.gedcom_extra !== 'object') {
    person.gedcom_extra = {};
  }
  if (!person.gedcom_extra[tag] || typeof person.gedcom_extra[tag] !== 'object') {
    person.gedcom_extra[tag] = {};
  }
  const trimmed = value.trim();
  if (trimmed) {
    person.gedcom_extra[tag][subKey] = value;
  } else {
    delete person.gedcom_extra[tag][subKey];
    if (Object.keys(person.gedcom_extra[tag]).length === 0) {
      delete person.gedcom_extra[tag];
    }
  }
}

export function parseBirthSortKey(dateStr: string | null | undefined): [number, number, number] {
  if (!dateStr) return [9999, 99, 99];
  const raw = dateStr.trim().toUpperCase();
  if (!raw) return [9999, 99, 99];

  // Bei Zeiträumen (z. B. "BET 1880 AND 5 JUN 1890") nur das Startdatum auswerten
  const rangeMatch = raw.match(
    /^(?:BET|BETWEEN|ZWISCHEN|ZW\.?|FROM|VON)\s+(.+?)\s+(?:AND|UND|TO|BIS)\s+/
  );
  const s = rangeMatch ? rangeMatch[1].trim() : raw;

  // 1. ISO-Format: YYYY-MM-DD oder YYYY/MM/DD (ohne Dual-Dating wie 1720/21)
  const isoMatch = s.match(/\b(\d{4})[-/](\d{1,2})(?:[-/](\d{1,2}))?\b/);
  if (isoMatch) {
    const year = parseInt(isoMatch[1], 10);
    const month = parseInt(isoMatch[2], 10);
    const day = isoMatch[3] ? parseInt(isoMatch[3], 10) : 99;
    if (month >= 1 && month <= 12 && (day === 99 || (day >= 1 && day <= 31))) {
      return [year, month, day];
    }
  }

  // 2. Deutsches Format: DD.MM.YYYY
  const deMatch = s.match(/\b(\d{1,2})\.(\d{1,2})\.(\d{3,4})\b/);
  if (deMatch) {
    const day = parseInt(deMatch[1], 10);
    const month = parseInt(deMatch[2], 10);
    const year = parseInt(deMatch[3], 10);
    if (month >= 1 && month <= 12 && day >= 1 && day <= 31) {
      return [year, month, day];
    }
  }

  // 3. GEDCOM-Format (z.B. "20 MAY 1950", "ABT 1890", "1720/21")
  const yearMatch = s.match(/\b(\d{4})\b/) || s.match(/\b(\d{3})\b/);
  const year = yearMatch ? parseInt(yearMatch[1], 10) : 9999;

  const monthMap: Record<string, number> = {
    JAN: 1,
    FEB: 2,
    MAR: 3,
    MRZ: 3,
    MÄR: 3,
    MAER: 3,
    APR: 4,
    MAY: 5,
    MAI: 5,
    JUN: 6,
    JUL: 7,
    AUG: 8,
    SEP: 9,
    OCT: 10,
    OKT: 10,
    NOV: 11,
    DEC: 12,
    DEZ: 12,
  };
  let month = 99;
  for (const [mKey, mVal] of Object.entries(monthMap)) {
    if (new RegExp(`\\b${mKey}`, 'i').test(s)) {
      month = mVal;
      break;
    }
  }

  let day = 99;
  const withoutYear = yearMatch
    ? s.replace(/\b\d{4}\/\d{2,4}\b/, ' ').replace(yearMatch[0], ' ')
    : s;
  const withoutYearAndTime = withoutYear.replace(/\b\d{1,2}:\d{2}(?::\d{2})?\b/g, ' ');
  const dayMatch = withoutYearAndTime.match(/\b([0-2]?\d|3[01])\b/);
  if (dayMatch) {
    const d = parseInt(dayMatch[1], 10);
    if (d >= 1 && d <= 31) day = d;
  }

  return [year, month, day];
}

function extractTimeSeconds(val: string | null | undefined): number {
  if (!val) return -1;
  const m = val.match(/\b(\d{1,2}):(\d{2})(?::(\d{2}))?\b/);
  if (!m) return -1;
  const hours = parseInt(m[1], 10);
  const minutes = parseInt(m[2], 10);
  const seconds = m[3] ? parseInt(m[3], 10) : 0;
  if (hours > 23 || minutes > 59 || seconds > 59) return -1;
  return hours * 3600 + minutes * 60 + seconds;
}

/**
 * Compares two GEDCOM/ISO/German date strings chronologically, placing empty/unparseable dates last.
 */
export function compareDateSortKeys(
  a: string | null | undefined,
  b: string | null | undefined
): number {
  const [ya, ma, da] = parseBirthSortKey(a);
  const [yb, mb, db] = parseBirthSortKey(b);
  if (ya !== yb) return ya - yb;
  if (ma !== mb) return ma - mb;
  if (da !== db) return da - db;
  return 0;
}

export function comparePersonsByBirth(a: Person, b: Person): number {
  const cmp = compareDateSortKeys(a.birth_date, b.birth_date);
  return cmp !== 0 ? cmp : a.id.localeCompare(b.id);
}

/**
 * Returns a copy of spouse connections sorted chronologically by wedding date.
 */
export function sortSpousesByDate(spouses: SpouseConnection[] | undefined): SpouseConnection[] {
  if (!spouses || spouses.length <= 1) return spouses ? [...spouses] : [];
  return [...spouses].sort((a, b) => compareDateSortKeys(a.date, b.date));
}

/**
 * Returns a copy of child IDs sorted chronologically by each child's birth date.
 */
export function sortChildIdsByBirth(
  childIds: string[] | undefined,
  getPerson: (id: string) => Person | undefined
): string[] {
  if (!childIds || childIds.length <= 1) return childIds ? [...childIds] : [];
  return [...childIds].sort((a, b) =>
    compareDateSortKeys(getPerson(a)?.birth_date, getPerson(b)?.birth_date)
  );
}

export interface UsePersonsOptions {
  onIdRenamed?: (oldId: string, newId: string) => void;
  onCodesCalculated?: () => void;
  onResetTreeViewState?: () => void;
  onSetProbandTab?: (personId: string | null) => void;
  onEnsureTableView?: () => void;
  locale?: () => string;
}

export function usePersons(
  t: (key: string, named?: Record<string, unknown>) => string,
  options?: UsePersonsOptions
) {
  const trees = ref<string[]>([]);
  const activeTree = ref<string>('');
  const newTreeName = ref<string>('');

  const persons = ref<Person[]>([]);
  const personsMap = computed(() => {
    const m = new Map<string, Person>();
    for (const p of persons.value) {
      m.set(p.id, p);
    }
    return m;
  });
  const rootAncestors = ref<RootAncestorConfig[]>([]);
  const editedPersons = ref<Map<string, Person>>(new Map());
  const baseEditedPersons = ref<Map<string, Person>>(new Map());
  const selectedPerson = ref<Person | null>(null);
  const personDetails = ref<PersonDetails | null>(null);

  const selectedFatherId = ref<string>('');
  const selectedMotherId = ref<string>('');
  const parentEditError = ref<string>('');
  const editedSpouses = ref<Map<string, EditableSpouseData>>(new Map());
  const marriageEditError = ref<string>('');
  const relationActionError = ref<string>('');

  const selectedRootId = ref<string>('');
  const newRootCode = ref<string>('1');
  const newRootName = ref<string>('');
  const rootSearchQuery = ref<string>('');
  const activeProbandTab = ref<string | null>(null);

  const isEditing = ref<boolean>(false);
  const hasExternalEditConflict = ref<boolean>(false);
  const saveErrorAlert = ref<string>('');
  const statusMessage = ref<string>('');
  const isLoading = ref<boolean>(false);

  // Stammbaum löschen (2-Stufen-Sicherheitsabfrage)
  const showDeleteTreeModal = ref<boolean>(false);
  const treeToDelete = ref<string>('');

  // Modal-State für allgemeines Anlegen
  const showAddModal = ref<boolean>(false);
  const addPersonError = ref<string>('');

  // Design-Mode Konfiguration (inkl. Persistenz in localStorage)
  const designConfig = ref({
    horizontalLaneGap: 16,
    autoSubLanes: true,
    enableLineBridges: true,
    bridgeRadius: 8,
    minimizeBridges: true,
    cardConfig: { ...DEFAULT_CARD_CONFIG } as DesignCardConfig,
  });

  try {
    const savedDesignCfg = localStorage.getItem('stammbaum_design_config');
    if (savedDesignCfg) {
      const parsed = JSON.parse(savedDesignCfg);
      designConfig.value = {
        ...designConfig.value,
        ...parsed,
        cardConfig: {
          ...DEFAULT_CARD_CONFIG,
          ...(parsed.cardConfig || {}),
        },
      };
    }
  } catch {}

  watch(
    designConfig,
    newVal => {
      try {
        localStorage.setItem('stammbaum_design_config', JSON.stringify(newVal));
      } catch {}
    },
    { deep: true }
  );

  const columns = ref<ColumnConfig[]>([
    { key: 'henry_code', labelKey: 'col_henry', visible: true, detailVisible: true, editable: false },
    { key: 'generation', labelKey: 'col_gen', visible: true, detailVisible: true, editable: false },
    { key: 'branch', labelKey: 'col_branch', visible: false, detailVisible: false, editable: false },
    { key: 'surname', labelKey: 'col_surname', visible: true, detailVisible: true, editable: true },
    { key: 'given_name', labelKey: 'col_given', visible: true, detailVisible: true, editable: true },
    { key: 'birth_date', labelKey: 'col_birth', visible: true, detailVisible: true, editable: true, isDate: true },
    { key: 'birth_place', labelKey: 'col_birth_place', visible: true, detailVisible: true, editable: true },
    { key: 'death_date', labelKey: 'col_death', visible: true, detailVisible: true, editable: true, isDate: true },
    { key: 'death_place', labelKey: 'col_death_place', visible: true, detailVisible: true, editable: true },
    { key: 'sex', labelKey: 'col_sex', visible: false, detailVisible: true, editable: true },
    { key: 'id', labelKey: 'col_id', visible: true, detailVisible: true, editable: true },
    { key: 'father', labelKey: 'col_father', visible: true, detailVisible: false, editable: true },
    { key: 'mother', labelKey: 'col_mother', visible: true, detailVisible: false, editable: true },
    { key: 'spouses', labelKey: 'col_spouses', visible: true, detailVisible: false, editable: true },
    { key: 'children', labelKey: 'col_children', visible: true, detailVisible: false, editable: true },
    { key: 'chr_date', labelKey: 'col_chr_date', visible: false, detailVisible: true, editable: true, isDate: true },
    { key: 'chr_place', labelKey: 'col_chr_place', visible: false, detailVisible: true, editable: true },
    { key: 'buri_date', labelKey: 'col_buri_date', visible: false, detailVisible: true, editable: true, isDate: true },
    { key: 'buri_place', labelKey: 'col_buri_place', visible: false, detailVisible: true, editable: true },
    { key: 'occu', labelKey: 'col_occu', visible: false, detailVisible: true, editable: true },
    { key: 'reli', labelKey: 'col_reli', visible: false, detailVisible: true, editable: true },
    { key: 'titl', labelKey: 'col_titl', visible: false, detailVisible: true, editable: true },
    { key: 'resi', labelKey: 'col_resi', visible: false, detailVisible: true, editable: true },
    { key: 'note', labelKey: 'col_note', visible: false, detailVisible: true, editable: true },
    { key: 'sour', labelKey: 'col_sour', visible: false, detailVisible: true, editable: true },
    { key: 'alt_names_summary', labelKey: 'col_alt_names', visible: false, detailVisible: false, editable: true },
    { key: 'restriction', labelKey: 'col_restriction', visible: false, detailVisible: false, editable: false },
    { key: 'events_count', labelKey: 'col_events_count', visible: false, detailVisible: false, editable: false },
    { key: 'chan', labelKey: 'col_chan', visible: false, detailVisible: true, editable: false },
  ]);

  // Spalten- & Attributanzeige-Konfiguration (Persistenz in localStorage)
  const COLUMNS_STORAGE_KEY = 'stammbaum_columns_config';
  const savedColumnPrefs = new Map<
    string,
    { visible: boolean; detailVisible: boolean; order: number }
  >();

  try {
    const rawSavedCols = localStorage.getItem(COLUMNS_STORAGE_KEY);
    if (rawSavedCols) {
      const parsed = JSON.parse(rawSavedCols);
      if (Array.isArray(parsed)) {
        parsed.forEach((item: any, idx: number) => {
          if (item && typeof item.key === 'string') {
            savedColumnPrefs.set(item.key, {
              visible: typeof item.visible === 'boolean' ? item.visible : false,
              detailVisible: typeof item.detailVisible === 'boolean' ? item.detailVisible : true,
              order: idx,
            });
          }
        });
      }
    }
  } catch {}

  if (savedColumnPrefs.size > 0) {
    columns.value.forEach(c => {
      const pref = savedColumnPrefs.get(c.key);
      if (pref) {
        c.visible = pref.visible;
        c.detailVisible = pref.detailVisible;
      }
    });
    columns.value.sort((a, b) => {
      const oa = savedColumnPrefs.get(a.key)?.order ?? 9999;
      const ob = savedColumnPrefs.get(b.key)?.order ?? 9999;
      return oa - ob;
    });
  }

  watch(
    columns,
    newCols => {
      try {
        const presentKeys = new Set<string>();
        newCols.forEach((c, idx) => {
          presentKeys.add(c.key);
          savedColumnPrefs.set(c.key, {
            visible: c.visible,
            detailVisible: c.detailVisible,
            order: idx,
          });
        });
        const serialized: { key: string; visible: boolean; detailVisible: boolean }[] = newCols.map(
          c => ({
            key: c.key,
            visible: c.visible,
            detailVisible: c.detailVisible,
          })
        );
        // Bewahre auch dynamische GEDCOM-Attribute, falls aktuell noch kein Baum mit diesen geladen ist
        for (const [k, pref] of savedColumnPrefs.entries()) {
          if (!presentKeys.has(k)) {
            serialized.push({
              key: k,
              visible: pref.visible,
              detailVisible: pref.detailVisible,
            });
          }
        }
        localStorage.setItem(COLUMNS_STORAGE_KEY, JSON.stringify(serialized));
      } catch {}
    },
    { deep: true }
  );

  const sortKey = ref<string>('henry_code');
  const sortAsc = ref<boolean>(true);
  const columnFilters = ref<Record<string, ColumnFilter>>({});
  const tableQuickSearch = ref<string>('');
  const tableBranchFilter = ref<string>('');
  const tableBranchIncludeSubBranches = ref<boolean>(true);
  const tablePersonIdsFilter = ref<{ label: string; ids: string[] } | null>(null);

  function setTablePersonIdsFilter(ids: string[], label: string) {
    tablePersonIdsFilter.value = ids.length > 0 ? { label, ids: [...ids] } : null;
  }

  function clearTablePersonIdsFilter() {
    tablePersonIdsFilter.value = null;
  }

  const resolvedTableBranchIndex = useLineageBranches().useResolvedBranchIndex(() => ({
    rootPersonId: activeProbandTab.value,
    persons: persons.value,
    startCode: getActiveStartCode(),
    locale: options?.locale ? options.locale() : 'de',
  }));

  watch(activeProbandTab, () => {
    tableBranchFilter.value = '';
    tableBranchIncludeSubBranches.value = true;
    if (columnFilters.value.generation) {
      columnFilters.value.generation.selectedValues = [];
    }
  });

  watch(resolvedTableBranchIndex, idx => {
    if (
      tableBranchFilter.value &&
      tableBranchFilter.value !== BRANCH_FILTER_UNASSIGNED &&
      !idx?.branchById.has(tableBranchFilter.value)
    ) {
      tableBranchFilter.value = '';
    }
  });

  function ensureColumnFilters() {
    columns.value.forEach(c => {
      if (!columnFilters.value[c.key]) {
        columnFilters.value[c.key] = {
          text: '',
          dateOp: 'before',
          date1: '',
          date2: '',
          selectedValues: [],
        };
      } else if (!Array.isArray(columnFilters.value[c.key].selectedValues)) {
        columnFilters.value[c.key].selectedValues = [];
      }
    });
  }
  ensureColumnFilters();

  const activeFilterCount = computed(() => {
    let count = tableQuickSearch.value.trim() ? 1 : 0;
    if (activeProbandTab.value && tableBranchFilter.value) count++;
    if (tablePersonIdsFilter.value && tablePersonIdsFilter.value.ids.length > 0) count++;
    for (const col of activeTableColumns.value) {
      const f = columnFilters.value[col.key];
      if (!f) continue;
      if (col.isDate || col.key.includes('date')) {
        if (f.date1.trim() || (f.dateOp === 'between' && f.date2.trim())) count++;
      } else if (col.key === 'generation') {
        if (f.selectedValues.length > 0) count++;
      } else if (f.text.trim()) {
        count++;
      }
    }
    return count;
  });

  function clearAllColumnFilters() {
    tableQuickSearch.value = '';
    tableBranchFilter.value = '';
    tableBranchIncludeSubBranches.value = true;
    tablePersonIdsFilter.value = null;
    columns.value.forEach(c => {
      columnFilters.value[c.key] = {
        text: '',
        dateOp: 'before',
        date1: '',
        date2: '',
        selectedValues: [],
      };
    });
  }

  function getColLabel(col: ColumnConfig): string {
    if (col.labelKey) {
      const tr = t(col.labelKey);
      if (tr && tr !== col.labelKey) {
        return tr;
      }
    }
    return col.customLabel || col.labelKey;
  }

  function syncDynamicColumns(personList: Person[]) {
    const extraKeys = new Set<string>();
    personList.forEach(p => {
      if (p.gedcom_extra && typeof p.gedcom_extra === 'object') {
        Object.keys(p.gedcom_extra).forEach(k => {
          if (!KNOWN_GEDCOM_TAGS.has(k)) {
            extraKeys.add(`ged_${k}`);
          }
        });
      }
    });
    let addedWithSavedOrder = false;
    extraKeys.forEach(colKey => {
      if (!columns.value.some(c => c.key === colKey)) {
        const rawTag = colKey.replace(/^ged_/, '');
        const isSystem =
          rawTag === '_UID' ||
          rawTag === 'UID' ||
          rawTag.toLowerCase() === '_uid' ||
          rawTag.toLowerCase() === 'uid' ||
          rawTag.toUpperCase() === 'CHAN';
        const pref = savedColumnPrefs.get(colKey);
        if (pref) addedWithSavedOrder = true;
        const normalizedTag = rawTag.toLowerCase();
        const tagLabelKey = normalizedTag === 'uid' ? 'ged_tag__uid' : `ged_tag_${normalizedTag}`;
        columns.value.push({
          key: colKey,
          labelKey: tagLabelKey,
          customLabel: `GEDCOM: ${rawTag}`,
          visible: pref ? pref.visible : false,
          detailVisible: pref ? pref.detailVisible : true,
          editable: !isSystem,
        });
      }
    });
    if (addedWithSavedOrder) {
      columns.value.sort((a, b) => {
        const oa = savedColumnPrefs.get(a.key)?.order ?? 9999;
        const ob = savedColumnPrefs.get(b.key)?.order ?? 9999;
        return oa - ob;
      });
    }
    ensureColumnFilters();
  }

  const activeTableColumns = computed(() => {
    return columns.value.filter(
      c =>
        c.visible &&
        ((c.key !== 'henry_code' && c.key !== 'branch') || activeProbandTab.value !== null)
    );
  });

  const activeDetailColumns = computed(() => {
    return columns.value.filter(
      c =>
        c.detailVisible &&
        ((c.key !== 'henry_code' && c.key !== 'branch') || activeProbandTab.value !== null)
    );
  });

  function sortBy(key: string) {
    if (sortKey.value === key) sortAsc.value = !sortAsc.value;
    else {
      sortKey.value = key;
      sortAsc.value = true;
    }
  }

  const activePartnerCodeIndex = computed<PartnerCodeIndex>(() =>
    buildDesktopPartnerCodeMap(persons.value, activeProbandTab.value)
  );

  function getCode(p: Person) {
    return activeProbandTab.value ? p.proband_data[activeProbandTab.value]?.henry_code : null;
  }

  function getPartnerCodes(personId: string): string[] {
    return getPrimaryPartnerCodes(personId, activePartnerCodeIndex.value);
  }

  function getGen(p: Person) {
    return activeProbandTab.value ? p.proband_data[activeProbandTab.value]?.generation : null;
  }

  function getPersonBranch(p: Person): ResolvedLineageBranch | null {
    if (!activeProbandTab.value || !resolvedTableBranchIndex.value) return null;
    return resolvedTableBranchIndex.value.personToBranchMap.get(p.id) ?? null;
  }

  function getPersonAttr(person: Person, key: string): any {
    if (key === 'henry_code') return getCode(person);
    if (key === 'generation') return getGen(person);
    if (key === 'branch') {
      const br = getPersonBranch(person);
      if (!br) return null;
      const title = br.name?.trim() || br.progenitorName || br.henryCode;
      return br.short_code
        ? `${br.short_code} · ${title} [${br.henryCode}]`
        : `${title} [${br.henryCode}]`;
    }
    if (key === 'father') {
      if (!person.father_id) return null;
      const f = personsMap.value.get(person.father_id);
      return f ? `${f.surname || ''}, ${f.given_name || 'N.N.'}` : person.father_id;
    }
    if (key === 'mother') {
      if (!person.mother_id) return null;
      const m = personsMap.value.get(person.mother_id);
      return m ? `${m.surname || ''}, ${m.given_name || 'N.N.'}` : person.mother_id;
    }
    if (key === 'spouses') {
      if (!person.spouses || person.spouses.length === 0) return null;
      return sortSpousesByDate(person.spouses)
        .map(s => {
          const sp = personsMap.value.get(s.id);
          return sp ? `${sp.surname || ''}, ${sp.given_name || 'N.N.'}` : s.id;
        })
        .join('; ');
    }
    if (key === 'children') {
      if (!person.children_ids || person.children_ids.length === 0) return null;
      return sortChildIdsByBirth(person.children_ids, id => personsMap.value.get(id))
        .map(cid => {
          const c = personsMap.value.get(cid);
          return c ? `${c.surname || ''}, ${c.given_name || 'N.N.'}` : cid;
        })
        .join('; ');
    }
    if (key in person) return (person as any)[key];
    const extra = person.gedcom_extra;
    switch (key) {
      case 'chr_date':
        return readGedcomSub(extra, 'CHR', 'DATE');
      case 'chr_place':
        return readGedcomSub(extra, 'CHR', 'PLAC');
      case 'buri_date':
        return readGedcomSub(extra, 'BURI', 'DATE');
      case 'buri_place':
        return readGedcomSub(extra, 'BURI', 'PLAC');
      case 'occu':
        return readGedcomSub(extra, 'OCCU', '_val');
      case 'reli':
        return readGedcomSub(extra, 'RELI', '_val');
      case 'titl':
        return readGedcomSub(extra, 'TITL', '_val');
      case 'resi':
        return readGedcomSub(extra, 'RESI', '_val') || readGedcomSub(extra, 'RESI', 'PLAC');
      case 'note':
        return readGedcomSub(extra, 'NOTE', '_val');
      case 'sour':
        return readGedcomSub(extra, 'SOUR', '_val');
      case 'chan': {
        const d = readGedcomSub(extra, 'CHAN', 'DATE');
        const t = readGedcomSub(extra, 'CHAN', 'TIME');
        if (d && t) return `${d} ${t}`;
        return d || readGedcomSub(extra, 'CHAN', '_val') || null;
      }
      default:
        if (key.toLowerCase() === 'ged_chan') {
          const d = readGedcomSub(extra, 'CHAN', 'DATE');
          const t = readGedcomSub(extra, 'CHAN', 'TIME');
          if (d && t) return `${d} ${t}`;
          return d || readGedcomSub(extra, 'CHAN', '_val') || null;
        }
        if (key.startsWith('ged_')) {
          const rawTag = key.slice(4);
          const direct = readGedcomSub(extra, rawTag, '_val');
          if (direct) return direct;
          const entry = extra?.[rawTag];
          if (entry && typeof entry === 'object') {
            const parts: string[] = [];
            if (entry.TYPE) parts.push(String(entry.TYPE));
            if (entry.DATE) parts.push(String(entry.DATE));
            if (entry.PLAC) parts.push(String(entry.PLAC));
            if (parts.length > 0) return parts.join(' · ');
          }
          return null;
        }
        return null;
    }
  }

  function setPersonAttr(person: Person, key: string, value: string) {
    const valOrNull = value === '' ? null : value;
    switch (key) {
      case 'id':
        person.id = value;
        break;
      case 'father':
        person.father_id = valOrNull;
        if (selectedPerson.value && selectedPerson.value.id === person.id) {
          selectedFatherId.value = value || '';
        }
        break;
      case 'mother':
        person.mother_id = valOrNull;
        if (selectedPerson.value && selectedPerson.value.id === person.id) {
          selectedMotherId.value = value || '';
        }
        break;
      case 'surname':
        person.surname = valOrNull;
        break;
      case 'given_name':
        person.given_name = valOrNull;
        break;
      case 'sex':
        person.sex = valOrNull;
        break;
      case 'birth_date':
        person.birth_date = valOrNull;
        break;
      case 'birth_place':
        person.birth_place = valOrNull;
        break;
      case 'death_date':
        person.death_date = valOrNull;
        break;
      case 'death_place':
        person.death_place = valOrNull;
        break;
      case 'chr_date':
        writeGedcomSub(person, 'CHR', 'DATE', value);
        break;
      case 'chr_place':
        writeGedcomSub(person, 'CHR', 'PLAC', value);
        break;
      case 'buri_date':
        writeGedcomSub(person, 'BURI', 'DATE', value);
        break;
      case 'buri_place':
        writeGedcomSub(person, 'BURI', 'PLAC', value);
        break;
      case 'occu':
        writeGedcomSub(person, 'OCCU', '_val', value);
        break;
      case 'reli':
        writeGedcomSub(person, 'RELI', '_val', value);
        break;
      case 'titl':
        writeGedcomSub(person, 'TITL', '_val', value);
        break;
      case 'resi':
        writeGedcomSub(person, 'RESI', '_val', value);
        break;
      case 'note':
        writeGedcomSub(person, 'NOTE', '_val', value);
        break;
      case 'sour':
        writeGedcomSub(person, 'SOUR', '_val', value);
        break;
      case 'chan':
        return;
      default:
        if (
          key === 'ged__UID' ||
          key === 'ged_UID' ||
          key.toLowerCase() === 'ged__uid' ||
          key.toLowerCase() === 'ged_uid' ||
          key.toLowerCase() === 'ged_chan'
        ) {
          return;
        }
        if (key.startsWith('ged_')) {
          const rawTag = key.slice(4);
          writeGedcomSub(person, rawTag, '_val', value);
        }
        break;
    }
  }

  function getRelCode(relId: string | null) {
    if (!relId || !activeProbandTab.value) return null;
    const p = personsMap.value.get(relId);
    return p ? getCode(p) : null;
  }

  function getActiveStartCode(): string {
    if (!activeProbandTab.value) return '1';
    const r = rootAncestors.value.find(x => x.person_id === activeProbandTab.value);
    return r ? r.starting_code : '1';
  }

  const hasInvalidEditedPerson = computed(() => {
    if (!isEditing.value) return false;
    for (const [origId, editedPerson] of editedPersons.value.entries()) {
      const orig = personsMap.value.get(origId);
      if (!orig) continue;
      const isDifferent =
        editedPerson.id !== orig.id ||
        editedPerson.given_name !== orig.given_name ||
        editedPerson.surname !== orig.surname ||
        editedPerson.sex !== orig.sex ||
        editedPerson.birth_date !== orig.birth_date ||
        editedPerson.birth_place !== orig.birth_place ||
        editedPerson.death_date !== orig.death_date ||
        editedPerson.death_place !== orig.death_place ||
        (editedPerson.father_id || null) !== (orig.father_id || null) ||
        (editedPerson.mother_id || null) !== (orig.mother_id || null) ||
        JSON.stringify(editedPerson.gedcom_extra || {}) !== JSON.stringify(orig.gedcom_extra || {});
      if (isDifferent && !isValidGedcomXref(editedPerson.id)) {
        return true;
      }
    }
    return false;
  });

  const malePersons = computed(() => {
    return persons.value
      .filter(
        p =>
          (p.sex === 'M' || p.sex === 'X' || p.sex === 'U' || !p.sex) &&
          (!selectedPerson.value || p.id !== selectedPerson.value.id)
      )
      .sort((a, b) => (a.sex === 'M' ? 0 : 1) - (b.sex === 'M' ? 0 : 1));
  });

  const femalePersons = computed(() => {
    return persons.value
      .filter(
        p =>
          (p.sex === 'F' || p.sex === 'X' || p.sex === 'U' || !p.sex) &&
          (!selectedPerson.value || p.id !== selectedPerson.value.id)
      )
      .sort((a, b) => (a.sex === 'F' ? 0 : 1) - (b.sex === 'F' ? 0 : 1));
  });

  watch(personDetails, details => {
    parentEditError.value = '';
    if (details && details.parents) {
      const father = details.parents.find(p => {
        const full = persons.value.find(x => x.id === p.id);
        return full?.sex === 'M';
      });
      const mother = details.parents.find(p => {
        const full = persons.value.find(x => x.id === p.id);
        return full?.sex === 'F';
      });
      selectedFatherId.value = father ? father.id : details.parents[0]?.id || '';
      selectedMotherId.value = mother
        ? mother.id
        : details.parents.length > 1
          ? details.parents[1].id
          : '';
    } else {
      selectedFatherId.value = '';
      selectedMotherId.value = '';
    }
  });

  const displayPersons = computed(() => {
    const q = tableQuickSearch.value.trim().toLowerCase();
    const pIndex = activePartnerCodeIndex.value;
    let filtered = persons.value;

    if (activeProbandTab.value) {
      filtered = filtered.filter(p => {
        if (p.proband_data[activeProbandTab.value!]) return true;
        // Include married-in partners when quick search explicitly matches one of their partner codes
        if (q) {
          const pCodes = pIndex.codesByPersonId.get(p.id);
          if (pCodes && pCodes.some(c => c.toLowerCase().includes(q.replace(/[\[\]]/g, '').trim()))) {
            return true;
          }
        }
        return false;
      });
    }

    if (activeProbandTab.value && tableBranchFilter.value && resolvedTableBranchIndex.value) {
      const idx = resolvedTableBranchIndex.value;
      const bId = tableBranchFilter.value;
      const incSub = tableBranchIncludeSubBranches.value;
      filtered = filtered.filter(p => matchesLineageBranchFilter(p.id, idx, bId, incSub));
    }

    if (tablePersonIdsFilter.value && tablePersonIdsFilter.value.ids.length > 0) {
      const idSet = new Set(tablePersonIdsFilter.value.ids);
      filtered = filtered.filter(p => idSet.has(p.id));
    }

    if (q) {
      filtered = filtered.filter(p => {
        return (
          p.id.toLowerCase().includes(q) ||
          (p.surname || '').toLowerCase().includes(q) ||
          (p.given_name || '').toLowerCase().includes(q) ||
          matchesPersonCodeQuery(p, q, activeProbandTab.value, pIndex, true) ||
          (p.birth_date || '').toLowerCase().includes(q) ||
          (p.birth_place || '').toLowerCase().includes(q) ||
          (p.death_date || '').toLowerCase().includes(q) ||
          (p.death_place || '').toLowerCase().includes(q)
        );
      });
    }

    filtered = filtered.filter(p => {
      for (const col of activeTableColumns.value) {
        const filter = columnFilters.value[col.key];
        if (!filter) continue;
        const val = getPersonAttr(p, col.key);
        if (col.isDate || col.key.includes('date')) {
          if (filter.date1) {
            const valYear = extractYear(val);
            const f1 = extractYear(filter.date1);
            if (valYear === 0) return false;
            if (filter.dateOp === 'before' && valYear >= f1) return false;
            if (filter.dateOp === 'after' && valYear <= f1) return false;
            if (filter.dateOp === 'between') {
              const f2 = extractYear(filter.date2);
              if (valYear < f1 || valYear > f2) return false;
            }
          }
        } else if (col.key === 'generation') {
          if (filter.selectedValues && filter.selectedValues.length > 0) {
            const genToken =
              val === null || val === undefined || val === '' ? '__NONE__' : String(val);
            if (!filter.selectedValues.includes(genToken)) return false;
          }
        } else {
          if (
            filter.text &&
            String(val || '')
              .toLowerCase()
              .indexOf(filter.text.toLowerCase()) === -1
          )
            return false;
        }
      }
      return true;
    });

    const effectiveSortKey =
      (sortKey.value === 'henry_code' || sortKey.value === 'branch') && !activeProbandTab.value
        ? 'surname'
        : sortKey.value;
    const sortCol = columns.value.find(c => c.key === effectiveSortKey);
    const isChanSort =
      effectiveSortKey === 'chan' || effectiveSortKey.toLowerCase() === 'ged_chan';
    const isDateSort = Boolean(
      sortCol?.isDate || effectiveSortKey.includes('date') || isChanSort
    );

    if (isDateSort) {
      const mapped = filtered.map((p, idx) => {
        const raw = getPersonAttr(p, effectiveSortKey);
        const rawStr = raw !== null && raw !== undefined ? String(raw) : '';
        const [year, month, day] = parseBirthSortKey(rawStr);
        const time = isChanSort ? extractTimeSeconds(rawStr) : -1;
        return { idx, year, month, day, time, empty: year === 9999 };
      });
      mapped.sort((a, b) => {
        if (a.empty !== b.empty) return a.empty ? 1 : -1;
        if (a.empty && b.empty) return a.idx - b.idx;
        let cmp = a.year - b.year;
        if (cmp === 0) cmp = a.month - b.month;
        if (cmp === 0) cmp = a.day - b.day;
        if (cmp === 0 && isChanSort) cmp = a.time - b.time;
        if (cmp === 0) return a.idx - b.idx;
        return sortAsc.value ? cmp : -cmp;
      });
      return mapped.map(item => filtered[item.idx]);
    }

    const mapped = filtered.map((p, idx) => ({ idx, val: getPersonAttr(p, effectiveSortKey) ?? '' }));
    mapped.sort((a, b) => {
      if (a.val < b.val) return sortAsc.value ? -1 : 1;
      if (a.val > b.val) return sortAsc.value ? 1 : -1;
      return 0;
    });
    return mapped.map(item => filtered[item.idx]);
  });

  const filteredPersons = computed(() => {
    const query = rootSearchQuery.value.toLowerCase().trim();
    if (!query) return persons.value;
    return persons.value.filter(
      p =>
        p.id.toLowerCase().includes(query) ||
        (p.surname || '').toLowerCase().includes(query) ||
        (p.given_name || '').toLowerCase().includes(query) ||
        matchesPersonCodeQuery(p, query, activeProbandTab.value, activePartnerCodeIndex.value, true)
    );
  });

  async function loadTrees() {
    try {
      trees.value = await invoke<string[]>('get_trees');
    } catch (e) {}
  }

  async function loadPersons() {
    try {
      const res = await invoke<Person[]>('get_all_persons');
      persons.value = res;
      syncDynamicColumns(res);
      editedPersons.value = new Map(res.map(p => [p.id, clonePerson(p)]));
      baseEditedPersons.value = new Map(res.map(p => [p.id, clonePerson(p)]));
      if (selectedPerson.value) {
        const updatedSelected = res.find(p => p.id === selectedPerson.value!.id);
        selectedPerson.value = updatedSelected || null;
      }
    } catch (error) {}
  }

  async function loadRootAncestors() {
    try {
      rootAncestors.value = await invoke<RootAncestorConfig[]>('get_root_ancestors');
    } catch (e) {}
  }

  async function addRootAncestor(
    overridePersonId?: string,
    overrideStartingCode?: string,
    overrideName?: string
  ) {
    const pid = (overridePersonId ?? selectedRootId.value).trim();
    const code = (overrideStartingCode ?? newRootCode.value).trim() || '1';
    const branchName = (overrideName ?? newRootName.value).trim();
    if (!pid || !code) return;
    try {
      isLoading.value = true;
      await invoke('add_root_ancestor', {
        personId: pid,
        startingCode: code,
        name: branchName || null,
        shortCode: null,
        color: null,
        notes: null,
      });
      if (!overridePersonId) {
        selectedRootId.value = '';
        newRootCode.value = '1';
        newRootName.value = '';
      }
      await invoke('calculate_henry_codes_from_roots');
      await loadPersons();
      await loadRootAncestors();
      await useLineageBranches().loadLineageBranches();
    } catch (e) {
    } finally {
      isLoading.value = false;
    }
  }

  async function updateRootAncestorMetadata(payload: {
    personId: string;
    name: string;
    shortCode?: string;
    color?: string;
    notes?: string;
  }): Promise<RootAncestorConfig | null> {
    const updated = await invoke<RootAncestorConfig>('update_root_ancestor_metadata', {
      personId: payload.personId,
      name: (payload.name || '').trim(),
      shortCode: (payload.shortCode || '').trim(),
      color: (payload.color || '').trim(),
      notes: (payload.notes || '').trim(),
    });
    const idx = rootAncestors.value.findIndex(r => r.person_id === updated.person_id);
    if (idx >= 0) {
      const next = [...rootAncestors.value];
      next[idx] = updated;
      rootAncestors.value = next;
    } else {
      await loadRootAncestors();
    }
    return updated;
  }

  async function removeRootAncestor(personId: string, deleteBranches = false) {
    try {
      isLoading.value = true;
      await invoke('remove_root_ancestor', { personId, deleteBranches });
      await invoke('calculate_henry_codes_from_roots');
      await loadPersons();
      await loadRootAncestors();
      await useLineageBranches().loadLineageBranches();
    } catch (e) {
    } finally {
      isLoading.value = false;
    }
  }

  async function calculateCodes() {
    try {
      isLoading.value = true;
      statusMessage.value = 'Berechne Henry-Codes...';
      await invoke('calculate_henry_codes_from_roots');
      await loadPersons();
      await loadRootAncestors();
      options?.onCodesCalculated?.();
      statusMessage.value = 'Berechnet.';
    } catch (e) {
    } finally {
      isLoading.value = false;
    }
  }

  async function loadDetails(personId: string) {
    try {
      personDetails.value = await invoke<PersonDetails>('get_person_details', { personId });
      initEditedSpouses(personDetails.value?.spouses);
    } catch (error) {}
  }

  async function syncFromExternalChanges() {
    try {
      if (!isEditing.value) {
        await loadPersons();
        await loadRootAncestors();
        await useLineageBranches().loadLineageBranches();
        if (selectedPerson.value) {
          await loadDetails(selectedPerson.value.id);
        }
        return;
      }

      const prevPersonsMap = new Map(persons.value.map(p => [p.id, p]));
      const [freshPersons, freshRoots] = await Promise.all([
        invoke<Person[]>('get_all_persons'),
        invoke<RootAncestorConfig[]>('get_root_ancestors'),
        useLineageBranches().loadLineageBranches(),
      ]);
      rootAncestors.value = freshRoots;

      const freshMap = new Map(freshPersons.map(p => [p.id, p]));
      let conflictDetected = false;

      for (const [origId, editedPerson] of Array.from(editedPersons.value.entries())) {
        const baseOrig = baseEditedPersons.value.get(origId) || prevPersonsMap.get(origId);
        const freshOrig = freshMap.get(origId);
        const isSelected = selectedPerson.value?.id === origId;

        if (freshOrig) {
          if (baseOrig) {
            const mergeRes = mergePersonFieldsThreeWay(
              baseOrig,
              editedPerson,
              freshOrig,
              isSelected ? selectedFatherId.value || null : undefined,
              isSelected ? selectedMotherId.value || null : undefined
            );
            editedPersons.value.set(origId, mergeRes.merged);
            baseEditedPersons.value.set(origId, clonePerson(freshOrig));
            if (isSelected) {
              selectedFatherId.value = mergeRes.updatedFatherId || '';
              selectedMotherId.value = mergeRes.updatedMotherId || '';
            }
            if (mergeRes.hasConflict) {
              conflictDetected = true;
            }
          } else {
            // Lokal nicht veränderte oder neu gesyncte Zeile aktualisieren
            editedPersons.value.set(origId, clonePerson(freshOrig));
            baseEditedPersons.value.set(origId, clonePerson(freshOrig));
          }
        } else {
          // Person wurde extern gelöscht, zusammengeführt oder umbenannt
          const parentEditedInDrawer =
            isSelected &&
            baseOrig !== undefined &&
            ((selectedFatherId.value || null) !== (baseOrig.father_id || null) ||
              (selectedMotherId.value || null) !== (baseOrig.mother_id || null));
          const isRowDirty = baseOrig
            ? isPersonModified(editedPerson, baseOrig) || parentEditedInDrawer
            : true;
          if (isRowDirty) {
            conflictDetected = true;
          } else {
            editedPersons.value.delete(origId);
            baseEditedPersons.value.delete(origId);
          }
        }
      }

      for (const freshP of freshPersons) {
        if (!editedPersons.value.has(freshP.id)) {
          editedPersons.value.set(freshP.id, clonePerson(freshP));
        }
        if (!baseEditedPersons.value.has(freshP.id)) {
          baseEditedPersons.value.set(freshP.id, clonePerson(freshP));
        }
      }

      editedPersons.value = new Map(editedPersons.value);
      persons.value = freshPersons;
      syncDynamicColumns(freshPersons);

      if (selectedPerson.value) {
        const updatedSel = freshMap.get(selectedPerson.value.id) || null;
        selectedPerson.value = updatedSel;
        if (updatedSel && personDetails.value) {
          const origSpouses = personDetails.value.spouses || [];
          const hasDirtySpouse = origSpouses.some(sp => {
            const cur = editedSpouses.value.get(sp.family_id);
            if (!cur) return false;
            return (
              (cur.marriage_date.trim() || null) !== (sp.marriage_date || null) ||
              (cur.marriage_place.trim() || null) !== (sp.marriage_place || null) ||
              (cur.marriage_type.trim() || null) !== (sp.marriage_type || null) ||
              (cur.divorce_date.trim() || null) !== (sp.divorce_date || null) ||
              Boolean(cur.is_divorced) !== Boolean(sp.is_divorced) ||
              Boolean(cur.is_unmarried) !== Boolean(sp.is_unmarried) ||
              Boolean(cur.is_separated) !== Boolean(sp.is_separated) ||
              (cur.separation_date.trim() || null) !== (sp.separation_date || null)
            );
          });
          if (!hasDirtySpouse) {
            await loadDetails(updatedSel.id);
          } else {
            try {
              const latestDetails = await invoke<PersonDetails>('get_person_details', {
                personId: updatedSel.id,
              });
              if (JSON.stringify(latestDetails.spouses || []) !== JSON.stringify(origSpouses)) {
                conflictDetected = true;
              }
            } catch {}
          }
        } else if (!updatedSel) {
          personDetails.value = null;
        }
      }

      if (conflictDetected) {
        hasExternalEditConflict.value = true;
      }
    } catch (e) {
      console.error('Fehler beim Hintergrund-Abgleich (Personen):', e);
    }
  }

  const selectedImportFilePath = ref<string>('');
  const isImportModalVisible = ref<boolean>(false);

  async function handleImport() {
    try {
      const selected = await open({
        multiple: false,
        filters: [{ name: 'GEDCOM / GEDZIP (*.ged, *.gedcom, *.gdz)', extensions: ['ged', 'gedcom', 'gdz'] }],
      });
      if (selected && typeof selected === 'string') {
        selectedImportFilePath.value = selected;
        isImportModalVisible.value = true;
      }
    } catch (error) {
      statusMessage.value = `Importfehler: ${error}`;
    }
  }

  async function onImportModalCompleted(newActiveTree?: string) {
    isLoading.value = true;
    try {
      await loadTrees();
      if (newActiveTree) {
        activeTree.value = newActiveTree;
      } else if (!activeTree.value || !trees.value.includes(activeTree.value)) {
        try {
          const backendActive = await invoke<string>('get_active_tree');
          if (backendActive && trees.value.includes(backendActive)) {
            activeTree.value = backendActive;
          }
        } catch {}
      }
      await loadPersons();
      await loadRootAncestors();
      statusMessage.value = 'Import erfolgreich abgeschlossen.';
    } catch (err) {
      statusMessage.value = `Fehler beim Aktualisieren: ${err}`;
    } finally {
      isLoading.value = false;
    }
  }

  function initEditedSpouses(spList?: SpouseInfo[]) {
    editedSpouses.value.clear();
    marriageEditError.value = '';
    const target = spList || personDetails.value?.spouses;
    if (target) {
      target.forEach(sp => {
        editedSpouses.value.set(sp.family_id, {
          family_id: sp.family_id,
          marriage_date: sp.marriage_date || '',
          marriage_place: sp.marriage_place || '',
          marriage_type: sp.marriage_type || '',
          divorce_date: sp.divorce_date || '',
          is_divorced: Boolean(sp.is_divorced || sp.divorce_date),
          is_unmarried: Boolean(sp.is_unmarried),
          is_separated: Boolean(sp.is_separated || sp.separation_date),
          separation_date: sp.separation_date || '',
        });
      });
    }
  }

  function setSpouseAttr(
    familyId: string,
    field:
      | 'marriage_date'
      | 'marriage_place'
      | 'marriage_type'
      | 'divorce_date'
      | 'is_divorced'
      | 'is_unmarried'
      | 'is_separated'
      | 'separation_date',
    val: any
  ) {
    let item = editedSpouses.value.get(familyId);
    if (!item) {
      const orig = personDetails.value?.spouses.find(s => s.family_id === familyId);
      item = {
        family_id: familyId,
        marriage_date: orig?.marriage_date || '',
        marriage_place: orig?.marriage_place || '',
        marriage_type: orig?.marriage_type || '',
        divorce_date: orig?.divorce_date || '',
        is_divorced: Boolean(orig?.is_divorced || orig?.divorce_date),
        is_unmarried: Boolean(orig?.is_unmarried),
        is_separated: Boolean(orig?.is_separated || orig?.separation_date),
        separation_date: orig?.separation_date || '',
      };
      editedSpouses.value.set(familyId, item);
    }
    if (field === 'marriage_date') {
      item.marriage_date = String(val ?? '');
    } else if (field === 'marriage_place') {
      item.marriage_place = String(val ?? '');
    } else if (field === 'marriage_type') {
      item.marriage_type = String(val ?? '');
    } else if (field === 'divorce_date') {
      item.divorce_date = String(val ?? '');
      if (item.divorce_date.trim()) {
        item.is_divorced = true;
      }
    } else if (field === 'is_divorced') {
      item.is_divorced = Boolean(val);
    } else if (field === 'is_unmarried') {
      item.is_unmarried = Boolean(val);
    } else if (field === 'is_separated') {
      item.is_separated = Boolean(val);
    } else if (field === 'separation_date') {
      item.separation_date = String(val ?? '');
      if (item.separation_date.trim()) {
        item.is_separated = true;
      }
    }
  }

  async function saveMarriageDetails(familyId: string) {
    marriageEditError.value = '';
    const spData = editedSpouses.value.get(familyId);
    if (!spData) return;
    try {
      isLoading.value = true;
      await invoke('update_family_marriage', {
        familyId,
        marriageDate: spData.is_unmarried ? null : spData.marriage_date.trim() || null,
        marriagePlace: spData.is_unmarried ? null : spData.marriage_place.trim() || null,
        marriageType: spData.is_unmarried ? null : spData.marriage_type.trim() || null,
        divorceDate: spData.is_unmarried ? null : spData.divorce_date.trim() || null,
        isDivorced: spData.is_unmarried ? false : spData.is_divorced,
        isUnmarried: spData.is_unmarried,
        isSeparated: spData.is_unmarried ? spData.is_separated : false,
        separationDate: spData.is_unmarried ? spData.separation_date.trim() || null : null,
      });
      statusMessage.value = t('marriage_saved');
      if (selectedPerson.value) {
        await loadPersons();
        await loadDetails(selectedPerson.value.id);
      }
    } catch (err: any) {
      marriageEditError.value = String(err);
      statusMessage.value = `Fehler: ${err}`;
    } finally {
      isLoading.value = false;
    }
  }

  async function upsertPersonName(personId: string, name: PersonNameDto) {
    if (!personId) return;
    try {
      isLoading.value = true;
      await invoke('upsert_person_name', { personId, name });
      await loadPersons();
      if (selectedPerson.value) {
        await loadDetails(selectedPerson.value.id);
      }
    } catch (err: any) {
      statusMessage.value = `Fehler: ${err}`;
    } finally {
      isLoading.value = false;
    }
  }

  async function deletePersonName(nameId: string) {
    if (!nameId) return;
    try {
      isLoading.value = true;
      await invoke('delete_person_name', { nameId });
      await loadPersons();
      if (selectedPerson.value) {
        await loadDetails(selectedPerson.value.id);
      }
    } catch (err: any) {
      statusMessage.value = `Fehler: ${err}`;
    } finally {
      isLoading.value = false;
    }
  }

  async function linkSpouses(partnerId: string, personId?: string, isUnmarried?: boolean) {
    const targetId = personId || selectedPerson.value?.id;
    if (!targetId || !partnerId) return;
    relationActionError.value = '';
    try {
      isLoading.value = true;
      await invoke('link_spouses', {
        personId: targetId,
        partnerId,
        isUnmarried: Boolean(isUnmarried),
      });
      statusMessage.value = t('spouses_linked');
      await loadPersons();
      if (selectedPerson.value) {
        await loadDetails(selectedPerson.value.id);
      }
    } catch (err: any) {
      relationActionError.value = String(err);
      statusMessage.value = `Fehler: ${err}`;
    } finally {
      isLoading.value = false;
    }
  }

  async function unlinkFamily(familyId: string, _personId?: string) {
    if (!familyId) return;
    relationActionError.value = '';
    try {
      isLoading.value = true;
      await invoke('unlink_family', { familyId });
      statusMessage.value = t('family_unlinked');
      await loadPersons();
      if (selectedPerson.value) {
        await loadDetails(selectedPerson.value.id);
      }
    } catch (err: any) {
      relationActionError.value = String(err);
      statusMessage.value = `Fehler: ${err}`;
    } finally {
      isLoading.value = false;
    }
  }

  async function addChildLink(childId: string, parentId?: string) {
    const targetId = parentId || selectedPerson.value?.id;
    if (!targetId || !childId) return;
    relationActionError.value = '';
    try {
      isLoading.value = true;
      await invoke('add_child_link', {
        parentId: targetId,
        childId,
      });
      statusMessage.value = t('child_linked');
      await loadPersons();
      if (selectedPerson.value) {
        await loadDetails(selectedPerson.value.id);
      }
    } catch (err: any) {
      relationActionError.value = String(err);
      statusMessage.value = `Fehler: ${err}`;
    } finally {
      isLoading.value = false;
    }
  }

  async function removeChildLink(childId: string, parentId?: string) {
    const targetId = parentId || selectedPerson.value?.id;
    if (!targetId || !childId) return;
    relationActionError.value = '';
    try {
      isLoading.value = true;
      await invoke('remove_child_link', {
        parentId: targetId,
        childId,
      });
      statusMessage.value = t('child_unlinked');
      await loadPersons();
      if (selectedPerson.value) {
        await loadDetails(selectedPerson.value.id);
      }
    } catch (err: any) {
      relationActionError.value = String(err);
      statusMessage.value = `Fehler: ${err}`;
    } finally {
      isLoading.value = false;
    }
  }

  function toggleEditMode() {
    hasExternalEditConflict.value = false;
    if (isEditing.value) {
      saveErrorAlert.value = '';
      editedPersons.value = new Map(persons.value.map(p => [p.id, clonePerson(p)]));
    }
    baseEditedPersons.value = new Map(persons.value.map(p => [p.id, clonePerson(p)]));
    isEditing.value = !isEditing.value;
    parentEditError.value = '';
    marriageEditError.value = '';
    relationActionError.value = '';
    saveErrorAlert.value = '';
    initEditedSpouses();
  }

  async function saveChanges() {
    saveErrorAlert.value = '';

    // 1. Sammle alle geänderten Personen
    const updates: { original_id: string; person: Person }[] = [];
    for (const [origId, editedPerson] of editedPersons.value.entries()) {
      const origPerson = personsMap.value.get(origId);
      if (!origPerson) continue;

      const isDifferent =
        editedPerson.id !== origPerson.id ||
        editedPerson.given_name !== origPerson.given_name ||
        editedPerson.surname !== origPerson.surname ||
        editedPerson.sex !== origPerson.sex ||
        editedPerson.birth_date !== origPerson.birth_date ||
        editedPerson.birth_place !== origPerson.birth_place ||
        editedPerson.death_date !== origPerson.death_date ||
        editedPerson.death_place !== origPerson.death_place ||
        JSON.stringify(editedPerson.gedcom_extra || {}) !==
          JSON.stringify(origPerson.gedcom_extra || {});

      if (isDifferent) {
        const cloned = clonePerson(editedPerson);
        const chan = formatCurrentGedcomChan();
        if (!cloned.gedcom_extra || typeof cloned.gedcom_extra !== 'object') {
          cloned.gedcom_extra = {};
        }
        cloned.gedcom_extra.CHAN = { DATE: chan.DATE, TIME: chan.TIME };
        updates.push({ original_id: origId, person: cloned });
      }
    }

    // 1b. Modifizierte Eheeinträge speichern
    let marriageUpdated = false;
    if (personDetails.value && personDetails.value.spouses) {
      for (const origSp of personDetails.value.spouses) {
        const curSp = editedSpouses.value.get(origSp.family_id);
        if (curSp) {
          const mChanged = (curSp.marriage_date.trim() || null) !== (origSp.marriage_date || null);
          const mpChanged = (curSp.marriage_place.trim() || null) !== (origSp.marriage_place || null);
          const mtChanged = (curSp.marriage_type.trim() || null) !== (origSp.marriage_type || null);
          const dChanged = (curSp.divorce_date.trim() || null) !== (origSp.divorce_date || null);
          const divChanged = Boolean(curSp.is_divorced) !== Boolean(origSp.is_divorced);
          const unmChanged = Boolean(curSp.is_unmarried) !== Boolean(origSp.is_unmarried);
          const sepChanged = Boolean(curSp.is_separated) !== Boolean(origSp.is_separated);
          const sepDateChanged = (curSp.separation_date.trim() || null) !== (origSp.separation_date || null);
          if (mChanged || mpChanged || mtChanged || dChanged || divChanged || unmChanged || sepChanged || sepDateChanged) {
            await invoke('update_family_marriage', {
              familyId: origSp.family_id,
              marriageDate: curSp.is_unmarried ? null : curSp.marriage_date.trim() || null,
              marriagePlace: curSp.is_unmarried ? null : curSp.marriage_place.trim() || null,
              marriageType: curSp.is_unmarried ? null : curSp.marriage_type.trim() || null,
              divorceDate: curSp.is_unmarried ? null : curSp.divorce_date.trim() || null,
              isDivorced: curSp.is_unmarried ? false : curSp.is_divorced,
              isUnmarried: curSp.is_unmarried,
              isSeparated: curSp.is_unmarried ? curSp.is_separated : false,
              separationDate: curSp.is_unmarried ? curSp.separation_date.trim() || null : null,
            });
            marriageUpdated = true;
          }
        }
      }
    }

    // 1c. Modifizierte Elternzuweisungen speichern (inkl. synchronisierter Auswahl aus Detail-Drawer)
    if (selectedPerson.value) {
      const edSel = editedPersons.value.get(selectedPerson.value.id);
      if (edSel) {
        edSel.father_id = selectedFatherId.value || null;
        edSel.mother_id = selectedMotherId.value || null;
      }
    }
    let parentsUpdated = false;
    for (const [origId, editedPerson] of editedPersons.value.entries()) {
      const origPerson = personsMap.value.get(origId);
      if (!origPerson) continue;
      const fChanged = (editedPerson.father_id || null) !== (origPerson.father_id || null);
      const mChanged = (editedPerson.mother_id || null) !== (origPerson.mother_id || null);
      if (fChanged || mChanged) {
        try {
          await invoke('update_person_parents', {
            personId: origId,
            fatherId: editedPerson.father_id || null,
            motherId: editedPerson.mother_id || null,
          });
          parentsUpdated = true;
        } catch (err: any) {
          saveErrorAlert.value = `Fehler bei Eltern von ${editedPerson.given_name || origId}: ${err}`;
          return;
        }
      }
    }

    if (updates.length === 0) {
      isEditing.value = false;
      hasExternalEditConflict.value = false;
      statusMessage.value = t('changes_saved');
      if (parentsUpdated && rootAncestors.value.length > 0) {
        await invoke('calculate_henry_codes_from_roots');
      }
      if ((marriageUpdated || parentsUpdated) && selectedPerson.value) {
        await loadPersons();
        await loadRootAncestors();
        await loadDetails(selectedPerson.value.id);
      } else if (marriageUpdated || parentsUpdated) {
        await loadPersons();
        await loadRootAncestors();
      }
      return;
    }

    // 2. Gesamtheitliche Konsistenzprüfung vor dem Speichern
    for (const u of updates) {
      const trimmedId = (u.person.id || '').trim();
      const name = `${u.person.given_name || 'N.N.'} ${u.person.surname || ''}`.trim();
      if (!trimmedId) {
        const msg = t('id_required_for', { name });
        saveErrorAlert.value = msg;
        statusMessage.value = msg;
        return;
      }
      if (!isValidGedcomXref(trimmedId)) {
        const msg = t('xref_format_error', { id: trimmedId });
        saveErrorAlert.value = msg;
        statusMessage.value = msg;
        return;
      }
    }

    // IDs normalisieren (z.B. @I123@ -> I123)
    for (const u of updates) {
      u.person.id = normalizeGedcomXref(u.person.id);
    }

    // Duplikate innerhalb der geänderten Liste prüfen
    const targetIdMap = new Map<string, string>();
    for (const u of updates) {
      const newId = u.person.id;
      const name = `${u.person.given_name || 'N.N.'} ${u.person.surname || ''}`.trim();
      if (targetIdMap.has(newId)) {
        const first = targetIdMap.get(newId)!;
        const msg = t('id_duplicate_in_batch', { id: newId, nameA: first, nameB: name });
        saveErrorAlert.value = msg;
        statusMessage.value = msg;
        return;
      }
      targetIdMap.set(newId, name);
    }

    // Kollisionsprüfung gegen bestehende, unberührte Datensätze im Stammbaum
    const batchOrigIds = new Set(updates.map(u => u.original_id));
    for (const u of updates) {
      const newId = u.person.id;
      if (newId !== u.original_id) {
        if (!batchOrigIds.has(newId)) {
          const existing = personsMap.value.get(newId);
          if (existing) {
            const existingName =
              `${existing.given_name || 'N.N.'} ${existing.surname || ''}`.trim();
            const msg = t('id_already_used', { id: newId, name: existingName });
            saveErrorAlert.value = msg;
            statusMessage.value = msg;
            return;
          }
        }
      }
    }

    // 3. Atomares Speichern über Backend
    try {
      isLoading.value = true;
      await invoke('update_persons_batch', { updates });

      for (const u of updates) {
        const newId = u.person.id;
        if (newId !== u.original_id) {
          if (selectedPerson.value && selectedPerson.value.id === u.original_id) {
            selectedPerson.value.id = newId;
          }
          if (activeProbandTab.value === u.original_id) {
            activeProbandTab.value = newId;
          }
          options?.onIdRenamed?.(u.original_id, newId);
        }
      }

      statusMessage.value = t('changes_saved');
      isEditing.value = false;
      hasExternalEditConflict.value = false;
      saveErrorAlert.value = '';
      await loadPersons();
      await loadRootAncestors();
      if (selectedPerson.value) {
        await loadDetails(selectedPerson.value.id);
      }
    } catch (error: any) {
      saveErrorAlert.value = String(error);
      statusMessage.value = `Fehler beim Speichern: ${error}`;
    } finally {
      isLoading.value = false;
    }
  }

  async function savePersonParents() {
    if (!selectedPerson.value) return;
    parentEditError.value = '';
    try {
      isLoading.value = true;
      await invoke('update_person_parents', {
        personId: selectedPerson.value.id,
        fatherId: selectedFatherId.value || null,
        motherId: selectedMotherId.value || null,
      });
      statusMessage.value = t('parents_saved');
      await loadPersons();
      await loadDetails(selectedPerson.value.id);
    } catch (err: any) {
      parentEditError.value = String(err);
      statusMessage.value = `Fehler: ${err}`;
    } finally {
      isLoading.value = false;
    }
  }

  function calculateNextIdFromPersons(): string {
    let maxNum: number | null = null;
    let bestPrefix = 'I';
    persons.value.forEach(p => {
      const trimmed = (p.id || '').trim().replace(/^@+|@+$/g, '');
      const match = trimmed.match(/^([^0-9]*)(\d+)$/);
      if (match) {
        const prefix = match[1];
        const num = parseInt(match[2], 10);
        if (!isNaN(num)) {
          if (maxNum === null || num > maxNum) {
            maxNum = num;
            bestPrefix = prefix;
          }
        }
      }
    });
    if (maxNum !== null) {
      return `${bestPrefix}${maxNum + 1}`;
    }
    return 'I1';
  }

  function moveColumn(index: number, direction: 'up' | 'down') {
    const targetIndex = direction === 'up' ? index - 1 : index + 1;
    if (targetIndex >= 0 && targetIndex < columns.value.length) {
      const temp = columns.value[index];
      columns.value[index] = columns.value[targetIndex];
      columns.value[targetIndex] = temp;
    }
  }

  function reorderColumn(fromIndex: number, toIndex: number) {
    if (
      fromIndex === toIndex ||
      fromIndex < 0 ||
      fromIndex >= columns.value.length ||
      toIndex < 0 ||
      toIndex >= columns.value.length
    ) {
      return;
    }
    const [moved] = columns.value.splice(fromIndex, 1);
    columns.value.splice(toIndex, 0, moved);
  }

  function reorderColumnByKey(
    sourceKey: string,
    targetKey: string,
    position: 'before' | 'after'
  ) {
    if (sourceKey === targetKey) return;
    const fromIdx = columns.value.findIndex(c => c.key === sourceKey);
    if (fromIdx === -1 || !columns.value.some(c => c.key === targetKey)) return;

    const [moved] = columns.value.splice(fromIdx, 1);
    const targetIdx = columns.value.findIndex(c => c.key === targetKey);
    if (targetIdx === -1) {
      columns.value.splice(fromIdx, 0, moved);
      return;
    }
    const insertIdx = position === 'before' ? targetIdx : targetIdx + 1;
    columns.value.splice(insertIdx, 0, moved);
  }

  function resetPersonViewState() {
    selectedPerson.value = null;
    personDetails.value = null;
    isEditing.value = false;
    hasExternalEditConflict.value = false;
    parentEditError.value = '';
    rootSearchQuery.value = '';
    selectedRootId.value = '';
    selectedFatherId.value = '';
    selectedMotherId.value = '';
    activeProbandTab.value = null;
    tableQuickSearch.value = '';
    tablePersonIdsFilter.value = null;
    columns.value.forEach(c => {
      columnFilters.value[c.key] = {
        text: '',
        dateOp: 'before',
        date1: '',
        date2: '',
        selectedValues: [],
      };
    });
    options?.onResetTreeViewState?.();
  }

  async function handleTreeSwitch() {
    try {
      resetPersonViewState();
      if (!activeTree.value) {
        persons.value = [];
        editedPersons.value = new Map();
        baseEditedPersons.value = new Map();
        rootAncestors.value = [];
        useLineageBranches().clearLineageBranches();
        options?.onEnsureTableView?.();
        return;
      }
      await invoke('switch_tree', { treeName: activeTree.value });
      await loadRootAncestors();
      if (rootAncestors.value.length > 0) {
        await invoke('calculate_henry_codes_from_roots');
      }
      await loadPersons();
      await useLineageBranches().loadLineageBranches();
      if (rootAncestors.value.length > 0) {
        options?.onSetProbandTab?.(rootAncestors.value[0].person_id);
      } else {
        options?.onSetProbandTab?.(null);
        options?.onEnsureTableView?.();
      }
    } catch (error) {
      statusMessage.value = `Fehler beim Wechseln: ${error}`;
    }
  }

  async function createNewTree() {
    const name = newTreeName.value.trim();
    if (!name) return;
    try {
      activeTree.value = name;
      newTreeName.value = '';
      await handleTreeSwitch();
      await loadTrees();
      statusMessage.value = `Stammbaum '${name}' erstellt.`;
    } catch (error) {
      statusMessage.value = `Fehler beim Erstellen: ${error}`;
    }
  }

  function startDeleteTree() {
    if (!activeTree.value) return;
    treeToDelete.value = activeTree.value;
    showDeleteTreeModal.value = true;
  }

  function cancelDeleteTree() {
    showDeleteTreeModal.value = false;
  }

  async function confirmDeleteTree() {
    const deletedName = treeToDelete.value;
    try {
      isLoading.value = true;
      const remaining = await invoke<string[]>('delete_tree', { treeName: deletedName });
      showDeleteTreeModal.value = false;
      trees.value = remaining;
      if (remaining.length > 0) {
        activeTree.value = remaining[0];
        await handleTreeSwitch();
      } else {
        activeTree.value = '';
        resetPersonViewState();
        persons.value = [];
        editedPersons.value = new Map();
        baseEditedPersons.value = new Map();
        rootAncestors.value = [];
        options?.onEnsureTableView?.();
      }
      statusMessage.value = `Stammbaum '${deletedName}' wurde entfernt.`;
    } catch (err) {
      showDeleteTreeModal.value = false;
      statusMessage.value = `Fehler beim Löschen: ${err}`;
    } finally {
      isLoading.value = false;
    }
  }

  function openAddModal() {
    addPersonError.value = '';
    showAddModal.value = true;
  }

  async function handleAddPerson(payload: AddPersonPayload) {
    addPersonError.value = '';
    try {
      isLoading.value = true;
      if (!activeTree.value) {
        activeTree.value = 'stammbaum';
        await invoke('switch_tree', { treeName: 'stammbaum' });
        await loadTrees();
      }
      const newPersonId = await invoke<string>('add_person', {
        targetPersonId: payload.targetPersonId,
        relationType: payload.relationType,
        givenName: payload.givenName,
        surname: payload.surname,
        sex: payload.sex,
        birthDate: payload.birthDate,
        birthPlace: payload.birthPlace,
        deathDate: payload.deathDate,
        deathPlace: payload.deathPlace,
        customId: payload.customId,
        isAutoId: Boolean(payload.isAutoId),
        isUnmarried: Boolean(payload.isUnmarried || payload.relationType === 'unmarried_partner'),
      });

      // Zusätzliche Tabellenfelder (z. B. Religion, Beruf, Wohnort, Taufe, Bestattung, Notiz, Quelle etc.) speichern
      if (payload.extraAttributes && Object.keys(payload.extraAttributes).length > 0) {
        const dummyPerson: Person = {
          id: newPersonId,
          given_name: payload.givenName || null,
          surname: payload.surname || null,
          sex: payload.sex || null,
          birth_date: payload.birthDate || null,
          birth_place: payload.birthPlace || null,
          death_date: payload.deathDate || null,
          death_place: payload.deathPlace || null,
          proband_data: {},
          gedcom_extra: {},
          spouses: [],
          parent_ids: [],
        };

        for (const [key, val] of Object.entries(payload.extraAttributes)) {
          if (val !== undefined && val !== null && String(val).trim() !== '') {
            setPersonAttr(dummyPerson, key, String(val).trim());
          }
        }

        await invoke('update_persons_batch', {
          updates: [
            {
              original_id: newPersonId,
              person: dummyPerson,
            },
          ],
        });
      }

      showAddModal.value = false;
      await loadPersons();
      await loadRootAncestors();
      if (payload.targetPersonId) await loadDetails(payload.targetPersonId);
    } catch (error: any) {
      addPersonError.value = String(error);
    } finally {
      isLoading.value = false;
    }
  }

  async function deletePerson(personId: string) {
    isLoading.value = true;
    try {
      await invoke('delete_person', { personId });
      if (selectedPerson.value?.id === personId) {
        selectedPerson.value = null;
        personDetails.value = null;
      }
      await loadPersons();
      await loadRootAncestors();
    } finally {
      isLoading.value = false;
    }
  }

  async function deletePersonsBatch(personIds: string[]) {
    if (personIds.length === 0) return;
    isLoading.value = true;
    try {
      await invoke('delete_persons_batch', { personIds });
      if (selectedPerson.value && personIds.includes(selectedPerson.value.id)) {
        selectedPerson.value = null;
        personDetails.value = null;
      }
      await loadPersons();
      await loadRootAncestors();
    } finally {
      isLoading.value = false;
    }
  }

  async function mergePersons(targetId: string, sourceId: string, fields: PersonMergeFieldsDto) {
    isLoading.value = true;
    try {
      await invoke('merge_persons', {
        targetId,
        sourceId,
        fields,
      });
      await loadPersons();
      await loadRootAncestors();
      const updated = persons.value.find(p => p.id === targetId);
      if (updated) {
        selectedPerson.value = updated;
        await loadDetails(targetId);
      }
    } finally {
      isLoading.value = false;
    }
  }

  async function getPersonEvents(personId: string): Promise<PersonEventDto[]> {
    try {
      return await invoke<PersonEventDto[]>('get_person_events', { personId });
    } catch (e) {
      console.warn('Failed to load person events:', e);
      return [];
    }
  }

  async function initTrees() {
    await loadTrees();
    if (trees.value.length > 0) {
      if (!activeTree.value || !trees.value.includes(activeTree.value)) {
        try {
          const backendActive = await invoke<string>('get_active_tree');
          activeTree.value =
            backendActive && trees.value.includes(backendActive)
              ? backendActive
              : trees.value[0];
        } catch {
          activeTree.value = trees.value[0];
        }
      }
      await handleTreeSwitch();
    } else {
      activeTree.value = '';
      await handleTreeSwitch();
    }
  }

  return {
    trees,
    activeTree,
    newTreeName,
    persons,
    rootAncestors,
    editedPersons,
    selectedPerson,
    personDetails,
    selectedFatherId,
    selectedMotherId,
    parentEditError,
    selectedRootId,
    newRootCode,
    newRootName,
    rootSearchQuery,
    activeProbandTab,
    isEditing,
    hasExternalEditConflict,
    saveErrorAlert,
    statusMessage,
    isLoading,
    showDeleteTreeModal,
    treeToDelete,
    showAddModal,
    addPersonError,
    designConfig,
    columns,
    sortKey,
    sortAsc,
    columnFilters,
    tableQuickSearch,
    tableBranchFilter,
    tableBranchIncludeSubBranches,
    tablePersonIdsFilter,
    setTablePersonIdsFilter,
    clearTablePersonIdsFilter,
    resolvedTableBranchIndex,
    activeFilterCount,
    clearAllColumnFilters,
    activeTableColumns,
    activeDetailColumns,
    hasInvalidEditedPerson,
    malePersons,
    femalePersons,
    displayPersons,
    filteredPersons,
    ensureColumnFilters,
    getColLabel,
    syncDynamicColumns,
    sortBy,
    getCode,
    getPartnerCodes,
    activePartnerCodeIndex,
    getGen,
    getPersonBranch,
    getPersonAttr,
    setPersonAttr,
    getRelCode,
    getActiveStartCode,
    loadTrees,
    loadPersons,
    loadRootAncestors,
    syncFromExternalChanges,
    addRootAncestor,
    updateRootAncestorMetadata,
    removeRootAncestor,
    calculateCodes,
    loadDetails,
    handleImport,
    selectedImportFilePath,
    isImportModalVisible,
    onImportModalCompleted,
    toggleEditMode,
    saveChanges,
    savePersonParents,
    editedSpouses,
    marriageEditError,
    relationActionError,
    initEditedSpouses,
    setSpouseAttr,
    saveMarriageDetails,
    linkSpouses,
    upsertPersonName,
    deletePersonName,
    unlinkFamily,
    addChildLink,
    removeChildLink,
    calculateNextIdFromPersons,
    moveColumn,
    reorderColumn,
    reorderColumnByKey,
    handleTreeSwitch,
    createNewTree,
    startDeleteTree,
    cancelDeleteTree,
    confirmDeleteTree,
    openAddModal,
    handleAddPerson,
    deletePerson,
    deletePersonsBatch,
    mergePersons,
    getPersonEvents,
    initTrees,
  };
}
