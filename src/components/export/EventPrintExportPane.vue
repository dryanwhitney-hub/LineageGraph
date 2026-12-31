<script setup lang="ts">
import { ref, computed, watch } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { save } from '@tauri-apps/plugin-dialog';
import { useI18n } from 'vue-i18n';
import { FALLBACK_LOCALE, resolveLocale } from '../../locales/registry';
import {
  buildInteractiveExportTree,
  type ExportPersonInput,
} from '../../utils/exportTreeBuilder';
import { useLineageBranches } from '../../composables/useLineageBranches';
import type { Person } from '../../composables/usePersons';
import { DEFAULT_VIEWER_BASE_URL } from '../../viewer/shared/lgviewFormat';
import type { ResearchTaskDto, ResearchScope } from '../../types/research';
import {
  extractEventBadgeCandidates,
  matchGuestListCsv,
  generateBadgesCsv,
  generateBadgesPrintHtml,
  generateTableTentsPrintHtml,
  generateCorrectionCardsPrintHtml,
  generateResearchPosterPrintHtml,
  type EventPrintDocType,
  type EventPrintLocale,
  type BadgeCardPreset,
  type TableTentFormat,
  type ResearchPosterPaper,
  type EventBadgeCandidate,
  type GuestCsvMatchResult,
} from '../../utils/eventPrintExport';

interface RootAncestorConfig {
  person_id: string;
  starting_code: string;
  given_name: string | null;
  surname: string | null;
}

const props = defineProps<{
  persons: ExportPersonInput[];
  rootAncestors: RootAncestorConfig[];
  activeProbandId: string | null;
  selectedExportRootId: string;
  exportStartCode: string;
}>();

const emit = defineEmits<{
  (e: 'update:selectedExportRootId', id: string): void;
  (e: 'update:exportStartCode', code: string): void;
  (e: 'select-proband', personId: string): void;
}>();

const { t, locale } = useI18n();
const { useResolvedBranchIndex } = useLineageBranches();

const activeDoc = ref<EventPrintDocType>('badges');
const isLeftPanelCollapsed = ref(false);
const previewIframeRef = ref<HTMLIFrameElement | null>(null);
const csvInputRef = ref<HTMLInputElement | null>(null);

const statusMsg = ref('');
const errorMsg = ref('');
const isExporting = ref(false);

// Shared base event settings
const eventTitle = ref<string>(localStorage.getItem('lineagegraph_event_print_title') || '');
const eventSubtitle = ref<string>('');
const viewerBaseUrl = ref<string>(
  localStorage.getItem('lineagegraph_share_viewer_url') || DEFAULT_VIEWER_BASE_URL
);
// Never persist event password to localStorage
const eventPassword = ref<string>('');
const showEventPassword = ref(false);

watch(eventTitle, v => {
  try { localStorage.setItem('lineagegraph_event_print_title', v); } catch {}
});
watch(viewerBaseUrl, v => {
  try { localStorage.setItem('lineagegraph_share_viewer_url', v); } catch {}
});

// Badge options
const livingOnly = ref(true);
const includePartners = ref(true);
const selectedBranchFilter = ref<string>('all');
const maxGenerationFilter = ref<number | null>(null);
const badgeSearch = ref('');
const selectedKeys = ref<Set<string>>(new Set());
const hasManualSelection = ref(false);
const csvMatchResult = ref<GuestCsvMatchResult | null>(null);

const badgePreset = ref<BadgeCardPreset>('90x54');
const blankBadgeCount = ref<number>(10);
const showGeneration = ref(true);
const showHenryCode = ref(true);
const showCutMarks = ref(true);

// Table tent options
const tentFormat = ref<TableTentFormat>('a5_fold');
const tentCopies = ref<number>(4);

// Correction card options
const correctionSheets = ref<number>(5);

// Research poster options
const posterScope = ref<'proband_descendants' | 'all'>('proband_descendants');
const posterPaper = ref<ResearchPosterPaper>('A3');
const posterMaxItems = ref<number>(36);
const posterGapTypes = ref<string[]>([
  'MISSING_PARENTS',
  'MISSING_DEATH',
  'MISSING_PLACE',
  'CHILD_GAP',
]);
const researchTasks = ref<ResearchTaskDto[]>([]);
const isLoadingGaps = ref(false);
const gapsLoadedOnce = ref(false);
const gapsError = ref('');

const resolvedLocale = computed<EventPrintLocale>(() => {
  const r = resolveLocale(locale.value) ?? FALLBACK_LOCALE;
  return (['de', 'en', 'fr', 'pt'].includes(r) ? r : 'de') as EventPrintLocale;
});

