<script setup lang="ts">
import { ref, computed, watch, onMounted, onUnmounted } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import { useI18n } from 'vue-i18n';
import { useDateFormat } from '../../composables/useDateFormat';
import ExportLanguageSelect, { type ExportLocaleSelection } from '../common/ExportLanguageSelect.vue';
import { FALLBACK_LOCALE, resolveLocale } from '../../locales/registry';
import type { ExportPersonInput } from '../../utils/exportTreeBuilder';
import {
  bundleDtoToModel,
  type DesignDocumentSummaryDto,
  type DesignTreeBundleDto,
} from '../../composables/useDesignStudioStore';
import type { LineagePolicy } from '../../domain/design/sceneTypes';
import { useLineageBranches } from '../../composables/useLineageBranches';
import { formatBranchRefLabel } from '../../domain/lineage/branchHierarchy';
import {
  DEFAULT_LATEX_TEMPLATES,
  generateLatexExport,
  generateStarterMainTex,
  normalizeLatexTemplateConfig,
  type DetectedBranchInfo,
  type LatexExportResult,
  type LatexTemplateConfig,
  type LatexTemplateEntry,
} from '../../utils/latexExport';
import LatexConfigModal from './LatexConfigModal.vue';
import LatexStarterProjectModal from './LatexStarterProjectModal.vue';

interface RootAncestorConfig {
  person_id: string;
  starting_code: string;
  given_name: string | null;
  surname: string | null;
  name?: string;
  short_code?: string;
  color?: string;
  notes?: string;
}

interface LatexBookConfigDto {
  root_person_id: string;
  selected_branch_ids_json: string;
  excluded_branch_ids_json: string;
  branches_migrated: boolean;
  lineage_policy: string;
  template_id: string;
  template_config_json: string | null;
  max_generations: number;
  include_ancestors_block: boolean;
  export_locale: string;
  book_title: string;
  book_subtitle: string;
  updated_at: string;
}

interface LatexBookFileStatusDto {
  file_name: string;
  role: string;
  exists: boolean;
  action: 'create' | 'update' | 'delete' | string;
}

interface LatexIntroAnchorDto {
  rel_path: string;
  anchor_person_id: string;
}

interface LatexDirectoryInspectionDto {
  dir_path: string;
  dir_exists: boolean;
  is_writable: boolean;
  main_tex_exists: boolean;
  master_tex_name?: string | null;
  detected_master_files?: string[];
  files: LatexBookFileStatusDto[];
  obsolete_files: string[];
  existing_intro_files: string[];
  existing_intro_anchors?: LatexIntroAnchorDto[];
  error: string | null;
}

interface LatexDirectorySyncResultDto {
  written_files: string[];
  deleted_files: string[];
  skipped_protected_files: string[];
}

interface LatexStarterProjectResultDto {
  main_tex_path: string;
  created_main: boolean;
  created_dirs: string[];
}

interface LatexIntroFileResultDto {
  file_path: string;
  rel_path: string;
  created: boolean;
}

const props = defineProps<{
  activeTree: string;
  persons: ExportPersonInput[];
  rootAncestors: RootAncestorConfig[];
  activeProbandId: string | null;
  selectedExportRootId: string;
  exportStartCode: string;
}>();

const emit = defineEmits<{
  (e: 'update:selectedExportRootId', value: string): void;
  (e: 'update:exportStartCode', value: string): void;
  (e: 'select-proband', personId: string): void;
  (
    e: 'update-root-metadata',
    payload: { personId: string; name: string; shortCode?: string; color?: string; notes?: string }
  ): void;
}>();

const { t, locale } = useI18n();
const { dateFormat } = useDateFormat();

const isLeftPanelCollapsed = ref(false);
const saveStatusMsg = ref('');
const saveErrorMsg = ref('');
const exportLangOverride = ref<ExportLocaleSelection>('auto');

const effectiveExportLocale = computed(
  () =>
    exportLangOverride.value === 'auto'
      ? resolveLocale(locale.value) ?? FALLBACK_LOCALE
      : exportLangOverride.value
);

// Stammahn- & Buch-Einstellungen (persistiert in SQLite pro root_person_id)
const lineagePolicy = ref<LineagePolicy>('patrilinear');
const latexMaxGenerations = ref<number>(20);
const includeAncestorsBlock = ref<boolean>(false);
const selectedBranchIds = ref<string[]>([]);
const excludedBranchIds = ref<string[]>([]);
const useManualBranchSelection = ref<boolean>(true);
const branchSplitGeneration = ref<number>(3);
const branchFilterQuery = ref('');
const bookTitle = ref('');
const bookSubtitle = ref('');

const {
  allLineageBranches,
  loadLineageBranches,
  upsertLineageBranch,
  deleteLineageBranch,
  bulkCreateLineageBranches,
  getBranchesForRoot,
} = useLineageBranches();

const showAddCentralBranchDrawer = ref(false);
const addBranchAnchorId = ref('');
const addBranchCustomName = ref('');
const editingCentralAnchorId = ref<string | null>(null);
const editingCentralName = ref('');
const editingRootFriendlyInline = ref(false);
const editingRootFriendlyName = ref('');
const confirmDeleteCentralBranchId = ref<string | null>(null);
const isBranchMutationRunning = ref(false);

function startInlineRootRename() {
  if (!latexExportResult.value) return;
  editingCentralAnchorId.value = null;
  editingRootFriendlyName.value = latexExportResult.value.rootCustomName || '';
  editingRootFriendlyInline.value = true;
}

function cancelInlineRootRename() {
  editingRootFriendlyInline.value = false;
  editingRootFriendlyName.value = '';
}

function saveInlineRootRename() {
  if (!latexExportResult.value) return;
  const activeRoot = props.rootAncestors.find(
    r => r.person_id === latexExportResult.value?.rootPersonId
  );
  emit('update-root-metadata', {
    personId: latexExportResult.value.rootPersonId,
    name: editingRootFriendlyName.value.trim(),
    shortCode: activeRoot?.short_code || '',
    color: activeRoot?.color || '',
    notes: activeRoot?.notes || '',
  });
  editingRootFriendlyInline.value = false;
  editingRootFriendlyName.value = '';
}

// Optionale Design-Studio-Teilbäume für den aktuellen Stammahn (nur Einmal-Übernahme)
const designSubtreeAnchorIds = ref<string[]>([]);

// Lokaler Buch-Projektordner (localStorage pro activeTree + rootPersonId)
const LEGACY_BOOK_DIR_KEY = 'lg_latex_book_target_dir';
const bookTargetDir = ref<string>('');
const directoryInspection = ref<LatexDirectoryInspectionDto | null>(null);
const isInspectingDir = ref(false);
const isSyncingDir = ref(false);
const isOpeningIntroPath = ref<string | null>(null);

// Vorlagen & Modals
const savedLatexTemplates = ref<LatexTemplateEntry[]>([]);
const selectedLatexTemplateId = ref<string>(DEFAULT_LATEX_TEMPLATES[0].id);
const activeLatexTemplate = ref<LatexTemplateConfig>(
  normalizeLatexTemplateConfig(structuredClone(DEFAULT_LATEX_TEMPLATES[0]))
);
const showLatexConfigModal = ref(false);
const showStarterModal = ref(false);
const isInitializingStarter = ref(false);

const detectedMasterFiles = computed<string[]>(() => {
  const insp = directoryInspection.value;
  if (!insp) return [];
  if (insp.detected_master_files && insp.detected_master_files.length > 0) {
    return insp.detected_master_files;
  }
  if (insp.master_tex_name) return [insp.master_tex_name];
  return insp.main_tex_exists ? ['main.tex'] : [];
});

const primaryMasterTexName = computed<string | null>(
  () => directoryInspection.value?.master_tex_name || detectedMasterFiles.value[0] || null
);

const additionalMasterFiles = computed<string[]>(() =>
  detectedMasterFiles.value.slice(1)
);

// Vorschau-Zustand
const activeLatexFileIndex = ref(0);
const latexViewMode = ref<'visual' | 'source'>('visual');
const latexCopySuccess = ref(false);

// Persistenz-Guards
let isHydratingConfig = false;
let configSaveTimer: ReturnType<typeof setTimeout> | null = null;
let inspectRequestSeq = 0;
let inspectDebounceTimer: ReturnType<typeof setTimeout> | null = null;

const effectiveRootPersonId = computed(() => {
  if (props.rootAncestors.some(r => r.person_id === props.selectedExportRootId)) {
    return props.selectedExportRootId;
  }
  return (
    props.rootAncestors[0]?.person_id ||
    props.selectedExportRootId ||
    props.persons[0]?.id ||
    ''
  );
});

const effectiveStartCode = computed(() => {
  const found = props.rootAncestors.find(r => r.person_id === effectiveRootPersonId.value);
  return found?.starting_code || props.exportStartCode || '1';
});

const sortedPersonsFallback = computed(() =>
  [...props.persons].sort((a, b) => {
    const sa = (a.surname || '').toLowerCase();
    const sb = (b.surname || '').toLowerCase();
    if (sa !== sb) return sa.localeCompare(sb);
    return (a.given_name || '').toLowerCase().localeCompare((b.given_name || '').toLowerCase());
  })
);

