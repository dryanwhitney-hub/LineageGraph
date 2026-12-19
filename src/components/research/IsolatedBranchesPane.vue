<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import type { Person } from '../../composables/usePersons';
import type {
  IsolatedBranchDto,
  IsolatedBranchStatus,
  IsolatedBranchesResultDto,
  MatchReasonItem,
  SuggestedConnection,
} from '../../types/research';
import IsolatedArchipelagoMap from './IsolatedArchipelagoMap.vue';
import IsolatedBranchMiniGraph from './IsolatedBranchMiniGraph.vue';

const props = defineProps<{
  data: IsolatedBranchesResultDto | null;
  isLoading: boolean;
  error: string | null;
  persons: Person[];
  onlyWithSuggestions?: boolean;
}>();

const emit = defineEmits<{
  (e: 'update:onlyWithSuggestions', val: boolean): void;
  (e: 'refresh-isolated'): void;
  (e: 'update-branch-state', branch: IsolatedBranchDto, status: IsolatedBranchStatus, notes?: string | null): void;
  (e: 'analyze-branch', branch: IsolatedBranchDto, displayLabel: string): void;
  (e: 'navigate-tree', personId: string): void;
  (e: 'navigate-table-branch', branch: IsolatedBranchDto, displayLabel: string): void;
  (e: 'open-details', personId: string): void;
  (e: 'request-delete-branch', branch: IsolatedBranchDto, displayLabel: string): void;
  (e: 'request-delete-persons-batch', personIds: string[], label: string): void;
  (e: 'request-merge-persons', targetId: string, sourceId: string): void;
  (e: 'request-link-persons', payload: {
    isolatedPersonId: string;
    mainPersonId: string;
    relation: 'main_is_parent' | 'isolated_is_parent' | 'spouse';
  }): void;
}>();

const { t } = useI18n();

// Filter, sort & view states
const filterBranchType = ref<'all' | 'multi_gen' | 'large' | 'small' | 'single' | 'configured'>('all');
const filterGenMode = ref<'all' | 'exact_1' | 'le_n' | 'ge_n' | 'exact_n'>('all');
const filterGenN = ref<number>(2);
const filterBranchStatus = ref<'open' | 'all' | 'resolved'>('open');
const sortMode = ref<'size' | 'confidence' | 'depth' | 'earliest' | 'name'>('size');
const filterSearchBranch = ref<string>('');
const viewMode = ref<'split' | 'singletons'>('split');
const showArchipelagoMap = ref<boolean>(true);

// Master-Detail selection & inspector local state
const selectedBranchId = ref<number | null>(null);
const inspectingConnectionKey = ref<string | null>(null);
const showAllPersonsInInspector = ref<boolean>(false);
const inspectorPersonSearch = ref<string>('');
const editingNotes = ref<boolean>(false);
const notesDraft = ref<string>('');

// Singleton table multi-select
const selectedSingletonIds = ref<Set<string>>(new Set());

const personById = computed(() => {
  const map = new Map<string, Person>();
  for (const p of props.persons) {
    map.set(p.id, p);
  }
  return map;
});

function formatPersonName(p: Person | undefined | null): string {
  if (!p) return '';
  const full = `${p.given_name || ''} ${p.surname || ''}`.trim();
  return full || p.id;
}

function formatBranchName(branch: IsolatedBranchDto): string {
  if (branch.name_kind === 'singleton') {
    return t('research.branchNameSingleton', { name: branch.name_value || branch.anchor_person_id });
  }
  if (branch.name_kind === 'surname' && branch.name_value) {
    return t('research.branchNameSurname', { surname: branch.name_value });
  }
  return t('research.branchNameUnnamed', { count: branch.person_count });
}

function formatPersonCount(count: number): string {
  return count === 1
    ? `1 ${t('research.isolatedPersonSingular', 'Person')}`
    : `${count} ${t('research.isolatedPersons', 'Personen')}`;
}

function formatGenerationCount(depth: number): string {
  return depth === 1
    ? `1 ${t('research.isolatedGenerationSingular', 'Generation')}`
    : `${depth} ${t('research.isolatedGenerations', 'Generationen')}`;
}

function formatYearRange(earliest: number | null, latest: number | null): string {
  if (earliest && latest) {
    return earliest === latest ? String(earliest) : `${earliest} – ${latest}`;
  }
  if (earliest) return String(earliest);
  if (latest) return String(latest);
  return '';
}

function formatReasonItem(item: MatchReasonItem): string {
  switch (item.code) {
    case 'same_surname':
      return t('research.reasonSameSurname', { name: item.text_param || '' });
    case 'phonetic_surname':
      return t('research.reasonPhoneticSurname', { name: item.text_param || '' });
    case 'alt_name_match':
      return t('research.reasonAltName', { name: item.text_param || '' });
    case 'given_name_exact':
      return t('research.reasonGivenExact');
    case 'given_name_partial':
      return t('research.reasonGivenPartial');
    case 'same_place':
      return t('research.reasonSamePlace', { place: item.text_param || '' });
    case 'birth_year_exact':
      return t('research.reasonBirthYearExact');
    case 'birth_year_close':
      return t('research.reasonBirthYearClose', { diff: item.diff_years ?? 0 });
    case 'generation_gap':
      return t('research.reasonGenerationGap', { diff: item.diff_years ?? 0 });
    case 'association_link':
      return item.text_param
        ? t('research.reasonAssociationRole', { role: item.text_param })
        : t('research.reasonAssociation');
    default:
      return item.text_param || item.code;
  }
}

function formatConnectionReasons(conn: SuggestedConnection): string {
  if (conn.reason_items && conn.reason_items.length > 0) {
    return conn.reason_items.map(formatReasonItem).join(' • ');
  }
  return conn.match_reason;
}

function suggestionKindLabel(kind: string): string {
  if (kind === 'association') return t('research.kindAssociation', 'Assoziation');
  if (kind === 'duplicate') return t('research.kindDuplicate', 'Duplikat');
  return t('research.kindRelationship', 'Verwandtschaft');
}

function suggestionKindIcon(kind: string): string {
  if (kind === 'association') return '🔗';
  if (kind === 'duplicate') return '🔀';
  return '🌿';
}

function suggestedRelationHint(conn: SuggestedConnection): string {
  switch (conn.suggested_relation) {
    case 'same_person':
      return t('research.relHintSamePerson', 'Vermutlich identische Person');
    case 'main_is_parent':
      return t('research.relHintMainIsParent', {
        parent: conn.main_person_name,
        child: conn.isolated_person_name,
      });
    case 'isolated_is_parent':
      return t('research.relHintIsoIsParent', {
        parent: conn.isolated_person_name,
        child: conn.main_person_name,
      });
    case 'sibling_or_spouse':
      return t('research.relHintSiblingOrSpouse', 'Gleiche Generation (Geschwister oder Partner)');
    case 'associated':
      return t('research.relHintAssociated', 'Über Ereignis/Rolle (z. B. Taufpate) verknüpft');
    default:
      return '';
  }
}

// 1-hop family context for Quick-Inspector
interface FamilyContext {
  person: Person | null;
  parents: string[];
  spouses: string[];
  children: string[];
}

function getFamilyContext(personId: string): FamilyContext {
  const p = personById.value.get(personId) || null;
  if (!p) return { person: null, parents: [], spouses: [], children: [] };

  const parentIds = new Set<string>(p.parent_ids || []);
  if (p.father_id) parentIds.add(p.father_id);
  if (p.mother_id) parentIds.add(p.mother_id);

  const parents = Array.from(parentIds)
    .map(id => formatPersonName(personById.value.get(id)))
    .filter(Boolean);

  const spouses = (p.spouses || [])
    .map(s => formatPersonName(personById.value.get(s.id)))
    .filter(Boolean);

  const children = (p.children_ids || [])
    .map(id => formatPersonName(personById.value.get(id)))
    .filter(Boolean);

  return { person: p, parents, spouses, children };
}

// Mini-Timeline percentage helper
const timelineBounds = computed(() => {
  const minY = props.data?.global_earliest_year ?? null;
  const maxY = props.data?.global_latest_year ?? null;
  if (minY === null || maxY === null || maxY <= minY) return null;
  const span = maxY - minY;
  const mainStart = props.data?.main_tree_earliest_year;
  const mainEnd = props.data?.main_tree_latest_year;
  return {
    minY,
    maxY,
    span,
    mainLeftPct: mainStart != null ? ((mainStart - minY) / span) * 100 : 0,
    mainWidthPct:
      mainStart != null && mainEnd != null
        ? Math.max(4, ((mainEnd - mainStart) / span) * 100)
        : 100,
  };
});

function getBranchTimelineStyle(branch: IsolatedBranchDto): { left: string; width: string } | null {
  const bounds = timelineBounds.value;
  if (!bounds) return null;
  const s = branch.earliest_year ?? branch.latest_year;
  const e = branch.latest_year ?? branch.earliest_year;
  if (s === null || e === null) return null;
  const leftPct = Math.max(0, Math.min(96, ((s - bounds.minY) / bounds.span) * 100));
  const widthPct = Math.max(4, Math.min(100 - leftPct, ((e - s) / bounds.span) * 100));
  return { left: `${leftPct}%`, width: `${widthPct}%` };
}

const totalBridgeCount = computed(() => {
  if (!props.data?.branches) return 0;
  return props.data.branches.reduce((acc, b) => acc + b.suggested_connections.length, 0);
});