const resolvedBranchIndex = useResolvedBranchIndex(() => ({
  rootPersonId: props.selectedExportRootId || null,
  persons: props.persons.map(p => ({
    ...p,
    proband_data: (p as unknown as Person).proband_data || {},
  })),
  startCode: props.exportStartCode || '1',
  locale: resolvedLocale.value,
}));

const rawTreeResult = computed(() => {
  if (!props.selectedExportRootId) return null;
  return buildInteractiveExportTree(
    props.persons,
    props.selectedExportRootId,
    props.exportStartCode || '1',
    resolvedBranchIndex.value
  );
});

watch(
  () => props.selectedExportRootId,
  newId => {
    if (!newId || eventTitle.value.trim()) return;
    const p = props.persons.find(x => x.id === newId);
    const label = (p?.surname || `${p?.given_name || ''} ${p?.surname || ''}`).trim() || 'Familie';
    eventTitle.value = `Familientreffen ${label}`;
  },
  { immediate: true }
);

function onDefinedRootChange(personId: string) {
  if (!personId) return;
  const cfg = props.rootAncestors.find(r => r.person_id === personId);
  emit('update:selectedExportRootId', personId);
  emit('update:exportStartCode', cfg?.starting_code || '1');
  emit('select-proband', personId);
  hasManualSelection.value = false;
  csvMatchResult.value = null;
}

const allBadgeCandidates = computed<EventBadgeCandidate[]>(() =>
  extractEventBadgeCandidates(rawTreeResult.value?.rootNode, viewerBaseUrl.value, {
    includePartners: includePartners.value,
  })
);

const availableBranches = computed(() => {
  const map = new Map<string, { id: string; label: string; color: string; count: number }>();
  for (const c of allBadgeCandidates.value) {
    if (livingOnly.value && !c.isPotentiallyLiving) continue;
    const existing = map.get(c.branchId);
    if (existing) {
      existing.count++;
    } else {
      const label = [c.branchShortCode, c.branchName].filter(Boolean).join(' · ') || t('export_event_branch_root');
      map.set(c.branchId, { id: c.branchId, label, color: c.branchColorHex, count: 1 });
    }
  }
  return Array.from(map.values()).sort((a, b) => a.label.localeCompare(b.label, 'de'));
});

const maxAvailableGeneration = computed(() => {
  let max = 1;
  for (const c of allBadgeCandidates.value) {
    if (c.generation > max) max = c.generation;
  }
  return max;
});

const filteredBadgeCandidates = computed<EventBadgeCandidate[]>(() => {
  const q = badgeSearch.value.trim().toLowerCase();
  return allBadgeCandidates.value.filter(c => {
    if (livingOnly.value && !c.isPotentiallyLiving) return false;
    if (selectedBranchFilter.value !== 'all' && c.branchId !== selectedBranchFilter.value) return false;
    if (maxGenerationFilter.value !== null && c.generation > maxGenerationFilter.value) return false;
    if (q) {
      const hay = `${c.fullName} ${c.henryCode} ${c.branchName} ${c.branchShortCode}`.toLowerCase();
      if (!hay.includes(q)) return false;
    }
    return true;
  });
});

// Keep selection synchronized automatically until user customizes it
watch(
  filteredBadgeCandidates,
  list => {
    if (!hasManualSelection.value) {
      selectedKeys.value = new Set(list.map(c => c.key));
    }
  },
  { immediate: true }
);

const selectedCandidates = computed<EventBadgeCandidate[]>(() => {
  const set = selectedKeys.value;
  return allBadgeCandidates.value.filter(c => set.has(c.key));
});

const branchMetaByPersonId = computed(() => {
  const map = new Map<string, { shortCode: string; name: string; colorHex: string }>();
  for (const c of allBadgeCandidates.value) {
    if (!c.isPartner && c.personId) {
      map.set(c.personId, {
        shortCode: c.branchShortCode,
        name: c.branchName,
        colorHex: c.branchColorHex,
      });
    }
  }
  return map;
});

function toggleCandidateKey(key: string) {
  hasManualSelection.value = true;
  const next = new Set(selectedKeys.value);
  if (next.has(key)) next.delete(key);
  else next.add(key);
  selectedKeys.value = next;
}

function selectAllFiltered() {
  hasManualSelection.value = true;
  const next = new Set(selectedKeys.value);
  for (const c of filteredBadgeCandidates.value) next.add(c.key);
  selectedKeys.value = next;
}

