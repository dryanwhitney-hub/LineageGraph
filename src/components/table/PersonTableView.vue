<script setup lang="ts">
import { ref, computed, watch, onBeforeUnmount } from 'vue';
import { useI18n } from 'vue-i18n';
import {
  isValidGedcomXref,
  sortSpousesByDate,
  sortChildIdsByBirth,
  type Person,
  type PersonNameDto,
  type SpouseConnection,
  type ColumnConfig,
  type ColumnFilter,
} from '../../composables/usePersons';
import DateInput from '../common/DateInput.vue';
import { formatDisplayDate } from '../../composables/useDateFormat';
import {
  BRANCH_FILTER_UNASSIGNED,
  formatBranchHierarchyTooltip,
  type LineageBranchIndex,
  type ResolvedLineageBranch,
} from '../../domain/lineage/branchHierarchy';
import {
  buildDesktopPartnerCodeMap,
  matchesPersonCodeQuery,
} from '../../domain/lineage/partnerCodes';

const props = withDefaults(
  defineProps<{
    activeTableColumns: ColumnConfig[];
    displayPersons: Person[];
    allPersons?: Person[];
    selectedPerson: Person | null;
    isEditing: boolean;
    editedPersons: Map<string, Person>;
    sortKey: string;
    sortAsc: boolean;
    columnFilters: Record<string, ColumnFilter>;
    quickSearch?: string;
    activeProbandTab?: string | null;
    branchIndex?: LineageBranchIndex | null;
    branchFilter?: string;
    branchIncludeSubBranches?: boolean;
    personIdsFilter?: { label: string; ids: string[] } | null;
    activeFilterCount?: number;
    saveErrorAlert: string;
    malePersons?: Person[];
    femalePersons?: Person[];
    getColLabel: (col: ColumnConfig) => string;
    getCode: (person: Person) => string | null;
    getPartnerCodes?: (personId: string) => string[];
    getGen: (person: Person) => number | null;
    getPersonAttr: (person: Person, key: string) => any;
    setPersonAttr: (person: Person, key: string, value: string) => void;
  }>(),
  {
    quickSearch: '',
    activeProbandTab: null,
    branchIndex: null,
    branchFilter: '',
    branchIncludeSubBranches: true,
    personIdsFilter: null,
    activeFilterCount: 0,
    allPersons: () => [],
    malePersons: () => [],
    femalePersons: () => [],
    getPartnerCodes: () => [],
  }
);

const emit = defineEmits<{
  select: [person: Person];
  'select-by-id': [personId: string];
  sort: [key: string];
  'reorder-column': [payload: { sourceKey: string; targetKey: string; position: 'before' | 'after' }];
  'update:quickSearch': [val: string];
  'update:branchFilter': [val: string];
  'update:branchIncludeSubBranches': [val: boolean];
  'clear-person-ids-filter': [];
  'clear-all-filters': [];
  'clear-save-error': [];
  'link-spouses': [payload: { personId: string; partnerId: string; isUnmarried: boolean }];
  'upsert-alt-name': [payload: { personId: string; name: PersonNameDto }];
  'delete-alt-name': [payload: { nameId: string }];
  'unlink-family': [payload: { personId: string; familyId: string }];
  'add-child-link': [payload: { parentId: string; childId: string }];
  'remove-child-link': [payload: { parentId: string; childId: string }];
}>();

const { t, locale } = useI18n();
const activeIdField = ref<string | null>(null);
const activeDateFilterCol = ref<string | null>(null);
const showGenFilterPopover = ref<boolean>(false);
const showBranchFilterMenu = ref<boolean>(false);

// --- Column Header Drag & Drop Reordering (Pointer Events) ---
const tableScrollRef = ref<HTMLDivElement | null>(null);
const theadRowRef = ref<HTMLTableRowElement | null>(null);
const colDragState = ref<{
  active: boolean;
  fromIndex: number;
  sourceKey: string;
  overIndex: number;
  dropPosition: 'before' | 'after';
  label: string;
  pointerX: number;
  pointerY: number;
} | null>(null);

let pendingColDrag: {
  fromIndex: number;
  sourceKey: string;
  label: string;
  startX: number;
  startY: number;
} | null = null;
let colDragAutoScrollRaf: number | null = null;
let colDragLastClientX = 0;
let suppressNextSortClick = false;

function updateColDropTarget(clientX: number) {
  const state = colDragState.value;
  const row = theadRowRef.value;
  if (!state || !row) return;

  const ths = Array.from(row.querySelectorAll('th'));
  if (ths.length === 0) return;

  const firstRect = ths[0].getBoundingClientRect();
  if (clientX <= firstRect.left) {
    state.overIndex = 0;
    state.dropPosition = 'before';
    return;
  }

  const lastRect = ths[ths.length - 1].getBoundingClientRect();
  if (clientX >= lastRect.right) {
    state.overIndex = ths.length - 1;
    state.dropPosition = 'after';
    return;
  }

  for (let i = 0; i < ths.length; i++) {
    const rect = ths[i].getBoundingClientRect();
    if (clientX >= rect.left && clientX <= rect.right) {
      state.overIndex = i;
      state.dropPosition = clientX < rect.left + rect.width / 2 ? 'before' : 'after';
      return;
    }
  }
}

function startColAutoScroll() {
  if (colDragAutoScrollRaf !== null) return;
  const step = () => {
    if (!colDragState.value?.active) {
      colDragAutoScrollRaf = null;
      return;
    }
    const scrollEl = tableScrollRef.value;
    if (scrollEl) {
      const rect = scrollEl.getBoundingClientRect();
      const edgeZone = 48;
      let delta = 0;
      if (colDragLastClientX < rect.left + edgeZone) {
        const ratio = Math.min(1, (rect.left + edgeZone - colDragLastClientX) / edgeZone);
        delta = -Math.ceil(ratio * 12);
      } else if (colDragLastClientX > rect.right - edgeZone) {
        const ratio = Math.min(1, (colDragLastClientX - (rect.right - edgeZone)) / edgeZone);
        delta = Math.ceil(ratio * 12);
      }
      if (delta !== 0) {
        const prev = scrollEl.scrollLeft;
        scrollEl.scrollLeft += delta;
        if (scrollEl.scrollLeft !== prev) {
          updateColDropTarget(colDragLastClientX);
        }
      }
    }
    colDragAutoScrollRaf = window.requestAnimationFrame(step);
  };
  colDragAutoScrollRaf = window.requestAnimationFrame(step);
}

function onColDragKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape' && (colDragState.value?.active || pendingColDrag)) {
    event.preventDefault();
    event.stopPropagation();
    cancelColDrag();
  }
}

function cancelColDrag() {
  pendingColDrag = null;
  colDragState.value = null;
  if (colDragAutoScrollRaf !== null) {
    window.cancelAnimationFrame(colDragAutoScrollRaf);
    colDragAutoScrollRaf = null;
  }
  window.removeEventListener('pointermove', onColPointerMove);
  window.removeEventListener('pointerup', onColPointerUp);
  window.removeEventListener('pointercancel', cancelColDrag);
  window.removeEventListener('keydown', onColDragKeydown, true);
  document.body.style.userSelect = '';
  document.body.style.cursor = '';
}

function onHeaderPointerDown(index: number, col: ColumnConfig, event: PointerEvent) {
  if (event.button !== 0 || props.activeTableColumns.length < 2) return;

  pendingColDrag = {
    fromIndex: index,
    sourceKey: col.key,
    label: props.getColLabel(col),
    startX: event.clientX,
    startY: event.clientY,
  };
  colDragLastClientX = event.clientX;
  window.addEventListener('pointermove', onColPointerMove);
  window.addEventListener('pointerup', onColPointerUp);
  window.addEventListener('pointercancel', cancelColDrag);
  window.addEventListener('keydown', onColDragKeydown, true);
}

function onColPointerMove(event: PointerEvent) {
  if (!pendingColDrag && !colDragState.value) return;

  if (pendingColDrag && !colDragState.value) {
    const dist = Math.hypot(
      event.clientX - pendingColDrag.startX,
      event.clientY - pendingColDrag.startY
    );
    if (dist < 6) return;

    activeDateFilterCol.value = null;
    showGenFilterPopover.value = false;
    showBranchFilterMenu.value = false;
    suppressNextSortClick = true;

    colDragState.value = {
      active: true,
      fromIndex: pendingColDrag.fromIndex,
      sourceKey: pendingColDrag.sourceKey,
      overIndex: pendingColDrag.fromIndex,
      dropPosition: 'before',
      label: pendingColDrag.label,
      pointerX: event.clientX,
      pointerY: event.clientY,
    };
    document.body.style.userSelect = 'none';
    document.body.style.cursor = 'grabbing';
    startColAutoScroll();
  }

  if (colDragState.value?.active) {
    colDragState.value.pointerX = event.clientX;
    colDragState.value.pointerY = event.clientY;
    colDragLastClientX = event.clientX;
    updateColDropTarget(event.clientX);
  }
}

function onColPointerUp() {
  const state = colDragState.value;
  if (state?.active) {
    const { fromIndex, sourceKey, overIndex, dropPosition } = state;
    const isNoOp =
      overIndex === fromIndex ||
      (dropPosition === 'before' && overIndex === fromIndex + 1) ||
      (dropPosition === 'after' && overIndex === fromIndex - 1);

    if (!isNoOp) {
      const targetCol = props.activeTableColumns[overIndex];
      if (targetCol && targetCol.key !== sourceKey) {
        emit('reorder-column', {
          sourceKey,
          targetKey: targetCol.key,
          position: dropPosition,
        });
      }
    }
    window.setTimeout(() => {
      suppressNextSortClick = false;
    }, 0);
  }
  cancelColDrag();
}

function onHeaderClick(colKey: string) {
  if (suppressNextSortClick) {
    suppressNextSortClick = false;
    return;
  }
  emit('sort', colKey);
}

function isColDropBefore(index: number): boolean {
  const s = colDragState.value;
  if (!s?.active || s.dropPosition !== 'before') return false;
  if (s.overIndex !== index) return false;
  return index !== s.fromIndex && index !== s.fromIndex + 1;
}

function isColDropAfter(index: number): boolean {
  const s = colDragState.value;
  if (!s?.active || s.dropPosition !== 'after') return false;
  if (s.overIndex !== index) return false;
  return index !== s.fromIndex && index !== s.fromIndex - 1;
}

onBeforeUnmount(() => {
  cancelColDrag();
});

const availableBranches = computed<ResolvedLineageBranch[]>(() => {
  if (!props.activeProbandTab || !props.branchIndex) return [];
  return props.branchIndex.branches;
});