function getTargetDirStorageKey(rootId: string): string {
  const treeKey = (props.activeTree || 'default').trim() || 'default';
  return `lg_latex_book_dir::${treeKey}::${rootId}`;
}

function loadLocalBookTargetDir(rootId: string) {
  if (!rootId) {
    bookTargetDir.value = '';
    return;
  }
  const scoped = localStorage.getItem(getTargetDirStorageKey(rootId));
  if (scoped !== null) {
    bookTargetDir.value = scoped;
    return;
  }
  // Einmaliger Fallback auf den bisherigen globalen Key
  const legacy = localStorage.getItem(LEGACY_BOOK_DIR_KEY) || '';
  bookTargetDir.value = legacy;
}

function persistLocalBookTargetDir(rootId: string, dirPath: string) {
  if (!rootId) return;
  localStorage.setItem(getTargetDirStorageKey(rootId), dirPath);
}

// Design-Studio-Teilbäume für den aktuellen Stammahn prüfen (für optionalen Button)
async function loadDesignSubtreesForRoot(rootId: string) {
  if (!rootId) {
    designSubtreeAnchorIds.value = [];
    return;
  }
  try {
    const docs = await invoke<DesignDocumentSummaryDto[]>('list_design_documents', {
      rootPersonId: rootId,
      documentKind: 'master',
    });
    const masterDoc = docs?.[0];
    if (!masterDoc) {
      designSubtreeAnchorIds.value = [];
      return;
    }
    const dto = await invoke<DesignTreeBundleDto>('load_design_tree_bundle', {
      documentId: masterDoc.id,
    });
    const model = bundleDtoToModel(dto);
    const anchors = Object.values(model.rootDocument.subtreeMounts || {}).map(
      m => m.anchorPersonId
    );
    designSubtreeAnchorIds.value = Array.from(new Set(anchors));
  } catch {
    designSubtreeAnchorIds.value = [];
  }
}

// Vorlagen laden & auswählen
async function loadLatexTemplates() {
  try {
    const list = await invoke<LatexTemplateEntry[]>('get_latex_templates');
    savedLatexTemplates.value = list || [];
  } catch (err) {
    console.warn('Could not load LaTeX templates:', err);
  }
}

function selectLatexTemplate(id: string) {
  selectedLatexTemplateId.value = id;
  const builtin = DEFAULT_LATEX_TEMPLATES.find(tpl => tpl.id === id);
  if (builtin) {
    activeLatexTemplate.value = normalizeLatexTemplateConfig(structuredClone(builtin));
    return;
  }
  const saved = savedLatexTemplates.value.find(tpl => tpl.id === id);
  if (saved) {
    try {
      const parsed = JSON.parse(saved.config_data) as Partial<LatexTemplateConfig>;
      activeLatexTemplate.value = normalizeLatexTemplateConfig({
        ...parsed,
        id: saved.id,
        name: saved.name,
      });
      return;
    } catch {
      // Fallback
    }
  }
  selectedLatexTemplateId.value = DEFAULT_LATEX_TEMPLATES[0].id;
  activeLatexTemplate.value = normalizeLatexTemplateConfig(
    structuredClone(DEFAULT_LATEX_TEMPLATES[0])
  );
}

async function handleSaveLatexTemplate(asNew: boolean, name: string) {
  const trimmed = name.trim();
  if (!trimmed) return;
  const overwriteId =
    !asNew && !selectedLatexTemplateId.value.startsWith('builtin_')
      ? selectedLatexTemplateId.value
      : null;
  try {
    const saved = await invoke<LatexTemplateEntry>('save_latex_template', {
      name: trimmed,
      createdAt: new Date().toISOString(),
      configData: JSON.stringify(activeLatexTemplate.value),
      overwriteId,
    });
    await loadLatexTemplates();
    selectLatexTemplate(saved.id);
    saveStatusMsg.value = t('export_latex_template_saved');
    scheduleSaveBookConfig();
  } catch (err) {
    saveErrorMsg.value = String(err);
  }
}

async function handleDeleteLatexTemplate() {
  if (selectedLatexTemplateId.value.startsWith('builtin_')) return;
  try {
    await invoke('delete_latex_template', { id: selectedLatexTemplateId.value });
    await loadLatexTemplates();
    selectLatexTemplate(DEFAULT_LATEX_TEMPLATES[0].id);
    scheduleSaveBookConfig();
  } catch (err) {
    saveErrorMsg.value = String(err);
  }
}

// SQLite-Buchkonfiguration pro Stammahn laden & speichern
async function loadBookConfigForRoot(rootId: string) {
  if (!rootId) return;
  isHydratingConfig = true;
  let needsTemplateVersionPersist = false;
  try {
    loadLocalBookTargetDir(rootId);
    const cfg = await invoke<LatexBookConfigDto | null>('get_latex_book_config', {
      rootPersonId: rootId,
    });
    if (cfg) {
      try {
        const parsed = JSON.parse(cfg.selected_branch_ids_json);
        selectedBranchIds.value = Array.isArray(parsed)
          ? parsed.filter((x): x is string => typeof x === 'string')
          : [];
      } catch {
        selectedBranchIds.value = [];
      }
      try {
        const parsedExcl = JSON.parse(cfg.excluded_branch_ids_json || '[]');
        excludedBranchIds.value = Array.isArray(parsedExcl)
          ? parsedExcl.filter((x): x is string => typeof x === 'string')
          : [];
      } catch {
        excludedBranchIds.value = [];
      }
      useManualBranchSelection.value = true;
      lineagePolicy.value =
        cfg.lineage_policy === 'matrilinear' || cfg.lineage_policy === 'oldest_branch'
          ? cfg.lineage_policy
          : 'patrilinear';
      latexMaxGenerations.value = Math.max(1, Math.min(50, cfg.max_generations || 20));
      includeAncestorsBlock.value = Boolean(cfg.include_ancestors_block);
      exportLangOverride.value = (cfg.export_locale as ExportLocaleSelection) || 'auto';
      bookTitle.value = cfg.book_title || '';
      bookSubtitle.value = cfg.book_subtitle || '';
      selectLatexTemplate(cfg.template_id || DEFAULT_LATEX_TEMPLATES[0].id);
      if (cfg.template_config_json) {
        try {
          const parsedTpl = JSON.parse(cfg.template_config_json) as Partial<LatexTemplateConfig>;
          if (parsedTpl && typeof parsedTpl === 'object') {
            if (typeof parsedTpl.templateVersion !== 'number' || parsedTpl.templateVersion < 2) {
              needsTemplateVersionPersist = true;
            }
            activeLatexTemplate.value = normalizeLatexTemplateConfig({
              ...parsedTpl,
              id: selectedLatexTemplateId.value,
              name: parsedTpl.name || activeLatexTemplate.value.name,
            });
          }
        } catch {
          // Fallback auf Basis-Vorlage
        }
      }
    } else {
      // Standard-Initialzustand für einen neuen Stammahn (keine Vor-Selektion überschreiben)
      selectedBranchIds.value = [];
      excludedBranchIds.value = [];
      useManualBranchSelection.value = true;
      lineagePolicy.value = 'patrilinear';
      latexMaxGenerations.value = 20;
      includeAncestorsBlock.value = false;
      exportLangOverride.value = 'auto';
      bookTitle.value = '';
      bookSubtitle.value = '';
      selectLatexTemplate(DEFAULT_LATEX_TEMPLATES[0].id);
    }
  } catch (err) {
    console.warn('Could not load latex book config:', err);
  } finally {
    isHydratingConfig = false;
    if (needsTemplateVersionPersist) {
      scheduleSaveBookConfig();
    }
  }
}

async function persistBookConfigNow(explicitRootId?: string) {
  const rootId = explicitRootId || effectiveRootPersonId.value;
  if (!rootId || isHydratingConfig) return;
  try {
    await invoke<LatexBookConfigDto>('save_latex_book_config', {
      config: {
        root_person_id: rootId,
        selected_branch_ids_json: JSON.stringify(selectedBranchIds.value),
        excluded_branch_ids_json: JSON.stringify(excludedBranchIds.value),
        branches_migrated: true,
        lineage_policy: lineagePolicy.value,
        template_id: selectedLatexTemplateId.value,
        template_config_json: JSON.stringify(activeLatexTemplate.value),
        max_generations: Math.max(1, Math.min(50, Number(latexMaxGenerations.value) || 20)),
        include_ancestors_block: includeAncestorsBlock.value,
        export_locale: exportLangOverride.value,
        book_title: bookTitle.value,
        book_subtitle: bookSubtitle.value,
        updated_at: new Date().toISOString(),
      } satisfies LatexBookConfigDto,
    });
  } catch (err) {
    console.warn('Could not persist latex book config:', err);
  }
}

function flushPendingBookConfigSave(explicitRootId?: string) {
  if (configSaveTimer) {
    clearTimeout(configSaveTimer);
    configSaveTimer = null;
    void persistBookConfigNow(explicitRootId);
  }
}

function handleCloseConfigModal() {
  showLatexConfigModal.value = false;
  flushPendingBookConfigSave();
}

function scheduleSaveBookConfig() {
  if (isHydratingConfig) return;
  if (configSaveTimer) clearTimeout(configSaveTimer);
  configSaveTimer = setTimeout(() => {
    configSaveTimer = null;
    void persistBookConfigNow();
  }, 350);
}

