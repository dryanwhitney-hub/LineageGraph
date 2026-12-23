<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import type { DesignStudioStore } from '../../composables/useDesignStudioStore';
import { useLocalAiSettings } from '../../composables/useLocalAiSettings';
import type { CardDisplayConfig, DesignCardConfig } from '../../types/design';
import type {
  CardDensityProfile,
  CardScaleHarmonization,
  DesignTargetZone,
  PlacementSettings,
} from '../../domain/design/sceneTypes';

type ZoneToolMode = 'none' | 'draw_polygon' | 'draw_circle' | 'draw_fan';

const ZONE_PALETTE = ['#c2410c', '#2563eb', '#0d9488', '#7c3aed', '#db2777', '#65a30d'];

const props = defineProps<{
  store: DesignStudioStore;
  focusPerson: (personId: string) => void;
}>();

const emit = defineEmits<{
  (e: 'card-config-changed', cfg: DesignCardConfig): void;
  (e: 'open-ai-exchange', tab: 'export' | 'import'): void;
  (e: 'open-local-ai-settings'): void;
  (e: 'local-ai-applied'): void;
}>();

const localAi = useLocalAiSettings();
const localAiPrompt = ref('');
const localAiGenerateTrees = ref(true);
const localAiRigidSubtrees = ref(true);
const localAiSendVisionPng = ref(true);
const hasEmbeddedSubtrees = computed(
  () => (scene.value?.subtreeFrames?.length ?? 0) > 0
);

async function handleRunLocalAi() {
  if (!localAi.isLocalAiReady.value || !localAiPrompt.value.trim()) return;
  const rep = await props.store.runLocalAiLayoutPass({
    endpointUrl: localAi.endpointUrl.value,
    modelId: localAi.effectiveModelId.value,
    userPrompt: localAiPrompt.value.trim(),
    privacyMode: localAi.localPrivacyMode.value,
    forceGenerateTrees: localAiGenerateTrees.value,
    treatSubtreesAsRigidBlocks: hasEmbeddedSubtrees.value && localAiRigidSubtrees.value,
    sendWireframePng: localAiSendVisionPng.value,
  });
  if (rep) {
    emit('local-ai-applied');
  }
}

watch(
  () => props.store.activeInspectorTab.value,
  tab => {
    if (tab === 'zones') {
      localAi.checkEngine();
    }
  }
);

onMounted(() => {
  if (props.store.activeInspectorTab.value === 'zones') {
    localAi.checkEngine();
  }
});

const { t } = useI18n();

const bgFileInputRef = ref<HTMLInputElement | null>(null);
const pngMaskFileInputRef = ref<HTMLInputElement | null>(null);
const svgImportInput = ref('');
const svgActionStatus = ref('');

const activeDoc = computed(() => props.store.activeDocument.value);
const scene = computed(() => props.store.sceneGraph.value);
const isCollapsed = computed(() => props.store.isInspectorCollapsed.value);
const activeTab = computed(() => props.store.activeInspectorTab.value);
const activeZoneTool = computed(() => props.store.activeZoneTool.value);
const showTargetZones = computed(() => props.store.showTargetZones.value);
const selectedZoneId = computed(() => props.store.selectedZoneId.value);
const openReviewCards = computed(() => props.store.openReviewCards.value);
const openReviewCount = computed(() => props.store.openReviewCount.value);
const filterNeedsReviewOnly = computed(() => props.store.filterNeedsReviewOnly.value);
const pinnedItems = computed(() => props.store.pinnedItems.value);
const isSolvingLayout = computed(() => props.store.isSolvingLayout.value);
const solverProgress = computed(() => props.store.solverProgress.value);
const resolvedZoneBySubtree = computed(() => props.store.resolvedZoneBySubtree.value);
const lastSolveSummary = computed(() => props.store.lastSolveSummary.value);

const sortedZones = computed<DesignTargetZone[]>(() => {
  const zones = activeDoc.value?.targetZones ?? [];
  return [...zones].sort((a, b) => a.sortOrder - b.sortOrder || a.name.localeCompare(b.name));
});

const harmonization = computed<CardScaleHarmonization>(() => {
  return (
    activeDoc.value?.placementSettings.scaleHarmonization ?? {
      mode: 'locked_uniform',
      minRelativeScale: 0.72,
      maxRelativeScale: 1.28,
      minNameFontSizePx: 10,
      harmonizeCardProfile: true,
    }
  );
});

const isUniformSubtreeSize = computed(
  () => harmonization.value.mode === 'locked_uniform'
);

function toggleUniformSubtreeSize() {
  const next = !isUniformSubtreeSize.value;
  updateHarmonizationField({
    mode: next ? 'locked_uniform' : 'independent_fit',
    harmonizeCardProfile: next,
  });
}

const subtreeMountOptions = computed(() => {
  const doc = activeDoc.value;
  if (!doc) return [];
  const personNameById = new Map<string, string>();
  for (const card of scene.value?.cards ?? []) {
    personNameById.set(card.personId, card.fullName);
  }
  const branchByAnchorId = props.store.resolvedBranchIndex.value?.branchByAnchorId;
  return Object.values(doc.subtreeMounts).map(mount => ({
    mount,
    label: personNameById.get(mount.anchorPersonId) || mount.anchorPersonId,
    subDocName: props.store.documentsById.value[mount.subDocumentId]?.name || '',
    branch: branchByAnchorId?.get(mount.anchorPersonId) ?? null,
  }));
});

function updateCardField(partial: Partial<CardDisplayConfig>) {
  props.store.updateCardConfig(partial);
  if (props.store.activeDocument.value) {
    emit('card-config-changed', { ...props.store.activeDocument.value.cardConfig });
  }
}

function updateHarmonizationField(partial: Partial<CardScaleHarmonization>) {
  props.store.updateScaleHarmonization(partial);
  if (props.store.activeDocument.value) {
    emit('card-config-changed', { ...props.store.activeDocument.value.cardConfig });
  }
}

function updatePlacementField(partial: Partial<PlacementSettings>) {
  props.store.updatePlacementSettings(partial);
}

function resolvedZoneNameFor(anchorId: string): string {
  const entry = resolvedZoneBySubtree.value[anchorId];
  if (!entry || !entry.zoneId) return '';
  const z = activeDoc.value?.targetZones.find(item => item.id === entry.zoneId);
  return z ? `${z.name} (${entry.reason})` : entry.reason;
}

function toggleDockCollapse() {
  props.store.isInspectorCollapsed.value = !props.store.isInspectorCollapsed.value;
}

function selectTab(tab: 'cards' | 'zones' | 'reviews') {
  props.store.openInspectorTab(tab);
}

function toggleZoneTool(tool: ZoneToolMode) {
  if (props.store.activeZoneTool.value === tool) {
    props.store.activeZoneTool.value = 'none';
  } else {
    props.store.activeZoneTool.value = tool;
    props.store.setShowTargetZones(true);
  }
}

function triggerBgFileSelect() {
  bgFileInputRef.value?.click();
}

async function onBgFileInputChange(ev: Event) {
  const input = ev.target as HTMLInputElement;
  const file = input.files?.[0];
  input.value = '';
  if (!file) return;
  await props.store.uploadBackgroundAsset(file);
}