function clearSelection() {
  hasManualSelection.value = true;
  selectedKeys.value = new Set();
  csvMatchResult.value = null;
}

function resetAutoSelection() {
  hasManualSelection.value = false;
  csvMatchResult.value = null;
  selectedKeys.value = new Set(filteredBadgeCandidates.value.map(c => c.key));
}

function onGuestCsvSelected(event: Event) {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  input.value = '';
  if (!file) return;
  const reader = new FileReader();
  reader.onload = () => {
    const text = typeof reader.result === 'string' ? reader.result : '';
    const result = matchGuestListCsv(text, allBadgeCandidates.value);
    csvMatchResult.value = result;
    hasManualSelection.value = true;
    selectedKeys.value = new Set(result.matchedKeys);
    statusMsg.value = t('export_event_csv_matched_summary', {
      matched: result.matchedCount,
      total: result.totalInputRows,
    });
  };
  reader.readAsText(file, 'utf-8');
}

function toggleGapType(gapType: string) {
  const idx = posterGapTypes.value.indexOf(gapType);
  if (idx >= 0) {
    posterGapTypes.value = posterGapTypes.value.filter(g => g !== gapType);
  } else {
    posterGapTypes.value = [...posterGapTypes.value, gapType];
  }
}

async function loadResearchGaps() {
  isLoadingGaps.value = true;
  gapsError.value = '';
  try {
    const scope: ResearchScope = {
      scope_type:
        posterScope.value === 'proband_descendants' && props.selectedExportRootId
          ? 'proband_descendants'
          : 'all',
      proband_id: props.selectedExportRootId || props.activeProbandId,
      person_id: null,
      person_ids: null,
    };
    const result = await invoke<ResearchTaskDto[]>('analyze_research_gaps', {
      scope,
      settings: { max_age_years: 110, child_gap_years: 3.5 },
    });
    researchTasks.value = result;
    gapsLoadedOnce.value = true;
  } catch (err: any) {
    gapsError.value = String(err?.message || err);
  } finally {
    isLoadingGaps.value = false;
  }
}

watch(activeDoc, doc => {
  statusMsg.value = '';
  errorMsg.value = '';
  if (doc === 'research_poster' && !gapsLoadedOnce.value && !isLoadingGaps.value) {
    loadResearchGaps();
  }
});

watch(posterScope, () => {
  if (activeDoc.value === 'research_poster') {
    loadResearchGaps();
  }
});

const effectiveTitle = computed(() => eventTitle.value.trim() || 'Familientreffen');

const previewHtml = computed<string>(() => {
  if (activeDoc.value === 'badges') {
    return generateBadgesPrintHtml(selectedCandidates.value, {
      eventTitle: effectiveTitle.value,
      viewerBaseUrl: viewerBaseUrl.value,
      preset: badgePreset.value,
      blankBadgeCount: blankBadgeCount.value,
      showGeneration: showGeneration.value,
      showHenryCode: showHenryCode.value,
      showCutMarks: showCutMarks.value,
      locale: resolvedLocale.value,
    });
  }
  if (activeDoc.value === 'table_tents') {
    return generateTableTentsPrintHtml({
      eventTitle: effectiveTitle.value,
      subtitle: eventSubtitle.value,
      viewerBaseUrl: viewerBaseUrl.value,
      eventPassword: eventPassword.value,
      format: tentFormat.value,
      copies: tentCopies.value,
      locale: resolvedLocale.value,
    });
  }
  if (activeDoc.value === 'correction_cards') {
    return generateCorrectionCardsPrintHtml({
      eventTitle: effectiveTitle.value,
      sheetCount: correctionSheets.value,
      locale: resolvedLocale.value,
    });
  }
  return generateResearchPosterPrintHtml(researchTasks.value, {
    eventTitle: effectiveTitle.value,
    viewerBaseUrl: viewerBaseUrl.value,
    paper: posterPaper.value,
    maxItems: posterMaxItems.value,
    gapTypes: posterGapTypes.value,
    locale: resolvedLocale.value,
    branchMetaByPersonId: branchMetaByPersonId.value,
  });
});

const badgePerPage = computed(() =>
  badgePreset.value === '105x74' ? 6 : badgePreset.value === '85x55' ? 8 : 10
);