watch(
  [
    selectedBranchIds,
    excludedBranchIds,
    lineagePolicy,
    selectedLatexTemplateId,
    activeLatexTemplate,
    latexMaxGenerations,
    includeAncestorsBlock,
    exportLangOverride,
    bookTitle,
    bookSubtitle,
  ],
  () => {
    scheduleSaveBookConfig();
  },
  { deep: true }
);

let hydrateRequestSeq = 0;
let lastHydratedContextKey = '';

async function hydrateForCurrentTreeAndRoot(rootId: string, treeName: string, force = false) {
  if (!rootId) return;
  const contextKey = `${treeName}::${rootId}`;
  if (!force && contextKey === lastHydratedContextKey) return;
  const reqId = ++hydrateRequestSeq;
  lastHydratedContextKey = contextKey;

  await loadLatexTemplates();
  if (reqId !== hydrateRequestSeq) return;
  await Promise.all([
    loadBookConfigForRoot(rootId),
    loadDesignSubtreesForRoot(rootId),
    loadLineageBranches(),
  ]);
  if (reqId !== hydrateRequestSeq) return;

  if (bookTargetDir.value.trim()) {
    void inspectBookDirectory();
  } else {
    directoryInspection.value = null;
  }
}

watch(
  () => props.activeTree,
  (newTree, prevTree) => {
    if (prevTree && newTree !== prevTree) {
      // Modals beim Baumwechsel schließen, damit keine veralteten Zustände mitwandern
      showLatexConfigModal.value = false;
      showStarterModal.value = false;
      lastHydratedContextKey = '';
      if (configSaveTimer) {
        clearTimeout(configSaveTimer);
        configSaveTimer = null;
      }
    }
  }
);

watch(
  [effectiveRootPersonId, () => props.activeTree, () => props.persons],
  async ([rootId, treeName, personsList], [prevRootId, prevTree]) => {
    if (prevRootId && prevRootId !== rootId && prevTree === treeName) {
      flushPendingBookConfigSave(prevRootId);
    }
    if (!rootId || personsList.length === 0) return;
    // Warten bis persons tatsächlich zum aktuellen Baum / Root passen (nach switch_tree + loadPersons)
    if (!personsList.some(p => p.id === rootId)) return;
    await hydrateForCurrentTreeAndRoot(rootId, treeName);
  }
);

const centralBranchesForRoot = computed(() => {
  void allLineageBranches.value;
  return getBranchesForRoot(effectiveRootPersonId.value);
});

// Export-Ergebnis live berechnen (abgesichert, damit ein Daten-Fehler niemals das UI/Modals blockiert)
const latexExportResult = computed<LatexExportResult | null>(() => {
  if (!effectiveRootPersonId.value || props.persons.length === 0) return null;
  if (!props.persons.some(p => p.id === effectiveRootPersonId.value)) return null;
  try {
    return generateLatexExport(props.persons, {
      rootPersonId: effectiveRootPersonId.value,
      startCode: effectiveStartCode.value,
      lineagePolicy: lineagePolicy.value,
      rootAncestors: props.rootAncestors,
      designSubtreeAnchorIds: designSubtreeAnchorIds.value,
      maxGenerations: Math.max(1, Math.min(50, Number(latexMaxGenerations.value) || 20)),
      includeAncestorsBlock: includeAncestorsBlock.value,
      selectedBranchIds: selectedBranchIds.value,
      definedBranches: centralBranchesForRoot.value,
      excludedBranchIds: excludedBranchIds.value,
      useManualBranchSelection: useManualBranchSelection.value,
      branchSplitGeneration: branchSplitGeneration.value,
      existingIntroFiles: directoryInspection.value?.existing_intro_files || [],
      existingIntroAnchors: directoryInspection.value?.existing_intro_anchors || [],
      template: activeLatexTemplate.value,
      locale: effectiveExportLocale.value,
      dateFormat: dateFormat.value,
    });
  } catch (err) {
    console.error('LaTeX export generation failed:', err);
    return null;
  }
});

const defaultStarterTitle = computed(() => {
  if (bookTitle.value.trim()) return bookTitle.value.trim();
  const rootName = latexExportResult.value?.rootFullName || '';
  return rootName ? `Familienchronik ${rootName}` : 'Familienchronik';
});

const defaultStarterSubtitle = computed(() => {
  if (bookSubtitle.value.trim()) return bookSubtitle.value.trim();
  return effectiveExportLocale.value === 'en'
    ? 'Genealogical Family Book'
    : 'Genealogisches Familienbuch';
});

const activeLatexFile = computed(() => {
  const files = latexExportResult.value?.files || [];
  if (files.length === 0) return null;
  return files[activeLatexFileIndex.value] || files[0];
});

watch(
  () => latexExportResult.value?.files.length,
  len => {
    if (len && activeLatexFileIndex.value >= len) {
      activeLatexFileIndex.value = 0;
    }
  }
);

const previewSheetStyle = computed(() => ({
  '--sheet-margin-mm': '22px',
  '--sheet-font-pt': '11pt',
  '--entry-indent-em': `${activeLatexTemplate.value.indentStepEm ?? 1.15}em`,
  '--entry-spacing-em': `${activeLatexTemplate.value.entrySpacingEm ?? 0.45}em`,
}));

// Hierarchische Stamm-Auswahl (zentrale lineage_branches + pro-Buch Ausschlussliste)
const centralAnchorIdSet = computed(
  () => new Set(centralBranchesForRoot.value.map(b => b.anchor_person_id))
);

const unreferencedIntroFiles = computed(() => {
  const existing = directoryInspection.value?.existing_intro_files || [];
  const res = latexExportResult.value;
  if (!res || existing.length === 0) return [];
  const referenced = new Set<string>([
    res.rootIntroRelPath,
    ...res.activeSplitBranches.map(b => b.introRelPath),
  ]);
  return existing.filter(f => !referenced.has(f));
});

const centralAvailableBranches = computed(() => {
  const all = latexExportResult.value?.allAvailableBranches || [];
  return all.filter(b => centralAnchorIdSet.value.has(b.personId));
});

const unbranchedCandidates = computed(() => {
  const all = latexExportResult.value?.allAvailableBranches || [];
  return all.filter(b => !centralAnchorIdSet.value.has(b.personId));
});

const filteredCentralBranches = computed(() => {
  const q = branchFilterQuery.value.trim().toLowerCase();
  const list = centralAvailableBranches.value;
  if (!q) return list;
  return list.filter(
    b =>
      b.customName.toLowerCase().includes(q) ||
      b.name.toLowerCase().includes(q) ||
      b.code.toLowerCase().includes(q) ||
      b.shortCode.toLowerCase().includes(q) ||
      `gen. ${b.generation}`.includes(q)
  );
});

const activeBranchIdSet = computed(
  () => new Set((latexExportResult.value?.activeSplitBranches || []).map(b => b.personId))
);

function toggleBranchExclusion(personId: string) {
  if (excludedBranchIds.value.includes(personId)) {
    excludedBranchIds.value = excludedBranchIds.value.filter(id => id !== personId);
  } else {
    excludedBranchIds.value = [...excludedBranchIds.value, personId];
  }
}

async function addCentralBranchesByGeneration(gen: number) {
  if (!effectiveRootPersonId.value) return;
  const ids = (latexExportResult.value?.allAvailableBranches || [])
    .filter(b => b.generation === gen && !centralAnchorIdSet.value.has(b.personId))
    .map(b => b.personId);
  if (ids.length === 0) return;
  try {
    isBranchMutationRunning.value = true;
    await bulkCreateLineageBranches(effectiveRootPersonId.value, ids);
  } finally {
    isBranchMutationRunning.value = false;
  }
}

async function adoptDesignSubtreesAsBranches() {
  if (!effectiveRootPersonId.value || designSubtreeAnchorIds.value.length === 0) return;
  try {
    isBranchMutationRunning.value = true;
    await bulkCreateLineageBranches(effectiveRootPersonId.value, designSubtreeAnchorIds.value);
  } finally {
    isBranchMutationRunning.value = false;
  }
}

async function addSingleCentralBranchFromExport() {
  if (!effectiveRootPersonId.value || !addBranchAnchorId.value) return;
  try {
    isBranchMutationRunning.value = true;
    await upsertLineageBranch({
      root_person_id: effectiveRootPersonId.value,
      anchor_person_id: addBranchAnchorId.value,
      name: addBranchCustomName.value.trim(),
    });
    excludedBranchIds.value = excludedBranchIds.value.filter(id => id !== addBranchAnchorId.value);
    addBranchAnchorId.value = '';
    addBranchCustomName.value = '';
  } finally {
    isBranchMutationRunning.value = false;
  }
}

function startInlineBranchRename(b: DetectedBranchInfo) {
  editingCentralAnchorId.value = b.personId;
  editingCentralName.value = b.customName || '';
}

function cancelInlineBranchRename() {
  editingCentralAnchorId.value = null;
  editingCentralName.value = '';
}

async function saveInlineBranchRename(b: DetectedBranchInfo) {
  if (!effectiveRootPersonId.value) return;
  try {
    isBranchMutationRunning.value = true;
    await upsertLineageBranch({
      id: b.centralBranchId || null,
      root_person_id: effectiveRootPersonId.value,
      anchor_person_id: b.personId,
      name: editingCentralName.value.trim(),
      short_code: b.shortCode || '',
      color: b.color || '',
      notes: b.notes || '',
    });
    editingCentralAnchorId.value = null;
    editingCentralName.value = '';
  } finally {
    isBranchMutationRunning.value = false;
  }
}