function renameZone(zone: DesignTargetZone, newName: string) {
  const trimmed = newName.trim();
  if (!trimmed || trimmed === zone.name) return;
  props.store.upsertTargetZone({ ...zone, name: trimmed });
}

function updateZoneFillRatio(zoneId: string, ratio: number) {
  props.store.updateTargetZoneLive(zoneId, z => {
    z.targetFillRatio = Math.max(0.2, Math.min(0.95, ratio));
  });
}

function zoneShapeLabel(zone: DesignTargetZone): string {
  if (zone.shape.kind === 'polygon') return `${t('design_dock_tool_polygon')} (${zone.shape.points.length})`;
  if (zone.shape.kind === 'circle_sector') {
    const isFull = Math.abs(zone.shape.endAngleDeg - zone.shape.startAngleDeg) >= 359;
    return isFull ? t('design_dock_tool_circle') : t('design_dock_tool_fan');
  }
  return 'SVG Path';
}

function zoneColorAt(idx: number): string {
  return ZONE_PALETTE[idx % ZONE_PALETTE.length];
}

async function handleImportSvg() {
  if (!svgImportInput.value.trim()) return;
  const count = await props.store.importZonesFromSvgInput(svgImportInput.value);
  if (count > 0) {
    svgActionStatus.value = `+${count} Zone(n) importiert`;
    svgImportInput.value = '';
    props.store.setShowTargetZones(true);
  } else {
    svgActionStatus.value = 'Kein gültiger SVG-Pfad erkannt';
  }
}

async function handleCopySvg() {
  const { svgContent } = props.store.exportZonesAsSvgDocument();
  if (!svgContent) return;
  try {
    await navigator.clipboard.writeText(svgContent);
    svgActionStatus.value = 'SVG in Zwischenablage kopiert';
  } catch {
    svgActionStatus.value = 'Kopieren nicht möglich';
  }
}

async function handleSaveSvg() {
  await props.store.saveZonesAsSvgFile();
  svgActionStatus.value = 'SVG-Export ausgeführt';
}

function triggerPngMaskSelect() {
  pngMaskFileInputRef.value?.click();
}

async function onPngMaskFileInputChange(ev: Event) {
  const input = ev.target as HTMLInputElement;
  const file = input.files?.[0];
  input.value = '';
  if (!file) return;
  const res = await props.store.importZoneFromPngMaskFile(file);
  if (res) {
    svgActionStatus.value = t('design_dock_png_mask_imported', {
      name: res.zoneName,
      points: res.pointCount,
    });
  } else {
    svgActionStatus.value = t('design_dock_png_mask_failed');
  }
}

function focusAndSelectReview(personId: string) {
  props.store.selectedPersonId.value = personId;
  props.focusPerson(personId);
}

function focusPinnedItem(kind: 'person' | 'group' | 'subtree' | 'edge', key: string, focusPersonId?: string) {
  if (kind === 'subtree') {
    props.store.selectedSubtreeAnchorId.value = key;
  } else if (kind === 'person') {
    props.store.selectedPersonId.value = key;
  } else if (kind === 'edge') {
    props.store.selectedEdgeKey.value = key;
  } else {
    props.store.selectedGroupKey.value = key;
  }
  if (focusPersonId) {
    props.focusPerson(focusPersonId);
  }
}
</script>