const selectedBranchObj = computed<ResolvedLineageBranch | null>(() => {
  if (!props.branchFilter || props.branchFilter === BRANCH_FILTER_UNASSIGNED || !props.branchIndex) {
    return null;
  }
  return props.branchIndex.branchById.get(props.branchFilter) ?? null;
});

function selectBranchFilter(val: string) {
  emit('update:branchFilter', val);
  showBranchFilterMenu.value = false;
}

function getAssignedBranch(person: Person): ResolvedLineageBranch | null {
  if (!props.activeProbandTab || !props.branchIndex) return null;
  return props.branchIndex.personToBranchMap.get(person.id) ?? null;
}

function formatRestrictionTooltip(resn?: string | null): string {
  if (!resn) return '';
  const tokens = resn
    .split(',')
    .map(s => s.trim().toUpperCase())
    .filter(Boolean);
  const lines: string[] = [];
  if (tokens.includes('LOCKED')) lines.push(`🔐 ${t('ged_resn_locked')}: ${t('ged_resn_locked_tooltip')}`);
  if (tokens.includes('CONFIDENTIAL')) lines.push(`🛡️ ${t('ged_resn_confidential')}: ${t('ged_resn_confidential_tooltip')}`);
  if (tokens.includes('PRIVACY')) lines.push(`🔒 ${t('ged_resn_privacy')}: ${t('ged_resn_privacy_tooltip')}`);
  return lines.join('\n') || resn;
}

function getBranchTooltip(br: ResolvedLineageBranch): string {
  return formatBranchHierarchyTooltip(br, props.branchIndex?.branchById, locale.value);
}

function toggleDateFilterPopover(colKey: string) {
  showGenFilterPopover.value = false;
  showBranchFilterMenu.value = false;
  activeDateFilterCol.value = activeDateFilterCol.value === colKey ? null : colKey;
}

interface GenerationFilterOption {
  token: string;
  gen: number | null;
  count: number;
}

const availableGenerationOptions = computed<GenerationFilterOption[]>(() => {
  const counts = new Map<string, { gen: number | null; count: number }>();
  const sourcePersons = props.activeProbandTab
    ? personPool.value.filter(p => Boolean(p.proband_data[props.activeProbandTab!]))
    : personPool.value;

  for (const p of sourcePersons) {
    const g = props.getGen(p);
    const token = g === null || g === undefined ? '__NONE__' : String(g);
    const existing = counts.get(token);
    if (existing) {
      existing.count++;
    } else {
      counts.set(token, { gen: g ?? null, count: 1 });
    }
  }

  const options: GenerationFilterOption[] = Array.from(counts.entries()).map(([token, info]) => ({
    token,
    gen: info.gen,
    count: info.count,
  }));

  options.sort((a, b) => {
    if (a.gen === null && b.gen === null) return 0;
    if (a.gen === null) return 1;
    if (b.gen === null) return -1;
    return a.gen - b.gen;
  });

  if (!props.activeProbandTab && options.length === 1 && options[0].gen === null) {
    return [];
  }
  return options;
});

function toggleGenFilterPopover() {
  activeDateFilterCol.value = null;
  showBranchFilterMenu.value = false;
  showGenFilterPopover.value = !showGenFilterPopover.value;
}

function isGenFilterActive(): boolean {
  const f = props.columnFilters.generation;
  return Boolean(f && f.selectedValues && f.selectedValues.length > 0);
}

function isGenOptionSelected(token: string): boolean {
  const f = props.columnFilters.generation;
  return Boolean(f && f.selectedValues && f.selectedValues.includes(token));
}

function toggleGenOption(token: string) {
  const f = props.columnFilters.generation;
  if (!f) return;
  if (!Array.isArray(f.selectedValues)) f.selectedValues = [];
  const idx = f.selectedValues.indexOf(token);
  if (idx >= 0) {
    f.selectedValues.splice(idx, 1);
  } else {
    f.selectedValues.push(token);
  }
}

function selectAllGenOptions() {
  const f = props.columnFilters.generation;
  if (!f) return;
  f.selectedValues = availableGenerationOptions.value.map(o => o.token);
}

function clearGenFilter() {
  const f = props.columnFilters.generation;
  if (f) {
    f.selectedValues = [];
  }
}

function formatGenOptionLabel(opt: GenerationFilterOption): string {
  if (opt.gen === null) return t('table_gen_filter_none');
  return t('table_gen_filter_option', { gen: opt.gen });
}

function getGenFilterSummary(): string {
  const f = props.columnFilters.generation;
  const selected = f?.selectedValues ?? [];
  if (selected.length === 0) return t('table_gen_filter_btn');

  const sorted = [...selected].sort((a, b) => {
    if (a === '__NONE__') return 1;
    if (b === '__NONE__') return -1;
    return Number(a) - Number(b);
  });

  if (sorted.length <= 3) {
    return sorted.map(tok => (tok === '__NONE__' ? '–' : tok)).join(', ');
  }
  return t('table_gen_filter_selected_count', { count: sorted.length });
}

function isDateFilterActive(colKey: string): boolean {
  const f = props.columnFilters[colKey];
  if (!f) return false;
  return Boolean(f.date1.trim() || (f.dateOp === 'between' && f.date2.trim()));
}

function getDateFilterSummary(colKey: string): string {
  const f = props.columnFilters[colKey];
  if (!f || !f.date1.trim()) return t('table_date_filter_btn');
  if (f.dateOp === 'before') return `📅 < ${f.date1.trim()}`;
  if (f.dateOp === 'after') return `📅 > ${f.date1.trim()}`;
  return `📅 ${f.date1.trim()}–${f.date2.trim() || '...'}`;
}

function clearDateFilterForCol(colKey: string) {
  const f = props.columnFilters[colKey];
  if (f) {
    f.dateOp = 'before';
    f.date1 = '';
    f.date2 = '';
  }
}

// Schnelles O(1) Lookup für Personen
const personPool = computed<Person[]>(() => {
  return props.allPersons && props.allPersons.length > 0 ? props.allPersons : props.displayPersons;
});

const personMap = computed<Map<string, Person>>(() => {
  const map = new Map<string, Person>();
  for (const p of personPool.value) {
    map.set(p.id, p);
  }
  return map;
});

function getPersonById(id: string): Person | undefined {
  return personMap.value.get(id);
}

function getPersonDisplayName(id: string): string {
  const p = getPersonById(id);
  if (!p) return id;
  const name = `${p.surname || ''}, ${p.given_name || 'N.N.'}`.trim();
  return `${name} (${p.id})`;
}

function getPersonShortName(id: string): string {
  const p = getPersonById(id);
  if (!p) return id;
  const name = `${p.given_name || 'N.N.'} ${p.surname || ''}`.trim();
  return name || id;
}

function getSpouseSymbol(sp: SpouseConnection): string {
  if (sp.is_unmarried) return '⚯';
  if (sp.is_divorced || sp.divorce_date) return '⚮';
  return '⚭';
}

function getSpouseTooltip(sp: SpouseConnection): string {
  if (sp.is_unmarried) {
    const parts = [`⚯ ${t('unmarried_partnership_label')}`];
    if (sp.is_separated || sp.separation_date) {
      const sepDate = sp.separation_date ? `: ${formatDisplayDate(sp.separation_date)}` : '';
      parts.push(`${t('is_separated')}${sepDate}`);
    }
    return parts.join(' · ');
  }
  const parts: string[] = [];
  if (sp.date) parts.push(`⚭ ${formatDisplayDate(sp.date)}`);
  else parts.push('⚭');
  if (sp.is_divorced || sp.divorce_date) {
    const divDate = sp.divorce_date ? ` ${formatDisplayDate(sp.divorce_date)}` : '';
    parts.push(`⚮ ${t('is_divorced')}${divDate}`);
  }
  return parts.join(' · ');
}

// On-Demand Popover-Zustand für Relationen & Alternativnamen
const activePopover = ref<{
  type: 'father' | 'mother' | 'spouse' | 'child' | 'alt_name';
  personId: string;
} | null>(null);
const popoverCandidateId = ref<string>('');
const popoverSearch = ref<string>('');
const popoverIsUnmarried = ref<boolean>(false);

const altNameEditId = ref<string>('');
const altNameEditIsPrimary = ref<boolean>(false);
const altNameEditType = ref<string>('MAIDEN');
const altNameEditTypePhrase = ref<string>('');
const altNameEditGiven = ref<string>('');
const altNameEditSurname = ref<string>('');
const altNameEditNick = ref<string>('');

function getNameTypeLabel(nameType?: string | null, phrase?: string | null): string {
  if (!nameType) return '';
  if (nameType === 'OTHER' && phrase) return phrase;
  const key = `ged_name_type_${nameType.toLowerCase()}`;
  const tr = t(key);
  return tr && tr !== key ? tr : nameType;
}

function getNameTypeTooltip(nameType?: string | null): string {
  if (!nameType) return '';
  const key = `ged_name_type_${nameType.toLowerCase()}_tooltip`;
  const tr = t(key);
  return tr && tr !== key ? tr : '';
}

function getAltNameChipTooltip(nm: PersonNameDto): string {
  const parts: string[] = [];
  if (nm.name_type) {
    const label = getNameTypeLabel(nm.name_type, nm.type_phrase);
    const tip = getNameTypeTooltip(nm.name_type);
    parts.push(tip ? `${label}: ${tip}` : label);
  } else if (nm.nickname && nm.is_primary) {
    parts.push(t('ged7_nickname_placeholder'));
  }
  return parts.join('\n');
}