async function removeCentralBranchFromExport(b: DetectedBranchInfo) {
  if (!b.centralBranchId) return;
  try {
    isBranchMutationRunning.value = true;
    confirmDeleteCentralBranchId.value = null;
    await deleteLineageBranch(b.centralBranchId);
    excludedBranchIds.value = excludedBranchIds.value.filter(id => id !== b.personId);
  } finally {
    isBranchMutationRunning.value = false;
  }
}

function getBranchIntroDisplayLabel(b: DetectedBranchInfo): string {
  const refLbl = formatBranchRefLabel(
    b.code,
    b.customName,
    effectiveExportLocale.value,
    activeLatexTemplate.value.branchHeadingStyle || 'name_with_progenitor'
  );
  return `${refLbl} — ${b.name}`;
}

// Verzeichnis-Inspektion (debounced & race-safe)
const expectedExportFileKey = computed(() => {
  const files = latexExportResult.value?.files || [];
  return files.map(f => `${f.role}:${f.fileName}`).join('|');
});

async function inspectBookDirectory() {
  const dir = bookTargetDir.value.trim();
  const res = latexExportResult.value;
  if (!dir || !res) {
    inspectRequestSeq++;
    directoryInspection.value = null;
    isInspectingDir.value = false;
    return;
  }
  const reqId = ++inspectRequestSeq;
  isInspectingDir.value = true;
  try {
    const expectedFiles = res.files.map(f => ({
      file_name: f.fileName,
      role: f.role,
    }));
    const dto = await invoke<LatexDirectoryInspectionDto>('inspect_latex_book_directory', {
      dirPath: dir,
      expectedFiles,
    });
    if (reqId !== inspectRequestSeq) return;
    directoryInspection.value = dto;
  } catch (err) {
    if (reqId !== inspectRequestSeq) return;
    directoryInspection.value = null;
    saveErrorMsg.value = String(err);
  } finally {
    if (reqId === inspectRequestSeq) {
      isInspectingDir.value = false;
    }
  }
}

watch([bookTargetDir, expectedExportFileKey], () => {
  if (inspectDebounceTimer) {
    clearTimeout(inspectDebounceTimer);
    inspectDebounceTimer = null;
  }
  if (bookTargetDir.value.trim()) {
    inspectDebounceTimer = setTimeout(() => {
      inspectDebounceTimer = null;
      void inspectBookDirectory();
    }, 250);
  } else {
    inspectRequestSeq++;
    directoryInspection.value = null;
  }
});

async function pickBookTargetDirectory(): Promise<string | null> {
  try {
    const picked = await open({
      directory: true,
      multiple: false,
      defaultPath: bookTargetDir.value || undefined,
    });
    if (typeof picked === 'string' && picked.trim()) {
      const clean = picked.trim();
      bookTargetDir.value = clean;
      persistLocalBookTargetDir(effectiveRootPersonId.value, clean);
      saveErrorMsg.value = '';
      return clean;
    }
    return null;
  } catch (err) {
    saveErrorMsg.value = String(err);
    return null;
  }
}

// 1. Primärer Alltags-Sync: aktualisiert ausschließlich export/ + bereinigt verwaiste stamm_*.tex
async function syncExportDirectory() {
  const res = latexExportResult.value;
  if (!res) return;
  if (!bookTargetDir.value.trim()) {
    const picked = await pickBookTargetDirectory();
    if (!picked) return;
  }

  isSyncingDir.value = true;
  saveStatusMsg.value = '';
  saveErrorMsg.value = '';
  try {
    const payload = res.files.map(f => ({
      file_name: f.fileName,
      content: f.texContent,
    }));
    const syncRes = await invoke<LatexDirectorySyncResultDto>('sync_latex_export_directory', {
      dirPath: bookTargetDir.value.trim(),
      files: payload,
      pruneObsoleteStammFiles: true,
    });
    await inspectBookDirectory();
    saveStatusMsg.value = t('export_latex_sync_export_success', {
      written: syncRes.written_files.length,
      deleted: syncRes.deleted_files.length,
    });
  } catch (err) {
    saveErrorMsg.value = `${t('export_latex_sync_err')}: ${err}`;
  } finally {
    isSyncingDir.value = false;
  }
}

// 2. Sekundär: Einmal-Aktion Starter-Projekt (Master .tex) initialisieren
async function handleInitializeStarterProject(
  mainTexContent: string,
  overwriteMain: boolean,
  title: string,
  subtitle: string,
  masterFileName: string
) {
  if (!bookTargetDir.value.trim()) {
    const picked = await pickBookTargetDirectory();
    if (!picked) return;
  }

  isInitializingStarter.value = true;
  saveStatusMsg.value = '';
  saveErrorMsg.value = '';
  try {
    bookTitle.value = title;
    bookSubtitle.value = subtitle;
    await invoke<LatexStarterProjectResultDto>('init_latex_starter_project', {
      dirPath: bookTargetDir.value.trim(),
      mainTexContent,
      overwriteMain,
      masterFileName,
    });
    // Direkt export/ mit synchronisieren, damit die Master-Datei sofort kompilierbar ist
    const res = latexExportResult.value;
    if (res && res.files.length > 0) {
      await invoke<LatexDirectorySyncResultDto>('sync_latex_export_directory', {
        dirPath: bookTargetDir.value.trim(),
        files: res.files.map(f => ({ file_name: f.fileName, content: f.texContent })),
        pruneObsoleteStammFiles: true,
      });
    }
    showStarterModal.value = false;
    await inspectBookDirectory();
    saveStatusMsg.value = t('export_latex_starter_init_success', { file: masterFileName });
  } catch (err) {
    saveErrorMsg.value = String(err);
  } finally {
    isInitializingStarter.value = false;
  }
}

// 3. Tertiär: Einmal-Export (Komplettpaket in frei gewählten Ordner)
async function exportOneShotBundleToFolder() {
  const res = latexExportResult.value;
  if (!res || res.files.length === 0) return;
  saveStatusMsg.value = '';
  saveErrorMsg.value = '';
  try {
    const picked = await open({
      directory: true,
      multiple: false,
      defaultPath: bookTargetDir.value || undefined,
    });
    if (typeof picked !== 'string' || !picked.trim()) return;

    const starterMain = generateStarterMainTex({
      engine: 'pdflatex',
      documentClass: 'scrbook',
      paperSize: 'a4paper',
      fontSize: '11pt',
      marginMm: 22,
      title: defaultStarterTitle.value,
      subtitle: defaultStarterSubtitle.value,
      locale: effectiveExportLocale.value,
      enableIndexGeneration: activeLatexTemplate.value.enableIndexGeneration,
    });

    const out = await invoke<LatexDirectorySyncResultDto>('export_latex_one_shot_bundle', {
      dirPath: picked.trim(),
      exportFiles: res.files.map(f => ({
        file_name: f.fileName,
        content: f.texContent,
      })),
      mainTexContent: starterMain,
    });
    saveStatusMsg.value = t('export_latex_save_bundle_success', {
      count: out.written_files.length,
    });
  } catch (err) {
    saveErrorMsg.value = String(err);
  }
}

// Optionale Intro-Datei anlegen & im System-Editor öffnen
async function createOrOpenIntroFile(
  relIntroPath: string,
  headingComment: string,
  anchorPersonId?: string
) {
  saveErrorMsg.value = '';
  if (!bookTargetDir.value.trim()) {
    const picked = await pickBookTargetDirectory();
    if (!picked) return;
  }

  isOpeningIntroPath.value = relIntroPath;
  try {
    const res = await invoke<LatexIntroFileResultDto>('create_or_open_latex_intro_file', {
      dirPath: bookTargetDir.value.trim(),
      relIntroPath,
      headingComment,
      anchorPersonId: anchorPersonId?.trim() || null,
    });
    if (res.created) {
      saveStatusMsg.value = t('export_latex_intro_created_msg', { file: res.rel_path });
    }
    await inspectBookDirectory();
  } catch (err) {
    saveErrorMsg.value = String(err);
  } finally {
    isOpeningIntroPath.value = null;
  }
}

async function copyActiveLatexSource() {
  if (!activeLatexFile.value) return;
  try {
    await navigator.clipboard.writeText(activeLatexFile.value.texContent);
    latexCopySuccess.value = true;
    setTimeout(() => (latexCopySuccess.value = false), 1800);
  } catch (err) {
    saveErrorMsg.value = String(err);
  }
}

function handlePreviewClick(evt: MouseEvent) {
  const target = evt.target as HTMLElement | null;
  const linkEl = target?.closest('.preview-branch-link') as HTMLElement | null;
  if (!linkEl) return;
  const targetFile = linkEl.dataset.targetBranch;
  if (!targetFile || !latexExportResult.value) return;
  const idx = latexExportResult.value.files.findIndex(f => f.fileName === targetFile);
  if (idx !== -1) {
    activeLatexFileIndex.value = idx;
  }
}