const filteredBranches = computed<IsolatedBranchDto[]>(() => {
  if (!props.data?.branches) return [];
  let list = props.data.branches;

  // Type filter
  if (filterBranchType.value === 'configured') {
    list = list.filter(b => b.is_configured_tree);
  } else {
    // Unless user explicitly asks for configured trees or searches, keep configured trees visible under 'all'
    if (filterBranchType.value === 'multi_gen') {
      list = list.filter(b => !b.is_configured_tree && b.generation_depth >= 2);
    } else if (filterBranchType.value === 'large') {
      list = list.filter(b => !b.is_configured_tree && b.person_count > 5);
    } else if (filterBranchType.value === 'small') {
      list = list.filter(b => !b.is_configured_tree && b.person_count >= 2 && b.person_count <= 5);
    } else if (filterBranchType.value === 'single') {
      list = list.filter(b => !b.is_configured_tree && b.person_count === 1);
    }
  }

  // Status filter
  if (filterBranchStatus.value === 'open') {
    list = list.filter(b => b.status === 'open');
  } else if (filterBranchStatus.value === 'resolved') {
    list = list.filter(b => b.status === 'separate' || b.status === 'ignored');
  }

  // Only with suggestions
  if (props.onlyWithSuggestions) {
    list = list.filter(b => b.suggested_connections.length > 0);
  }

  // Generation filter
  const n = filterGenN.value || 1;
  if (filterGenMode.value === 'exact_1') {
    list = list.filter(b => b.generation_depth === 1);
  } else if (filterGenMode.value === 'le_n') {
    list = list.filter(b => b.generation_depth <= n);
  } else if (filterGenMode.value === 'ge_n') {
    list = list.filter(b => b.generation_depth >= n);
  } else if (filterGenMode.value === 'exact_n') {
    list = list.filter(b => b.generation_depth === n);
  }

  // Search query
  const q = filterSearchBranch.value.trim().toLowerCase();
  if (q) {
    list = list.filter(b =>
      formatBranchName(b).toLowerCase().includes(q) ||
      b.name.toLowerCase().includes(q) ||
      b.top_surnames.some(s => s.toLowerCase().includes(q)) ||
      b.top_places.some(p => p.toLowerCase().includes(q)) ||
      b.root_ancestors.some(r => r.name.toLowerCase().includes(q)) ||
      b.persons.some(p => p.name.toLowerCase().includes(q) || p.id.toLowerCase().includes(q)) ||
      (b.notes && b.notes.toLowerCase().includes(q))
    );
  }

  // Sort
  return [...list].sort((a, b) => {
    if (sortMode.value === 'confidence') {
      return (
        b.best_confidence_score - a.best_confidence_score ||
        b.person_count - a.person_count
      );
    }
    if (sortMode.value === 'depth') {
      return b.generation_depth - a.generation_depth || b.person_count - a.person_count;
    }
    if (sortMode.value === 'earliest') {
      return (a.earliest_year ?? 9999) - (b.earliest_year ?? 9999);
    }
    if (sortMode.value === 'name') {
      return formatBranchName(a).localeCompare(formatBranchName(b));
    }
    // default 'size': non-configured first, then largest
    if (a.is_configured_tree !== b.is_configured_tree) {
      return a.is_configured_tree ? 1 : -1;
    }
    return b.person_count - a.person_count || b.generation_depth - a.generation_depth;
  });
});

const singletonBranches = computed(() =>
  filteredBranches.value.filter(b => !b.is_configured_tree && b.person_count === 1)
);

const selectedBranch = computed<IsolatedBranchDto | null>(() => {
  if (!filteredBranches.value.length) return null;
  if (selectedBranchId.value !== null) {
    const found = filteredBranches.value.find(b => b.id === selectedBranchId.value);
    if (found) return found;
  }
  return filteredBranches.value[0];
});

watch(
  filteredBranches,
  list => {
    if (list.length === 0) {
      selectedBranchId.value = null;
    } else if (!list.some(b => b.id === selectedBranchId.value)) {
      selectedBranchId.value = list[0].id;
    }
  },
  { immediate: true }
);

watch(
  () => selectedBranch.value?.id,
  () => {
    inspectingConnectionKey.value = null;
    showAllPersonsInInspector.value = false;
    inspectorPersonSearch.value = '';
    editingNotes.value = false;
  }
);

const activeInspectedIsolatedPersonId = computed<string | null>(() => {
  if (!inspectingConnectionKey.value || !selectedBranch.value) return null;
  const match = selectedBranch.value.suggested_connections.find(
    c => `${c.isolated_person_id}_${c.main_person_id}` === inspectingConnectionKey.value
  );
  return match?.isolated_person_id ?? null;
});

const inspectorFilteredPersons = computed(() => {
  if (!selectedBranch.value) return [];
  const q = inspectorPersonSearch.value.trim().toLowerCase();
  const base = q
    ? selectedBranch.value.persons.filter(
        p =>
          p.name.toLowerCase().includes(q) ||
          p.id.toLowerCase().includes(q) ||
          (p.birth_place && p.birth_place.toLowerCase().includes(q)) ||
          (p.death_place && p.death_place.toLowerCase().includes(q))
      )
    : selectedBranch.value.persons;

  if (showAllPersonsInInspector.value || q) {
    return base;
  }
  return base.slice(0, 12);
});

function selectBranch(branchId: number) {
  selectedBranchId.value = branchId;
  viewMode.value = 'split';
}

function jumpToTargetIsland(branchId: number | null) {
  if (!branchId) return;
  if (!filteredBranches.value.some(b => b.id === branchId)) {
    filterBranchType.value = 'all';
    filterBranchStatus.value = 'all';
    filterGenMode.value = 'all';
    filterSearchBranch.value = '';
    emit('update:onlyWithSuggestions', false);
  }
  selectedBranchId.value = branchId;
  viewMode.value = 'split';
}

function toggleInspectConnection(conn: SuggestedConnection) {
  const key = `${conn.isolated_person_id}_${conn.main_person_id}`;
  inspectingConnectionKey.value = inspectingConnectionKey.value === key ? null : key;
}

function handleStatusSelect(branch: IsolatedBranchDto, val: string) {
  emit('update-branch-state', branch, val as IsolatedBranchStatus, branch.notes);
}

function startNotesEdit(branch: IsolatedBranchDto) {
  notesDraft.value = branch.notes || '';
  editingNotes.value = true;
}

function saveNotesEdit(branch: IsolatedBranchDto) {
  emit('update-branch-state', branch, (branch.status as IsolatedBranchStatus) || 'open', notesDraft.value);
  editingNotes.value = false;
}

function toggleSingletonSelection(personId: string) {
  const next = new Set(selectedSingletonIds.value);
  if (next.has(personId)) next.delete(personId);
  else next.add(personId);
  selectedSingletonIds.value = next;
}

const allSingletonsSelected = computed(() => {
  if (singletonBranches.value.length === 0) return false;
  return singletonBranches.value.every(b => selectedSingletonIds.value.has(b.anchor_person_id));
});

function toggleAllSingletons() {
  if (allSingletonsSelected.value) {
    selectedSingletonIds.value = new Set();
  } else {
    selectedSingletonIds.value = new Set(singletonBranches.value.map(b => b.anchor_person_id));
  }
}

function handleBatchDeleteSingletons() {
  const ids = Array.from(selectedSingletonIds.value).filter(id =>
    singletonBranches.value.some(b => b.anchor_person_id === id)
  );
  if (!ids.length) return;
  emit(
    'request-delete-persons-batch',
    ids,
    t('research.batchDeleteSingletonsLabel', { count: ids.length })
  );
  selectedSingletonIds.value = new Set();
}
</script>