<template>
  <aside class="design-inspector-dock" :class="{ collapsed: isCollapsed }" @click.stop>
    <!-- Eingeklappte Rail -->
    <div v-if="isCollapsed" class="dock-rail">
      <button
        type="button"
        class="dock-collapse-btn"
        :title="t('design_dock_expand')"
        @click="toggleDockCollapse"
      >
        »
      </button>
      <button
        type="button"
        class="dock-rail-btn"
        :class="{ active: activeTab === 'cards' }"
        :title="t('design_tt_tab_cards')"
        @click="selectTab('cards')"
      >
        🪪
      </button>
      <button
        type="button"
        class="dock-rail-btn"
        :class="{ active: activeTab === 'zones' }"
        :title="t('design_tt_tab_zones')"
        @click="selectTab('zones')"
      >
        ✨
      </button>
      <button
        type="button"
        class="dock-rail-btn is-review-rail"
        :class="{ active: activeTab === 'reviews' }"
        :title="t('design_tt_tab_reviews')"
        @click="selectTab('reviews')"
      >
        ⚠️
        <span v-if="openReviewCount > 0" class="rail-badge">{{ openReviewCount }}</span>
      </button>
    </div>

    <!-- Ausgeklappter Inspektor -->
    <template v-else>
      <header class="dock-header">
        <div class="dock-tabs" role="tablist">
          <button
            type="button"
            role="tab"
            class="dock-tab"
            :class="{ active: activeTab === 'cards' }"
            :title="t('design_tt_tab_cards')"
            @click="selectTab('cards')"
          >
            <span>🪪</span>
            <span class="tab-label">{{ t('design_dock_tab_cards') }}</span>
          </button>
          <button
            type="button"
            role="tab"
            class="dock-tab"
            :class="{ active: activeTab === 'zones' }"
            :title="t('design_tt_tab_zones')"
            @click="selectTab('zones')"
          >
            <span>✨</span>
            <span class="tab-label">{{ t('design_dock_tab_zones') }}</span>
          </button>
          <button
            type="button"
            role="tab"
            class="dock-tab"
            :class="{ active: activeTab === 'reviews' }"
            :title="t('design_tt_tab_reviews')"
            @click="selectTab('reviews')"
          >
            <span>⚠️</span>
            <span class="tab-label">{{ t('design_dock_tab_reviews') }}</span>
            <span v-if="openReviewCount > 0" class="tab-badge">{{ openReviewCount }}</span>
          </button>
        </div>

        <button
          type="button"
          class="dock-collapse-btn"
          :title="t('design_dock_collapse')"
          @click="toggleDockCollapse"
        >
          «
        </button>
      </header>

      <div v-if="activeDoc" class="dock-body">
        <!-- TAB 1: Kacheln & Maßstab -->
        <div v-if="activeTab === 'cards'" class="dock-panel">
          <section class="dock-section">
            <div class="section-head">
              <h4>Kachelprofil</h4>
            </div>
            <select
              class="dock-select"
              :title="t('design_tt_card_profile')"
              :value="activeDoc.cardDensityProfile"
              @change="e => store.setCardDensityProfile((e.target as HTMLSelectElement).value as CardDensityProfile)"
            >
              <option value="detail">Detail (184 px)</option>
              <option value="standard">Standard (170 px)</option>
              <option value="compact_years">Nur Jahre (136 px)</option>
              <option value="narrow">Schmal (112 px)</option>
            </select>
          </section>

          <section class="dock-section">
            <h4>{{ t('design_dock_own_attributes') }}</h4>
            <div class="check-grid">
              <label :title="t('design_tt_attr_person_name')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.showPersonName !== false"
                  @change="updateCardField({ showPersonName: activeDoc.cardConfig.showPersonName === false })"
                />
                #2 {{ t('design_dock_show_person_name') }}
              </label>
              <label :title="t('design_tt_attr_henry')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.showHenryId"
                  @change="updateCardField({ showHenryId: !activeDoc.cardConfig.showHenryId })"
                />
                #1 Henry-Code
              </label>
              <label :title="t('design_tt_attr_generation')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.showGeneration"
                  @change="updateCardField({ showGeneration: !activeDoc.cardConfig.showGeneration })"
                />
                #1 Generation
              </label>
              <label :title="t('design_tt_attr_birth_date')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.showBirthDate"
                  @change="updateCardField({ showBirthDate: !activeDoc.cardConfig.showBirthDate })"
                />
                * Geburtsdatum
              </label>
              <label :title="t('design_tt_attr_birth_place')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.showBirthPlace"
                  @change="updateCardField({ showBirthPlace: !activeDoc.cardConfig.showBirthPlace })"
                />
                * Geburtsort
              </label>
              <label :title="t('design_tt_attr_chr_date')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.showChrDate"
                  @change="updateCardField({ showChrDate: !activeDoc.cardConfig.showChrDate })"
                />
                ~ Taufdatum
              </label>
              <label :title="t('design_tt_attr_chr_place')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.showChrPlace"
                  @change="updateCardField({ showChrPlace: !activeDoc.cardConfig.showChrPlace })"
                />
                ~ Taufort
              </label>
              <label :title="t('design_tt_attr_death_date')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.showDeathDate"
                  @change="updateCardField({ showDeathDate: !activeDoc.cardConfig.showDeathDate })"
                />
                † Sterbedatum
              </label>
              <label :title="t('design_tt_attr_death_place')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.showDeathPlace"
                  @change="updateCardField({ showDeathPlace: !activeDoc.cardConfig.showDeathPlace })"
                />
                † Sterbeort
              </label>
              <label :title="t('design_tt_attr_occupation')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.showOccupation"
                  @change="updateCardField({ showOccupation: !activeDoc.cardConfig.showOccupation })"
                />
                Beruf / Stand
              </label>
              <label :title="t('design_tt_attr_only_years')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.showOnlyYears"
                  @change="updateCardField({ showOnlyYears: !activeDoc.cardConfig.showOnlyYears })"
                />
                Nur Jahreszahlen
              </label>
              <label :title="t('design_tt_attr_compact_height')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.dynamicCompactHeight !== false"
                  @change="updateCardField({ dynamicCompactHeight: activeDoc.cardConfig.dynamicCompactHeight === false })"
                />
                Kompakthöhe
              </label>
            </div>

            <div class="radio-row">
              <span>Lebensdaten:</span>
              <label :title="t('design_tt_life_layout_single')">
                <input
                  type="radio"
                  :checked="activeDoc.cardConfig.lifeDatesLayout === 'single'"
                  @change="updateCardField({ lifeDatesLayout: 'single' })"
                />
                1 Zeile
              </label>
              <label :title="t('design_tt_life_layout_multi')">
                <input
                  type="radio"
                  :checked="activeDoc.cardConfig.lifeDatesLayout === 'multi'"
                  @change="updateCardField({ lifeDatesLayout: 'multi' })"
                />
                Mehrzeilig
              </label>
            </div>
          </section>

          <section class="dock-section">
            <h4>{{ t('design_dock_spouse_attributes') }}</h4>
            <div class="check-grid">
              <label :title="t('design_tt_attr_spouse_name')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.showSpouseName"
                  @change="updateCardField({ showSpouseName: !activeDoc.cardConfig.showSpouseName })"
                />
                Partner-Name
              </label>
              <label :title="t('design_tt_attr_spouse_henry')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.showSpouseHenryId !== false"
                  @change="updateCardField({ showSpouseHenryId: activeDoc.cardConfig.showSpouseHenryId === false })"
                />
                {{ t('design_dock_show_spouse_henry') }}
              </label>
              <label :title="t('design_tt_attr_marriage_counter')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.showMarriageCounter"
                  @change="updateCardField({ showMarriageCounter: !activeDoc.cardConfig.showMarriageCounter })"
                />
                Ehenummer (1., 2.)
              </label>
              <label :title="t('design_tt_attr_marriage_date')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.showMarriageDate"
                  @change="updateCardField({ showMarriageDate: !activeDoc.cardConfig.showMarriageDate })"
                />
                Heiratsdatum
              </label>
              <label :title="t('design_tt_attr_marriage_place')">
                <input
                  type="checkbox"
                  :checked="Boolean(activeDoc.cardConfig.showMarriagePlace)"
                  @change="updateCardField({ showMarriagePlace: !activeDoc.cardConfig.showMarriagePlace })"
                />
                {{ t('design_dock_show_marriage_place') }}
              </label>
              <label :title="t('design_tt_attr_divorce')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.showDivorce"
                  @change="updateCardField({ showDivorce: !activeDoc.cardConfig.showDivorce })"
                />
                Scheidung
              </label>
              <label :title="t('design_tt_attr_spouse_birth_date')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.showSpouseBirthDate"
                  @change="updateCardField({ showSpouseBirthDate: !activeDoc.cardConfig.showSpouseBirthDate })"
                />
                Partner * Datum
              </label>
              <label :title="t('design_tt_attr_spouse_birth_place')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.showSpouseBirthPlace"
                  @change="updateCardField({ showSpouseBirthPlace: !activeDoc.cardConfig.showSpouseBirthPlace })"
                />
                Partner * Ort
              </label>
              <label :title="t('design_tt_attr_spouse_death_date')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.showSpouseDeathDate"
                  @change="updateCardField({ showSpouseDeathDate: !activeDoc.cardConfig.showSpouseDeathDate })"
                />
                Partner † Datum
              </label>
              <label :title="t('design_tt_attr_spouse_death_place')">
                <input
                  type="checkbox"
                  :checked="activeDoc.cardConfig.showSpouseDeathPlace"
                  @change="updateCardField({ showSpouseDeathPlace: !activeDoc.cardConfig.showSpouseDeathPlace })"
                />
                Partner † Ort
              </label>
            </div>
          </section>

          <section class="dock-section">
            <h4>Zeilen-Stil (Fett / Kursiv)</h4>
            <div class="typo-list">
              <div class="typo-row">
                <span>#1 Code</span>
                <button type="button" :title="t('design_tt_line_bold')" :class="{ active: activeDoc.cardConfig.line1Bold }" @click="updateCardField({ line1Bold: !activeDoc.cardConfig.line1Bold })">B</button>
                <button type="button" :title="t('design_tt_line_italic')" :class="{ active: activeDoc.cardConfig.line1Italic }" @click="updateCardField({ line1Italic: !activeDoc.cardConfig.line1Italic })">I</button>
              </div>
              <div class="typo-row">
                <span>#2 Name</span>
                <button type="button" :title="t('design_tt_line_bold')" :class="{ active: activeDoc.cardConfig.line2Bold }" @click="updateCardField({ line2Bold: !activeDoc.cardConfig.line2Bold })">B</button>
                <button type="button" :title="t('design_tt_line_italic')" :class="{ active: activeDoc.cardConfig.line2Italic }" @click="updateCardField({ line2Italic: !activeDoc.cardConfig.line2Italic })">I</button>
              </div>
              <div class="typo-row">
                <span>#3 Daten</span>
                <button type="button" :title="t('design_tt_line_bold')" :class="{ active: activeDoc.cardConfig.line3Bold }" @click="updateCardField({ line3Bold: !activeDoc.cardConfig.line3Bold })">B</button>
                <button type="button" :title="t('design_tt_line_italic')" :class="{ active: activeDoc.cardConfig.line3Italic }" @click="updateCardField({ line3Italic: !activeDoc.cardConfig.line3Italic })">I</button>
              </div>
              <div class="typo-row">
                <span>#4 Partner</span>
                <button type="button" :title="t('design_tt_line_bold')" :class="{ active: activeDoc.cardConfig.line4Bold }" @click="updateCardField({ line4Bold: !activeDoc.cardConfig.line4Bold })">B</button>
                <button type="button" :title="t('design_tt_line_italic')" :class="{ active: activeDoc.cardConfig.line4Italic }" @click="updateCardField({ line4Italic: !activeDoc.cardConfig.line4Italic })">I</button>
              </div>
              <div class="typo-row">
                <span>#5 P-Daten</span>
                <button type="button" :title="t('design_tt_line_bold')" :class="{ active: activeDoc.cardConfig.line5Bold }" @click="updateCardField({ line5Bold: !activeDoc.cardConfig.line5Bold })">B</button>
                <button type="button" :title="t('design_tt_line_italic')" :class="{ active: activeDoc.cardConfig.line5Italic }" @click="updateCardField({ line5Italic: !activeDoc.cardConfig.line5Italic })">I</button>
              </div>
            </div>
          </section>

          <section class="dock-section">
            <h4>{{ t('design_dock_harmonization_title') }}</h4>
            <label class="single-check" :title="t('design_tt_harmonize_uniform_check')">
              <input
                type="checkbox"
                :checked="isUniformSubtreeSize"
                @change="toggleUniformSubtreeSize"
              />
              {{ t('design_dock_harmonize_uniform_check') }}
            </label>

            <label class="slider-row" :title="t('design_tt_min_name_font')">
              <span>{{ t('design_dock_min_name_font') }}: <strong>{{ harmonization.minNameFontSizePx }} px</strong></span>
              <input
                type="range"
                min="6"
                max="22"
                step="1"
                :value="harmonization.minNameFontSizePx"
                @input="e => updateHarmonizationField({ minNameFontSizePx: Number((e.target as HTMLInputElement).value) })"
              />
            </label>
          </section>

          <section class="dock-section">
            <h4>🖼️ Hintergrundbild / Wappen</h4>
            <button type="button" class="dock-btn full-width" :title="t('design_tt_bg_upload')" @click="triggerBgFileSelect">
              📁 Bild / Wappen in Projekt-DB laden…
            </button>
            <input
              ref="bgFileInputRef"
              type="file"
              accept="image/*"
              class="sr-hidden-file"
              @change="onBgFileInputChange"
            />
            <template v-if="activeDoc.bgAssetId">
              <label class="single-check" :title="t('design_tt_bg_visible')">
                <input
                  type="checkbox"
                  :checked="activeDoc.bgConfig.visible"
                  @change="store.updateBackgroundConfig({ visible: !activeDoc.bgConfig.visible }, true)"
                />
                Sichtbar im Baum & Sub-Baum
              </label>
              <label class="single-check" :title="t('design_tt_bg_lock')">
                <input
                  type="checkbox"
                  :checked="activeDoc.bgConfig.locked === false"
                  @change="store.updateBackgroundConfig({ locked: activeDoc.bgConfig.locked === false })"
                />
                {{ activeDoc.bgConfig.locked === false ? '🔓 Auf Canvas verschiebbar' : '🔒 Bild fixieren' }}
              </label>
              <label class="slider-row" :title="t('design_tt_bg_scale')">
                <span>Größe: <strong>{{ activeDoc.bgConfig.scale }}%</strong></span>
                <input
                  type="range"
                  min="20"
                  max="300"
                  :value="activeDoc.bgConfig.scale"
                  @input="e => store.updateBackgroundConfig({ scale: Number((e.target as HTMLInputElement).value) })"
                />
              </label>
              <label class="slider-row" :title="t('design_tt_bg_opacity')">
                <span>Deckkraft: <strong>{{ activeDoc.bgConfig.opacity }}%</strong></span>
                <input
                  type="range"
                  min="5"
                  max="100"
                  :value="activeDoc.bgConfig.opacity"
                  @input="e => store.updateBackgroundConfig({ opacity: Number((e.target as HTMLInputElement).value) })"
                />
              </label>
              <div class="xy-row">
                <label>
                  X:
                  <input
                    type="number"
                    :value="activeDoc.bgConfig.x"
                    @change="e => store.updateBackgroundConfig({ x: Number((e.target as HTMLInputElement).value) }, true)"
                  />
                </label>
                <label>
                  Y:
                  <input
                    type="number"
                    :value="activeDoc.bgConfig.y"
                    @change="e => store.updateBackgroundConfig({ y: Number((e.target as HTMLInputElement).value) }, true)"
                  />
                </label>
              </div>
              <button type="button" class="dock-btn danger full-width" :title="t('design_tt_bg_remove')" @click="store.removeBackgroundAsset()">
                🗑️ Bild entfernen
              </button>
            </template>
          </section>
        </div>

        <!-- TAB 2: Zielzonen & Masken -->
        <div v-else-if="activeTab === 'zones'" class="dock-panel">
          <section class="dock-section ai-exchange-card">
            <div class="section-head">
              <h4>🤖 {{ t('design_ai_dock_title') }}</h4>
            </div>
            <p class="hint-note">{{ t('design_ai_dock_desc') }}</p>
            <div class="btn-row">
              <button
                type="button"
                class="dock-btn primary"
                :title="t('design_ai_tt_export')"
                @click="emit('open-ai-exchange', 'export')"
              >
                📤 {{ t('design_ai_dock_export_btn') }}
              </button>
              <button
                type="button"
                class="dock-btn"
                :title="t('design_ai_tt_import')"
                @click="emit('open-ai-exchange', 'import')"
              >
                📥 {{ t('design_ai_dock_import_btn') }}
              </button>
            </div>
          </section>

          <section class="dock-section local-ai-direct-card">
            <div class="section-head">
              <h4>🔒 {{ t('local_ai_dock_title') }}</h4>
              <button
                type="button"
                class="dock-link-btn"
                :title="t('local_ai_open_settings_btn')"
                @click="emit('open-local-ai-settings')"
              >
                ⚙️
              </button>
            </div>

            <div v-if="localAi.isLocalAiReady.value" class="local-ai-ready-box">
              <div class="local-ai-meta-line">
                <span class="local-dot online"></span>
                <span>{{ localAi.effectiveModelId.value }}</span>
              </div>
              <textarea
                v-model="localAiPrompt"
                rows="3"
                class="dock-textarea"
                :placeholder="t('local_ai_dock_prompt_placeholder')"
                :disabled="store.isRunningLocalAi.value"
              ></textarea>
              <label class="single-check">
                <input v-model="localAiGenerateTrees" type="checkbox" />
                <span>{{ t('local_ai_dock_gen_trees') }}</span>
              </label>
              <label class="single-check" :title="t('local_ai_dock_send_vision_png_tt')">
                <input v-model="localAiSendVisionPng" type="checkbox" />
                <span>🖼️ {{ t('local_ai_dock_send_vision_png') }}</span>
              </label>
              <label
                v-if="hasEmbeddedSubtrees"
                class="single-check"
                :title="t('design_ai_rigid_subtrees_tt')"
              >
                <input v-model="localAiRigidSubtrees" type="checkbox" />
                <span>🧱 {{ t('design_ai_rigid_subtrees_label') }}</span>
              </label>
              <button
                type="button"
                class="dock-btn primary full-width"
                :disabled="store.isRunningLocalAi.value || !localAiPrompt.trim()"
                @click="handleRunLocalAi"
              >
                {{
                  store.isRunningLocalAi.value
                    ? `⏳ ${t('local_ai_dock_running')}`
                    : `✨ ${t('local_ai_dock_run_btn')}`
                }}
              </button>
              <p v-if="store.lastLocalAiRun.value" class="status-note">
                <strong>{{ store.lastLocalAiRun.value.aiRationale }}</strong><br />
                <span v-if="store.lastLocalAiRun.value.usedVision">👁️ Vision · </span>
                {{ t('design_ai_metric_overlaps') }}: {{ store.lastLocalAiRun.value.report.overlapCount }} ·
                {{ t('design_ai_metric_oob') }}: {{ store.lastLocalAiRun.value.report.outOfBoundsCount }} ·
                {{ t('design_ai_metric_crossings') }}: {{ store.lastLocalAiRun.value.report.estimatedEdgeCrossings }}
              </p>
            </div>

            <div v-else class="local-ai-offline-box">
              <p class="hint-note">{{ t('local_ai_dock_offline_hint') }}</p>
              <div class="btn-row">
                <button
                  type="button"
                  class="dock-btn full-width"
                  @click="emit('open-local-ai-settings')"
                >
                  ⚙️ {{ t('local_ai_open_settings_btn') }}
                </button>
                <button
                  type="button"
                  class="dock-btn"
                  :disabled="localAi.isCheckingEngine.value"
                  :title="t('local_ai_check_btn')"
                  @click="localAi.checkEngine()"
                >
                  🔄
                </button>
              </div>
            </div>
          </section>

          <section class="dock-section solver-card">
            <div class="section-head">
              <h4>🧩 {{ t('design_dock_solver_title') }}</h4>
            </div>
            <label class="slider-row compact" :title="t('design_tt_line_spacing')">
              <span>{{ t('design_dock_line_spacing') }}: <strong>{{ Math.round(activeDoc.placementSettings.edgeLineSpacingPx ?? 8) }} px</strong></span>
              <input
                type="range"
                min="4"
                max="24"
                step="1"
                :value="activeDoc.placementSettings.edgeLineSpacingPx ?? 8"
                @input="e => updatePlacementField({ edgeLineSpacingPx: Number((e.target as HTMLInputElement).value) })"
              />
            </label>
            <label class="field-label" :title="t('design_tt_bridge_style')">
              <span>{{ t('design_dock_bridge_style') }}</span>
              <select
                class="dock-select"
                :value="activeDoc.placementSettings.bridgeStyle || 'arc'"
                @change="e => updatePlacementField({ bridgeStyle: (e.target as HTMLSelectElement).value as 'arc' | 'gap' })"
              >
                <option value="arc">{{ t('design_dock_bridge_arc') }}</option>
                <option value="gap">{{ t('design_dock_bridge_gap') }}</option>
              </select>
            </label>
            <label class="slider-row compact" :title="t('design_tt_edge_padding')">
              <span>{{ t('design_dock_edge_padding') }}: <strong>{{ Math.round(activeDoc.placementSettings.edgeObstaclePaddingPx ?? 12) }} px</strong></span>
              <input
                type="range"
                min="4"
                max="30"
                step="1"
                :value="activeDoc.placementSettings.edgeObstaclePaddingPx ?? 12"
                @input="e => updatePlacementField({ edgeObstaclePaddingPx: Number((e.target as HTMLInputElement).value) })"
              />
            </label>

            <button
              type="button"
              class="dock-btn primary full-width"
              :disabled="isSolvingLayout"
              :title="t('design_tt_solve_full')"
              @click="store.solveDesignLayout('full')"
            >
              {{ isSolvingLayout ? `⏳ ${t('design_dock_solving')}` : `🚀 ${t('design_dock_solve_zone_btn')}` }}
            </button>

            <div v-if="isSolvingLayout && solverProgress" class="solver-progress-box">
              <div class="progress-track">
                <div class="progress-fill" :style="{ width: `${solverProgress.percent}%` }"></div>
              </div>
              <span class="progress-text">{{ solverProgress.percent }}% · {{ solverProgress.message }}</span>
            </div>

            <p v-else-if="lastSolveSummary" class="status-note">
              Weltfaktor: <strong>{{ lastSolveSummary.computedWorldScale.toFixed(2) }}×</strong> ·
              Kacheln: <strong>{{ lastSolveSummary.masterCardScale.toFixed(2) }}×</strong> ·
              Kollisionen: {{ lastSolveSummary.overlaps }} ({{ lastSolveSummary.elapsedMs }} ms)
            </p>
          </section>

          <section class="dock-section">
            <div class="section-head">
              <h4>{{ t('design_dock_zone_tools') }}</h4>
              <button
                type="button"
                class="dock-mini-btn"
                :class="{ active: showTargetZones }"
                :title="showTargetZones ? t('design_tt_zones_hide') : t('design_tt_zones_show')"
                @click="store.setShowTargetZones(!showTargetZones)"
              >
                {{ showTargetZones ? t('design_dock_zones_hide') : t('design_dock_zones_show') }}
              </button>
            </div>
            <div class="tool-grid">
              <button
                type="button"
                class="dock-tool-btn"
                :class="{ active: activeZoneTool === 'draw_polygon' }"
                :title="t('design_tt_tool_polygon')"
                @click="toggleZoneTool('draw_polygon')"
              >
                <span>⬠</span>
                <span>{{ t('design_dock_tool_polygon') }}</span>
              </button>
              <button
                type="button"
                class="dock-tool-btn"
                :class="{ active: activeZoneTool === 'draw_circle' }"
                :title="t('design_tt_tool_circle')"
                @click="toggleZoneTool('draw_circle')"
              >
                <span>◯</span>
                <span>{{ t('design_dock_tool_circle') }}</span>
              </button>
              <button
                type="button"
                class="dock-tool-btn"
                :class="{ active: activeZoneTool === 'draw_fan' }"
                :title="t('design_tt_tool_fan')"
                @click="toggleZoneTool('draw_fan')"
              >
                <span>◔</span>
                <span>{{ t('design_dock_tool_fan') }}</span>
              </button>
            </div>
            <p v-if="activeZoneTool !== 'none'" class="tool-hint">
              {{ t('design_zone_drawing_hint') }}
            </p>
          </section>

          <section class="dock-section">
            <div class="section-head">
              <h4>{{ t('design_dock_zones_list') }} ({{ sortedZones.length }})</h4>
            </div>

            <p v-if="sortedZones.length === 0" class="empty-hint">
              {{ t('design_dock_zones_empty') }}
            </p>

            <div v-else class="zone-list">
              <div
                v-for="(zone, idx) in sortedZones"
                :key="zone.id"
                class="zone-card"
                :class="{ selected: selectedZoneId === zone.id }"
                @click="store.selectedZoneId.value = zone.id"
              >
                <div class="zone-card-top">
                  <span class="zone-swatch" :style="{ background: zoneColorAt(idx) }"></span>
                  <input
                    class="zone-name-input"
                    type="text"
                    :title="t('design_tt_zone_name')"
                    :value="zone.name"
                    @click.stop
                    @change="e => renameZone(zone, (e.target as HTMLInputElement).value)"
                  />
                  <div class="zone-card-actions" @click.stop>
                    <button
                      type="button"
                      class="icon-btn"
                      :disabled="idx === 0"
                      :title="t('design_dock_zone_move_up')"
                      @click="store.moveTargetZoneOrder(zone.id, -1)"
                    >
                      ↑
                    </button>
                    <button
                      type="button"
                      class="icon-btn"
                      :disabled="idx === sortedZones.length - 1"
                      :title="t('design_dock_zone_move_down')"
                      @click="store.moveTargetZoneOrder(zone.id, 1)"
                    >
                      ↓
                    </button>
                    <button
                      type="button"
                      class="icon-btn danger"
                      :title="t('design_dock_zone_delete')"
                      @click="store.deleteTargetZone(zone.id)"
                    >
                      ✕
                    </button>
                  </div>
                </div>

                <div class="zone-meta-row">
                  <span class="zone-shape-chip">{{ zoneShapeLabel(zone) }}</span>
                </div>

                <label class="slider-row compact" :title="t('design_tt_zone_fill_ratio')" @click.stop>
                  <span>{{ t('design_dock_zone_fill_ratio') }}: <strong>{{ Math.round(zone.targetFillRatio * 100) }}%</strong></span>
                  <input
                    type="range"
                    min="0.2"
                    max="0.95"
                    step="0.02"
                    :value="zone.targetFillRatio"
                    @input="e => updateZoneFillRatio(zone.id, Number((e.target as HTMLInputElement).value))"
                    @change="store.commitTargetZone(zone.id)"
                  />
                </label>
              </div>
            </div>
          </section>

          <section v-if="subtreeMountOptions.length > 0" class="dock-section">
            <h4>{{ t('design_dock_subtree_mapping') }}</h4>
            <div class="mapping-list">
              <div v-for="entry in subtreeMountOptions" :key="entry.mount.anchorPersonId" class="mapping-item">
                <div class="mapping-row">
                  <button
                    type="button"
                    class="mapping-label"
                    :title="t('design_tt_mapping_focus')"
                    @click="store.selectedSubtreeAnchorId.value = entry.mount.anchorPersonId; focusPerson(entry.mount.anchorPersonId)"
                  >
                    {{ entry.label }}
                  </button>
                  <select
                    class="dock-select small"
                    :title="t('design_tt_mapping_zone')"
                    :value="entry.mount.targetZoneId || ''"
                    @change="e => store.setSubtreeTargetZone(entry.mount.anchorPersonId, (e.target as HTMLSelectElement).value || null)"
                  >
                    <option value="">{{ t('design_dock_zone_unassigned') }}</option>
                    <option v-for="z in sortedZones" :key="z.id" :value="z.id">{{ z.name }}</option>
                  </select>
                </div>
                <span v-if="!entry.mount.targetZoneId && resolvedZoneNameFor(entry.mount.anchorPersonId)" class="mapping-resolved-hint">
                  ↳ Auto: {{ resolvedZoneNameFor(entry.mount.anchorPersonId) }}
                </span>
                <div class="mapping-branch-meta">
                  <span v-if="entry.branch" class="mapping-branch-pill">
                    <span
                      class="branch-dot"
                      :style="{ backgroundColor: entry.branch.color || '#64748b' }"
                    ></span>
                    {{ entry.branch.short_code || entry.branch.name || `[${entry.branch.henryCode}]` }}
                  </span>
                  <button
                    v-else-if="entry.mount.anchorPersonId !== store.effectiveRootId.value"
                    type="button"
                    class="dock-mini-btn"
                    :title="t('design_branches_save_central_btn')"
                    @click="store.saveSubtreeAnchorAsCentralBranch(entry.mount.anchorPersonId, entry.subDocName)"
                  >
                    🌿 {{ t('design_dock_save_as_branch') }}
                  </button>
                </div>
              </div>
            </div>
          </section>

          <details class="dock-section dock-collapsible">
            <summary class="dock-collapsible-summary">{{ t('design_dock_comfy_svg_toggle') }}</summary>
            <div class="dock-collapsible-body">
              <input
                ref="pngMaskFileInputRef"
                type="file"
                accept="image/png,image/webp,image/jpeg"
                style="display: none"
                @change="onPngMaskFileInputChange"
              />
              <button
                type="button"
                class="dock-btn full-width"
                :title="t('design_tt_png_mask_import')"
                @click="triggerPngMaskSelect"
              >
                🖼️ {{ t('design_dock_png_mask_import') }}
              </button>
              <textarea
                v-model="svgImportInput"
                class="svg-textarea"
                rows="3"
                :title="t('design_tt_comfy_textarea')"
                :placeholder="t('design_dock_comfy_svg_placeholder')"
              ></textarea>
              <div class="btn-row">
                <button type="button" class="dock-btn primary" :title="t('design_tt_comfy_import')" @click="handleImportSvg">
                  {{ t('design_dock_comfy_svg_import') }}
                </button>
                <button type="button" class="dock-btn" :disabled="sortedZones.length === 0" :title="t('design_tt_comfy_copy')" @click="handleCopySvg">
                  {{ t('design_dock_comfy_svg_copy') }}
                </button>
                <button type="button" class="dock-btn" :disabled="sortedZones.length === 0" :title="t('design_tt_comfy_save')" @click="handleSaveSvg">
                  {{ t('design_dock_comfy_svg_save') }}
                </button>
              </div>
              <p v-if="svgActionStatus" class="status-note">{{ svgActionStatus }}</p>
            </div>
          </details>
        </div>

        <!-- TAB 3: Prüfungen & Pins -->
        <div v-else class="dock-panel">
          <section class="dock-section">
            <div class="section-head">
              <h4>{{ t('design_dock_reviews_title') }} ({{ openReviewCount }})</h4>
              <button
                v-if="openReviewCount > 0"
                type="button"
                class="dock-mini-btn is-warning"
                :title="t('design_tt_reviews_resolve_all')"
                @click="store.resolveAllReviews()"
              >
                ✓ {{ t('design_dock_reviews_resolve_all') }}
              </button>
            </div>

            <button
              v-if="openReviewCount > 0"
              type="button"
              class="dock-btn full-width"
              :disabled="isSolvingLayout"
              :title="t('design_tt_solve_inc')"
              @click="store.solveDesignLayout('incremental')"
            >
              ⚡ {{ t('design_dock_solve_inc_btn') }}
            </button>

            <label v-if="openReviewCount > 0" class="single-check" :title="t('design_tt_reviews_filter')">
              <input
                type="checkbox"
                :checked="filterNeedsReviewOnly"
                @change="store.filterNeedsReviewOnly.value = !filterNeedsReviewOnly"
              />
              Nur ungeprüfte Einträge hervorheben
            </label>

            <p v-if="openReviewCards.length === 0" class="empty-hint">
              {{ t('design_dock_reviews_empty') }}
            </p>

            <div v-else class="work-list">
              <div v-for="card in openReviewCards" :key="card.personId" class="work-row is-review">
                <button
                  type="button"
                  class="work-main"
                  :title="t('design_tt_review_focus')"
                  @click="focusAndSelectReview(card.personId)"
                >
                  <span class="work-title">{{ card.fullName }}</span>
                  <span class="work-sub">{{ card.henryCode ? `#${card.henryCode}` : card.personId }}</span>
                </button>
                <button
                  type="button"
                  class="icon-btn confirm"
                  :title="t('design_tt_review_resolve_one')"
                  @click="store.resolvePersonReview(card.personId)"
                >
                  ✓
                </button>
              </div>
            </div>
          </section>

          <section class="dock-section">
            <div class="section-head">
              <h4>{{ t('design_dock_pins_title') }} ({{ pinnedItems.length }})</h4>
              <button
                v-if="pinnedItems.length > 0"
                type="button"
                class="dock-mini-btn"
                :title="t('design_tt_pins_unpin_all')"
                @click="store.unpinAllItems()"
              >
                {{ t('design_dock_pins_unpin_all') }}
              </button>
            </div>

            <p v-if="pinnedItems.length === 0" class="empty-hint">
              {{ t('design_dock_pins_empty') }}
            </p>

            <div v-else class="work-list">
              <div v-for="item in pinnedItems" :key="`${item.kind}:${item.key}`" class="work-row">
                <button
                  type="button"
                  class="work-main"
                  :title="t('design_tt_pin_focus')"
                  @click="focusPinnedItem(item.kind, item.key, item.personId)"
                >
                  <span class="work-title">
                    <span v-if="item.kind !== 'subtree'" class="kind-pill">{{ item.kind === 'edge' ? '🔗' : item.kind === 'group' ? '👥' : '🪪' }}</span>
                    {{ item.label }}
                  </span>
                  <span v-if="item.summary" class="work-sub">{{ item.summary }}</span>
                </button>
                <div class="work-actions">
                  <button
                    type="button"
                    class="icon-btn"
                    :title="t('design_tt_pin_unpin')"
                    @click="store.unpinItem(item.kind, item.key)"
                  >
                    📍
                  </button>
                  <button
                    type="button"
                    class="icon-btn danger"
                    :title="t('design_tt_pin_reset')"
                    @click="store.resetPinnedItemOverride(item.kind, item.key)"
                  >
                    ↺
                  </button>
                </div>
              </div>
            </div>
          </section>
        </div>
      </div>
    </template>
  </aside>