const previewSummaryText = computed(() => {
  if (activeDoc.value === 'badges') {
    const total = selectedCandidates.value.length + Math.max(0, blankBadgeCount.value || 0);
    const sheets = Math.max(1, Math.ceil(total / badgePerPage.value));
    return t('export_event_summary_badges', {
      selected: selectedCandidates.value.length,
      blank: Math.max(0, blankBadgeCount.value || 0),
      sheets,
    });
  }
  if (activeDoc.value === 'table_tents') {
    const sheets = tentFormat.value === 'a5_fold' ? tentCopies.value : Math.ceil(tentCopies.value / 2);
    return t('export_event_summary_tents', { copies: tentCopies.value, sheets });
  }
  if (activeDoc.value === 'correction_cards') {
    return t('export_event_summary_cards', {
      cards: correctionSheets.value * 4,
      sheets: correctionSheets.value,
    });
  }
  const openCount = researchTasks.value.filter(
    tk => (tk.status === 'open' || tk.status === 'in_progress') && posterGapTypes.value.includes(tk.gap_type)
  ).length;
  return t('export_event_summary_poster', { count: Math.min(openCount, posterMaxItems.value), total: openCount });
});

function safeFileSlug(raw: string): string {
  return (
    raw
      .trim()
      .replace(/[^a-zA-Z0-9äöüÄÖÜß_-]+/g, '_')
      .replace(/^_+|_+$/g, '') || 'event'
  );
}

function triggerPrint() {
  errorMsg.value = '';
  const win = previewIframeRef.value?.contentWindow;
  if (!win) {
    errorMsg.value = t('export_event_print_error');
    return;
  }
  win.focus();
  win.print();
}

async function savePrintHtml() {
  statusMsg.value = '';
  errorMsg.value = '';
  isExporting.value = true;
  try {
    const defaultPath = `${safeFileSlug(effectiveTitle.value)}_${activeDoc.value}.html`;
    const filePath = await save({
      title: t('export_event_save_html_title'),
      defaultPath,
      filters: [{ name: 'HTML (*.html)', extensions: ['html'] }],
    });
    if (!filePath) return;
    await invoke('save_design_file', { filePath, content: previewHtml.value });
    statusMsg.value = t('export_event_save_success', { path: filePath });
  } catch (err: any) {
    errorMsg.value = t('export_save_error', { error: String(err) });
  } finally {
    isExporting.value = false;
  }
}

async function saveBadgesCsvFile() {
  statusMsg.value = '';
  errorMsg.value = '';
  isExporting.value = true;
  try {
    const defaultPath = `${safeFileSlug(effectiveTitle.value)}_badges.csv`;
    const filePath = await save({
      title: t('export_event_save_csv_title'),
      defaultPath,
      filters: [{ name: 'CSV (*.csv)', extensions: ['csv'] }],
    });
    if (!filePath) return;
    const csv = generateBadgesCsv(selectedCandidates.value, ';');
    await invoke('save_design_file', { filePath, content: csv });
    statusMsg.value = t('export_event_save_success', { path: filePath });
  } catch (err: any) {
    errorMsg.value = t('export_save_error', { error: String(err) });
  } finally {
    isExporting.value = false;
  }
}

const GAP_TYPE_OPTIONS = [
  { key: 'MISSING_PARENTS', labelKey: 'export_event_gap_parents' },
  { key: 'MISSING_DEATH', labelKey: 'export_event_gap_death' },
  { key: 'MISSING_PLACE', labelKey: 'export_event_gap_place' },
  { key: 'CHILD_GAP', labelKey: 'export_event_gap_child' },
] as const;
</script>