<template>
  <div class="isolated-pane">
    <!-- Toolbar -->
    <div class="isolated-toolbar">
      <div class="toolbar-row">
        <!-- Zweig-Typ -->
        <div class="filter-group">
          <label class="filter-label">{{ t('research.filterBranchType', 'Zweig-Typ:') }}</label>
          <select v-model="filterBranchType" class="filter-select">
            <option value="all">{{ t('research.filterBranchAll', 'Alle Zweige & Inseln') }}</option>
            <option value="multi_gen">{{ t('research.filterBranchMultiGen', 'Mehrgenerationen (≥ 2 Gen.)') }}</option>
            <option value="large">{{ t('research.filterBranchLarge', 'Große Familien (> 5 Personen)') }}</option>
            <option value="small">{{ t('research.filterBranchSmall', 'Kleinfragmente (2–5 Personen)') }}</option>
            <option value="single">{{ t('research.filterBranchSingle', 'Nur Einzelpersonen (1 Person)') }}</option>
            <option
              v-if="(data?.configured_other_trees_count ?? 0) > 0"
              value="configured"
            >
              🌿 {{ t('research.filterBranchConfigured', 'Weitere Stammbäume') }} ({{ data?.configured_other_trees_count }})
            </option>
          </select>
        </div>

        <!-- Generationen -->
        <div class="filter-group">
          <label class="filter-label">📈 {{ t('research.filterGenLabel', 'Generationen:') }}</label>
          <select v-model="filterGenMode" class="filter-select">
            <option value="all">{{ t('research.filterGenAll', 'Alle Generationen') }}</option>
            <option value="exact_1">{{ t('research.filterGenExact1', '1 Generation (ohne Kinder)') }}</option>
            <option value="le_n">{{ t('research.filterGenLeN', 'Bis zu n Generationen (≤ n)') }}</option>
            <option value="ge_n">{{ t('research.filterGenGeN', 'Ab n Generationen (≥ n)') }}</option>
            <option value="exact_n">{{ t('research.filterGenExactN', 'Genau n Generationen (= n)') }}</option>
          </select>
          <input
            v-if="filterGenMode === 'le_n' || filterGenMode === 'ge_n' || filterGenMode === 'exact_n'"
            type="number"
            min="1"
            max="50"
            v-model.number="filterGenN"
            class="filter-input-number"
            :title="t('research.filterGenNPlaceholder', 'n')"
          />
        </div>

        <!-- Status -->
        <div class="filter-group">
          <label class="filter-label">{{ t('research.statusLabel', 'Status:') }}</label>
          <select v-model="filterBranchStatus" class="filter-select">
            <option value="open">{{ t('research.branchStatusOpen', 'Offen') }}</option>
            <option value="all">{{ t('research.statusAll', 'Alle Status') }}</option>
            <option value="resolved">{{ t('research.branchStatusResolved', 'Separat / Ignoriert') }}</option>
          </select>
        </div>

        <!-- Sortierung -->
        <div class="filter-group">
          <label class="filter-label">{{ t('research.sortLabel', 'Sortierung:') }}</label>
          <select v-model="sortMode" class="filter-select">
            <option value="size">{{ t('research.sortBranchSize', 'Personenanzahl') }}</option>
            <option value="confidence">{{ t('research.sortBranchConfidence', 'Bester Vorschlag (%)') }}</option>
            <option value="depth">{{ t('research.sortBranchDepth', 'Generationentiefe') }}</option>
            <option value="earliest">{{ t('research.sortBranchEarliest', 'Ältestes Jahr') }}</option>
            <option value="name">{{ t('research.sortName', 'Name (A–Z)') }}</option>
          </select>
        </div>

        <!-- Schnellfilter: Nur mit Vorschlägen -->
        <button
          type="button"
          class="btn-pill-toggle"
          :class="{ active: onlyWithSuggestions }"
          @click="emit('update:onlyWithSuggestions', !onlyWithSuggestions)"
        >
          💡 {{ t('research.onlyWithSuggestions', 'Nur mit Vorschlägen') }}
        </button>

        <!-- Archipel-Karte Toggle -->
        <button
          v-if="data && data.branches.length > 0"
          type="button"
          class="btn-pill-toggle"
          :class="{ active: showArchipelagoMap }"
          @click="showArchipelagoMap = !showArchipelagoMap"
        >
          🗺️ {{ t('research.archipelagoToggle', 'Archipel-Karte') }}
          <span v-if="totalBridgeCount > 0" class="mini-pill-count">{{ totalBridgeCount }}</span>
        </button>

        <!-- Ansichts-Umschalter: Master-Detail vs. Einzelpersonen-Tabelle -->
        <div class="view-mode-switch">
          <button
            type="button"
            class="vm-btn"
            :class="{ active: viewMode === 'split' }"
            @click="viewMode = 'split'"
          >
            🗂️ {{ t('research.viewMasterDetail', 'Insel-Inspektor') }}
          </button>
          <button
            type="button"
            class="vm-btn"
            :class="{ active: viewMode === 'singletons' }"
            @click="viewMode = 'singletons'"
          >
            👤 {{ t('research.viewSingletonsTable', 'Einzelpersonen') }}
            <span class="mini-pill-count">{{ singletonBranches.length }}</span>
          </button>
        </div>

        <!-- Suche -->
        <div class="search-wrap">
          <span class="search-icon">🔍</span>
          <input
            type="text"
            v-model="filterSearchBranch"
            :placeholder="t('research.filterSearchPlaceholder', 'Nachname, Ort oder Ahne suchen...')"
            class="search-input"
          />
          <button
            v-if="filterSearchBranch"
            type="button"
            @click="filterSearchBranch = ''"
            class="btn-clear-search"
          >
            ✕
          </button>
        </div>
      </div>
    </div>

    <!-- Main Body -->
    <main class="isolated-content">
      <div v-if="isLoading" class="state-box">
        <span class="spinner">↻</span>
        <p>{{ t('common.loading', 'Lade isolierte Zweige...') }}</p>
      </div>

      <div v-else-if="error" class="alert-error">
        <span>⚠️ {{ error }}</span>
        <button type="button" @click="emit('refresh-isolated')" class="btn-retry">
          {{ t('common.retry', 'Erneut versuchen') }}
        </button>
      </div>

      <div
        v-else-if="data && data.branches.length === 0"
        class="celebration-box"
      >
        <span class="celebration-icon">🎉</span>
        <h3>{{ t('research.noIsolatedBranchesFound', 'Keine isolierten Zweige gefunden') }}</h3>
        <p>{{ t('research.noIsolatedBranchesHint', 'Alle erfassten Personen sind lückenlos über Verwandtschaftsbeziehungen mit dem Hauptstamm verbunden.') }}</p>
      </div>

      <template v-else-if="data">
        <!-- Aufklappbare Archipel-Übersichtskarte -->
        <IsolatedArchipelagoMap
          v-if="showArchipelagoMap && filteredBranches.length > 0"
          :data="data"
          :visible-branches="filteredBranches"
          :selected-branch-id="selectedBranch?.id ?? null"
          :format-branch-name="formatBranchName"
          @select-branch="selectBranch"
        />

        <!-- Empty filter state -->
        <div v-if="filteredBranches.length === 0" class="state-box">
          <span class="empty-icon">🔎</span>
          <h3>{{ t('research.noBranchesMatchFilter', 'Keine Zweige entsprechen den gewählten Filterkriterien.') }}</h3>
        </div>

        <!-- MODE A: Einzelpersonen-Kompakttabelle mit Sammel-Löschung -->
        <div v-else-if="viewMode === 'singletons'" class="singletons-table-card">
          <div class="singletons-header">
            <div class="singletons-title">
              👤 {{ t('research.singletonsTableTitle', 'Isolierte Einzelpersonen') }} ({{ singletonBranches.length }})
            </div>
            <div class="singletons-bulk-actions">
              <button
                v-if="selectedSingletonIds.size > 0"
                type="button"
                class="btn-action btn-action-danger"
                @click="handleBatchDeleteSingletons"
              >
                🗑️ {{ t('research.deleteSelectedSingletons', { count: selectedSingletonIds.size }) }}
              </button>
            </div>
          </div>

          <div v-if="singletonBranches.length === 0" class="state-box compact">
            <p>{{ t('research.noSingletonsMatchFilter', 'Keine Einzelpersonen im aktuellen Filter.') }}</p>
          </div>

          <div v-else class="singletons-table-wrap">
            <table class="singletons-table">
              <thead>
                <tr>
                  <th class="col-check">
                    <input
                      type="checkbox"
                      :checked="allSingletonsSelected"
                      @change="toggleAllSingletons"
                    />
                  </th>
                  <th>{{ t('research.colPerson', 'Person') }}</th>
                  <th>{{ t('col_birth', 'Geburt') }}</th>
                  <th>{{ t('col_death', 'Tod') }}</th>
                  <th>{{ t('research.colPlace', 'Ort') }}</th>
                  <th>{{ t('research.colBestSuggestion', 'Bester Vorschlag') }}</th>
                  <th>{{ t('research.statusLabel', 'Status') }}</th>
                  <th class="col-actions">{{ t('research.colActions', 'Aktionen') }}</th>
                </tr>
              </thead>
              <tbody>
                <tr v-for="br in singletonBranches" :key="br.id">
                  <td class="col-check">
                    <input
                      type="checkbox"
                      :checked="selectedSingletonIds.has(br.anchor_person_id)"
                      @change="toggleSingletonSelection(br.anchor_person_id)"
                    />
                  </td>
                  <td>
                    <button
                      type="button"
                      class="link-person-btn"
                      @click="emit('open-details', br.anchor_person_id)"
                    >
                      <span>{{ br.persons[0]?.sex === 'F' ? '♀' : br.persons[0]?.sex === 'M' ? '♂' : '•' }}</span>
                      <strong>{{ br.persons[0]?.name || br.name_value }}</strong>
                      <span class="sub-id">({{ br.anchor_person_id }})</span>
                    </button>
                  </td>
                  <td>{{ br.persons[0]?.birth_date || '—' }}</td>
                  <td>{{ br.persons[0]?.death_date || '—' }}</td>
                  <td>{{ br.top_places[0] || '—' }}</td>
                  <td>
                    <button
                      v-if="br.suggested_connections.length > 0"
                      type="button"
                      class="sugg-mini-btn"
                      @click="selectBranch(br.id)"
                    >
                      {{ suggestionKindIcon(br.suggested_connections[0].suggestion_kind) }}
                      {{ br.best_confidence_score }}% → {{ br.suggested_connections[0].main_person_name }}
                    </button>
                    <span v-else class="muted-dash">—</span>
                  </td>
                  <td>
                    <select
                      class="status-select-compact"
                      :value="br.status"
                      @change="handleStatusSelect(br, ($event.target as HTMLSelectElement).value)"
                    >
                      <option value="open">{{ t('research.branchStatusOpen', 'Offen') }}</option>
                      <option value="separate">{{ t('research.branchStatusSeparate', 'Bewusst separat') }}</option>
                      <option value="ignored">{{ t('research.statusIgnored', 'Ignoriert') }}</option>
                    </select>
                  </td>
                  <td class="col-actions">
                    <button
                      type="button"
                      class="btn-icon-sm"
                      @click="selectBranch(br.id)"
                      :title="t('research.viewMasterDetail', 'Im Inspektor öffnen')"
                    >
                      🔍
                    </button>
                    <button
                      type="button"
                      class="btn-icon-sm"
                      @click="emit('navigate-tree', br.anchor_person_id)"
                      :title="t('research.jumpTreeTitle', 'Im Stammbaum anzeigen')"
                    >
                      🌳
                    </button>
                    <button
                      type="button"
                      class="btn-icon-sm btn-icon-danger"
                      @click="emit('request-delete-branch', br, formatBranchName(br))"
                      :title="t('delete_person_btn', 'Person löschen')"
                    >
                      🗑️
                    </button>
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>

        <!-- MODE B: Master-Detail Split Layout -->
        <div v-else class="master-detail-grid">
          <!-- Left Master List -->
          <aside class="master-list">
            <div class="master-list-header">
              <span>{{ filteredBranches.length }} {{ t('research.itemsShown', 'Einträge') }}</span>
              <span v-if="timelineBounds" class="timeline-range-caption">
                {{ timelineBounds.minY }}–{{ timelineBounds.maxY }}
              </span>
            </div>

            <div class="master-list-scroll">
              <button
                v-for="branch in filteredBranches"
                :key="branch.id"
                type="button"
                class="master-item"
                :class="{
                  active: selectedBranch?.id === branch.id,
                  'is-configured': branch.is_configured_tree,
                  'is-resolved': branch.status !== 'open',
                }"
                @click="selectedBranchId = branch.id"
              >
                <div class="master-item-top">
                  <span class="mi-icon">
                    {{ branch.is_configured_tree ? '🌿' : branch.person_count === 1 ? '👤' : '🏝️' }}
                  </span>
                  <span class="mi-title">{{ formatBranchName(branch) }}</span>
                  <span
                    v-if="branch.best_confidence_score > 0"
                    class="mi-score-pill"
                    :class="{ high: branch.best_confidence_score >= 80 }"
                  >
                    💡 {{ branch.best_confidence_score }}%
                  </span>
                </div>

                <div class="master-item-meta">
                  <span>{{ formatPersonCount(branch.person_count) }}</span>
                  <span v-if="branch.person_count > 1">· {{ formatGenerationCount(branch.generation_depth) }}</span>
                  <span v-if="formatYearRange(branch.earliest_year, branch.latest_year)">
                    · {{ formatYearRange(branch.earliest_year, branch.latest_year) }}
                  </span>
                </div>

                <div class="master-item-tags">
                  <span v-if="branch.is_configured_tree" class="mi-tag tag-configured">
                    {{ t('research.configuredOtherTreeBadge', 'Weiterer Stammbaum') }}
                  </span>
                  <span v-if="branch.status === 'separate'" class="mi-tag tag-separate">
                    {{ t('research.branchStatusSeparate', 'Bewusst separat') }}
                  </span>
                  <span v-else-if="branch.status === 'ignored'" class="mi-tag tag-ignored">
                    {{ t('research.statusIgnored', 'Ignoriert') }}
                  </span>
                  <span v-if="branch.top_places[0]" class="mi-place">
                    📍 {{ branch.top_places[0] }}
                  </span>
                </div>

                <!-- Mini-Timeline bar -->
                <div v-if="timelineBounds && getBranchTimelineStyle(branch)" class="mini-timeline-track">
                  <div
                    class="mini-timeline-main"
                    :style="{
                      left: timelineBounds.mainLeftPct + '%',
                      width: timelineBounds.mainWidthPct + '%',
                    }"
                  />
                  <div
                    class="mini-timeline-branch"
                    :class="{ configured: branch.is_configured_tree }"
                    :style="getBranchTimelineStyle(branch)!"
                  />
                </div>
              </button>
            </div>
          </aside>

          <!-- Right Detail Inspector -->
          <section v-if="selectedBranch" class="detail-inspector">
            <!-- Inspector Header -->
            <div class="inspector-header">
              <div class="ih-left">
                <span class="ih-icon">
                  {{ selectedBranch.is_configured_tree ? '🌿' : selectedBranch.person_count === 1 ? '👤' : '🏝️' }}
                </span>
                <div>
                  <h3 class="ih-title">{{ formatBranchName(selectedBranch) }}</h3>
                  <div class="ih-badges">
                    <span class="branch-badge badge-count">
                      👥 {{ formatPersonCount(selectedBranch.person_count) }}
                    </span>
                    <span v-if="selectedBranch.person_count > 1" class="branch-badge badge-depth">
                      📈 {{ formatGenerationCount(selectedBranch.generation_depth) }}
                    </span>
                    <span
                      v-if="formatYearRange(selectedBranch.earliest_year, selectedBranch.latest_year)"
                      class="branch-badge badge-years"
                    >
                      📅 {{ formatYearRange(selectedBranch.earliest_year, selectedBranch.latest_year) }}
                    </span>
                    <span v-if="selectedBranch.is_configured_tree" class="branch-badge badge-configured">
                      🌿 {{ t('research.configuredOtherTreeBadge', 'Weiterer Stammbaum') }}
                    </span>
                  </div>
                </div>
              </div>

              <!-- Status & Primary Actions -->
              <div class="ih-actions">
                <select
                  class="status-select"
                  :value="selectedBranch.status"
                  @change="handleStatusSelect(selectedBranch, ($event.target as HTMLSelectElement).value)"
                  :title="t('research.branchStatusTooltip', 'Bearbeitungsstatus dieser Insel')"
                >
                  <option value="open">{{ t('research.branchStatusOpen', 'Offen') }}</option>
                  <option value="separate">{{ t('research.branchStatusSeparate', 'Bewusst separat') }}</option>
                  <option value="ignored">{{ t('research.statusIgnored', 'Ignoriert') }}</option>
                </select>

                <button
                  type="button"
                  class="btn-action"
                  @click="emit('navigate-tree', selectedBranch.root_ancestors[0]?.id || selectedBranch.persons[0]?.id)"
                  :title="t('research.jumpTreeTitle', 'Im Stammbaum anzeigen')"
                >
                  🌳 {{ t('research.jumpTree', 'Im Baum zeigen') }}
                </button>
                <button
                  type="button"
                  class="btn-action"
                  @click="emit('navigate-table-branch', selectedBranch, formatBranchName(selectedBranch))"
                  :title="t('research.jumpTableBranchTitle', 'Alle Personen dieses Zweigs in der Tabelle anzeigen')"
                >
                  📋 {{ t('research.jumpTable', 'In Tabelle zeigen') }}
                </button>
                <button
                  type="button"
                  class="btn-action btn-action-primary"
                  @click="emit('analyze-branch', selectedBranch, formatBranchName(selectedBranch))"
                  :title="t('research.analyzeBranchGaps', 'Lücken dieses Zweigs analysieren')"
                >
                  🔬 {{ t('research.analyzeBranchGaps', 'Lücken analysieren') }}
                </button>
                <button
                  v-if="!selectedBranch.is_configured_tree"
                  type="button"
                  class="btn-action btn-action-danger"
                  @click="emit('request-delete-branch', selectedBranch, formatBranchName(selectedBranch))"
                  :title="selectedBranch.person_count === 1 ? t('delete_person_btn', 'Person löschen') : t('delete_branch_btn', 'Zweig löschen')"
                >
                  🗑️ {{ selectedBranch.person_count === 1 ? t('delete_person_btn', 'Person löschen') : t('delete_branch_btn', 'Zweig löschen') }}
                </button>
              </div>
            </div>

            <!-- Configured other tree protection notice -->
            <div v-if="selectedBranch.is_configured_tree" class="configured-tree-notice">
              <span>🌿</span>
              <span>{{ t('research.configuredOtherTreeHint', 'Diese Komponente enthält einen weiteren konfigurierten Stammahnen und wird daher als eigenständiger Stammbaum geschützt (kein direktes Löschen im Insel-Finder).') }}</span>
            </div>

            <!-- Notes bar -->
            <div class="branch-notes-bar">
              <div v-if="!editingNotes" class="notes-display-row">
                <span class="notes-label">📝 {{ t('research.notesLabel', 'Notizen:') }}</span>
                <span v-if="selectedBranch.notes" class="notes-text">{{ selectedBranch.notes }}</span>
                <span v-else class="notes-placeholder">{{ t('research.branchNotesEmpty', 'Noch keine Notiz zu diesem Zweig hinterlegt.') }}</span>
                <button type="button" class="btn-link-sm" @click="startNotesEdit(selectedBranch)">
                  {{ selectedBranch.notes ? t('research.editNotes', 'Bearbeiten') : t('research.addNotes', 'Notiz hinzufügen') }}
                </button>
              </div>
              <div v-else class="notes-edit-row">
                <textarea
                  v-model="notesDraft"
                  rows="2"
                  class="notes-textarea"
                  :placeholder="t('research.branchNotesPlaceholder', 'Hinweis zur Herkunft, Forschungsstand oder Grund für bewusste Trennung...')"
                />
                <div class="notes-edit-btns">
                  <button type="button" class="btn-action btn-action-primary" @click="saveNotesEdit(selectedBranch)">
                    {{ t('save', 'Speichern') }}
                  </button>
                  <button type="button" class="btn-action" @click="editingNotes = false">
                    {{ t('cancel', 'Abbrechen') }}
                  </button>
                </div>
              </div>
            </div>

            <!-- Visual Mini-Tree (for multi-person islands) -->
            <IsolatedBranchMiniGraph
              v-if="selectedBranch.person_count > 1"
              :branch="selectedBranch"
              :highlighted-person-id="activeInspectedIsolatedPersonId"
              @open-details="pid => emit('open-details', pid)"
              @navigate-tree="pid => emit('navigate-tree', pid)"
            />

            <!-- Singleton Quick Summary Card (avoids duplicate Spitzenahnen + Personen sections!) -->
            <div v-else-if="selectedBranch.persons[0]" class="singleton-summary-box">
              <div class="singleton-summary-left">
                <span class="singleton-gender">
                  {{ selectedBranch.persons[0].sex === 'F' ? '♀' : selectedBranch.persons[0].sex === 'M' ? '♂' : '•' }}
                </span>
                <div>
                  <div class="singleton-name">
                    {{ selectedBranch.persons[0].name }}
                    <span class="sub-id">({{ selectedBranch.persons[0].id }})</span>
                  </div>
                  <div class="singleton-facts">
                    <span v-if="selectedBranch.persons[0].birth_date || selectedBranch.persons[0].birth_place">
                      ⭐ {{ selectedBranch.persons[0].birth_date || '?' }}
                      <template v-if="selectedBranch.persons[0].birth_place"> · {{ selectedBranch.persons[0].birth_place }}</template>
                    </span>
                    <span v-if="selectedBranch.persons[0].death_date || selectedBranch.persons[0].death_place">
                      ✝ {{ selectedBranch.persons[0].death_date || '?' }}
                      <template v-if="selectedBranch.persons[0].death_place"> · {{ selectedBranch.persons[0].death_place }}</template>
                    </span>
                  </div>
                </div>
              </div>
              <button
                type="button"
                class="btn-action btn-action-primary"
                @click="emit('open-details', selectedBranch.persons[0].id)"
              >
                🔍 {{ t('research.openDrawer', 'Details öffnen') }}
              </button>
            </div>

            <!-- Categorized Suggested Connections -->
            <div v-if="selectedBranch.suggested_connections.length > 0" class="suggested-connections-box">
              <div class="suggested-header">
                <span class="suggested-title">
                  💡 {{ t('research.suggestedConnectionsTitle', 'Mögliche Anknüpfungspunkte:') }}
                </span>
              </div>

              <div class="suggested-list">
                <div
                  v-for="conn in selectedBranch.suggested_connections"
                  :key="conn.isolated_person_id + '_' + conn.main_person_id"
                  class="suggested-item-wrapper"
                >
                  <div class="suggested-item">
                    <div class="suggested-item-left">
                      <span
                        class="kind-badge"
                        :class="`kind-${conn.suggestion_kind}`"
                      >
                        {{ suggestionKindIcon(conn.suggestion_kind) }} {{ suggestionKindLabel(conn.suggestion_kind) }}
                      </span>
                      <span
                        class="confidence-badge"
                        :class="{ 'high-conf': conn.confidence_score >= 80 }"
                      >
                        {{ conn.confidence_score }}%
                      </span>
                      <span
                        v-if="conn.target_scope === 'isolated_branch'"
                        class="scope-island-pill"
                        :title="t('research.islandToIslandHint', 'Verbindung zu einer anderen isolierten Insel')"
                      >
                        🏝️ ↔ 🏝️
                      </span>
                      <span class="suggested-text">
                        <strong>{{ conn.isolated_person_name }}</strong>
                        <span class="arrow-sep">↔</span>
                        <strong>{{ conn.main_person_name }}</strong>
                        <span class="suggested-reason">({{ formatConnectionReasons(conn) }})</span>
                      </span>
                    </div>

                    <div class="suggested-item-actions">
                      <button
                        type="button"
                        class="btn-candidate-jump"
                        @click="toggleInspectConnection(conn)"
                      >
                        🔍 {{ inspectingConnectionKey === (conn.isolated_person_id + '_' + conn.main_person_id) ? t('close', 'Schließen') : t('research.viewCandidate', 'Kandidat ansehen') }}
                      </button>
                    </div>
                  </div>

                  <!-- Side-by-Side Family-Context Quick-Inspector -->
                  <div
                    v-if="inspectingConnectionKey === (conn.isolated_person_id + '_' + conn.main_person_id)"
                    class="quick-inspector-card"
                  >
                    <div class="inspector-grid">
                      <!-- Left: Isolated Person + 1-hop Family Context -->
                      <div class="inspector-col isolated-col">
                        <span class="col-kicker">🏝️ {{ t('research.isolatedCandidate', 'Isolierter Zweig') }}</span>
                        <h4
                          class="inspector-person-name clickable-name"
                          @click="emit('open-details', conn.isolated_person_id)"
                        >
                          {{ conn.isolated_person_name }}
                          <span class="sub-id">({{ conn.isolated_person_id }})</span>
                        </h4>
                        <template v-for="ctx in [getFamilyContext(conn.isolated_person_id)]" :key="'iso_' + conn.isolated_person_id">
                          <div v-if="ctx.person" class="inspector-details">
                            <div class="detail-row" v-if="ctx.person.birth_date || ctx.person.birth_place">
                              <span class="det-icon">⭐</span>
                              <span>{{ ctx.person.birth_date || '?' }}<template v-if="ctx.person.birth_place"> · {{ ctx.person.birth_place }}</template></span>
                            </div>
                            <div class="detail-row" v-if="ctx.person.death_date || ctx.person.death_place">
                              <span class="det-icon">✝</span>
                              <span>{{ ctx.person.death_date || '?' }}<template v-if="ctx.person.death_place"> · {{ ctx.person.death_place }}</template></span>
                            </div>
                            <div class="family-ctx-block">
                              <div v-if="ctx.parents.length" class="ctx-line">
                                <span class="ctx-lbl">{{ t('research.ctxParents', 'Eltern:') }}</span>
                                <span>{{ ctx.parents.join(', ') }}</span>
                              </div>
                              <div v-if="ctx.spouses.length" class="ctx-line">
                                <span class="ctx-lbl">{{ t('research.ctxSpouses', 'Partner:') }}</span>
                                <span>{{ ctx.spouses.join(', ') }}</span>
                              </div>
                              <div v-if="ctx.children.length" class="ctx-line">
                                <span class="ctx-lbl">{{ t('research.ctxChildren', 'Kinder:') }}</span>
                                <span>{{ ctx.children.slice(0, 4).join(', ') }}<template v-if="ctx.children.length > 4"> +{{ ctx.children.length - 4 }}</template></span>
                              </div>
                            </div>
                          </div>
                        </template>
                      </div>

                      <!-- Middle: Bridge Score & Relation Hint -->
                      <div class="inspector-middle">
                        <span class="kind-badge" :class="`kind-${conn.suggestion_kind}`">
                          {{ suggestionKindIcon(conn.suggestion_kind) }} {{ suggestionKindLabel(conn.suggestion_kind) }}
                        </span>
                        <span class="match-score-badge" :class="{ high: conn.confidence_score >= 80 }">
                          {{ conn.confidence_score }}%
                        </span>
                        <span class="match-reason-text">{{ formatConnectionReasons(conn) }}</span>
                        <span v-if="suggestedRelationHint(conn)" class="rel-hint-pill">
                          {{ suggestedRelationHint(conn) }}
                        </span>
                      </div>

                      <!-- Right: Target Person + 1-hop Family Context -->
                      <div class="inspector-col main-col">
                        <span class="col-kicker">
                          {{ conn.target_scope === 'isolated_branch' ? '🏝️ ' + t('research.otherIslandCandidate', 'Andere Insel') : '🌳 ' + t('research.mainTreeCandidate', 'Hauptstammbaum') }}
                        </span>
                        <h4
                          class="inspector-person-name clickable-name"
                          @click="emit('open-details', conn.main_person_id)"
                        >
                          {{ conn.main_person_name }}
                          <span class="sub-id">({{ conn.main_person_id }})</span>
                        </h4>
                        <template v-for="ctx in [getFamilyContext(conn.main_person_id)]" :key="'main_' + conn.main_person_id">
                          <div v-if="ctx.person" class="inspector-details">
                            <div class="detail-row" v-if="ctx.person.birth_date || ctx.person.birth_place">
                              <span class="det-icon">⭐</span>
                              <span>{{ ctx.person.birth_date || '?' }}<template v-if="ctx.person.birth_place"> · {{ ctx.person.birth_place }}</template></span>
                            </div>
                            <div class="detail-row" v-if="ctx.person.death_date || ctx.person.death_place">
                              <span class="det-icon">✝</span>
                              <span>{{ ctx.person.death_date || '?' }}<template v-if="ctx.person.death_place"> · {{ ctx.person.death_place }}</template></span>
                            </div>
                            <div class="family-ctx-block">
                              <div v-if="ctx.parents.length" class="ctx-line">
                                <span class="ctx-lbl">{{ t('research.ctxParents', 'Eltern:') }}</span>
                                <span>{{ ctx.parents.join(', ') }}</span>
                              </div>
                              <div v-if="ctx.spouses.length" class="ctx-line">
                                <span class="ctx-lbl">{{ t('research.ctxSpouses', 'Partner:') }}</span>
                                <span>{{ ctx.spouses.join(', ') }}</span>
                              </div>
                              <div v-if="ctx.children.length" class="ctx-line">
                                <span class="ctx-lbl">{{ t('research.ctxChildren', 'Kinder:') }}</span>
                                <span>{{ ctx.children.slice(0, 4).join(', ') }}<template v-if="ctx.children.length > 4"> +{{ ctx.children.length - 4 }}</template></span>
                              </div>
                            </div>
                          </div>
                        </template>
                      </div>
                    </div>

                    <!-- Context-appropriate Actions (Link vs. Merge!) -->
                    <div class="inspector-actions">
                      <div class="inspector-actions-left">
                        <button
                          type="button"
                          class="btn-inspect-action btn-tree"
                          @click="emit('navigate-tree', conn.main_person_id)"
                        >
                          🌳 {{ t('research.viewCandidateInTree', 'Im Stammbaum öffnen') }}
                        </button>
                        <button
                          v-if="conn.target_scope === 'isolated_branch' && conn.target_branch_id"
                          type="button"
                          class="btn-inspect-action btn-tree"
                          @click="jumpToTargetIsland(conn.target_branch_id)"
                        >
                          🏝️ {{ t('research.jumpToTargetIsland', 'Ziel-Insel anzeigen') }}
                        </button>
                      </div>

                      <div class="inspector-actions-right">
                        <!-- Relationship / Association direct linking actions -->
                        <template v-if="conn.suggestion_kind !== 'duplicate'">
                          <button
                            type="button"
                            class="btn-inspect-action"
                            :class="conn.suggested_relation === 'main_is_parent' ? 'btn-link-primary' : 'btn-link-secondary'"
                            @click="emit('request-link-persons', { isolatedPersonId: conn.isolated_person_id, mainPersonId: conn.main_person_id, relation: 'main_is_parent' })"
                          >
                            🔗 {{ t('research.linkMainAsParent', { name: conn.main_person_name }) }}
                          </button>
                          <button
                            type="button"
                            class="btn-inspect-action"
                            :class="conn.suggested_relation === 'isolated_is_parent' ? 'btn-link-primary' : 'btn-link-secondary'"
                            @click="emit('request-link-persons', { isolatedPersonId: conn.isolated_person_id, mainPersonId: conn.main_person_id, relation: 'isolated_is_parent' })"
                          >
                            🔗 {{ t('research.linkIsoAsParent', { name: conn.isolated_person_name }) }}
                          </button>
                          <button
                            type="button"
                            class="btn-inspect-action"
                            :class="conn.suggested_relation === 'sibling_or_spouse' ? 'btn-link-primary' : 'btn-link-secondary'"
                            @click="emit('request-link-persons', { isolatedPersonId: conn.isolated_person_id, mainPersonId: conn.main_person_id, relation: 'spouse' })"
                          >
                            💍 {{ t('research.linkAsSpouse', 'Als Partner verknüpfen') }}
                          </button>
                          <button
                            type="button"
                            class="btn-inspect-action btn-close-inspect"
                            @click="emit('request-merge-persons', conn.main_person_id, conn.isolated_person_id)"
                          >
                            🔀 {{ t('research.mergeCandidates', 'Zusammenführen...') }}
                          </button>
                        </template>

                        <!-- Duplicate primary merge action -->
                        <template v-else>
                          <button
                            type="button"
                            class="btn-inspect-action btn-merge"
                            @click="emit('request-merge-persons', conn.main_person_id, conn.isolated_person_id)"
                          >
                            🔀 {{ t('research.mergeCandidates', 'Zusammenführen...') }}
                          </button>
                          <button
                            type="button"
                            class="btn-inspect-action btn-link-secondary"
                            @click="emit('request-link-persons', { isolatedPersonId: conn.isolated_person_id, mainPersonId: conn.main_person_id, relation: 'spouse' })"
                          >
                            💍 {{ t('research.linkAsSpouse', 'Als Partner verknüpfen') }}
                          </button>
                        </template>
                      </div>
                    </div>
                  </div>
                </div>
              </div>
            </div>

            <!-- Multi-person Metadata Sections: Apex Roots, Married-in Spouses, Top Places, Full Person List -->
            <template v-if="selectedBranch.person_count > 1">
              <!-- True Apex Ancestors -->
              <div v-if="selectedBranch.root_ancestors.length > 0" class="detail-section">
                <span class="detail-section-label">👑 {{ t('research.rootAncestors', 'Spitzenahnen:') }}</span>
                <div class="branch-chips-list">
                  <div
                    v-for="root in selectedBranch.root_ancestors"
                    :key="root.id"
                    class="person-chip root-chip"
                    @click="emit('open-details', root.id)"
                  >
                    <span class="chip-gender">{{ root.sex === 'F' ? '♀' : root.sex === 'M' ? '♂' : '•' }}</span>
                    <span class="chip-name">{{ root.name }}</span>
                    <span v-if="root.birth_date || root.death_date" class="chip-dates">
                      ({{ root.birth_date || '?' }} – {{ root.death_date || '?' }})
                    </span>
                    <span v-if="root.birth_place || root.death_place" class="chip-place">
                      📍 {{ root.birth_place || root.death_place }}
                    </span>
                  </div>
                </div>
              </div>

              <!-- Married-in Spouses (clearly separated from true roots!) -->
              <div v-if="selectedBranch.married_in_spouses.length > 0" class="detail-section">
                <span class="detail-section-label">💍 {{ t('research.marriedInSpouses', 'Angeheiratete Partner:') }}</span>
                <div class="branch-chips-list">
                  <div
                    v-for="sp in selectedBranch.married_in_spouses"
                    :key="sp.id"
                    class="person-chip married-chip"
                    @click="emit('open-details', sp.id)"
                  >
                    <span class="chip-gender">{{ sp.sex === 'F' ? '♀' : sp.sex === 'M' ? '♂' : '•' }}</span>
                    <span class="chip-name">{{ sp.name }}</span>
                    <span class="chip-sub">({{ t('research.miniGraphGenShort', { gen: sp.generation_in_branch + 1 }) }})</span>
                  </div>
                </div>
              </div>

              <!-- Top Places -->
              <div v-if="selectedBranch.top_places.length > 0" class="detail-section">
                <span class="detail-section-label">📍 {{ t('research.topPlaces', 'Wichtigste Orte:') }}</span>
                <div class="places-pills-list">
                  <span v-for="place in selectedBranch.top_places" :key="place" class="place-pill">
                    {{ place }}
                  </span>
                </div>
              </div>

              <!-- Full searchable & expandable Persons list -->
              <div class="detail-section detail-section-col">
                <div class="persons-list-head">
                  <span class="detail-section-label">
                    👥 {{ t('research.personsPreview', 'Personen im Zweig:') }} ({{ selectedBranch.persons.length }})
                  </span>
                  <input
                    v-if="selectedBranch.persons.length > 10"
                    type="text"
                    v-model="inspectorPersonSearch"
                    class="mini-search-input"
                    :placeholder="t('research.filterPersonsInBranch', 'Im Zweig filtern...')"
                  />
                </div>
                <div class="branch-chips-list">
                  <div
                    v-for="p in inspectorFilteredPersons"
                    :key="p.id"
                    class="person-chip"
                    @click="emit('open-details', p.id)"
                  >
                    <span class="chip-gen-tag">G{{ p.generation_in_branch + 1 }}</span>
                    <span class="chip-name">{{ p.name }}</span>
                    <span v-if="p.birth_date" class="chip-sub">(* {{ p.birth_date }})</span>
                  </div>
                  <button
                    v-if="!inspectorPersonSearch && selectedBranch.persons.length > 12"
                    type="button"
                    class="btn-expand-persons"
                    @click="showAllPersonsInInspector = !showAllPersonsInInspector"
                  >
                    {{
                      showAllPersonsInInspector
                        ? t('research.showLessPersons', 'Weniger anzeigen')
                        : t('research.showAllPersons', { count: selectedBranch.persons.length - 12 })
                    }}
                  </button>
                </div>
              </div>
            </template>
          </section>
        </div>
      </template>
    </main>
  </div>