</template>

<style scoped>
.design-inspector-dock {
  width: 318px;
  min-width: 318px;
  height: 100%;
  display: flex;
  flex-direction: column;
  background: #fbf8f3;
  border-right: 1px solid #e2d8ca;
  color: #2c241b;
  font-size: 12px;
  user-select: none;
  z-index: 25;
  overflow: hidden;
}

.design-inspector-dock.collapsed {
  width: 40px;
  min-width: 40px;
}

.dock-rail {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  padding: 8px 4px;
}

.dock-rail-btn {
  position: relative;
  width: 30px;
  height: 30px;
  border-radius: 7px;
  border: 1px solid transparent;
  background: transparent;
  cursor: pointer;
  font-size: 14px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.dock-rail-btn:hover {
  background: #efe7dc;
}

.dock-rail-btn.active {
  background: #f5ebd9;
  border-color: #c2410c;
}

.rail-badge {
  position: absolute;
  top: -3px;
  right: -3px;
  min-width: 14px;
  height: 14px;
  padding: 0 3px;
  border-radius: 999px;
  background: #d97706;
  color: #fff;
  font-size: 9px;
  font-weight: 700;
  line-height: 14px;
  text-align: center;
}

.dock-header {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 6px 8px;
  border-bottom: 1px solid #e2d8ca;
  background: #f5efe6;
}

.dock-tabs {
  display: flex;
  flex: 1;
  gap: 4px;
  min-width: 0;
}

.dock-tab {
  flex: 1 1 auto;
  min-width: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 3px;
  padding: 5px 5px;
  border: 1px solid #ddd2c2;
  border-radius: 6px;
  background: #fffdf9;
  color: #4b3e30;
  font-size: 11px;
  font-weight: 600;
  cursor: pointer;
  white-space: nowrap;
}

.dock-tab.active {
  background: #c2410c;
  border-color: #c2410c;
  color: #fff;
}

.tab-label {
  overflow: hidden;
  text-overflow: ellipsis;
}

.tab-badge {
  min-width: 15px;
  height: 15px;
  padding: 0 4px;
  border-radius: 999px;
  background: #f59e0b;
  color: #1f160c;
  font-size: 10px;
  font-weight: 700;
  line-height: 15px;
}

.dock-tab.active .tab-badge {
  background: #fff;
  color: #c2410c;
}

.dock-collapse-btn {
  width: 24px;
  height: 24px;
  border-radius: 6px;
  border: 1px solid #d9cdbd;
  background: #fffdf9;
  color: #4b3e30;
  font-weight: 700;
  cursor: pointer;
  flex-shrink: 0;
}

.dock-collapse-btn:hover {
  background: #efe6da;
}

.dock-body {
  flex: 1;
  overflow-y: auto;
  padding: 10px;
}

.dock-panel {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.dock-section {
  background: #ffffff;
  border: 1px solid #e6ddd0;
  border-radius: 8px;
  padding: 9px 10px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.dock-section h4 {
  margin: 0;
  font-size: 11.5px;
  font-weight: 700;
  color: #5c4d3c;
  text-transform: uppercase;
  letter-spacing: 0.03em;
}

.section-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
}

.dock-select {
  width: 100%;
  padding: 5px 8px;
  border-radius: 6px;
  border: 1px solid #d5c9b8;
  background: #fffdf9;
  color: #2c241b;
  font-size: 12px;
}

.dock-select.small {
  width: 138px;
  padding: 3px 6px;
  font-size: 11px;
}

.check-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 5px 8px;
}

.check-grid label,
.single-check,
.radio-row label {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-size: 11.5px;
  color: #362c22;
  cursor: pointer;
}

.radio-row {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 11.5px;
  padding-top: 2px;
  border-top: 1px dashed #ebe3d6;
}

.typo-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.typo-row {
  display: grid;
  grid-template-columns: 1fr 26px 26px;
  align-items: center;
  gap: 4px;
  font-size: 11.5px;
}

.typo-row button {
  height: 22px;
  border: 1px solid #d6cab8;
  border-radius: 4px;
  background: #faf6f0;
  font-weight: 700;
  cursor: pointer;
}

.typo-row button.active {
  background: #c2410c;
  border-color: #c2410c;
  color: #fff;
}

.field-label {
  display: flex;
  flex-direction: column;
  gap: 4px;
  font-size: 11.5px;
  color: #4b3e30;
}

.slider-row {
  display: flex;
  flex-direction: column;
  gap: 3px;
  font-size: 11.5px;
}

.slider-row.compact {
  margin-top: 4px;
}

.slider-row input[type='range'] {
  width: 100%;
  accent-color: #c2410c;
}

.xy-row {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
}

.xy-row label {
  display: flex;
  align-items: center;
  gap: 4px;
  font-size: 11.5px;
}

.xy-row input {
  width: 100%;
  padding: 3px 6px;
  border: 1px solid #d5c9b8;
  border-radius: 5px;
}

.dock-btn,
.dock-mini-btn {
  padding: 5px 9px;
  border-radius: 6px;
  border: 1px solid #d4c8b6;
  background: #faf6f0;
  color: #2c241b;
  font-size: 11.5px;
  font-weight: 600;
  cursor: pointer;
}

.dock-btn:hover,
.dock-mini-btn:hover {
  background: #efe7dc;
}

.dock-btn.primary {
  background: #c2410c;
  border-color: #c2410c;
  color: #fff;
}

.dock-btn.danger {
  color: #b91c1c;
  border-color: #f3c4c4;
  background: #fff5f5;
}

.dock-mini-btn.active {
  background: #1d4ed8;
  border-color: #1d4ed8;
  color: #fff;
}

.dock-mini-btn.is-warning {
  background: #fef3c7;
  border-color: #f59e0b;
  color: #92400e;
}

.full-width {
  width: 100%;
}

.tool-grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 5px;
}