function formatAltNameChipText(nm: PersonNameDto): string {
  const namePart = !nm.is_primary
    ? (nm.full_value || `${nm.given_name || ''} ${nm.surname || ''}`).replace(/\//g, '').trim()
    : '';
  const nickPart = nm.nickname?.trim() ? `„${nm.nickname.trim()}“` : '';
  const prefix = nm.name_type
    ? `${getNameTypeLabel(nm.name_type, nm.type_phrase)}: `
    : nm.is_primary && nickPart
      ? ''
      : '';
  return `${prefix}${[namePart, nickPart].filter(Boolean).join(' ')}`.trim();
}

function openAltNamePopover(personId: string, existing?: PersonNameDto) {
  if (
    !existing &&
    activePopover.value?.type === 'alt_name' &&
    activePopover.value?.personId === personId &&
    !altNameEditId.value
  ) {
    activePopover.value = null;
    return;
  }
  if (existing) {
    altNameEditId.value = existing.id;
    altNameEditIsPrimary.value = Boolean(existing.is_primary);
    altNameEditType.value = existing.name_type || 'MAIDEN';
    altNameEditTypePhrase.value = existing.type_phrase || '';
    altNameEditGiven.value = existing.given_name || '';
    altNameEditSurname.value = existing.surname || '';
    altNameEditNick.value = existing.nickname || '';
  } else {
    altNameEditId.value = '';
    altNameEditIsPrimary.value = false;
    altNameEditType.value = 'MAIDEN';
    altNameEditTypePhrase.value = '';
    altNameEditGiven.value = '';
    altNameEditSurname.value = '';
    altNameEditNick.value = '';
  }
  activePopover.value = { type: 'alt_name', personId };
}

function confirmSaveAltName(personId: string) {
  const g = altNameEditGiven.value.trim();
  const s = altNameEditSurname.value.trim();
  const nk = altNameEditNick.value.trim();
  if (!g && !s && !nk) return;
  emit('upsert-alt-name', {
    personId,
    name: {
      id: altNameEditId.value,
      is_primary: altNameEditIsPrimary.value,
      full_value: g || s ? `${g} /${s}/`.trim() : null,
      name_type: altNameEditType.value || null,
      type_phrase: altNameEditType.value === 'OTHER' ? altNameEditTypePhrase.value.trim() || null : null,
      given_name: g || null,
      surname: s || null,
      prefix: null,
      nickname: nk || null,
      surname_prefix: null,
      suffix: null,
      lang: null,
    },
  });
  activePopover.value = null;
  altNameEditId.value = '';
}

function handleDeleteAltName(nm: PersonNameDto) {
  if (!nm.id || nm.is_primary) return;
  emit('delete-alt-name', { nameId: nm.id });
}

function toggleAddPopover(
  type: 'father' | 'mother' | 'spouse' | 'child',
  personId: string
) {
  if (activePopover.value?.type === type && activePopover.value?.personId === personId) {
    activePopover.value = null;
  } else {
    activePopover.value = { type, personId };
    popoverSearch.value = '';
    popoverIsUnmarried.value = false;
    if (type === 'father') {
      popoverCandidateId.value = props.editedPersons.get(personId)?.father_id || '';
    } else if (type === 'mother') {
      popoverCandidateId.value = props.editedPersons.get(personId)?.mother_id || '';
    } else {
      popoverCandidateId.value = '';
    }
  }
}

const tablePartnerCodeIndex = computed(() =>
  buildDesktopPartnerCodeMap(personPool.value, props.activeProbandTab)
);

function getFilteredFatherCandidates(currentPerson: Person): Person[] {
  const q = popoverSearch.value.toLowerCase().trim();
  const pool =
    props.malePersons && props.malePersons.length > 0
      ? props.malePersons
      : personPool.value.filter(p => p.sex === 'M');
  let list = pool.filter(p => p.id !== currentPerson.id);
  if (q) {
    list = list.filter(
      p =>
        p.id.toLowerCase().includes(q) ||
        (p.surname || '').toLowerCase().includes(q) ||
        (p.given_name || '').toLowerCase().includes(q) ||
        matchesPersonCodeQuery(p, q, props.activeProbandTab, tablePartnerCodeIndex.value, true)
    );
  }
  return list.slice(0, 50);
}

function getFilteredMotherCandidates(currentPerson: Person): Person[] {
  const q = popoverSearch.value.toLowerCase().trim();
  const pool =
    props.femalePersons && props.femalePersons.length > 0
      ? props.femalePersons
      : personPool.value.filter(p => p.sex === 'F');
  let list = pool.filter(p => p.id !== currentPerson.id);
  if (q) {
    list = list.filter(
      p =>
        p.id.toLowerCase().includes(q) ||
        (p.surname || '').toLowerCase().includes(q) ||
        (p.given_name || '').toLowerCase().includes(q) ||
        matchesPersonCodeQuery(p, q, props.activeProbandTab, tablePartnerCodeIndex.value, true)
    );
  }
  return list.slice(0, 50);
}

function getFilteredPartnerCandidates(person: Person): Person[] {
  const q = popoverSearch.value.toLowerCase().trim();
  const existingSpouseIds = new Set((person.spouses || []).map(s => s.id));
  let list = personPool.value.filter(p => p.id !== person.id && !existingSpouseIds.has(p.id));
  if (q) {
    list = list.filter(
      p =>
        p.id.toLowerCase().includes(q) ||
        (p.surname || '').toLowerCase().includes(q) ||
        (p.given_name || '').toLowerCase().includes(q) ||
        matchesPersonCodeQuery(p, q, props.activeProbandTab, tablePartnerCodeIndex.value, true)
    );
  }
  return list.slice(0, 50);
}

function getFilteredChildCandidates(person: Person): Person[] {
  const q = popoverSearch.value.toLowerCase().trim();
  const existingChildIds = new Set(person.children_ids || []);
  let list = personPool.value.filter(p => p.id !== person.id && !existingChildIds.has(p.id));
  if (q) {
    list = list.filter(
      p =>
        p.id.toLowerCase().includes(q) ||
        (p.surname || '').toLowerCase().includes(q) ||
        (p.given_name || '').toLowerCase().includes(q) ||
        matchesPersonCodeQuery(p, q, props.activeProbandTab, tablePartnerCodeIndex.value, true)
    );
  }
  return list.slice(0, 50);
}

function confirmSetParent(personId: string, role: 'father' | 'mother') {
  const target = props.editedPersons.get(personId);
  if (target) {
    props.setPersonAttr(target, role, popoverCandidateId.value);
  }
  activePopover.value = null;
}

function confirmAddSpouse(personId: string) {
  if (!popoverCandidateId.value) return;
  emit('link-spouses', {
    personId,
    partnerId: popoverCandidateId.value,
    isUnmarried: popoverIsUnmarried.value,
  });
  activePopover.value = null;
  popoverCandidateId.value = '';
  popoverIsUnmarried.value = false;
}

function confirmAddChild(personId: string) {
  if (!popoverCandidateId.value) return;
  emit('add-child-link', { parentId: personId, childId: popoverCandidateId.value });
  activePopover.value = null;
  popoverCandidateId.value = '';
}

function handleUnlinkSpouse(person: Person, sp: SpouseConnection) {
  const spName = getPersonDisplayName(sp.id);
  const msg = t('confirm_unlink_spouse', { name: spName });
  if (window.confirm(msg)) {
    if (sp.family_id) {
      emit('unlink-family', { personId: person.id, familyId: sp.family_id });
    }
  }
}

function handleUnlinkChild(person: Person, childId: string) {
  const childName = getPersonDisplayName(childId);
  const msg = t('confirm_unlink_child', { name: childName });
  if (window.confirm(msg)) {
    emit('remove-child-link', { parentId: person.id, childId });
  }
}

// Client-seitige Paginierung zur DOM-Entlastung bei großen Stammbäumen
const pageSize = ref<number>(100);
const currentPage = ref<number>(1);

const totalEntries = computed(() => props.displayPersons.length);
const totalPages = computed(() => {
  if (pageSize.value === -1) return 1;
  return Math.ceil(totalEntries.value / pageSize.value) || 1;
});

const paginatedPersons = computed(() => {
  if (pageSize.value === -1) return props.displayPersons;
  const start = (currentPage.value - 1) * pageSize.value;
  return props.displayPersons.slice(start, start + pageSize.value);
});

watch(
  () => props.displayPersons.length,
  () => {
    if (currentPage.value > totalPages.value) {
      currentPage.value = 1;
    }
  }
);
</script>

<template>
  <div class="table-view-wrapper" @click="activeDateFilterCol = null; showGenFilterPopover = false; showBranchFilterMenu = false">
    <div v-if="saveErrorAlert" class="save-error-banner" @click.stop>
      <span>⚠️ {{ saveErrorAlert }}</span>
      <button class="btn-close-sm" @click="emit('clear-save-error')">✕</button>
    </div>

    <!-- Obere Schnellfilter-Leiste -->
    <div class="table-toolbar" @click.stop>
      <div class="toolbar-filters-left">
        <div class="quick-search-box">
          <span class="search-icon">🔍</span>
          <input
            type="text"
            :value="quickSearch"
            @input="emit('update:quickSearch', ($event.target as HTMLInputElement).value)"
            :placeholder="t('table_quick_search_placeholder')"
            class="quick-search-input"
          />
          <button
            v-if="quickSearch"
            type="button"
            class="btn-clear-search"
            @click="emit('update:quickSearch', '')"
          >
            ✕
          </button>
        </div>

        <div
          v-if="activeProbandTab && availableBranches.length > 0"
          class="table-branch-filter-bar"
        >
          <div class="branch-filter-wrapper">
            <button
              type="button"
              class="btn-branch-filter"
              :class="{ active: Boolean(branchFilter), open: showBranchFilterMenu }"
              @click.stop="activeDateFilterCol = null; showGenFilterPopover = false; showBranchFilterMenu = !showBranchFilterMenu"
            >
              <span
                v-if="selectedBranchObj?.color"
                class="branch-color-dot"
                :style="{ backgroundColor: selectedBranchObj.color }"
              ></span>
              <span v-else>🌿</span>
              <span class="branch-filter-btn-text">
                <template v-if="branchFilter === BRANCH_FILTER_UNASSIGNED">
                  {{ t('table_branch_unassigned') }}
                </template>
                <template v-else-if="selectedBranchObj">
                  <strong v-if="selectedBranchObj.short_code">[{{ selectedBranchObj.short_code }}]</strong>
                  {{ selectedBranchObj.name?.trim() || `${selectedBranchObj.progenitorName} [${selectedBranchObj.henryCode}]` }}
                </template>
                <template v-else>
                  {{ t('table_branch_all') }}
                </template>
              </span>
              <span class="caret">▾</span>
            </button>

            <ul v-if="showBranchFilterMenu" class="branch-filter-dropdown" @click.stop>
              <li
                class="branch-filter-item"
                :class="{ selected: !branchFilter }"
                @click="selectBranchFilter('')"
              >
                <span>🌿</span>
                <span class="bf-label">{{ t('table_branch_all') }}</span>
              </li>
              <li
                class="branch-filter-item"
                :class="{ selected: branchFilter === BRANCH_FILTER_UNASSIGNED }"
                @click="selectBranchFilter(BRANCH_FILTER_UNASSIGNED)"
              >
                <span class="branch-color-dot unassigned"></span>
                <span class="bf-label">{{ t('table_branch_unassigned') }}</span>
              </li>
              <li
                v-for="br in availableBranches"
                :key="br.id"
                class="branch-filter-item"
                :class="{ selected: branchFilter === br.id }"
                :style="{ paddingLeft: `${10 + br.depth * 14}px` }"
                :title="getBranchTooltip(br)"
                @click="selectBranchFilter(br.id)"
              >
                <span
                  class="branch-color-dot"
                  :style="{ backgroundColor: br.color || '#64748b' }"
                ></span>
                <span v-if="br.short_code" class="bf-short">{{ br.short_code }}</span>
                <span class="bf-label">
                  {{ br.name?.trim() || `${br.progenitorName} [${br.henryCode}]` }}
                </span>
                <span v-if="br.name?.trim()" class="bf-code">[{{ br.henryCode }}]</span>
                <span class="bf-count">{{ br.totalDescendantCount }}</span>
              </li>
            </ul>
          </div>

          <label
            v-if="branchFilter && branchFilter !== BRANCH_FILTER_UNASSIGNED"
            class="branch-sub-toggle"
            :title="branchIncludeSubBranches ? t('table_branch_include_subs_tt') : t('table_branch_direct_only_tt')"
          >
            <input
              type="checkbox"
              :checked="branchIncludeSubBranches"
              @change="emit('update:branchIncludeSubBranches', ($event.target as HTMLInputElement).checked)"
            />
            <span>{{ t('table_branch_include_subs') }}</span>
          </label>
        </div>
        <div
          v-if="personIdsFilter && personIdsFilter.ids.length > 0"
          class="person-ids-filter-pill"
          :title="personIdsFilter.label"
        >
          <span>🏝️ {{ personIdsFilter.label }} ({{ personIdsFilter.ids.length }})</span>
          <button
            type="button"
            class="btn-clear-ids-pill"
            @click="emit('clear-person-ids-filter')"
            :title="t('close', 'Schließen')"
          >
            ✕
          </button>
        </div>
      </div>
      <div class="toolbar-meta">
        <button
          v-if="activeFilterCount > 0"
          type="button"
          class="btn-clear-all-filters"
          @click="emit('clear-all-filters')"
        >
          {{ t('table_clear_all_filters', { count: activeFilterCount }) }}
        </button>
      </div>
    </div>

    <div ref="tableScrollRef" class="table-scroll-area">
      <table>
        <thead>
          <tr ref="theadRowRef">
            <th
              v-for="(col, colIndex) in activeTableColumns"
              :key="col.key"
              :class="{
                'is-col-dragging': colDragState?.active && colDragState.fromIndex === colIndex,
                'col-drop-before': isColDropBefore(colIndex),
                'col-drop-after': isColDropAfter(colIndex),
              }"
            >
              <div
                class="th-header"
                :title="t('table_col_drag_hint')"
                @pointerdown="onHeaderPointerDown(colIndex, col, $event)"
                @click="onHeaderClick(col.key)"
              >
                <span>{{ getColLabel(col) }}<span v-if="col.key === 'id'" style="color: #dc2626;"> *</span></span>
                <span class="sort-icon" :class="{ active: sortKey === col.key }">
                  {{ sortKey === col.key ? (sortAsc ? '▲' : '▼') : '↕' }}
                </span>
              </div>
              <div class="filter-controls" @click.stop v-if="columnFilters[col.key]">
                <template v-if="col.isDate || col.key.includes('date')">
                  <div class="date-filter-wrapper">
                    <button
                      type="button"
                      class="btn-date-filter-trigger"
                      :class="{ active: isDateFilterActive(col.key) }"
                      @click.stop="toggleDateFilterPopover(col.key)"
                    >
                      {{ getDateFilterSummary(col.key) }}
                    </button>
                    <div
                      v-if="activeDateFilterCol === col.key"
                      class="date-filter-popover"
                      @click.stop
                    >
                      <div class="popover-header">
                        <span>{{ getColLabel(col) }}</span>
                        <button type="button" class="btn-popover-close" @click="activeDateFilterCol = null">✕</button>
                      </div>
                      <div class="date-popover-body">
                        <select v-model="columnFilters[col.key].dateOp" class="filter-sel">
                          <option value="before">{{ t('table_date_before') }}</option>
                          <option value="after">{{ t('table_date_after') }}</option>
                          <option value="between">{{ t('table_date_between_from') }} / {{ t('table_date_between_to') }}</option>
                        </select>
                        <input
                          type="text"
                          v-model="columnFilters[col.key].date1"
                          :placeholder="columnFilters[col.key].dateOp === 'between' ? t('table_date_between_from') : 'YYYY'"
                          class="filter-inp"
                        />
                        <input
                          v-if="columnFilters[col.key].dateOp === 'between'"
                          type="text"
                          v-model="columnFilters[col.key].date2"
                          :placeholder="t('table_date_between_to')"
                          class="filter-inp"
                        />
                        <div class="date-popover-actions">
                          <button
                            v-if="isDateFilterActive(col.key)"
                            type="button"
                            class="btn-date-clear"
                            @click="clearDateFilterForCol(col.key)"
                          >
                            {{ t('table_date_clear') }}
                          </button>
                          <button
                            type="button"
                            class="btn-popover-confirm"
                            @click="activeDateFilterCol = null"
                          >
                            {{ t('apply') }}
                          </button>
                        </div>
                      </div>
                    </div>
                  </div>
                </template>
                <template v-else-if="col.key === 'generation'">
                  <div class="date-filter-wrapper">
                    <button
                      type="button"
                      class="btn-date-filter-trigger"
                      :class="{ active: isGenFilterActive() }"
                      @click.stop="toggleGenFilterPopover"
                    >
                      {{ getGenFilterSummary() }}
                    </button>
                    <div
                      v-if="showGenFilterPopover"
                      class="date-filter-popover gen-filter-popover"
                      @click.stop
                    >
                      <div class="popover-header">
                        <span>{{ getColLabel(col) }}</span>
                        <button type="button" class="btn-popover-close" @click="showGenFilterPopover = false">✕</button>
                      </div>
                      <div v-if="availableGenerationOptions.length === 0" class="gen-popover-empty">
                        {{ t('table_gen_filter_no_proband') }}
                      </div>
                      <template v-else>
                        <div class="gen-popover-bulk">
                          <button
                            type="button"
                            class="btn-gen-bulk"
                            @click="selectAllGenOptions"
                          >
                            {{ t('settings_matrix_select_all') }}
                          </button>
                          <button
                            type="button"
                            class="btn-gen-bulk"
                            :disabled="!isGenFilterActive()"
                            @click="clearGenFilter"
                          >
                            {{ t('settings_matrix_select_none') }}
                          </button>
                        </div>
                        <div class="gen-popover-list">
                          <label
                            v-for="opt in availableGenerationOptions"
                            :key="'gen-opt-' + opt.token"
                            class="gen-popover-option"
                            :class="{ selected: isGenOptionSelected(opt.token) }"
                          >
                            <input
                              type="checkbox"
                              :checked="isGenOptionSelected(opt.token)"
                              @change="toggleGenOption(opt.token)"
                            />
                            <span class="gen-opt-label">{{ formatGenOptionLabel(opt) }}</span>
                            <span class="gen-opt-count">{{ opt.count }}</span>
                          </label>
                        </div>
                      </template>
                      <div class="date-popover-actions">
                        <button
                          v-if="isGenFilterActive()"
                          type="button"
                          class="btn-date-clear"
                          @click="clearGenFilter"
                        >
                          {{ t('table_date_clear') }}
                        </button>
                        <button
                          type="button"
                          class="btn-popover-confirm"
                          @click="showGenFilterPopover = false"
                        >
                          {{ t('apply') }}
                        </button>
                      </div>
                    </div>
                  </div>
                </template>
                <template v-else>
                  <input
                    type="text"
                    v-model="columnFilters[col.key].text"
                    :placeholder="t('table_filter_placeholder')"
                    class="filter-inp"
                  />
                </template>
              </div>
            </th>
          </tr>
        </thead>
        <tbody>
        <tr
          v-for="person in paginatedPersons"
          :key="person.id"
          @click="emit('select', person)"
          :class="{ active: selectedPerson?.id === person.id }"
        >
          <template v-for="col in activeTableColumns" :key="col.key">
            <td>
              <template v-if="!isEditing || !col.editable">
                <span v-if="col.key === 'henry_code'">
                  <strong v-if="getCode(person)">{{ getCode(person) }}</strong>
                  <span
                    v-else-if="getPartnerCodes && getPartnerCodes(person.id).length > 0"
                    class="partner-code-cell"
                  >
                    {{ getPartnerCodes(person.id).join(', ') }}
                  </span>
                  <strong v-else>-</strong>
                </span>
                <span v-else-if="col.key === 'generation'">{{ getGen(person) ?? '-' }}</span>
                <span v-else-if="col.key === 'branch'" class="branch-table-cell">
                  <template v-if="getAssignedBranch(person)">
                    <span
                      class="table-branch-badge"
                      :data-tooltip="getBranchTooltip(getAssignedBranch(person)!)"
                    >
                      <span
                        v-if="getAssignedBranch(person)!.color"
                        class="branch-color-dot"
                        :style="{ backgroundColor: getAssignedBranch(person)!.color }"
                      ></span>
                      <span v-if="getAssignedBranch(person)!.short_code" class="table-branch-short">
                        {{ getAssignedBranch(person)!.short_code }}
                      </span>
                      <span v-else class="table-branch-name">
                        {{ getAssignedBranch(person)!.name?.trim() || `[${getAssignedBranch(person)!.henryCode}]` }}
                      </span>
                    </span>
                  </template>
                  <span v-else class="text-muted">-</span>
                </span>
                <span v-else-if="col.key === 'id'">
                  <small><strong>{{ person.id }}</strong></small>
                </span>
                <span v-else-if="col.key === 'father'">
                  <button
                    v-if="person.father_id"
                    type="button"
                    class="btn-relation-link"
                    @click.stop="emit('select-by-id', person.father_id!)"
                    :data-tooltip="t('table_jump_to_person_tooltip')"
                  >
                    {{ getPersonDisplayName(person.father_id) }}
                  </button>
                  <span v-else class="text-muted">-</span>
                </span>
                <span v-else-if="col.key === 'mother'">
                  <button
                    v-if="person.mother_id"
                    type="button"
                    class="btn-relation-link"
                    @click.stop="emit('select-by-id', person.mother_id!)"
                    :data-tooltip="t('table_jump_to_person_tooltip')"
                  >
                    {{ getPersonDisplayName(person.mother_id) }}
                  </button>
                  <span v-else class="text-muted">-</span>
                </span>
                <div v-else-if="col.key === 'spouses'" class="chips-container">
                  <template v-if="person.spouses && person.spouses.length > 0">
                    <span
                      v-for="sp in sortSpousesByDate(person.spouses)"
                      :key="sp.id"
                      class="table-chip spouse-chip"
                      @click.stop="emit('select-by-id', sp.id)"
                      :data-tooltip="getSpouseTooltip(sp)"
                    >
                      {{ getSpouseSymbol(sp) }} {{ getPersonShortName(sp.id) }}
                    </span>
                  </template>
                  <span v-else class="text-muted">-</span>
                </div>
                <div v-else-if="col.key === 'children'" class="chips-container">
                  <template v-if="person.children_ids && person.children_ids.length > 0">
                    <span
                      v-for="cid in sortChildIdsByBirth(person.children_ids, getPersonById)"
                      :key="cid"
                      class="table-chip child-chip"
                      @click.stop="emit('select-by-id', cid)"
                    >
                      {{ getPersonShortName(cid) }}
                    </span>
                  </template>
                  <span v-else class="text-muted">-</span>
                </div>
                <span v-else-if="col.key === 'surname'">
                  <span
                    v-if="person.restriction?.toUpperCase().includes('LOCKED')"
                    :data-tooltip="formatRestrictionTooltip(person.restriction)"
                  >🔐 </span>
                  <span
                    v-else-if="person.restriction"
                    :data-tooltip="formatRestrictionTooltip(person.restriction)"
                  >🔒 </span>
                  {{ getPersonAttr(person, col.key) || '-' }}
                </span>
                <div v-else-if="col.key === 'alt_names_summary'" class="chips-container">
                  <template v-if="person.alt_names && person.alt_names.length > 0">
                    <span
                      v-for="nm in person.alt_names"
                      :key="nm.id"
                      class="table-chip alt-name-table-chip"
                      :data-tooltip="getAltNameChipTooltip(nm)"
                    >
                      {{ formatAltNameChipText(nm) }}
                    </span>
                  </template>
                  <span v-else-if="person.alt_names_summary">{{ person.alt_names_summary }}</span>
                  <span v-else class="text-muted">-</span>
                </div>
                <span v-else-if="col.key === 'restriction'" :data-tooltip="formatRestrictionTooltip(person.restriction)">
                  {{ person.restriction || '-' }}
                </span>
                <span v-else-if="col.isDate || col.key.includes('date') || col.key === 'chan'">
                  {{ formatDisplayDate(getPersonAttr(person, col.key)) || '-' }}
                </span>
                <span v-else>
                  {{ getPersonAttr(person, col.key) || (col.key === 'given_name' ? 'N.N.' : '-') }}
                </span>
              </template>
              <template v-else-if="editedPersons.get(person.id) && !person.restriction?.toUpperCase().includes('LOCKED')">
                <select
                  v-if="col.key === 'sex'"
                  :value="editedPersons.get(person.id)!.sex || 'U'"
                  @change="
                    setPersonAttr(
                      editedPersons.get(person.id)!,
                      'sex',
                      ($event.target as HTMLSelectElement).value
                    )
                  "
                  @click.stop
                >
                  <option value="M">M</option>
                  <option value="F">F</option>
                  <option value="X">X</option>
                  <option value="U">U</option>
                </select>

                <!-- Vater Bearbeitung (On-Demand Popover statt 4500 Options) -->
                <div v-else-if="col.key === 'father'" class="relation-cell-edit" @click.stop>
                  <span class="relation-text-box">
                    {{
                      editedPersons.get(person.id)?.father_id
                        ? getPersonDisplayName(editedPersons.get(person.id)!.father_id!)
                        : t('no_father')
                    }}
                  </span>
                  <button
                    type="button"
                    class="btn-edit-rel-cell"
                    :data-tooltip="t('edit_father_btn')"
                    @click.stop="toggleAddPopover('father', person.id)"
                  >
                    ✏️
                  </button>
                  <div
                    v-if="activePopover?.type === 'father' && activePopover?.personId === person.id"
                    class="relation-popover"
                    @click.stop
                  >
                    <div class="popover-header">
                      <span>{{ t('col_father') }}</span>
                      <button type="button" class="btn-popover-close" @click="activePopover = null">✕</button>
                    </div>
                    <div class="popover-body">
                      <input
                        v-model="popoverSearch"
                        type="text"
                        :placeholder="t('search_placeholder')"
                        class="popover-search-input"
                        autofocus
                      />
                      <div class="popover-candidates-list">
                        <div
                          class="popover-candidate-item"
                          :class="{ selected: !popoverCandidateId }"
                          @click="popoverCandidateId = ''"
                        >
                          <em>{{ t('no_father') }}</em>
                        </div>
                        <div
                          v-for="cand in getFilteredFatherCandidates(person)"
                          :key="cand.id"
                          class="popover-candidate-item"
                          :class="{ selected: popoverCandidateId === cand.id }"
                          @click="popoverCandidateId = cand.id"
                        >
                          {{ cand.surname || '' }}, {{ cand.given_name || 'N.N.' }}
                          <small class="text-muted">({{ cand.id }})</small>
                        </div>
                      </div>
                      <button
                        type="button"
                        class="btn-popover-confirm"
                        @click="confirmSetParent(person.id, 'father')"
                      >
                        {{ t('apply') }}
                      </button>
                    </div>
                  </div>
                </div>

                <!-- Mutter Bearbeitung (On-Demand Popover) -->
                <div v-else-if="col.key === 'mother'" class="relation-cell-edit" @click.stop>
                  <span class="relation-text-box">
                    {{
                      editedPersons.get(person.id)?.mother_id
                        ? getPersonDisplayName(editedPersons.get(person.id)!.mother_id!)
                        : t('no_mother')
                    }}
                  </span>
                  <button
                    type="button"
                    class="btn-edit-rel-cell"
                    :data-tooltip="t('edit_mother_btn')"
                    @click.stop="toggleAddPopover('mother', person.id)"
                  >
                    ✏️
                  </button>
                  <div
                    v-if="activePopover?.type === 'mother' && activePopover?.personId === person.id"
                    class="relation-popover"
                    @click.stop
                  >
                    <div class="popover-header">
                      <span>{{ t('col_mother') }}</span>
                      <button type="button" class="btn-popover-close" @click="activePopover = null">✕</button>
                    </div>
                    <div class="popover-body">
                      <input
                        v-model="popoverSearch"
                        type="text"
                        :placeholder="t('search_placeholder')"
                        class="popover-search-input"
                        autofocus
                      />
                      <div class="popover-candidates-list">
                        <div
                          class="popover-candidate-item"
                          :class="{ selected: !popoverCandidateId }"
                          @click="popoverCandidateId = ''"
                        >
                          <em>{{ t('no_mother') }}</em>
                        </div>
                        <div
                          v-for="cand in getFilteredMotherCandidates(person)"
                          :key="cand.id"
                          class="popover-candidate-item"
                          :class="{ selected: popoverCandidateId === cand.id }"
                          @click="popoverCandidateId = cand.id"
                        >
                          {{ cand.surname || '' }}, {{ cand.given_name || 'N.N.' }}
                          <small class="text-muted">({{ cand.id }})</small>
                        </div>
                      </div>
                      <button
                        type="button"
                        class="btn-popover-confirm"
                        @click="confirmSetParent(person.id, 'mother')"
                      >
                        {{ t('apply') }}
                      </button>
                    </div>
                  </div>
                </div>

                <!-- Ehepartner Bearbeitung -->
                <div v-else-if="col.key === 'spouses'" class="chips-edit-container" @click.stop>
                  <div class="chips-container">
                    <span
                      v-for="sp in sortSpousesByDate(person.spouses)"
                      :key="sp.id"
                      class="table-chip spouse-chip"
                    >
                      <span class="chip-label" @click.stop="emit('select-by-id', sp.id)" :data-tooltip="getSpouseTooltip(sp)">
                        {{ getSpouseSymbol(sp) }} {{ getPersonShortName(sp.id) }}
                      </span>
                      <button
                        type="button"
                        class="chip-remove-btn"
                        :data-tooltip="t('unlink_spouse_btn')"
                        @click.stop="handleUnlinkSpouse(person, sp)"
                      >
                        ✕
                      </button>
                    </span>
                    <button
                      type="button"
                      class="btn-chip-add"
                      :data-tooltip="t('btn_add_spouse')"
                      @click.stop="toggleAddPopover('spouse', person.id)"
                    >
                      ➕
                    </button>
                  </div>
                  <div
                    v-if="activePopover?.type === 'spouse' && activePopover?.personId === person.id"
                    class="relation-popover"
                    @click.stop
                  >
                    <div class="popover-header">
                      <span>{{ popoverIsUnmarried ? '⚯' : '⚭' }} {{ t('btn_add_spouse') }}</span>
                      <button type="button" class="btn-popover-close" @click="activePopover = null">✕</button>
                    </div>
                    <div class="popover-body">
                      <div class="partner-mode-toggle" role="group" :aria-label="t('btn_add_spouse')">
                        <button
                          type="button"
                          class="partner-mode-btn"
                          :class="{ active: !popoverIsUnmarried }"
                          @click.stop="popoverIsUnmarried = false"
                        >
                          ⚭ {{ t('partner_mode_marriage') }}
                        </button>
                        <button
                          type="button"
                          class="partner-mode-btn"
                          :class="{ active: popoverIsUnmarried }"
                          @click.stop="popoverIsUnmarried = true"
                        >
                          ⚯ {{ t('partner_mode_unmarried') }}
                        </button>
                      </div>
                      <input
                        v-model="popoverSearch"
                        type="text"
                        :placeholder="t('search_placeholder')"
                        class="popover-search-input"
                        autofocus
                      />
                      <div class="popover-candidates-list">
                        <div
                          v-for="cand in getFilteredPartnerCandidates(person)"
                          :key="cand.id"
                          class="popover-candidate-item"
                          :class="{ selected: popoverCandidateId === cand.id }"
                          @click="popoverCandidateId = cand.id"
                        >
                          {{ cand.surname || '' }}, {{ cand.given_name || 'N.N.' }}
                          <small class="text-muted">({{ cand.id }})</small>
                        </div>
                      </div>
                      <button
                        type="button"
                        class="btn-popover-confirm"
                        :disabled="!popoverCandidateId"
                        @click="confirmAddSpouse(person.id)"
                      >
                        {{ t('btn_add_spouse') }}
                      </button>
                    </div>
                  </div>
                </div>

                <!-- Kinder Bearbeitung -->
                <div v-else-if="col.key === 'children'" class="chips-edit-container" @click.stop>
                  <div class="chips-container">
                    <span
                      v-for="cid in sortChildIdsByBirth(person.children_ids, getPersonById)"
                      :key="cid"
                      class="table-chip child-chip"
                    >
                      <span class="chip-label" @click.stop="emit('select-by-id', cid)">
                        {{ getPersonShortName(cid) }}
                      </span>
                      <button
                        type="button"
                        class="chip-remove-btn"
                        :data-tooltip="t('unlink_child_btn')"
                        @click.stop="handleUnlinkChild(person, cid)"
                      >
                        ✕
                      </button>
                    </span>
                    <button
                      type="button"
                      class="btn-chip-add"
                      :data-tooltip="t('btn_add_child')"
                      @click.stop="toggleAddPopover('child', person.id)"
                    >
                      ➕
                    </button>
                  </div>
                  <div
                    v-if="activePopover?.type === 'child' && activePopover?.personId === person.id"
                    class="relation-popover"
                    @click.stop
                  >
                    <div class="popover-header">
                      <span>{{ t('btn_add_child') }}</span>
                      <button type="button" class="btn-popover-close" @click="activePopover = null">✕</button>
                    </div>
                    <div class="popover-body">
                      <input
                        v-model="popoverSearch"
                        type="text"
                        :placeholder="t('search_placeholder')"
                        class="popover-search-input"
                        autofocus
                      />
                      <div class="popover-candidates-list">
                        <div
                          v-for="cand in getFilteredChildCandidates(person)"
                          :key="cand.id"
                          class="popover-candidate-item"
                          :class="{ selected: popoverCandidateId === cand.id }"
                          @click="popoverCandidateId = cand.id"
                        >
                          {{ cand.surname || '' }}, {{ cand.given_name || 'N.N.' }}
                          <small class="text-muted">({{ cand.id }})</small>
                        </div>
                      </div>
                      <button
                        type="button"
                        class="btn-popover-confirm"
                        :disabled="!popoverCandidateId"
                        @click="confirmAddChild(person.id)"
                      >
                        {{ t('btn_add_child') }}
                      </button>
                    </div>
                  </div>
                </div>

                <!-- Alternativnamen Bearbeitung (Inline-Popover) -->
                <div v-else-if="col.key === 'alt_names_summary'" class="chips-edit-container" @click.stop>
                  <div class="chips-container">
                    <span
                      v-for="nm in person.alt_names || []"
                      :key="nm.id"
                      class="table-chip alt-name-table-chip"
                      :data-tooltip="getAltNameChipTooltip(nm)"
                    >
                      <span class="chip-label" @click.stop="openAltNamePopover(person.id, nm)">
                        {{ formatAltNameChipText(nm) }}
                      </span>
                      <button
                        v-if="!nm.is_primary"
                        type="button"
                        class="chip-remove-btn"
                        :data-tooltip="t('delete_btn')"
                        @click.stop="handleDeleteAltName(nm)"
                      >
                        ✕
                      </button>
                    </span>
                    <button
                      type="button"
                      class="btn-chip-add"
                      :data-tooltip="t('ged7_add_alt_name_btn')"
                      @click.stop="openAltNamePopover(person.id)"
                    >
                      ➕
                    </button>
                  </div>
                  <div
                    v-if="activePopover?.type === 'alt_name' && activePopover?.personId === person.id"
                    class="relation-popover alt-name-popover"
                    @click.stop
                  >
                    <div class="popover-header">
                      <span>🏷️ {{ altNameEditId ? t('ged7_edit_alt_name_title') : t('ged7_add_alt_name_btn') }}</span>
                      <button type="button" class="btn-popover-close" @click="activePopover = null">✕</button>
                    </div>
                    <div class="popover-body alt-name-popover-body">
                      <select
                        v-model="altNameEditType"
                        class="popover-search-input"
                        :data-tooltip="getNameTypeTooltip(altNameEditType)"
                      >
                        <option value="MAIDEN">{{ getNameTypeLabel('MAIDEN') }}</option>
                        <option value="MARRIED">{{ getNameTypeLabel('MARRIED') }}</option>
                        <option value="BIRTH">{{ getNameTypeLabel('BIRTH') }}</option>
                        <option value="AKA">{{ getNameTypeLabel('AKA') }}</option>
                        <option value="PROFESSIONAL">{{ getNameTypeLabel('PROFESSIONAL') }}</option>
                        <option value="IMMIGRANT">{{ getNameTypeLabel('IMMIGRANT') }}</option>
                        <option value="OTHER">{{ getNameTypeLabel('OTHER') }}</option>
                      </select>
                      <div v-if="getNameTypeTooltip(altNameEditType)" class="alt-name-type-hint">
                        ℹ️ {{ getNameTypeTooltip(altNameEditType) }}
                      </div>
                      <input
                        v-if="altNameEditType === 'OTHER'"
                        v-model="altNameEditTypePhrase"
                        type="text"
                        class="popover-search-input"
                        :placeholder="t('ged7_name_type_phrase_placeholder')"
                      />
                      <input
                        v-model="altNameEditGiven"
                        type="text"
                        class="popover-search-input"
                        :placeholder="t('col_given')"
                      />
                      <input
                        v-model="altNameEditSurname"
                        type="text"
                        class="popover-search-input"
                        :placeholder="t('col_surname')"
                      />
                      <input
                        v-model="altNameEditNick"
                        type="text"
                        class="popover-search-input"
                        :placeholder="t('ged7_nickname_placeholder')"
                      />
                      <button
                        type="button"
                        class="btn-popover-confirm"
                        :disabled="!altNameEditGiven.trim() && !altNameEditSurname.trim() && !altNameEditNick.trim()"
                        @click="confirmSaveAltName(person.id)"
                      >
                        💾 {{ t('save_btn') }}
                      </button>
                    </div>
                  </div>
                </div>

                <div v-else-if="col.key === 'id'" class="xref-input-wrapper" @click.stop>
                  <input
                    :value="getPersonAttr(editedPersons.get(person.id)!, col.key) ?? ''"
                    @input="
                      setPersonAttr(
                        editedPersons.get(person.id)!,
                        col.key,
                        ($event.target as HTMLInputElement).value
                      )
                    "
                    @focus="activeIdField = 'table-' + person.id"
                    @blur="activeIdField = null"
                    :class="{ 'input-warning': !isValidGedcomXref(editedPersons.get(person.id)?.id) }"
                    :placeholder="t('field_required')"
                    class="w-100"
                  />
                  <div
                    v-if="activeIdField === 'table-' + person.id"
                    class="xref-tooltip"
                    @mousedown.prevent
                  >
                    <div class="xref-tooltip-header">
                      <span>📌 {{ t('xref_tooltip_title') }}</span>
                      <span
                        :class="
                          isValidGedcomXref(editedPersons.get(person.id)?.id)
                            ? 'xref-badge-valid'
                            : 'xref-badge-invalid'
                        "
                      >
                        {{
                          isValidGedcomXref(editedPersons.get(person.id)?.id)
                            ? '✓ ' + t('xref_valid')
                            : '⚠️ ' + t('xref_invalid')
                        }}
                      </span>
                    </div>
                    <div class="xref-tooltip-body">
                      {{ t('xref_tooltip_desc') }}
                    </div>
                  </div>
                </div>
                <DateInput
                  v-else-if="col.isDate || col.key.includes('date')"
                  :modelValue="getPersonAttr(editedPersons.get(person.id)!, col.key) ?? ''"
                  @update:modelValue="setPersonAttr(editedPersons.get(person.id)!, col.key, $event)"
                  @click.stop
                />
                <input
                  v-else
                  :value="getPersonAttr(editedPersons.get(person.id)!, col.key) ?? ''"
                  @input="
                    setPersonAttr(
                      editedPersons.get(person.id)!,
                      col.key,
                      ($event.target as HTMLInputElement).value
                    )
                  "
                  @click.stop
                />
              </template>
              <template v-else>
                <span :data-tooltip="t('ged7_locked_table_hint')">
                  <template v-if="col.key === 'surname'">🔐 </template>
                  {{ getPersonAttr(person, col.key) || '-' }}
                </span>
              </template>
            </td>
          </template>
        </tr>
        <tr v-if="displayPersons.length === 0">
          <td :colspan="Math.max(activeTableColumns.length, 1)" class="empty">
            {{ t('no_data') }}
          </td>
        </tr>
      </tbody>
    </table>
    </div>

    <div
      v-if="colDragState?.active"
      class="table-col-drag-ghost"
      :style="{ left: colDragState.pointerX + 14 + 'px', top: colDragState.pointerY - 18 + 'px' }"
    >
      <svg viewBox="0 0 12 16" width="11" height="14" aria-hidden="true">
        <circle cx="3.5" cy="3.5" r="1.25" />
        <circle cx="8.5" cy="3.5" r="1.25" />
        <circle cx="3.5" cy="8" r="1.25" />
        <circle cx="8.5" cy="8" r="1.25" />
        <circle cx="3.5" cy="12.5" r="1.25" />
        <circle cx="8.5" cy="12.5" r="1.25" />
      </svg>
      <span>{{ colDragState.label }}</span>
    </div>

    <!-- Paginierungs-Leiste -->
    <div class="pagination-bar" v-if="displayPersons.length > 0">
      <div class="pagination-info">
        {{
          t('showing_entries', {
            start: pageSize === -1 ? 1 : Math.min((currentPage - 1) * pageSize + 1, totalEntries),
            end: pageSize === -1 ? totalEntries : Math.min(currentPage * pageSize, totalEntries),
            total: totalEntries,
          })
        }}
      </div>
      <div class="pagination-controls" v-if="pageSize !== -1 && totalPages > 1">
        <button
          type="button"
          class="btn-page"
          :disabled="currentPage <= 1"
          @click="currentPage = 1"
          :data-tooltip="t('table_page_first')"
        >
          ««
        </button>
        <button
          type="button"
          class="btn-page"
          :disabled="currentPage <= 1"
          @click="currentPage--"
          :data-tooltip="t('table_page_prev')"
        >
          ‹
        </button>
        <span class="page-indicator">
          {{ t('page_x_of_y', { page: currentPage, total: totalPages }) }}
        </span>
        <button
          type="button"
          class="btn-page"
          :disabled="currentPage >= totalPages"
          @click="currentPage++"
          :data-tooltip="t('table_page_next')"
        >
          ›
        </button>
        <button
          type="button"
          class="btn-page"
          :disabled="currentPage >= totalPages"
          @click="currentPage = totalPages"
          :data-tooltip="t('table_page_last')"
        >
          »»
        </button>
      </div>
      <div class="pagination-size">
        <label>{{ t('page_size') }}:</label>
        <select v-model.number="pageSize" @change="currentPage = 1" class="page-size-select">
          <option :value="50">50</option>
          <option :value="100">100</option>
          <option :value="250">250</option>
          <option :value="500">500</option>
          <option :value="-1">{{ t('all_entries') }}</option>
        </select>
      </div>
    </div>
  </div>