</template>

<style scoped>
.isolated-pane {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-height: 0;
  overflow: hidden;
}

.isolated-toolbar {
  background: #ffffff;
  border-bottom: 1px solid #e2e8f0;
  padding: 10px 20px;
  flex-shrink: 0;
}

.toolbar-row {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px 10px;
}

.filter-group {
  display: flex;
  align-items: center;
  gap: 5px;
}

.filter-label {
  font-size: 0.78rem;
  font-weight: 600;
  color: #475569;
  white-space: nowrap;
}

.filter-select {
  padding: 4px 8px;
  font-size: 0.8rem;
  color: #1e293b;
  background: #ffffff;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  outline: none;
}

.filter-input-number {
  width: 48px;
  padding: 4px 6px;
  font-size: 0.8rem;
  font-weight: 600;
  text-align: center;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
}

.btn-pill-toggle {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 4px 10px;
  font-size: 0.78rem;
  font-weight: 600;
  color: #475569;
  background: #f8fafc;
  border: 1px solid #cbd5e1;
  border-radius: 999px;
  cursor: pointer;
  transition: all 0.15s ease;
}
.btn-pill-toggle:hover {
  background: #f1f5f9;
}
.btn-pill-toggle.active {
  background: #eff6ff;
  border-color: #3b82f6;
  color: #1d4ed8;
}