.dock-collapsible {
  padding: 0;
}

.dock-collapsible-summary {
  padding: 8px 10px;
  font-size: 11.5px;
  font-weight: 700;
  color: #5b4d3f;
  cursor: pointer;
  user-select: none;
  list-style-position: inside;
}

.dock-collapsible-body {
  padding: 0 10px 10px;
  display: flex;
  flex-direction: column;
  gap: 7px;
}

.dock-tool-btn {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 6px 8px;
  border-radius: 6px;
  border: 1px solid #d5c9b8;
  background: #fffdf9;
  font-size: 11.5px;
  font-weight: 600;
  cursor: pointer;
}

.dock-tool-btn.active {
  background: #c2410c;
  border-color: #c2410c;
  color: #fff;
}

.tool-hint,
.empty-hint,
.status-note {
  margin: 0;
  font-size: 11px;
  color: #6b5c4c;
  line-height: 1.4;
}

.mapping-branch-meta {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-top: 2px;
}

.mapping-branch-pill {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: 10.5px;
  font-weight: 700;
  color: #1e293b;
  background: #f1f5f9;
  padding: 1px 7px;
  border-radius: 999px;
}

.mapping-branch-pill .branch-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  display: inline-block;
}

.zone-list,
.work-list,
.mapping-list {
  display: flex;
  flex-direction: column;
  gap: 7px;
}