onMounted(async () => {
  const rootId = effectiveRootPersonId.value;
  if (rootId && props.persons.some(p => p.id === rootId)) {
    await hydrateForCurrentTreeAndRoot(rootId, props.activeTree, true);
  } else {
    await loadLatexTemplates();
  }
});

onUnmounted(() => {
  if (inspectDebounceTimer) clearTimeout(inspectDebounceTimer);
  if (configSaveTimer) {
    clearTimeout(configSaveTimer);
    void persistBookConfigNow();
  }
});
</script>

<template>
  <div class="latex-export-workspace">
    <!-- Linke Steuerungs-Sidebar -->
    <aside class="latex-sidebar" :class="{ collapsed: isLeftPanelCollapsed }">
      <div class="sidebar-top-bar">
        <span v-if="!isLeftPanelCollapsed" class="sidebar-title">📚 {{ t('export_latex_sidebar_title') }}</span>
        <button
          type="button"
          class="btn-collapse-sidebar"
          @click="isLeftPanelCollapsed = !isLeftPanelCollapsed"
          :title="isLeftPanelCollapsed ? 'Sidebar öffnen' : 'Sidebar einklappen'"
        >
          {{ isLeftPanelCollapsed ? '▶' : '◀' }}
        </button>
      </div>

      <div v-if="!isLeftPanelCollapsed" class="sidebar-scroll-content">
        <!-- Karte 1: Stammahn & Genealogie -->
        <section class="export-card">
          <h4 class="card-title">1. {{ t('export_latex_source_title') }}</h4>

          <div class="field-row">
            <label class="field-lbl">{{ t('export_latex_proband_lbl') }}</label>
            <select
              v-if="rootAncestors.length > 0"
              :value="effectiveRootPersonId"
              @change="e => emit('update:selectedExportRootId', (e.target as HTMLSelectElement).value)"
              class="export-select"
            >
              <option v-for="ra in rootAncestors" :key="ra.person_id" :value="ra.person_id">
                [{{ ra.starting_code }}] {{ [ra.given_name, ra.surname].filter(Boolean).join(' ') }}
              </option>
            </select>
            <select
              v-else
              :value="effectiveRootPersonId"
              @change="e => emit('update:selectedExportRootId', (e.target as HTMLSelectElement).value)"
              class="export-select"
            >
              <option v-for="p in sortedPersonsFallback.slice(0, 120)" :key="p.id" :value="p.id">
                {{ [p.given_name, p.surname].filter(Boolean).join(' ') || 'N.N.' }}
              </option>
            </select>
          </div>

          <div class="field-row">
            <label class="field-lbl">{{ t('export_latex_policy_lbl') }}</label>
            <select v-model="lineagePolicy" class="export-select">
              <option value="patrilinear">{{ t('export_latex_policy_patri') }}</option>
              <option value="matrilinear">{{ t('export_latex_policy_matri') }}</option>
              <option value="oldest_branch">{{ t('export_latex_policy_oldest') }}</option>
            </select>
          </div>

          <div class="two-col-row">
            <div class="field-row">
              <label class="field-lbl">{{ t('export_language_label') }}</label>
              <ExportLanguageSelect v-model="exportLangOverride" />
            </div>
            <div class="field-row">
              <label class="field-lbl">{{ t('export_latex_max_gen_lbl') }}</label>
              <input type="number" v-model.number="latexMaxGenerations" min="1" max="50" class="export-input" />
            </div>
          </div>

          <label
            class="check-row"
            :class="{ disabled: !latexExportResult?.hasKnownAncestors }"
            :title="!latexExportResult?.hasKnownAncestors ? t('export_latex_no_ancestors_hint') : ''"
          >
            <input
              type="checkbox"
              v-model="includeAncestorsBlock"
              :disabled="!latexExportResult?.hasKnownAncestors"
            />
            <span>{{ t('export_latex_opt_include_ancestors') }}</span>
          </label>
        </section>

        <!-- Karte 2: Hierarchische Stämme & Intros (aus zentralen lineage_branches) -->
        <section v-if="latexExportResult" class="export-card">
          <div class="card-header-row">
            <h4 class="card-title">2. {{ t('export_latex_branch_split_title') }}</h4>
            <div class="card-header-badges">
              <span class="mini-count-badge">
                {{ latexExportResult.activeSplitBranches.length }} / {{ centralAvailableBranches.length }} {{ t('export_latex_branches_lbl') }}
              </span>
              <button
                type="button"
                class="btn-mini-action"
                @click="showAddCentralBranchDrawer = !showAddCentralBranchDrawer"
              >
                {{ showAddCentralBranchDrawer ? '✕' : '➕ ' + t('lineage_branch_add_central_short') }}
              </button>
            </div>
          </div>

          <div v-if="showAddCentralBranchDrawer" class="branch-central-add-box">
            <div class="gen-preselect-row">
              <span class="mini-lbl">{{ t('lineage_branch_quick_create_gen') }}:</span>
              <button
                v-for="g in latexExportResult.detectedGenerations.filter(x => x.generation >= 2 && x.branchesWithChildrenCount > 0)"
                :key="g.generation"
                type="button"
                class="gen-chip-btn"
                :disabled="isBranchMutationRunning"
                @click="addCentralBranchesByGeneration(g.generation)"
              >
                + Gen. {{ g.generation }} ({{ g.branchesWithChildrenCount }})
              </button>
            </div>
            <button
              v-if="designSubtreeAnchorIds.length > 0"
              type="button"
              class="btn-mini-action"
              :disabled="isBranchMutationRunning"
              @click="adoptDesignSubtreesAsBranches"
            >
              🎨 {{ t('export_latex_adopt_design_subtrees') }} ({{ designSubtreeAnchorIds.length }})
            </button>
            <div v-if="unbranchedCandidates.length > 0" class="central-single-add-row">
              <select v-model="addBranchAnchorId" class="export-select compact">
                <option value="">{{ t('lineage_branch_select_candidate_placeholder') }}</option>
                <option v-for="cand in unbranchedCandidates" :key="cand.personId" :value="cand.personId">
                  [{{ cand.code }}] {{ cand.name }} (G{{ cand.generation }})
                </option>
              </select>
              <div class="central-single-add-inputs">
                <input
                  v-model="addBranchCustomName"
                  type="text"
                  class="export-input compact"
                  :placeholder="t('lineage_branch_name_placeholder')"
                />
                <button
                  type="button"
                  class="btn-mini-action"
                  :disabled="!addBranchAnchorId || isBranchMutationRunning"
                  @click="addSingleCentralBranchFromExport"
                >
                  ➕ {{ t('add_btn') }}
                </button>
              </div>
            </div>
          </div>

          <input
            type="text"
            v-model="branchFilterQuery"
            class="export-input compact"
            :placeholder="t('export_latex_branch_filter_ph')"
          />

          <div class="branch-checklist">
            <!-- Hauptkapitel (Ebene 1) mit Friendly Name & Intro-Aktion -->
            <div class="branch-check-row root-chapter-row">
              <template v-if="!editingRootFriendlyInline">
                <div class="branch-main-info">
                  <span
                    v-if="latexExportResult.rootColor"
                    class="export-branch-color-dot"
                    :style="{ backgroundColor: latexExportResult.rootColor }"
                  ></span>
                  <span class="level-badge level-1">E1</span>
                  <span class="branch-code-badge">[{{ latexExportResult.rootCode }}]</span>
                  <span class="branch-name-txt">
                    {{ latexExportResult.rootCustomName || latexExportResult.rootFullName }}
                    <small v-if="latexExportResult.rootCustomName" class="branch-progenitor-sub">
                      ({{ latexExportResult.rootFullName }})
                    </small>
                  </span>
                  <span v-if="latexExportResult.rootShortCode" class="branch-code-badge">
                    {{ latexExportResult.rootShortCode }}
                  </span>
                </div>
                <div class="branch-row-inline-actions">
                  <button
                    v-if="rootAncestors.some(r => r.person_id === latexExportResult?.rootPersonId)"
                    type="button"
                    class="btn-branch-icon"
                    :title="t('lineage_branch_edit_btn')"
                    @click.stop="startInlineRootRename"
                  >
                    ✏️
                  </button>
                  <button
                    type="button"
                    class="btn-intro-inline"
                    :class="{ exists: latexExportResult.rootIntroExists }"
                    :disabled="isOpeningIntroPath === latexExportResult.rootIntroRelPath"
                    :title="latexExportResult.rootIntroRelPath"
                    @click="createOrOpenIntroFile(latexExportResult.rootIntroRelPath, `${latexExportResult.rootCustomName || t('lineage_branch_level_main')} [${latexExportResult.rootCode}] — ${latexExportResult.rootFullName}`, latexExportResult.rootPersonId)"
                  >
                    {{ latexExportResult.rootIntroExists ? '✍️ ' + t('export_latex_intro_open_short') : '➕ ' + t('export_latex_intro_create_short') }}
                  </button>
                </div>
              </template>
              <div v-else class="branch-inline-rename-row">
                <input
                  v-model="editingRootFriendlyName"
                  type="text"
                  class="export-input compact"
                  :placeholder="t('lineage_branch_main_name_placeholder')"
                  @keyup.enter="saveInlineRootRename"
                  @keyup.esc="cancelInlineRootRename"
                />
                <button type="button" class="btn-branch-icon" @click="saveInlineRootRename">💾</button>
                <button type="button" class="btn-branch-icon" @click="cancelInlineRootRename">✕</button>
              </div>
            </div>

            <!-- Zentrale Stämme & Substämme (Checkbox = in diesem Buch enthalten) -->
            <div
              v-for="b in filteredCentralBranches"
              :key="b.personId"
              class="branch-check-row"
              :class="{ selected: activeBranchIdSet.has(b.personId), excluded: !activeBranchIdSet.has(b.personId) }"
              :style="{ paddingLeft: `${8 + Math.min(b.treeDepth, 5) * 14}px` }"
            >
              <template v-if="editingCentralAnchorId !== b.personId">
                <label class="branch-check-label">
                  <input
                    type="checkbox"
                    :checked="activeBranchIdSet.has(b.personId)"
                    @change="toggleBranchExclusion(b.personId)"
                  />
                  <span
                    v-if="b.color"
                    class="export-branch-color-dot"
                    :style="{ backgroundColor: b.color }"
                  ></span>
                  <span
                    v-if="activeBranchIdSet.has(b.personId)"
                    class="level-badge"
                    :class="`level-${Math.min(b.headingLevel, 4)}`"
                  >
                    E{{ b.headingLevel }}
                  </span>
                  <span class="branch-code-badge">[{{ b.code }}]</span>
                  <span class="branch-name-txt" :title="b.customName ? `${b.customName} (${b.name})` : b.name">
                    {{ b.customName || b.name }}
                    <small v-if="b.customName" class="branch-progenitor-sub">({{ b.name }})</small>
                  </span>
                  <span v-if="b.shortCode" class="branch-code-badge">{{ b.shortCode }}</span>
                  <span class="branch-meta-txt">G{{ b.generation }} · {{ b.totalDescendantCount }}</span>
                </label>
                <div class="branch-row-inline-actions">
                  <template v-if="b.centralBranchId && confirmDeleteCentralBranchId === b.centralBranchId">
                    <button
                      type="button"
                      class="btn-branch-icon danger"
                      :disabled="isBranchMutationRunning"
                      @click.stop="removeCentralBranchFromExport(b)"
                    >
                      {{ t('settings_confirm_yes') }}
                    </button>
                    <button
                      type="button"
                      class="btn-branch-icon"
                      @click.stop="confirmDeleteCentralBranchId = null"
                    >
                      ✕
                    </button>
                  </template>
                  <template v-else>
                    <button
                      type="button"
                      class="btn-branch-icon"
                      :title="t('lineage_branch_edit_btn')"
                      @click.stop="startInlineBranchRename(b)"
                    >
                      ✏️
                    </button>
                    <button
                      v-if="b.centralBranchId"
                      type="button"
                      class="btn-branch-icon danger"
                      :title="t('lineage_branch_delete_btn')"
                      :disabled="isBranchMutationRunning"
                      @click.stop="confirmDeleteCentralBranchId = b.centralBranchId"
                    >
                      🗑️
                    </button>
                    <button
                      v-if="activeBranchIdSet.has(b.personId)"
                      type="button"
                      class="btn-intro-inline"
                      :class="{ exists: b.introExists }"
                      :disabled="isOpeningIntroPath === b.introRelPath"
                      :title="b.introRelPath"
                      @click.stop="createOrOpenIntroFile(b.introRelPath, getBranchIntroDisplayLabel(b), b.personId)"
                    >
                      {{ b.introExists ? '✍️' : '➕' }}
                    </button>
                  </template>
                </div>
              </template>
              <div v-else class="branch-inline-rename-row">
                <input
                  v-model="editingCentralName"
                  type="text"
                  class="export-input compact"
                  :placeholder="t('lineage_branch_name_placeholder')"
                  @keyup.enter="saveInlineBranchRename(b)"
                  @keyup.esc="cancelInlineBranchRename"
                />
                <button
                  type="button"
                  class="btn-branch-icon"
                  :disabled="isBranchMutationRunning"
                  @click="saveInlineBranchRename(b)"
                >
                  💾
                </button>
                <button type="button" class="btn-branch-icon" @click="cancelInlineBranchRename">
                  ✕
                </button>
              </div>
            </div>

            <div v-if="filteredCentralBranches.length === 0" class="hint-text pad-xs">
              {{ centralAvailableBranches.length === 0 ? t('lineage_branch_export_empty_hint') : t('export_latex_no_branches') }}
            </div>
          </div>
        </section>

        <!-- Karte 3: Familienbuch-Sync & Vorlage -->
        <section class="export-card">
          <div class="card-header-row">
            <h4 class="card-title">3. {{ t('export_latex_book_sync_title') }}</h4>
            <button type="button" class="btn-mini-action" @click="showLatexConfigModal = true">
              ⚙️ {{ t('export_latex_open_config_btn') }}
            </button>
          </div>

          <div class="field-row">
            <label class="field-lbl">{{ t('export_latex_template_select') }}</label>
            <select
              :value="selectedLatexTemplateId"
              @change="e => selectLatexTemplate((e.target as HTMLSelectElement).value)"
              class="export-select"
            >
              <optgroup :label="t('export_latex_builtin_templates')">
                <option v-for="tpl in DEFAULT_LATEX_TEMPLATES" :key="tpl.id" :value="tpl.id">
                  {{ tpl.name }}
                </option>
              </optgroup>
              <optgroup v-if="savedLatexTemplates.length > 0" :label="t('export_latex_saved_templates')">
                <option v-for="st in savedLatexTemplates" :key="st.id" :value="st.id">
                  {{ st.name }}
                </option>
              </optgroup>
            </select>
          </div>

          <div class="field-row">
            <label class="field-lbl">{{ t('export_latex_target_dir_lbl') }}</label>
            <div class="dir-picker-row">
              <input
                type="text"
                :value="bookTargetDir"
                readonly
                class="export-input dir-readonly"
                :placeholder="t('export_latex_target_dir_ph')"
              />
              <button type="button" class="btn-pick-dir" @click="pickBookTargetDirectory">
                📂 {{ t('export_latex_pick_dir_btn') }}
              </button>
            </div>
          </div>

          <!-- Status-Zeile zu Master-Datei (.tex) & export/ Sync-Plan -->
          <div v-if="directoryInspection" class="sync-status-box">
            <div
              class="main-tex-pill"
              :class="directoryInspection.main_tex_exists ? 'ok' : 'missing'"
            >
              <template v-if="directoryInspection.main_tex_exists && primaryMasterTexName">
                <div>✓ {{ t('export_latex_main_tex_found', { file: primaryMasterTexName }) }}</div>
                <div v-if="additionalMasterFiles.length > 0" class="main-tex-multi-sub">
                  {{ t('export_latex_master_multi_hint', { files: additionalMasterFiles.join(', ') }) }}
                </div>
              </template>
              <template v-else>
                ⚠️ {{ t('export_latex_main_tex_missing') }}
              </template>
            </div>
            <div class="sync-status-title">{{ t('export_latex_sync_plan_title') }} (<code>export/</code>):</div>
            <ul class="sync-file-list">
              <li v-for="f in directoryInspection.files" :key="f.file_name" class="sync-file-row">
                <span class="sync-badge" :class="`badge-${f.action}`">
                  {{
                    f.action === 'delete'
                      ? '🗑️ ' + t('export_latex_act_delete')
                      : f.action === 'update'
                        ? '🔄 ' + t('export_latex_act_update')
                        : '✨ ' + t('export_latex_act_create')
                  }}
                </span>
                <span class="sync-fname">{{ f.file_name }}</span>
              </li>
            </ul>
            <div v-if="unreferencedIntroFiles.length > 0" class="sync-unreferenced-box">
              <div class="sync-unreferenced-title">
                ℹ️ {{ t('export_latex_unreferenced_intros_lbl', { count: unreferencedIntroFiles.length }) }}
              </div>
              <ul class="sync-unreferenced-list">
                <li v-for="uf in unreferencedIntroFiles" :key="uf" class="sync-unreferenced-row">
                  <code>{{ uf }}</code>
                </li>
              </ul>
            </div>
          </div>

          <!-- 3 klare Export-Aktionen -->
          <div class="export-actions-stack">
            <button
              type="button"
              class="btn-primary-sync"
              :disabled="!latexExportResult || isSyncingDir"
              @click="syncExportDirectory"
            >
              {{ isSyncingDir ? '⏳ ...' : '🔄 ' + t('export_latex_sync_export_btn') }}
            </button>
            <button
              type="button"
              class="btn-secondary-action"
              :disabled="!latexExportResult"
              @click="showStarterModal = true"
            >
              📘 {{ t('export_latex_starter_init_btn') }}
            </button>
            <button
              type="button"
              class="btn-tertiary-action"
              :disabled="!latexExportResult"
              @click="exportOneShotBundleToFolder"
            >
              📦 {{ t('export_latex_oneshot_export_btn') }}
            </button>
          </div>

          <div v-if="saveStatusMsg" class="status-banner ok">{{ saveStatusMsg }}</div>
          <div v-if="saveErrorMsg" class="status-banner err">{{ saveErrorMsg }}</div>
        </section>
      </div>
    </aside>

    <!-- Rechter Vorschau-Bereich -->
    <main class="latex-preview-main">
      <div class="preview-topbar" v-if="latexExportResult && activeLatexFile">
        <div class="preview-stats">
          <span class="stat-pill">👥 {{ latexExportResult.totalEntries }} {{ t('export_latex_entries_lbl') }}</span>
          <span class="stat-pill">🧬 {{ latexExportResult.maxGenerationReached }} {{ t('export_latex_gens_lbl') }}</span>
          <span class="stat-pill">🌿 {{ latexExportResult.activeSplitBranches.length }} {{ t('export_latex_branches_lbl') }}</span>
          <span v-if="latexExportResult.ancestorsEntryCount > 0" class="stat-pill anc">
            ⬆️ {{ latexExportResult.ancestorsEntryCount }} {{ t('export_latex_ancestors_pill') }}
          </span>
        </div>

        <div class="preview-mode-controls">
          <button
            type="button"
            class="btn-viewport"
            :class="{ active: latexViewMode === 'visual' }"
            @click="latexViewMode = 'visual'"
          >
            🖨️ {{ t('export_latex_view_visual') }}
          </button>
          <button
            type="button"
            class="btn-viewport"
            :class="{ active: latexViewMode === 'source' }"
            @click="latexViewMode = 'source'"
          >
            💻 {{ t('export_latex_view_source') }}
          </button>
          <button type="button" class="btn-copy-code" @click="copyActiveLatexSource">
            {{ latexCopySuccess ? '✓ ' + t('export_latex_copied') : '📋 ' + t('export_latex_copy_code') }}
          </button>
        </div>
      </div>

      <!-- Datei-Tabs (Format, Gliederung, Vorfahren, Hauptstamm, hierarchische Stämme) -->
      <div v-if="latexExportResult && latexExportResult.files.length > 0" class="file-tabs-strip">
        <button
          v-for="(f, idx) in latexExportResult.files"
          :key="f.fileName"
          type="button"
          class="file-tab-btn"
          :class="{ active: activeLatexFileIndex === idx, [`role-${f.role}`]: true }"
          @click="activeLatexFileIndex = idx"
          :title="f.fileName"
        >
          <span v-if="f.role === 'format'">🎨</span>
          <span v-else-if="f.role === 'structure'">📑</span>
          <span v-else-if="f.isMainFile">🌳</span>
          <span v-else>🌿</span>
          <span>{{ f.label }}</span>
        </button>
      </div>

      <!-- Vorschau-Inhalt -->
      <div v-if="activeLatexFile" class="preview-viewport">
        <div
          v-if="latexViewMode === 'visual'"
          class="latex-sheet-paper"
          :style="previewSheetStyle"
          @click="handlePreviewClick"
          v-html="activeLatexFile.previewHtml"
        ></div>
        <div v-else class="latex-source-container">
          <pre class="latex-source-code"><code>{{ activeLatexFile.texContent }}</code></pre>
        </div>
      </div>
      <div v-else class="preview-empty-state">
        <p>{{ t('export_latex_empty_preview') }}</p>
      </div>
    </main>

    <!-- Erscheinungsbild- & Textmasken-Modal (Standard + Experten-Modus) -->
    <LatexConfigModal
      :show="showLatexConfigModal"
      :template="activeLatexTemplate"
      :selected-template-id="selectedLatexTemplateId"
      :saved-templates="savedLatexTemplates"
      :builtin-templates="DEFAULT_LATEX_TEMPLATES"
      @close="handleCloseConfigModal"
      @select-template="selectLatexTemplate"
      @save-template="handleSaveLatexTemplate"
      @delete-template="handleDeleteLatexTemplate"
    />

    <!-- Einmal-Dialog: Starter-Projekt (Master .tex) initialisieren -->
    <LatexStarterProjectModal
      :show="showStarterModal"
      :book-target-dir="bookTargetDir"
      :main-tex-exists="Boolean(directoryInspection?.main_tex_exists)"
      :master-tex-name="primaryMasterTexName"
      :detected-master-files="detectedMasterFiles"
      :default-title="defaultStarterTitle"
      :default-subtitle="defaultStarterSubtitle"
      :locale="effectiveExportLocale"
      :enable-index-generation="activeLatexTemplate.enableIndexGeneration"
      :is-busy="isInitializingStarter"
      @close="showStarterModal = false"
      @pick-dir="pickBookTargetDirectory"
      @initialize="handleInitializeStarterProject"
    />
  </div>