.mini-pill-count {
  background: rgba(15, 23, 42, 0.08);
  padding: 0 5px;
  border-radius: 999px;
  font-size: 0.7rem;
  font-weight: 700;
}

.view-mode-switch {
  display: inline-flex;
  background: #f1f5f9;
  border: 1px solid #e2e8f0;
  border-radius: 7px;
  padding: 2px;
  gap: 2px;
}
.vm-btn {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 3px 9px;
  font-size: 0.76rem;
  font-weight: 600;
  color: #64748b;
  background: transparent;
  border: none;
  border-radius: 5px;
  cursor: pointer;
}
.vm-btn.active {
  background: #ffffff;
  color: #1e40af;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.08);
}

.search-wrap {
  position: relative;
  display: flex;
  align-items: center;
  margin-left: auto;
}
.search-icon {
  position: absolute;
  left: 8px;
  font-size: 0.78rem;
  color: #94a3b8;
  pointer-events: none;
}
.search-input {
  padding: 4px 24px 4px 26px;
  font-size: 0.8rem;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  width: 210px;
}
.btn-clear-search {
  position: absolute;
  right: 6px;
  border: none;
  background: transparent;
  color: #94a3b8;
  cursor: pointer;
  font-size: 0.75rem;
}

/* Main Content */
.isolated-content {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 14px 20px 20px 20px;
  display: flex;
  flex-direction: column;
}