</template>

<style scoped>
.table-view-wrapper {
  flex: 1;
  min-width: 0;
  height: 100%;
  display: flex;
  flex-direction: column;
  background: #ffffff;
  overflow: hidden;
}

.table-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  padding: 0.55rem 1rem;
  background: #f8fafc;
  border-bottom: 1px solid #e2e8f0;
  flex-shrink: 0;
  flex-wrap: wrap;
}

.toolbar-filters-left {
  display: flex;
  align-items: center;
  gap: 0.65rem;
  flex: 1;
  min-width: 0;
  flex-wrap: wrap;
}

.quick-search-box {
  position: relative;
  display: flex;
  align-items: center;
  flex: 1;
  min-width: 220px;
  max-width: 420px;
}

.table-branch-filter-bar {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.branch-filter-wrapper {
  position: relative;
}

.btn-branch-filter {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 0.36rem 0.68rem;
  border: 1px solid #cbd5e1;
  border-radius: 7px;
  background: #ffffff;
  color: #1e293b;
  font-size: 0.8rem;
  font-weight: 600;
  cursor: pointer;
  max-width: 300px;
}

.btn-branch-filter:hover,
.btn-branch-filter.open {
  border-color: #93c5fd;
  background: #eff6ff;
}

.btn-branch-filter.active {
  border-color: #0284c7;
  background: #e0f2fe;
  color: #0c4a6e;
}

.branch-filter-btn-text {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.btn-branch-filter .caret {
  font-size: 0.72rem;
  opacity: 0.75;
}

.branch-filter-dropdown {
  position: absolute;
  top: calc(100% + 4px);
  left: 0;
  min-width: 280px;
  max-width: 390px;
  max-height: 310px;
  overflow-y: auto;
  background: #ffffff;
  border: 1px solid #cbd5e1;
  border-radius: 8px;
  box-shadow: 0 10px 24px rgba(15, 23, 42, 0.14);
  list-style: none;
  margin: 0;
  padding: 4px 0;
  z-index: 40;
}

.branch-filter-item {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 0.42rem 0.75rem;
  font-size: 0.79rem;
  color: #1e293b;
  cursor: pointer;
  border-bottom: 1px solid #f1f5f9;
}

.branch-filter-item:last-child {
  border-bottom: none;
}

.branch-filter-item:hover {
  background: #eff6ff;
}

.branch-filter-item.selected {
  background: #e0f2fe;
  font-weight: 700;
}

.branch-color-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  flex-shrink: 0;
  display: inline-block;
}

.branch-color-dot.unassigned {
  border: 1.5px dashed #94a3b8;
  background: transparent;
}

.bf-short,
.table-branch-short {
  font-size: 0.68rem;
  font-weight: 700;
  background: #e0f2fe;
  color: #0369a1;
  padding: 1px 5px;
  border-radius: 4px;
  flex-shrink: 0;
}

.partner-code-cell {
  font-size: 0.78rem;
  font-weight: 600;
  color: #9a3412;
  background: #fff7ed;
  border: 1px solid #fed7aa;
  padding: 1px 6px;
  border-radius: 4px;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
}

.bf-label {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.bf-code {
  font-size: 0.72rem;
  color: #64748b;
  flex-shrink: 0;
}

.bf-count {
  font-size: 0.69rem;
  font-weight: 700;
  color: #475569;
  background: #f1f5f9;
  padding: 1px 6px;
  border-radius: 999px;
  flex-shrink: 0;
}

.branch-sub-toggle {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-size: 0.76rem;
  font-weight: 600;
  color: #334155;
  background: #ffffff;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  padding: 0.28rem 0.55rem;
  cursor: pointer;
  user-select: none;
}

.branch-table-cell {
  display: inline-flex;
  align-items: center;
}

.table-branch-badge {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 2px 7px;
  border-radius: 999px;
  border: 1px solid #e2e8f0;
  background: #f8fafc;
  font-size: 0.74rem;
  font-weight: 600;
  color: #1e293b;
  max-width: 170px;
}

.table-branch-name {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.search-icon {
  position: absolute;
  left: 0.65rem;
  font-size: 0.85rem;
  color: #64748b;
  pointer-events: none;
}

.quick-search-input {
  width: 100%;
  padding: 0.4rem 2rem 0.4rem 2.1rem;
  border: 1px solid #cbd5e1;
  border-radius: 7px;
  font-size: 0.83rem;
  background: #ffffff;
  color: #0f172a;
  transition: border-color 0.15s, box-shadow 0.15s;
}

.quick-search-input:focus {
  outline: none;
  border-color: #2563eb;
  box-shadow: 0 0 0 2px rgba(37, 99, 235, 0.15);
}

.btn-clear-search {
  position: absolute;
  right: 0.4rem;
  background: transparent;
  border: none;
  color: #94a3b8;
  cursor: pointer;
  font-size: 0.8rem;
  padding: 2px 5px;
  border-radius: 4px;
}

.btn-clear-search:hover {
  color: #334155;
  background: #f1f5f9;
}

.btn-clear-all-filters {
  background: #fee2e2;
  color: #b91c1c;
  border: 1px solid #fecaca;
  border-radius: 6px;
  padding: 0.35rem 0.75rem;
  font-size: 0.78rem;
  font-weight: 700;
  cursor: pointer;
  transition: all 0.15s;
}

.btn-clear-all-filters:hover {
  background: #fecaca;
}

.person-ids-filter-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 0.3rem 0.65rem;
  border-radius: 999px;
  background: #fef3c7;
  border: 1px solid #fcd34d;
  color: #92400e;
  font-size: 0.78rem;
  font-weight: 600;
  white-space: nowrap;
}

.btn-clear-ids-pill {
  border: none;
  background: transparent;
  color: #92400e;
  cursor: pointer;
  font-size: 0.78rem;
  line-height: 1;
  padding: 0 2px;
  border-radius: 4px;
}

.btn-clear-ids-pill:hover {
  background: rgba(146, 64, 14, 0.14);
}

.table-scroll-area {
  flex: 1;
  min-height: 0;
  overflow: auto;
}

table {
  width: 100%;
  border-collapse: separate;
  border-spacing: 0;
  text-align: left;
}

th,
td {
  padding: 0.5rem 0.75rem;
  border-bottom: 1px solid #e2e8f0;
  font-size: 0.84rem;
  color: #1e293b;
}

th {
  background-color: #f8fafc;
  font-weight: 700;
  color: #334155;
  position: sticky;
  top: 0;
  z-index: 5;
  vertical-align: top;
  border-bottom: 2px solid #cbd5e1;
}

.th-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 0.35rem;
  cursor: pointer;
  padding-bottom: 4px;
  margin-bottom: 4px;
  font-size: 0.8rem;
  white-space: nowrap;
  user-select: none;
}

.th-header:hover {
  color: #0f172a;
}

.th-header:active {
  cursor: grabbing;
}

th.is-col-dragging {
  opacity: 0.45;
  background: #eff6ff;
}

th.col-drop-before {
  box-shadow: inset 3px 0 0 0 #2563eb;
}

th.col-drop-after {
  box-shadow: inset -3px 0 0 0 #2563eb;
}

.table-col-drag-ghost {
  position: fixed;
  z-index: 10050;
  pointer-events: none;
  display: inline-flex;
  align-items: center;
  gap: 7px;
  padding: 6px 12px;
  background: #ffffff;
  color: #0f172a;
  border: 1.5px solid #2563eb;
  border-radius: 8px;
  box-shadow: 0 8px 20px rgba(15, 23, 42, 0.18);
  font-size: 0.82rem;
  font-weight: 600;
  white-space: nowrap;
}

.table-col-drag-ghost svg {
  fill: #2563eb;
  flex-shrink: 0;
}

.sort-icon {
  color: #94a3b8;
  font-size: 0.74rem;
}

.sort-icon.active {
  color: #2563eb;
}

.filter-controls {
  font-weight: normal;
}

.filter-inp,
.filter-sel {
  width: 100%;
  box-sizing: border-box;
  font-size: 0.76rem;
  padding: 0.26rem 0.45rem;
  border: 1px solid #cbd5e1;
  border-radius: 5px;
  background: #ffffff;
  color: #0f172a;
}

.filter-inp:focus,
.filter-sel:focus {
  outline: none;
  border-color: #2563eb;
}

.date-filter-wrapper {
  position: relative;
}

.btn-date-filter-trigger {
  width: 100%;
  text-align: left;
  background: #ffffff;
  color: #475569;
  border: 1px solid #cbd5e1;
  border-radius: 5px;
  padding: 0.25rem 0.5rem;
  font-size: 0.75rem;
  font-weight: 600;
  cursor: pointer;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.btn-date-filter-trigger:hover {
  border-color: #94a3b8;
  background: #f8fafc;
}

.btn-date-filter-trigger.active {
  background: #eff6ff;
  border-color: #3b82f6;
  color: #1d4ed8;
}

.date-filter-popover {
  position: absolute;
  top: calc(100% + 4px);
  left: 0;
  z-index: 120;
  background: #ffffff;
  border: 1px solid #cbd5e1;
  border-radius: 8px;
  box-shadow: 0 10px 24px rgba(15, 23, 42, 0.16);
  padding: 0.65rem;
  min-width: 220px;
}

.date-popover-body {
  display: flex;
  flex-direction: column;
  gap: 0.45rem;
}

.date-popover-actions {
  display: flex;
  justify-content: flex-end;
  gap: 0.4rem;
  margin-top: 0.2rem;
}

.btn-date-clear {
  background: #f1f5f9;
  color: #475569;
  border: 1px solid #cbd5e1;
  border-radius: 5px;
  padding: 0.28rem 0.55rem;
  font-size: 0.75rem;
  font-weight: 600;
  cursor: pointer;
}

.gen-filter-popover {
  min-width: 210px;
}

.gen-popover-bulk {
  display: flex;
  gap: 0.35rem;
  margin-bottom: 0.45rem;
}

.btn-gen-bulk {
  flex: 1;
  background: #f8fafc;
  color: #475569;
  border: 1px solid #cbd5e1;
  border-radius: 4px;
  padding: 0.2rem 0.45rem;
  font-size: 0.72rem;
  font-weight: 600;
  cursor: pointer;
}

.btn-gen-bulk:hover:not(:disabled) {
  background: #e2e8f0;
  color: #0f172a;
}

.btn-gen-bulk:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.gen-popover-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
  max-height: 220px;
  overflow-y: auto;
  margin-bottom: 0.45rem;
  padding-right: 2px;
}

.gen-popover-option {
  display: flex;
  align-items: center;
  gap: 0.45rem;
  padding: 0.28rem 0.4rem;
  border-radius: 5px;
  font-size: 0.78rem;
  color: #1e293b;
  cursor: pointer;
  user-select: none;
  font-weight: 500;
}

.gen-popover-option:hover {
  background: #f1f5f9;
}

.gen-popover-option.selected {
  background: #eff6ff;
  color: #1d4ed8;
  font-weight: 600;
}

.gen-popover-option input[type="checkbox"] {
  accent-color: #2563eb;
  margin: 0;
  cursor: pointer;
}

.gen-opt-label {
  flex: 1;
  white-space: nowrap;
}

.gen-opt-count {
  font-size: 0.7rem;
  font-weight: 600;
  color: #64748b;
  background: #f1f5f9;
  padding: 0.05rem 0.4rem;
  border-radius: 999px;
}

.gen-popover-option.selected .gen-opt-count {
  background: #dbeafe;
  color: #1d4ed8;
}

.gen-popover-empty {
  font-size: 0.76rem;
  color: #64748b;
  padding: 0.4rem 0.2rem 0.6rem;
  line-height: 1.35;
}

.w-100 {
  width: 100%;
  padding: 0.35rem 0.45rem;
  border: 1px solid #cbd5e1;
  border-radius: 5px;
  box-sizing: border-box;
}

tr {
  cursor: pointer;
  transition: background-color 0.1s;
}

tbody tr:hover {
  background-color: #f8fafc;
}

tbody tr.active {
  background-color: #eff6ff !important;
}

tbody tr.active td:first-child {
  box-shadow: inset 3px 0 0 #2563eb;
}

.empty {
  text-align: center;
  padding: 2.5rem 1rem;
  color: #64748b;
  font-size: 0.9rem;
}
.save-error-banner {
  background: #ffcdd2;
  color: #b71c1c;
  border: 1px solid #e57373;
  padding: 10px 14px;
  border-radius: 4px;
  font-size: 0.95rem;
  margin-bottom: 12px;
  font-weight: bold;
  display: flex;
  justify-content: space-between;
  align-items: center;
}
.btn-close-sm {
  background: transparent;
  border: none;
  font-size: 1rem;
  cursor: pointer;
  color: #b71c1c;
  font-weight: bold;
  padding: 0 4px;
}
.input-warning {
  border: 2px solid #e67e22 !important;
  box-shadow: 0 0 6px rgba(230, 126, 34, 0.4) !important;
  background-color: #fffaf0 !important;
}
.xref-input-wrapper {
  position: relative;
  display: block;
  width: 100%;
}
.xref-tooltip {
  position: absolute;
  top: 100%;
  left: 0;
  z-index: 1000;
  min-width: 290px;
  max-width: 350px;
  margin-top: 5px;
  padding: 8px 12px;
  background: #2c3e50;
  color: #ecf0f1;
  border-radius: 6px;
  font-size: 0.78rem;
  line-height: 1.4;
  box-shadow: 0 4px 14px rgba(0, 0, 0, 0.28);
  pointer-events: auto;
  text-align: left;
}
.xref-tooltip-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 8px;
  margin-bottom: 5px;
  padding-bottom: 4px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.15);
  font-weight: 600;
}
.xref-tooltip-body {
  font-size: 0.74rem;
  color: #bdc3c7;
}
.xref-badge-valid {
  color: #2ecc71;
  font-weight: bold;
  font-size: 0.75rem;
}
.xref-badge-invalid {
  color: #e67e22;
  font-weight: bold;
  font-size: 0.75rem;
}