<template>
  <div class="event-pane-layout">
    <!-- Left Settings Sidebar -->
    <aside class="event-sidebar" :class="{ collapsed: isLeftPanelCollapsed }">
      <div class="sidebar-header">
        <span v-if="!isLeftPanelCollapsed" class="sidebar-title">🎉 {{ t('export_event_sidebar_title') }}</span>
        <button
          type="button"
          class="btn-collapse"
          :title="isLeftPanelCollapsed ? t('export_event_expand') : t('export_event_collapse')"
          @click="isLeftPanelCollapsed = !isLeftPanelCollapsed"
        >
          {{ isLeftPanelCollapsed ? '»' : '«' }}
        </button>
      </div>

      <div v-if="!isLeftPanelCollapsed" class="sidebar-scroll">
        <!-- Document Type Switcher -->
        <section class="cfg-card">
          <div class="doc-switcher">
            <button
              type="button"
              class="doc-btn"
              :class="{ active: activeDoc === 'badges' }"
              @click="activeDoc = 'badges'"
            >
              🪪 {{ t('export_event_doc_badges') }}
            </button>
            <button
              type="button"
              class="doc-btn"
              :class="{ active: activeDoc === 'table_tents' }"
              @click="activeDoc = 'table_tents'"
            >
              ⛺ {{ t('export_event_doc_tents') }}
            </button>
            <button
              type="button"
              class="doc-btn"
              :class="{ active: activeDoc === 'correction_cards' }"
              @click="activeDoc = 'correction_cards'"
            >
              📝 {{ t('export_event_doc_cards') }}
            </button>
            <button
              type="button"
              class="doc-btn"
              :class="{ active: activeDoc === 'research_poster' }"
              @click="activeDoc = 'research_poster'"
            >
              🔎 {{ t('export_event_doc_poster') }}
            </button>
          </div>
        </section>

        <!-- General Event Info -->
        <section class="cfg-card">
          <label class="field-label">{{ t('export_event_title_label') }}</label>
          <input
            v-model="eventTitle"
            type="text"
            class="field-input"
            :placeholder="t('export_event_title_placeholder')"
          />

          <template v-if="rootAncestors.length > 0">
            <label class="field-label mt-2">{{ t('export_event_root_label') }}</label>
            <select
              class="field-input"
              :value="selectedExportRootId"
              @change="onDefinedRootChange(($event.target as HTMLSelectElement).value)"
            >
              <option v-for="r in rootAncestors" :key="r.person_id" :value="r.person_id">
                {{ r.given_name || '' }} {{ r.surname || '' }} ({{ r.starting_code || '1' }})
              </option>
            </select>
          </template>

          <label class="field-label mt-2">{{ t('export_event_url_label') }}</label>
          <input
            v-model="viewerBaseUrl"
            type="url"
            class="field-input mono"
            placeholder="https://lineagegraph-viewer.web.app/treffen/"
          />
        </section>

        <!-- BADGES Controls -->
        <template v-if="activeDoc === 'badges'">
          <section class="cfg-card">
            <div class="section-heading">{{ t('export_event_filter_heading') }}</div>

            <label class="chk-row">
              <input v-model="livingOnly" type="checkbox" />
              <span>{{ t('export_event_living_only') }}</span>
            </label>
            <label class="chk-row">
              <input v-model="includePartners" type="checkbox" />
              <span>{{ t('export_event_include_partners') }}</span>
            </label>

            <label class="field-label mt-2">{{ t('export_event_branch_filter') }}</label>
            <select v-model="selectedBranchFilter" class="field-input">
              <option value="all">{{ t('export_event_branch_all') }}</option>
              <option v-for="b in availableBranches" :key="b.id" :value="b.id">
                {{ b.label }} ({{ b.count }})
              </option>
            </select>

            <label class="field-label mt-2">{{ t('export_event_gen_filter') }}</label>
            <select
              class="field-input"
              :value="maxGenerationFilter ?? ''"
              @change="
                maxGenerationFilter = ($event.target as HTMLSelectElement).value
                  ? Number(($event.target as HTMLSelectElement).value)
                  : null
              "
            >
              <option value="">{{ t('export_event_gen_all') }}</option>
              <option v-for="g in maxAvailableGeneration" :key="g" :value="g">
                ≤ Gen. {{ g }}
              </option>
            </select>

            <!-- Guest Registration CSV Upload -->
            <div class="csv-upload-box mt-2">
              <input
                ref="csvInputRef"
                type="file"
                accept=".csv,.txt"
                class="hidden-file"
                @change="onGuestCsvSelected"
              />
              <button type="button" class="btn-secondary w-full" @click="csvInputRef?.click()">
                📥 {{ t('export_event_upload_csv') }}
              </button>
              <div class="hint-text">{{ t('export_event_upload_csv_hint') }}</div>
              <div v-if="csvMatchResult" class="match-report">
                <div>✅ {{ t('export_event_csv_matched_summary', { matched: csvMatchResult.matchedCount, total: csvMatchResult.totalInputRows }) }}</div>
                <div v-if="csvMatchResult.ambiguousRows.length > 0" class="warn-txt">
                  ⚠️ {{ t('export_event_csv_ambiguous', { count: csvMatchResult.ambiguousRows.length }) }}
                </div>
                <div v-if="csvMatchResult.unmatchedRows.length > 0" class="muted-txt">
                  • {{ t('export_event_csv_unmatched', { count: csvMatchResult.unmatchedRows.length }) }}
                </div>
              </div>
            </div>
          </section>

          <section class="cfg-card">
            <div class="section-heading">
              {{ t('export_event_participants_heading', { selected: selectedCandidates.length, filtered: filteredBadgeCandidates.length }) }}
            </div>
            <input
              v-model="badgeSearch"
              type="text"
              class="field-input"
              :placeholder="t('export_event_search_placeholder')"
            />
            <div class="quick-actions mt-1">
              <button type="button" class="link-btn" @click="selectAllFiltered">{{ t('export_event_select_all') }}</button>
              <button type="button" class="link-btn" @click="clearSelection">{{ t('export_event_select_none') }}</button>
              <button type="button" class="link-btn" @click="resetAutoSelection">{{ t('export_event_select_reset') }}</button>
            </div>
            <div class="candidate-list">
              <label
                v-for="c in filteredBadgeCandidates.slice(0, 250)"
                :key="c.key"
                class="candidate-row"
              >
                <input
                  type="checkbox"
                  :checked="selectedKeys.has(c.key)"
                  @change="toggleCandidateKey(c.key)"
                />
                <span class="branch-dot" :style="{ background: c.branchColorHex }"></span>
                <span class="cand-name">{{ c.fullName }}</span>
                <span class="cand-code">{{ c.henryCode }}</span>
              </label>
              <div v-if="filteredBadgeCandidates.length > 250" class="hint-text pad-sm">
                {{ t('export_event_list_truncated', { count: filteredBadgeCandidates.length - 250 }) }}
              </div>
            </div>
          </section>

          <section class="cfg-card">
            <div class="section-heading">{{ t('export_event_layout_heading') }}</div>
            <label class="field-label">{{ t('export_event_preset_label') }}</label>
            <select v-model="badgePreset" class="field-input">
              <option value="90x54">{{ t('export_event_preset_90x54') }}</option>
              <option value="85x55">{{ t('export_event_preset_85x55') }}</option>
              <option value="105x74">{{ t('export_event_preset_105x74') }}</option>
            </select>

            <label class="field-label mt-2">{{ t('export_event_blank_count') }}</label>
            <input v-model.number="blankBadgeCount" type="number" min="0" max="100" class="field-input" />

            <label class="chk-row mt-2">
              <input v-model="showGeneration" type="checkbox" />
              <span>{{ t('export_event_show_gen') }}</span>
            </label>
            <label class="chk-row">
              <input v-model="showHenryCode" type="checkbox" />
              <span>{{ t('export_event_show_code') }}</span>
            </label>
            <label class="chk-row">
              <input v-model="showCutMarks" type="checkbox" />
              <span>{{ t('export_event_show_cut') }}</span>
            </label>
          </section>
        </template>

        <!-- TABLE TENTS Controls -->
        <template v-else-if="activeDoc === 'table_tents'">
          <section class="cfg-card">
            <div class="section-heading">{{ t('export_event_tent_heading') }}</div>
            <label class="field-label">{{ t('export_event_tent_format') }}</label>
            <select v-model="tentFormat" class="field-input">
              <option value="a5_fold">{{ t('export_event_tent_a5') }}</option>
              <option value="a6_fold">{{ t('export_event_tent_a6') }}</option>
            </select>

            <label class="field-label mt-2">{{ t('export_event_tent_subtitle') }}</label>
            <input
              v-model="eventSubtitle"
              type="text"
              class="field-input"
              :placeholder="t('export_event_tent_subtitle_placeholder')"
            />

            <label class="field-label mt-2">{{ t('export_event_tent_copies') }}</label>
            <input v-model.number="tentCopies" type="number" min="1" max="30" class="field-input" />

            <label class="field-label mt-2">{{ t('export_event_tent_password') }}</label>
            <div class="pwd-row">
              <input
                v-model="eventPassword"
                :type="showEventPassword ? 'text' : 'password'"
                class="field-input mono"
                :placeholder="t('export_event_tent_password_placeholder')"
                autocomplete="off"
              />
              <button
                type="button"
                class="btn-secondary"
                @click="showEventPassword = !showEventPassword"
              >
                {{ showEventPassword ? '🙈' : '👁️' }}
              </button>
            </div>
            <div class="hint-text">{{ t('export_event_tent_password_hint') }}</div>
          </section>
        </template>

        <!-- CORRECTION CARDS Controls -->
        <template v-else-if="activeDoc === 'correction_cards'">
          <section class="cfg-card">
            <div class="section-heading">{{ t('export_event_cards_heading') }}</div>
            <label class="field-label">{{ t('export_event_cards_sheets') }}</label>
            <input v-model.number="correctionSheets" type="number" min="1" max="30" class="field-input" />
            <div class="hint-text mt-1">
              {{ t('export_event_cards_hint', { total: Math.max(1, correctionSheets) * 4 }) }}
            </div>
          </section>
        </template>

        <!-- RESEARCH POSTER Controls -->
        <template v-else-if="activeDoc === 'research_poster'">
          <section class="cfg-card">
            <div class="section-heading">{{ t('export_event_poster_heading') }}</div>
            <label class="field-label">{{ t('export_event_poster_scope') }}</label>
            <select v-model="posterScope" class="field-input">
              <option value="proband_descendants">{{ t('export_event_poster_scope_desc') }}</option>
              <option value="all">{{ t('export_event_poster_scope_all') }}</option>
            </select>

            <label class="field-label mt-2">{{ t('export_event_poster_paper') }}</label>
            <select v-model="posterPaper" class="field-input">
              <option value="A3">A3 (Poster)</option>
              <option value="A4">A4</option>
            </select>

            <label class="field-label mt-2">{{ t('export_event_poster_max') }}</label>
            <input v-model.number="posterMaxItems" type="number" min="4" max="120" class="field-input" />

            <label class="field-label mt-2">{{ t('export_event_poster_types') }}</label>
            <label v-for="gt in GAP_TYPE_OPTIONS" :key="gt.key" class="chk-row">
              <input
                type="checkbox"
                :checked="posterGapTypes.includes(gt.key)"
                @change="toggleGapType(gt.key)"
              />
              <span>{{ t(gt.labelKey) }}</span>
            </label>

            <button
              type="button"
              class="btn-secondary w-full mt-2"
              :disabled="isLoadingGaps"
              @click="loadResearchGaps"
            >
              🔄 {{ isLoadingGaps ? t('export_event_loading') : t('export_event_poster_reload') }}
            </button>
            <div v-if="gapsError" class="error-banner mt-1">{{ gapsError }}</div>
          </section>
        </template>

        <!-- Action Buttons -->
        <section class="cfg-card actions-card">
          <button type="button" class="btn-primary w-full" @click="triggerPrint">
            🖨️ {{ t('export_event_print_btn') }}
          </button>
          <button
            type="button"
            class="btn-secondary w-full"
            :disabled="isExporting"
            @click="savePrintHtml"
          >
            💾 {{ t('export_event_save_html_btn') }}
          </button>
          <button
            v-if="activeDoc === 'badges'"
            type="button"
            class="btn-secondary w-full"
            :disabled="isExporting || selectedCandidates.length === 0"
            @click="saveBadgesCsvFile"
          >
            📊 {{ t('export_event_save_csv_btn') }}
          </button>
          <div v-if="statusMsg" class="status-banner">{{ statusMsg }}</div>
          <div v-if="errorMsg" class="error-banner">{{ errorMsg }}</div>
        </section>
      </div>
    </aside>

    <!-- Right Live Print Preview -->
    <main class="event-preview-area">
      <header class="preview-toolbar">
        <span class="preview-summary">{{ previewSummaryText }}</span>
        <div class="preview-actions">
          <button type="button" class="btn-primary-sm" @click="triggerPrint">
            🖨️ {{ t('export_event_print_btn') }}
          </button>
          <button
            type="button"
            class="btn-secondary-sm"
            :disabled="isExporting"
            @click="savePrintHtml"
          >
            💾 {{ t('export_event_save_html_btn') }}
          </button>
        </div>
      </header>
      <iframe
        ref="previewIframeRef"
        class="preview-iframe"
        :srcdoc="previewHtml"
        sandbox="allow-same-origin allow-modals allow-scripts"
        title="Event Print Preview"
      />
    </main>
  </div>