.state-box {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 48px 20px;
  color: #64748b;
  text-align: center;
  gap: 8px;
}
.state-box.compact {
  padding: 24px;
}
.spinner {
  font-size: 1.5rem;
  animation: spin 1s linear infinite;
}
.empty-icon {
  font-size: 2rem;
}

.alert-error {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 12px 16px;
  background: #fef2f2;
  border: 1px solid #fecaca;
  border-radius: 8px;
  color: #b91c1c;
}
.btn-retry {
  padding: 4px 10px;
  border-radius: 6px;
  border: 1px solid #fca5a5;
  background: #ffffff;
  color: #b91c1c;
  cursor: pointer;
}

.celebration-box {
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 48px 24px;
  background: #f0fdf4;
  border: 1px solid #bbf7d0;
  border-radius: 10px;
  text-align: center;
  color: #166534;
}
.celebration-icon {
  font-size: 2.2rem;
  margin-bottom: 6px;
}

/* Master-Detail Split Layout */
.master-detail-grid {
  display: grid;
  grid-template-columns: 320px minmax(0, 1fr);
  gap: 14px;
  align-items: start;
  flex: 1;
  min-height: 0;
}

.master-list {
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  display: flex;
  flex-direction: column;
  max-height: calc(100vh - 290px);
  min-height: 360px;
  overflow: hidden;
  position: sticky;
  top: 0;
}