/* Relationale Spalten-Stile */
.btn-relation-link {
  background: none;
  border: none;
  color: #2980b9;
  font-size: 0.85rem;
  padding: 0;
  text-align: left;
  cursor: pointer;
  text-decoration: underline;
  display: inline-block;
}
.btn-relation-link:hover {
  color: #1a5276;
}
.text-muted {
  color: #95a5a6;
}
.chips-container {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  align-items: center;
}
.chips-edit-container {
  position: relative;
  display: inline-block;
  width: 100%;
}
.partner-mode-toggle {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 0.25rem;
  margin-bottom: 0.35rem;
}
.partner-mode-btn {
  border: 1px solid #cbd5e1;
  background: #ffffff;
  color: #475569;
  border-radius: 5px;
  padding: 0.22rem 0.35rem;
  font-size: 0.74rem;
  font-weight: 600;
  cursor: pointer;
  transition: background-color 0.15s, color 0.15s, border-color 0.15s;
}
.partner-mode-btn.active {
  background: #e0f2fe;
  color: #0369a1;
  border-color: #7dd3fc;
}
.alt-name-table-chip {
  background: #f0f9ff;
  border-color: #bae6fd;
  color: #0369a1;
}
.alt-name-popover {
  min-width: 240px;
}
.alt-name-popover-body {
  display: flex;
  flex-direction: column;
  gap: 5px;
}
.alt-name-type-hint {
  font-size: 0.71rem;
  line-height: 1.3;
  color: #475569;
  background: #f1f5f9;
  border-radius: 4px;
  padding: 3px 6px;
}
.table-chip {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 2px 7px;
  border-radius: 12px;
  font-size: 0.78rem;
  white-space: nowrap;
  background: #edf2f7;
  border: 1px solid #cbd5e0;
}
.spouse-chip {
  background: #fef3c7;
  border-color: #f59e0b;
  color: #92400e;
}
.child-chip {
  background: #dbeafe;
  border-color: #3b82f6;
  color: #1e40af;
}
.chip-label {
  cursor: pointer;
}
.chip-label:hover {
  text-decoration: underline;
}
.chip-remove-btn {
  background: transparent;
  border: none;
  cursor: pointer;
  color: #dc2626;
  font-size: 0.75rem;
  padding: 0 2px;
  line-height: 1;
  font-weight: bold;
}
.chip-remove-btn:hover {
  color: #991b1b;
}
.btn-chip-add {
  background: #e2e8f0;
  border: 1px dashed #94a3b8;
  border-radius: 10px;
  padding: 1px 6px;
  font-size: 0.72rem;
  cursor: pointer;
}
.btn-chip-add:hover {
  background: #cbd5e1;
}