</template>

<style scoped>
.event-pane-layout {
  display: flex;
  flex: 1;
  min-height: 0;
  width: 100%;
  background: #f1f5f9;
}

.event-sidebar {
  width: 340px;
  min-width: 340px;
  display: flex;
  flex-direction: column;
  background: #ffffff;
  border-right: 1px solid #cbd5e1;
  transition: width 0.18s ease, min-width 0.18s ease;
}

.event-sidebar.collapsed {
  width: 40px;
  min-width: 40px;
}

.sidebar-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 10px;
  border-bottom: 1px solid #e2e8f0;
  background: #f8fafc;
}

.sidebar-title {
  font-size: 0.85rem;
  font-weight: 700;
  color: #0f172a;
}

.btn-collapse {
  border: 1px solid #cbd5e1;
  background: #fff;
  color: #475569;
  border-radius: 4px;
  width: 24px;
  height: 24px;
  cursor: pointer;
  font-size: 0.78rem;
}

.sidebar-scroll {
  flex: 1;
  overflow-y: auto;
  padding: 10px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.cfg-card {
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  padding: 10px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.actions-card {
  gap: 6px;
}

.doc-switcher {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 5px;
}

.doc-btn {
  border: 1px solid #cbd5e1;
  background: #ffffff;
  color: #334155;
  border-radius: 6px;
  padding: 7px 6px;
  font-size: 0.74rem;
  font-weight: 600;
  cursor: pointer;
  text-align: center;
  transition: all 0.14s ease;
}

.doc-btn.active {
  background: #2563eb;
  color: #ffffff;
  border-color: #1d4ed8;
}

.section-heading {
  font-size: 0.75rem;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: #334155;
  margin-bottom: 3px;
}

.field-label {
  font-size: 0.74rem;
  font-weight: 600;
  color: #475569;
}

.field-input {
  width: 100%;
  box-sizing: border-box;
  border: 1px solid #cbd5e1;
  border-radius: 5px;
  padding: 6px 8px;
  font-size: 0.8rem;
  background: #fff;
  color: #0f172a;
}

.field-input.mono {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 0.74rem;
}

.chk-row {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 0.78rem;
  color: #1e293b;
  cursor: pointer;
  padding: 2px 0;
}

.pwd-row {
  display: flex;
  gap: 5px;
}

.csv-upload-box {
  padding-top: 6px;
  border-top: 1px solid #e2e8f0;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.hidden-file {
  display: none;
}

.match-report {
  background: #eff6ff;
  border: 1px solid #bfdbfe;
  border-radius: 5px;
  padding: 6px 8px;
  font-size: 0.73rem;
  color: #1e3a8a;
}

.warn-txt { color: #b45309; }
.muted-txt { color: #475569; }

.quick-actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.link-btn {
  background: none;
  border: none;
  padding: 0;
  font-size: 0.72rem;
  font-weight: 600;
  color: #2563eb;
  cursor: pointer;
}

.link-btn:hover { text-decoration: underline; }

.candidate-list {
  max-height: 190px;
  overflow-y: auto;
  border: 1px solid #e2e8f0;
  border-radius: 5px;
  background: #fff;
  margin-top: 4px;
}

.candidate-row {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 4px 6px;
  border-bottom: 1px solid #f1f5f9;
  font-size: 0.74rem;
  cursor: pointer;
}

.candidate-row:hover { background: #f8fafc; }

.branch-dot {
  width: 8px;
  height: 8px;
  border-radius: 99px;
  flex: 0 0 8px;
}

.cand-name {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: #0f172a;
}

.cand-code {
  font-size: 0.68rem;
  color: #64748b;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
}

.hint-text {
  font-size: 0.7rem;
  color: #64748b;
  line-height: 1.3;
}

.pad-sm { padding: 6px; }
.mt-1 { margin-top: 4px; }
.mt-2 { margin-top: 8px; }
.w-full { width: 100%; }

.btn-primary, .btn-primary-sm {
  border: none;
  border-radius: 6px;
  background: #2563eb;
  color: #fff;
  font-weight: 600;
  cursor: pointer;
}

.btn-primary { padding: 8px 12px; font-size: 0.8rem; }
.btn-primary-sm { padding: 5px 10px; font-size: 0.76rem; }
.btn-primary:hover, .btn-primary-sm:hover { background: #1d4ed8; }

.btn-secondary, .btn-secondary-sm {
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  background: #fff;
  color: #1e293b;
  font-weight: 600;
  cursor: pointer;
}

.btn-secondary { padding: 6px 10px; font-size: 0.76rem; }
.btn-secondary-sm { padding: 5px 10px; font-size: 0.76rem; }
.btn-secondary:hover, .btn-secondary-sm:hover { background: #f1f5f9; }
.btn-secondary:disabled, .btn-secondary-sm:disabled { opacity: 0.5; cursor: not-allowed; }

.status-banner {
  background: #ecfdf5;
  border: 1px solid #6ee7b7;
  color: #065f46;
  padding: 6px 8px;
  border-radius: 5px;
  font-size: 0.72rem;
  word-break: break-word;
}

.error-banner {
  background: #fef2f2;
  border: 1px solid #fca5a5;
  color: #991b1b;
  padding: 6px 8px;
  border-radius: 5px;
  font-size: 0.72rem;
  word-break: break-word;
}

.event-preview-area {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  background: #cbd5e1;
}

.preview-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 7px 14px;
  background: #ffffff;
  border-bottom: 1px solid #cbd5e1;
}

.preview-summary {
  font-size: 0.78rem;
  font-weight: 600;
  color: #334155;
}

.preview-actions {
  display: flex;
  gap: 6px;
}

.preview-iframe {
  flex: 1;
  width: 100%;
  border: none;
  background: #e2e8f0;
}
</style>