.master-list-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 8px 12px;
  background: #f8fafc;
  border-bottom: 1px solid #e2e8f0;
  font-size: 0.74rem;
  font-weight: 700;
  color: #475569;
}

.timeline-range-caption {
  font-weight: 600;
  color: #64748b;
}

.master-list-scroll {
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  padding: 6px;
  gap: 5px;
}

.master-item {
  width: 100%;
  text-align: left;
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 7px;
  padding: 8px 10px;
  cursor: pointer;
  display: flex;
  flex-direction: column;
  gap: 4px;
  transition: all 0.14s ease;
}
.master-item:hover {
  border-color: #93c5fd;
  background: #f8fafc;
}
.master-item.active {
  border-color: #2563eb;
  background: #eff6ff;
  box-shadow: 0 0 0 1px #2563eb;
}
.master-item.is-configured {
  border-left: 3px solid #0d9488;
}
.master-item.is-resolved {
  opacity: 0.78;
}

.master-item-top {
  display: flex;
  align-items: center;
  gap: 6px;
}
.mi-icon {
  font-size: 0.95rem;
  flex-shrink: 0;
}
.mi-title {
  font-size: 0.83rem;
  font-weight: 700;
  color: #0f172a;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  flex: 1;
}
.mi-score-pill {
  font-size: 0.68rem;
  font-weight: 700;
  padding: 1px 6px;
  border-radius: 999px;
  background: #fef3c7;
  color: #b45309;
  flex-shrink: 0;
}
.mi-score-pill.high {
  background: #dcfce7;
  color: #15803d;
}

.master-item-meta {
  font-size: 0.72rem;
  color: #475569;
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
}