/* Edit-Zelle für Eltern */
.relation-cell-edit {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 4px;
  background: #f8f9fa;
  border: 1px solid #dcdde1;
  border-radius: 4px;
  padding: 2px 6px;
}
.relation-text-box {
  font-size: 0.82rem;
  color: #2c3e50;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  max-width: 160px;
}
.btn-edit-rel-cell {
  background: transparent;
  border: none;
  cursor: pointer;
  font-size: 0.8rem;
  padding: 0 2px;
}
.btn-edit-rel-cell:hover {
  transform: scale(1.15);
}

/* Relationen Popover */
.relation-popover {
  position: absolute;
  top: 100%;
  left: 0;
  z-index: 100;
  margin-top: 4px;
  background: white;
  border: 1px solid #cbd5e0;
  border-radius: 6px;
  box-shadow: 0 6px 16px rgba(0, 0, 0, 0.22);
  padding: 8px;
  min-width: 260px;
  max-width: 340px;
}
.popover-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 6px;
  font-weight: bold;
  font-size: 0.82rem;
  color: #2c3e50;
  border-bottom: 1px solid #edf2f7;
  padding-bottom: 4px;
}
.btn-popover-close {
  background: none;
  border: none;
  cursor: pointer;
  color: #718096;
  font-weight: bold;
  font-size: 0.9rem;
}
.popover-body {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.popover-search-input {
  font-size: 0.8rem;
  padding: 4px 6px;
  border: 1px solid #3498db;
  border-radius: 4px;
  width: 100%;
  box-sizing: border-box;
}
.popover-candidates-list {
  max-height: 180px;
  overflow-y: auto;
  border: 1px solid #edf2f7;
  border-radius: 4px;
  display: flex;
  flex-direction: column;
}
.popover-candidate-item {
  padding: 5px 8px;
  font-size: 0.8rem;
  cursor: pointer;
  border-bottom: 1px solid #f1f2f6;
  text-align: left;
}
.popover-candidate-item:hover {
  background-color: #ebf5fb;
}
.popover-candidate-item.selected {
  background-color: #3498db;
  color: white;
}
.popover-candidate-item.selected small {
  color: #ecf0f1;
}
.btn-popover-confirm {
  background: #3b82f6;
  color: white;
  border: none;
  border-radius: 4px;
  padding: 5px 8px;
  font-size: 0.8rem;
  font-weight: bold;
  cursor: pointer;
  margin-top: 2px;
}
.btn-popover-confirm:hover:not(:disabled) {
  background: #2563eb;
}
.btn-popover-confirm:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

/* Paginierung */
.pagination-bar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 0.5rem 1rem;
  background-color: #f8fafc;
  border-top: 1px solid #e2e8f0;
  font-size: 0.82rem;
  color: #334155;
  flex-wrap: wrap;
  gap: 8px;
  flex-shrink: 0;
}
.pagination-info {
  font-size: 0.8rem;
  color: #64748b;
  font-weight: 500;
}
.pagination-controls {
  display: flex;
  align-items: center;
  gap: 6px;
}
.btn-page {
  padding: 0.25rem 0.55rem;
  background-color: #ffffff;
  border: 1px solid #cbd5e1;
  border-radius: 5px;
  color: #334155;
  cursor: pointer;
  font-size: 0.78rem;
  font-weight: 700;
  transition: all 0.15s;
}
.btn-page:hover:not(:disabled) {
  background-color: #2563eb;
  color: #ffffff;
  border-color: #1d4ed8;
}
.btn-page:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}
.page-indicator {
  font-size: 0.8rem;
  font-weight: 700;
  padding: 0 4px;
  color: #0f172a;
}
.pagination-size {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 0.8rem;
  color: #475569;
}
.page-size-select {
  padding: 0.22rem 0.45rem;
  border: 1px solid #cbd5e1;
  border-radius: 5px;
  background-color: #ffffff;
  color: #0f172a;
  font-size: 0.8rem;
}
</style>