</template>

<style scoped>
.latex-export-workspace {
  display: flex;
  flex: 1;
  min-height: 0;
  background: #f1f5f9;
}

.latex-sidebar {
  width: 400px;
  min-width: 350px;
  background: #ffffff;
  border-right: 1px solid #cbd5e1;
  display: flex;
  flex-direction: column;
  min-height: 0;
  transition: width 0.2s ease;
}

.latex-sidebar.collapsed {
  width: 44px;
  min-width: 44px;
}

.sidebar-top-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 12px;
  border-bottom: 1px solid #e2e8f0;
  background: #f8fafc;
}

.sidebar-title {
  font-size: 0.86rem;
  font-weight: 700;
  color: #0f172a;
}

.btn-collapse-sidebar {
  border: 1px solid #cbd5e1;
  background: #ffffff;
  border-radius: 4px;
  padding: 2px 7px;
  cursor: pointer;
  font-size: 0.75rem;
}

.sidebar-scroll-content {
  flex: 1;
  overflow-y: auto;
  padding: 12px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.export-card {
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  padding: 10px 12px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.card-header-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.card-title {
  margin: 0;
  font-size: 0.82rem;
  font-weight: 700;
  color: #1e293b;
}

.mini-count-badge {
  font-size: 0.72rem;
  font-weight: 700;
  color: #1d4ed8;
  background: #eff6ff;
  border: 1px solid #bfdbfe;
  padding: 1px 7px;
  border-radius: 999px;
}

.field-row {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.field-lbl,
.mini-lbl {
  font-size: 0.74rem;
  font-weight: 600;
  color: #475569;
}

.export-select,
.export-input {
  width: 100%;
  padding: 6px 8px;
  border: 1px solid #cbd5e1;
  border-radius: 5px;
  font-size: 0.8rem;
  background: #ffffff;
  color: #0f172a;
  box-sizing: border-box;
}

.export-input.compact {
  padding: 5px 8px;
  font-size: 0.76rem;
}

.two-col-row {
  display: grid;
  grid-template-columns: 1fr 88px;
  gap: 8px;
}

.check-row {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 0.76rem;
  color: #334155;
  cursor: pointer;
}

.check-row.disabled {
  opacity: 0.55;
  cursor: not-allowed;
}

.branch-quick-actions {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.gen-preselect-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px;
}

.gen-chip-btn {
  border: 1px solid #cbd5e1;
  background: #f8fafc;
  color: #334155;
  border-radius: 999px;
  padding: 2px 8px;
  font-size: 0.7rem;
  font-weight: 600;
  cursor: pointer;
}

.gen-chip-btn:hover {
  background: #e2e8f0;
}

.gen-chip-btn.clear-chip {
  color: #b91c1c;
  border-color: #fecaca;
  background: #fef2f2;
}

.btn-mini-action {
  padding: 4px 8px;
  border: 1px solid #bfdbfe;
  background: #eff6ff;
  color: #1d4ed8;
  border-radius: 5px;
  font-size: 0.72rem;
  font-weight: 600;
  cursor: pointer;
  white-space: nowrap;
}

.btn-mini-action:hover {
  background: #dbeafe;
}

.branch-checklist {
  max-height: 250px;
  overflow-y: auto;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  background: #f8fafc;
}

.branch-check-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  padding: 5px 8px;
  border-bottom: 1px solid #e2e8f0;
  font-size: 0.75rem;
}

.branch-check-row:last-child {
  border-bottom: none;
}

.branch-check-row.root-chapter-row {
  background: #eff6ff;
  font-weight: 600;
}

.branch-check-row.selected {
  background: #ffffff;
}

.branch-main-info,
.branch-check-label {
  display: flex;
  align-items: center;
  gap: 5px;
  min-width: 0;
  flex: 1;
  cursor: pointer;
}

.level-badge {
  font-size: 0.66rem;
  font-weight: 800;
  padding: 1px 5px;
  border-radius: 4px;
  flex-shrink: 0;
}

.level-badge.level-1 { background: #1d4ed8; color: #ffffff; }
.level-badge.level-2 { background: #0f766e; color: #ffffff; }
.level-badge.level-3 { background: #7c3aed; color: #ffffff; }
.level-badge.level-4 { background: #b45309; color: #ffffff; }

.branch-code-badge {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 0.72rem;
  font-weight: 700;
  color: #1e293b;
  flex-shrink: 0;
}

.branch-name-txt {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: #0f172a;
}

.branch-meta-txt {
  font-size: 0.68rem;
  color: #64748b;
  margin-left: auto;
  flex-shrink: 0;
}

.btn-intro-inline {
  border: 1px solid #cbd5e1;
  background: #ffffff;
  color: #475569;
  border-radius: 4px;
  padding: 2px 6px;
  font-size: 0.68rem;
  font-weight: 600;
  cursor: pointer;
  flex-shrink: 0;
}

.btn-intro-inline.exists {
  background: #ecfdf5;
  border-color: #6ee7b7;
  color: #047857;
}

.btn-intro-inline:hover:not(:disabled) {
  background: #e2e8f0;
}

.dir-picker-row {
  display: flex;
  gap: 6px;
}

.dir-readonly {
  background: #f8fafc;
  color: #475569;
  font-size: 0.74rem;
}

.btn-pick-dir {
  border: 1px solid #cbd5e1;
  background: #ffffff;
  border-radius: 5px;
  padding: 5px 9px;
  font-size: 0.75rem;
  font-weight: 600;
  cursor: pointer;
  white-space: nowrap;
}

.sync-status-box {
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  padding: 8px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.main-tex-pill {
  font-size: 0.72rem;
  font-weight: 600;
  padding: 4px 8px;
  border-radius: 5px;
}

.main-tex-pill.ok {
  background: #ecfdf5;
  color: #047857;
  border: 1px solid #a7f3d0;
}

.main-tex-pill.missing {
  background: #fffbeb;
  color: #92400e;
  border: 1px solid #fde68a;
}

.main-tex-multi-sub {
  margin-top: 2px;
  font-size: 0.67rem;
  font-weight: 500;
  color: #065f46;
}

.sync-status-title {
  font-size: 0.72rem;
  font-weight: 700;
  color: #334155;
}

.sync-file-list {
  list-style: none;
  margin: 0;
  padding: 0;
  max-height: 140px;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.sync-file-row {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 0.7rem;
}

.sync-badge {
  padding: 1px 6px;
  border-radius: 4px;
  font-weight: 700;
  white-space: nowrap;
}

.sync-badge.badge-create { background: #dbeafe; color: #1d4ed8; }
.sync-badge.badge-update { background: #ecfdf5; color: #047857; }
.sync-badge.badge-delete { background: #fee2e2; color: #b91c1c; }

.sync-fname {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  color: #334155;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.sync-unreferenced-box {
  margin-top: 4px;
  padding-top: 6px;
  border-top: 1px dashed #cbd5e1;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.sync-unreferenced-title {
  font-size: 0.69rem;
  color: #64748b;
}

.sync-unreferenced-list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.sync-unreferenced-row {
  font-size: 0.67rem;
  color: #64748b;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.export-actions-stack {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.btn-primary-sync {
  padding: 8px 12px;
  border: 1px solid #1d4ed8;
  border-radius: 6px;
  background: #2563eb;
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 700;
  cursor: pointer;
}

.btn-primary-sync:hover:not(:disabled) {
  background: #1d4ed8;
}

.btn-secondary-action,
.btn-tertiary-action {
  padding: 7px 10px;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  background: #f8fafc;
  color: #1e293b;
  font-size: 0.76rem;
  font-weight: 600;
  cursor: pointer;
}

.btn-secondary-action:hover:not(:disabled),
.btn-tertiary-action:hover:not(:disabled) {
  background: #e2e8f0;
}

.btn-primary-sync:disabled,
.btn-secondary-action:disabled,
.btn-tertiary-action:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.status-banner {
  padding: 7px 9px;
  border-radius: 6px;
  font-size: 0.74rem;
  line-height: 1.35;
}

.status-banner.ok {
  background: #ecfdf5;
  border: 1px solid #6ee7b7;
  color: #065f46;
}

.status-banner.err {
  background: #fef2f2;
  border: 1px solid #fca5a5;
  color: #991b1b;
}

.latex-preview-main {
  flex: 1;
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
}

.preview-topbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 14px;
  background: #ffffff;
  border-bottom: 1px solid #e2e8f0;
  gap: 12px;
  flex-wrap: wrap;
}

.preview-stats {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

.stat-pill {
  font-size: 0.74rem;
  font-weight: 600;
  background: #f1f5f9;
  color: #334155;
  padding: 3px 8px;
  border-radius: 999px;
}

.stat-pill.anc {
  background: #f5f3ff;
  color: #6d28d9;
}

.preview-mode-controls {
  display: flex;
  gap: 6px;
}

.btn-viewport,
.btn-copy-code {
  border: 1px solid #cbd5e1;
  background: #ffffff;
  border-radius: 5px;
  padding: 5px 10px;
  font-size: 0.76rem;
  font-weight: 600;
  cursor: pointer;
}

.btn-viewport.active {
  background: #0f172a;
  color: #ffffff;
  border-color: #0f172a;
}

.file-tabs-strip {
  display: flex;
  gap: 4px;
  padding: 6px 14px;
  background: #e2e8f0;
  overflow-x: auto;
}

.file-tab-btn {
  border: 1px solid transparent;
  background: #f8fafc;
  border-radius: 5px;
  padding: 5px 10px;
  font-size: 0.75rem;
  font-weight: 600;
  color: #475569;
  cursor: pointer;
  white-space: nowrap;
  display: flex;
  align-items: center;
  gap: 5px;
}

.file-tab-btn.active {
  background: #ffffff;
  color: #0f172a;
  border-color: #94a3b8;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.08);
}

.preview-viewport {
  flex: 1;
  overflow: auto;
  padding: 20px;
  display: flex;
  justify-content: center;
}

.latex-sheet-paper {
  width: 100%;
  max-width: 820px;
  min-height: 100%;
  background: #ffffff;
  border: 1px solid #cbd5e1;
  box-shadow: 0 4px 16px rgba(15, 23, 42, 0.08);
  padding: var(--sheet-margin-mm, 22px);
  font-size: var(--sheet-font-pt, 11pt);
  font-family: 'Georgia', 'Times New Roman', serif;
  color: #1e293b;
  height: fit-content;
}

.latex-sheet-paper :deep(.preview-entry) {
  margin-left: calc(var(--entry-indent, 0) * var(--entry-indent-em, 1.15em));
  margin-top: var(--entry-spacing-em, 0.45em);
  line-height: 1.45;
}

.latex-sheet-paper :deep(.preview-code),
.latex-sheet-paper :deep(.preview-name) {
  font-weight: 700;
  color: #0f172a;
  margin-right: 5px;
}

.latex-sheet-paper :deep(.preview-spouse-row) {
  margin-left: 1.4em;
  margin-top: 2px;
  font-size: 0.94em;
  color: #334155;
}

.latex-sheet-paper :deep(.preview-marriage-sym) {
  font-weight: 700;
  margin-right: 4px;
}

.latex-sheet-paper :deep(.preview-small) {
  font-size: 0.85em;
  color: #475569;
}

.latex-sheet-paper :deep(.preview-sc),
.latex-sheet-paper :deep(.preview-smallcaps) {
  font-variant: small-caps;
  font-weight: 400;
}

.latex-sheet-paper :deep(.preview-spfx),
.latex-sheet-paper :deep(.preview-alt-name) {
  font-weight: 400;
}

.latex-sheet-paper :deep(.preview-sf) {
  font-family: ui-sans-serif, system-ui, -apple-system, sans-serif;
}

.latex-sheet-paper :deep(.preview-md) {
  font-weight: 400;
}

.latex-sheet-paper :deep(.preview-branch-link) {
  color: #2563eb;
  text-decoration: underline;
  cursor: pointer;
}

.latex-sheet-paper :deep(.preview-overview-table) {
  width: 100%;
  border-collapse: collapse;
  margin: 12px 0;
  font-size: 0.86rem;
}

.latex-sheet-paper :deep(.preview-overview-table th),
.latex-sheet-paper :deep(.preview-overview-table td) {
  border-bottom: 1px solid #cbd5e1;
  padding: 5px 8px;
  text-align: left;
}

.latex-sheet-paper :deep(.preview-structure-item) {
  padding: 6px 8px;
  border-left: 3px solid #3b82f6;
  background: #f8fafc;
  margin: 6px 0;
  font-size: 0.85rem;
}

.latex-source-container {
  width: 100%;
  max-width: 960px;
  background: #0f172a;
  color: #e2e8f0;
  border-radius: 8px;
  padding: 16px;
  overflow: auto;
  height: fit-content;
}

.latex-source-code {
  margin: 0;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 0.82rem;
  line-height: 1.5;
  white-space: pre-wrap;
  word-break: break-word;
}

.hint-text {
  font-size: 0.74rem;
  color: #64748b;
  margin: 0;
}

.pad-xs {
  padding: 8px;
}

.preview-empty-state {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  color: #64748b;
}

.card-header-badges {
  display: flex;
  align-items: center;
  gap: 6px;
}

.branch-central-add-box {
  background: #f8fafc;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  padding: 7px 8px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.central-single-add-row {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.central-single-add-inputs {
  display: flex;
  gap: 4px;
}

.export-branch-color-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  flex-shrink: 0;
}

.branch-progenitor-sub {
  color: #64748b;
  font-weight: 400;
}

.branch-row-inline-actions {
  display: flex;
  align-items: center;
  gap: 3px;
  flex-shrink: 0;
}

.btn-branch-icon {
  background: transparent;
  border: 1px solid transparent;
  border-radius: 4px;
  padding: 1px 4px;
  font-size: 0.72rem;
  cursor: pointer;
}

.btn-branch-icon:hover {
  background: #f1f5f9;
  border-color: #cbd5e1;
}

.btn-branch-icon.danger:hover {
  background: #fef2f2;
  border-color: #fecaca;
}

.branch-inline-rename-row {
  display: flex;
  align-items: center;
  gap: 4px;
  width: 100%;
}

.branch-check-row.excluded {
  opacity: 0.65;
}
</style>