.master-item-tags {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 4px;
  font-size: 0.7rem;
}
.mi-tag {
  padding: 0 5px;
  border-radius: 4px;
  font-weight: 600;
}
.tag-configured { background: #ccfbf1; color: #115e59; }
.tag-separate { background: #e0f2fe; color: #0369a1; }
.tag-ignored { background: #f1f5f9; color: #64748b; }
.mi-place {
  color: #64748b;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

/* Mini-Timeline */
.mini-timeline-track {
  position: relative;
  height: 5px;
  background: #f1f5f9;
  border-radius: 999px;
  overflow: hidden;
  margin-top: 2px;
}
.mini-timeline-main {
  position: absolute;
  top: 0;
  bottom: 0;
  background: #dcfce7;
}
.mini-timeline-branch {
  position: absolute;
  top: 0;
  bottom: 0;
  background: #f59e0b;
  border-radius: 999px;
}
.mini-timeline-branch.configured {
  background: #0d9488;
}

/* Detail Inspector */
.detail-inspector {
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  padding: 14px 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.inspector-header {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 12px;
  flex-wrap: wrap;
  padding-bottom: 10px;
  border-bottom: 1px solid #f1f5f9;
}

.ih-left {
  display: flex;
  align-items: flex-start;
  gap: 10px;
}
.ih-icon {
  font-size: 1.45rem;
  line-height: 1.1;
}
.ih-title {
  margin: 0 0 4px 0;
  font-size: 1.05rem;
  font-weight: 700;
  color: #0f172a;
}
.ih-badges {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}
.branch-badge {
  font-size: 0.72rem;
  font-weight: 600;
  padding: 2px 7px;
  border-radius: 4px;
}
.badge-count { background: #eff6ff; color: #1d4ed8; border: 1px solid #bfdbfe; }
.badge-depth { background: #f0fdf4; color: #15803d; border: 1px solid #bbf7d0; }
.badge-years { background: #f8fafc; color: #475569; border: 1px solid #e2e8f0; }
.badge-configured { background: #ccfbf1; color: #115e59; border: 1px solid #99f6e4; }

.ih-actions {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px;
}

.status-select {
  padding: 4px 8px;
  font-size: 0.78rem;
  font-weight: 600;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  background: #f8fafc;
  color: #1e293b;
}

.btn-action {
  padding: 5px 10px;
  font-size: 0.78rem;
  font-weight: 600;
  color: #334155;
  background: #f8fafc;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  cursor: pointer;
  transition: all 0.14s ease;
}
.btn-action:hover {
  background: #e2e8f0;
}
.btn-action-primary {
  background: #eff6ff;
  border-color: #93c5fd;
  color: #1d4ed8;
}
.btn-action-primary:hover {
  background: #dbeafe;
}
.btn-action-danger {
  color: #b91c1c;
  border-color: #fca5a5;
  background: #fff1f2;
}
.btn-action-danger:hover {
  background: #fee2e2;
}

.configured-tree-notice {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 12px;
  background: #f0fdfa;
  border: 1px solid #99f6e4;
  border-radius: 6px;
  font-size: 0.78rem;
  color: #115e59;
}

.branch-notes-bar {
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  padding: 7px 10px;
  font-size: 0.78rem;
}
.notes-display-row {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}
.notes-label {
  font-weight: 700;
  color: #475569;
}
.notes-text {
  color: #1e293b;
  flex: 1;
}
.notes-placeholder {
  color: #94a3b8;
  font-style: italic;
  flex: 1;
}
.btn-link-sm {
  border: none;
  background: transparent;
  color: #2563eb;
  font-size: 0.75rem;
  font-weight: 600;
  cursor: pointer;
}
.notes-edit-row {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.notes-textarea {
  width: 100%;
  padding: 6px 8px;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  font-family: inherit;
  font-size: 0.8rem;
  resize: vertical;
}
.notes-edit-btns {
  display: flex;
  justify-content: flex-end;
  gap: 6px;
}

.singleton-summary-box {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
  padding: 12px 14px;
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
}
.singleton-summary-left {
  display: flex;
  align-items: center;
  gap: 10px;
}
.singleton-gender {
  font-size: 1.3rem;
  color: #475569;
}
.singleton-name {
  font-size: 0.92rem;
  font-weight: 700;
  color: #0f172a;
}
.singleton-facts {
  display: flex;
  gap: 12px;
  flex-wrap: wrap;
  font-size: 0.78rem;
  color: #475569;
  margin-top: 2px;
}

/* Suggested Connections & Quick Inspector */
.suggested-connections-box {
  background: #fffbeb;
  border: 1px solid #fde68a;
  border-radius: 8px;
  padding: 10px 12px;
}
.suggested-header {
  margin-bottom: 8px;
}
.suggested-title {
  font-size: 0.82rem;
  font-weight: 700;
  color: #92400e;
}
.suggested-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.suggested-item-wrapper {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.suggested-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 8px;
  background: #ffffff;
  border: 1px solid #fef3c7;
  border-radius: 6px;
  padding: 6px 10px;
  font-size: 0.8rem;
}
.suggested-item-left {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
}
.kind-badge {
  font-size: 0.69rem;
  font-weight: 700;
  padding: 1px 6px;
  border-radius: 4px;
  white-space: nowrap;
}
.kind-association { background: #ede9fe; color: #6d28d9; border: 1px solid #ddd6fe; }
.kind-duplicate { background: #dbeafe; color: #1d4ed8; border: 1px solid #bfdbfe; }
.kind-relationship { background: #dcfce7; color: #15803d; border: 1px solid #bbf7d0; }

.confidence-badge {
  font-size: 0.7rem;
  font-weight: 700;
  padding: 1px 5px;
  border-radius: 4px;
  background: #fef3c7;
  color: #b45309;
}
.confidence-badge.high-conf {
  background: #dcfce7;
  color: #15803d;
}
.scope-island-pill {
  font-size: 0.68rem;
  font-weight: 700;
  padding: 1px 5px;
  border-radius: 4px;
  background: #f1f5f9;
  color: #334155;
  border: 1px solid #cbd5e1;
}
.arrow-sep {
  color: #94a3b8;
  margin: 0 4px;
}
.suggested-reason {
  color: #64748b;
  font-size: 0.74rem;
  margin-left: 4px;
}
.btn-candidate-jump {
  padding: 3px 9px;
  font-size: 0.75rem;
  font-weight: 600;
  background: #f8fafc;
  border: 1px solid #cbd5e1;
  border-radius: 5px;
  color: #334155;
  cursor: pointer;
  white-space: nowrap;
}
.btn-candidate-jump:hover {
  background: #e2e8f0;
}

.quick-inspector-card {
  background: #ffffff;
  border: 1px solid #93c5fd;
  border-radius: 8px;
  padding: 12px 14px;
  box-shadow: 0 4px 8px -2px rgba(15, 23, 42, 0.06);
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.inspector-grid {
  display: grid;
  grid-template-columns: 1fr auto 1fr;
  gap: 12px;
  align-items: stretch;
}
.inspector-col {
  padding: 9px 11px;
  border-radius: 6px;
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.isolated-col { border-left: 3px solid #f59e0b; }
.main-col { border-left: 3px solid #10b981; }

.col-kicker {
  font-size: 0.67rem;
  font-weight: 700;
  text-transform: uppercase;
  color: #64748b;
  letter-spacing: 0.03em;
}
.inspector-person-name {
  margin: 0;
  font-size: 0.88rem;
  font-weight: 700;
  color: #0f172a;
}
.clickable-name {
  cursor: pointer;
}
.clickable-name:hover {
  color: #2563eb;
  text-decoration: underline;
}
.sub-id {
  font-size: 0.72rem;
  font-weight: 400;
  color: #64748b;
}

.inspector-details {
  display: flex;
  flex-direction: column;
  gap: 3px;
  font-size: 0.76rem;
  color: #475569;
}
.detail-row {
  display: flex;
  align-items: center;
  gap: 4px;
}
.family-ctx-block {
  margin-top: 4px;
  padding-top: 5px;
  border-top: 1px dashed #cbd5e1;
  display: flex;
  flex-direction: column;
  gap: 2px;
  font-size: 0.73rem;
}
.ctx-line {
  display: flex;
  gap: 5px;
}
.ctx-lbl {
  font-weight: 700;
  color: #334155;
  flex-shrink: 0;
}

.inspector-middle {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 5px;
  padding: 0 6px;
  text-align: center;
  max-width: 170px;
}
.match-score-badge {
  font-size: 0.82rem;
  font-weight: 800;
  padding: 2px 10px;
  border-radius: 999px;
  background: #e0f2fe;
  color: #0369a1;
  border: 1px solid #bae6fd;
}
.match-score-badge.high {
  background: #dcfce7;
  color: #15803d;
  border-color: #bbf7d0;
}
.match-reason-text {
  font-size: 0.71rem;
  color: #475569;
  line-height: 1.25;
}
.rel-hint-pill {
  font-size: 0.69rem;
  font-weight: 600;
  color: #1e40af;
  background: #eff6ff;
  border: 1px solid #bfdbfe;
  padding: 2px 7px;
  border-radius: 6px;
  line-height: 1.25;
}

.inspector-actions {
  display: flex;
  justify-content: space-between;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
  border-top: 1px solid #f1f5f9;
  padding-top: 8px;
}
.inspector-actions-left,
.inspector-actions-right {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px;
}

.btn-inspect-action {
  padding: 5px 10px;
  font-size: 0.76rem;
  font-weight: 600;
  border-radius: 5px;
  cursor: pointer;
  transition: all 0.14s ease;
}
.btn-tree {
  color: #0284c7;
  background: #f0f9ff;
  border: 1px solid #bae6fd;
}
.btn-tree:hover { background: #e0f2fe; }
.btn-merge {
  color: #ffffff;
  background: #2563eb;
  border: 1px solid #1d4ed8;
}
.btn-merge:hover { background: #1d4ed8; }
.btn-link-primary {
  color: #ffffff;
  background: #16a34a;
  border: 1px solid #15803d;
}
.btn-link-primary:hover { background: #15803d; }
.btn-link-secondary {
  color: #15803d;
  background: #f0fdf4;
  border: 1px solid #bbf7d0;
}
.btn-link-secondary:hover { background: #dcfce7; }
.btn-close-inspect {
  color: #475569;
  background: #ffffff;
  border: 1px solid #cbd5e1;
}
.btn-close-inspect:hover { background: #f1f5f9; }

/* Metadata sections */
.detail-section {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  font-size: 0.8rem;
  flex-wrap: wrap;
}
.detail-section-col {
  flex-direction: column;
}
.detail-section-label {
  font-weight: 700;
  color: #475569;
  min-width: 150px;
}
.persons-list-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  width: 100%;
  gap: 8px;
}
.mini-search-input {
  padding: 3px 8px;
  font-size: 0.76rem;
  border: 1px solid #cbd5e1;
  border-radius: 5px;
  width: 170px;
}

.branch-chips-list {
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
  align-items: center;
}
.person-chip {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 2px 8px;
  background: #f1f5f9;
  border: 1px solid #e2e8f0;
  border-radius: 12px;
  font-size: 0.75rem;
  color: #334155;
  cursor: pointer;
}
.person-chip:hover {
  background: #e2e8f0;
  color: #0f172a;
}
.person-chip.root-chip {
  background: #fefce8;
  border-color: #fde047;
  color: #854d0e;
  font-weight: 600;
}
.person-chip.married-chip {
  background: #f8fafc;
  border: 1px dashed #94a3b8;
  color: #475569;
}
.chip-gen-tag {
  font-size: 0.66rem;
  font-weight: 700;
  background: #e2e8f0;
  color: #475569;
  padding: 0 4px;
  border-radius: 4px;
}
.chip-dates,
.chip-place,
.chip-sub {
  font-size: 0.71rem;
  color: #64748b;
}
.btn-expand-persons {
  padding: 2px 9px;
  font-size: 0.74rem;
  font-weight: 600;
  color: #2563eb;
  background: #eff6ff;
  border: 1px solid #bfdbfe;
  border-radius: 12px;
  cursor: pointer;
}
.places-pills-list {
  display: flex;
  gap: 5px;
  flex-wrap: wrap;
}
.place-pill {
  font-size: 0.74rem;
  padding: 2px 7px;
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 4px;
  color: #475569;
}

/* Singletons Compact Table */
.singletons-table-card {
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  overflow: hidden;
}
.singletons-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 10px 14px;
  background: #f8fafc;
  border-bottom: 1px solid #e2e8f0;
}
.singletons-title {
  font-size: 0.86rem;
  font-weight: 700;
  color: #0f172a;
}
.singletons-table-wrap {
  overflow-x: auto;
}
.singletons-table {
  width: 100%;
  border-collapse: collapse;
  font-size: 0.79rem;
}
.singletons-table th {
  text-align: left;
  padding: 8px 10px;
  background: #f8fafc;
  border-bottom: 1px solid #e2e8f0;
  font-size: 0.73rem;
  font-weight: 700;
  color: #475569;
}
.singletons-table td {
  padding: 7px 10px;
  border-bottom: 1px solid #f1f5f9;
  color: #334155;
  vertical-align: middle;
}
.singletons-table tbody tr:hover {
  background: #f8fafc;
}
.col-check { width: 34px; text-align: center; }
.col-actions { white-space: nowrap; text-align: right; }
.link-person-btn {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  border: none;
  background: transparent;
  color: #0f172a;
  cursor: pointer;
  padding: 0;
  font-size: 0.8rem;
}
.link-person-btn:hover strong {
  color: #2563eb;
  text-decoration: underline;
}
.sugg-mini-btn {
  padding: 2px 7px;
  font-size: 0.72rem;
  font-weight: 600;
  background: #fef3c7;
  color: #92400e;
  border: 1px solid #fde68a;
  border-radius: 999px;
  cursor: pointer;
}
.sugg-mini-btn:hover { background: #fde68a; }
.muted-dash { color: #cbd5e1; }
.status-select-compact {
  padding: 2px 6px;
  font-size: 0.74rem;
  border: 1px solid #cbd5e1;
  border-radius: 5px;
  background: #ffffff;
}
.btn-icon-sm {
  border: 1px solid #e2e8f0;
  background: #ffffff;
  border-radius: 5px;
  padding: 2px 6px;
  cursor: pointer;
  margin-left: 3px;
  font-size: 0.78rem;
}
.btn-icon-sm:hover { background: #f1f5f9; }
.btn-icon-danger:hover { background: #fee2e2; border-color: #fca5a5; }

@keyframes spin {
  from { transform: rotate(0deg); }
  to { transform: rotate(360deg); }
}

@media (max-width: 1040px) {
  .master-detail-grid {
    grid-template-columns: 1fr;
  }
  .master-list {
    position: static;
    max-height: 280px;
    min-height: 0;
  }
  .inspector-grid {
    grid-template-columns: 1fr;
  }
}
</style>