.zone-card {
  border: 1px solid #e2d7c7;
  border-radius: 7px;
  padding: 7px 8px;
  background: #fdfbf8;
  cursor: pointer;
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.zone-card.selected {
  border-color: #c2410c;
  background: #fff7ed;
}

.zone-card-top {
  display: flex;
  align-items: center;
  gap: 6px;
}

.zone-swatch {
  width: 10px;
  height: 10px;
  border-radius: 50%;
  flex-shrink: 0;
}

.zone-name-input {
  flex: 1;
  min-width: 0;
  padding: 2px 5px;
  border: 1px solid transparent;
  border-radius: 4px;
  background: transparent;
  font-weight: 600;
  font-size: 12px;
  color: #2c241b;
}

.zone-name-input:focus {
  border-color: #c2410c;
  background: #fff;
  outline: none;
}

.zone-card-actions,
.work-actions {
  display: inline-flex;
  gap: 3px;
}

.icon-btn {
  width: 22px;
  height: 22px;
  border-radius: 4px;
  border: 1px solid #d8ccbb;
  background: #fff;
  cursor: pointer;
  font-size: 11px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.icon-btn:disabled {
  opacity: 0.4;
  cursor: default;
}

.icon-btn.danger:hover {
  background: #fee2e2;
  color: #b91c1c;
}

.icon-btn.confirm {
  background: #dcfce7;
  border-color: #86efac;
  color: #166534;
  font-weight: 700;
}

.zone-meta-row {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 10.5px;
}

.zone-shape-chip {
  padding: 1px 6px;
  border-radius: 999px;
  background: #efe7dc;
  color: #4b3e30;
}

.mapping-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
}

.mapping-label {
  border: none;
  background: transparent;
  padding: 0;
  text-align: left;
  font-size: 11.5px;
  font-weight: 600;
  color: #2c241b;
  cursor: pointer;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.mapping-label:hover {
  color: #c2410c;
  text-decoration: underline;
}

.svg-textarea {
  width: 100%;
  box-sizing: border-box;
  border: 1px solid #d5c9b8;
  border-radius: 6px;
  padding: 6px;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 10.5px;
  resize: vertical;
}

.btn-row {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
}

.work-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  padding: 5px 7px;
  border-radius: 6px;
  border: 1px solid #e5dacb;
  background: #fdfbf8;
}

.work-row.is-review {
  border-color: #fcd34d;
  background: #fffbeb;
}

.work-main {
  flex: 1;
  min-width: 0;
  border: none;
  background: transparent;
  padding: 0;
  text-align: left;
  cursor: pointer;
  display: flex;
  flex-direction: column;
  gap: 1px;
}

.work-title {
  font-size: 11.5px;
  font-weight: 600;
  color: #2c241b;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.work-sub {
  font-size: 10.5px;
  color: #7c6b58;
}

.kind-pill {
  margin-right: 3px;
}

.sr-hidden-file {
  display: none;
}

.solver-card {
  background: #fffcf7;
  border-color: #fed7aa;
}

.local-ai-direct-card {
  background: #f6fdf9;
  border-color: #bbf7d0;
}

.local-ai-ready-box,
.local-ai-offline-box {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.local-ai-meta-line {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 11px;
  font-weight: 600;
  color: #166534;
}

.local-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  display: inline-block;
}

.local-dot.online {
  background: #16a34a;
}

.dock-textarea {
  width: 100%;
  box-sizing: border-box;
  padding: 6px 8px;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  font-size: 11.5px;
  font-family: inherit;
  resize: vertical;
  background: #ffffff;
  color: #0f172a;
}

.dock-link-btn {
  background: transparent;
  border: none;
  cursor: pointer;
  font-size: 13px;
  padding: 2px 4px;
  border-radius: 4px;
}

.dock-link-btn:hover {
  background: rgba(15, 23, 42, 0.08);
}

.solver-progress-box {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.progress-track {
  height: 6px;
  border-radius: 999px;
  background: #f1e6d8;
  overflow: hidden;
}

.progress-fill {
  height: 100%;
  background: #c2410c;
  transition: width 0.12s ease;
}

.progress-text {
  font-size: 10.5px;
  color: #7c2d12;
}

.mapping-item {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.mapping-resolved-hint {
  font-size: 10px;
  color: #0f766e;
  padding-left: 2px;
}
</style>
