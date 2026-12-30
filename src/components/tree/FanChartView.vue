<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import type { Person } from '../../composables/usePersons';
import {
  buildFanChartScene,
  computeCoreTextLayout,
  computeSegmentTextLayout,
  formatPersonLifeDates,
  getShortPlace,
  type FanAngle,
  type FanChartVariant,
  type FanColorScheme,
  type FanLabelOptions,
  type FanSegment,
} from '../../domain/fanchart/fanChartLayout';
import {
  exportFanChartFile,
  type FanExportFormat,
  type FanPdfPaperSize,
} from '../../utils/fanChartExport';

const props = defineProps<{
  persons: Person[];
  rootPersonId: string | null;
  selectedPersonId: string;
  activeProbandId: string | null;
}>();

const emit = defineEmits<{
  (e: 'update:rootPersonId', personId: string): void;
  (e: 'select-person', person: Person): void;
  (e: 'open-details', personId: string): void;
}>();

const { t } = useI18n();

// --- View Configuration State ---
const variant = ref<FanChartVariant>('horizon');
const angle = ref<FanAngle>(240);
const ancestorDepth = ref<number>(4);
const descendantDepth = ref<number>(4);
const colorScheme = ref<FanColorScheme>('lineage');
const showGaps = ref<boolean>(true);
const showCenterPartner = ref<boolean>(true);
const showDescendantPartners = ref<boolean>(false);
const labels = ref<FanLabelOptions>({
  showYears: true,
  showBirthPlace: false,
  showCode: false,
});

// --- Proband Navigation History ---
const historyStack = ref<string[]>([]);
const isInternalHistoryJump = ref(false);

watch(
  () => props.rootPersonId,
  (nextId, prevId) => {
    if (isInternalHistoryJump.value) {
      isInternalHistoryJump.value = false;
      return;
    }
    if (prevId && nextId && prevId !== nextId) {
      if (historyStack.value[historyStack.value.length - 1] !== prevId) {
        historyStack.value = [...historyStack.value.slice(-19), prevId];
      }
    }
  }
);

function goBackHistory() {
  if (historyStack.value.length === 0) return;
  const prev = historyStack.value[historyStack.value.length - 1];
  historyStack.value = historyStack.value.slice(0, -1);
  isInternalHistoryJump.value = true;
  emit('update:rootPersonId', prev);
  const p = props.persons.find(x => x.id === prev);
  if (p) emit('select-person', p);
  nextTick(() => fitToScreen());
}

// --- Popover State ---
const showOptionsPopover = ref(false);
const showExportPopover = ref(false);
const exportFormat = ref<FanExportFormat>('svg');
const exportScale = ref<number>(3);
const exportPaperSize = ref<FanPdfPaperSize>('a3');
const exportIncludeTitle = ref<boolean>(true);
const exportIncludeLegend = ref<boolean>(true);
const isExporting = ref<boolean>(false);
const exportFeedback = ref<string>('');

function toggleOptionsPopover() {
  showExportPopover.value = false;
  showOptionsPopover.value = !showOptionsPopover.value;
}

function toggleExportPopover() {
  showOptionsPopover.value = false;
  showExportPopover.value = !showExportPopover.value;
}

function closePopovers() {
  showOptionsPopover.value = false;
  showExportPopover.value = false;
}

// --- Scene Calculation ---
const scene = computed(() => {
  return buildFanChartScene(props.persons, props.rootPersonId, {
    variant: variant.value,
    angle: angle.value,
    ancestorDepth: ancestorDepth.value,
    descendantDepth: descendantDepth.value,
    showGaps: showGaps.value,
    showCenterPartner: showCenterPartner.value,
    showDescendantPartners: showDescendantPartners.value,
    colorScheme: colorScheme.value,
    labels: labels.value,
    activeProbandId: props.activeProbandId,
  });
});

const nonCoreSegments = computed(() =>
  (scene.value?.segments ?? []).filter(s => s.branch !== 'core')
);

const coreSegment = computed(() =>
  (scene.value?.segments ?? []).find(s => s.branch === 'core') ?? null
);

// --- Pan & Zoom ---
const viewportRef = ref<HTMLDivElement | null>(null);
const pan = ref({ x: 0, y: 0 });
const zoom = ref(1);
const isDragging = ref(false);
let dragStart = { x: 0, y: 0 };

const originX = computed(() => (viewportRef.value?.clientWidth || 800) / 2 + pan.value.x);
const originY = computed(() => (viewportRef.value?.clientHeight || 600) / 2 + pan.value.y);

// Live screen-space label layouts: always crisp, progressively reveal details on zoom-in
const liveSegmentLabels = computed(() =>
  nonCoreSegments.value
    .filter(seg => !seg.isGap && seg.person)
    .map(seg => ({
      seg,
      layout: computeSegmentTextLayout(seg, labels.value, zoom.value),
    }))
    .filter(item => item.layout.mode !== 'hidden' && item.layout.lines.length > 0)
);

const liveCoreLines = computed(() => {
  if (!coreSegment.value) return [];
  return computeCoreTextLayout(coreSegment.value, labels.value, zoom.value);
});

function fitToScreen() {
  const vp = viewportRef.value;
  const sc = scene.value;
  if (!vp || !sc) return;
  const vw = Math.max(vp.clientWidth - 40, 200);
  const vh = Math.max(vp.clientHeight - 40, 200);
  const scaleX = vw / sc.bounds.width;
  const scaleY = vh / sc.bounds.height;
  const targetZoom = Math.max(0.25, Math.min(1.6, Math.min(scaleX, scaleY)));
  zoom.value = targetZoom;

  const centerX = sc.bounds.minX + sc.bounds.width / 2;
  const centerY = sc.bounds.minY + sc.bounds.height / 2;
  pan.value = {
    x: -centerX * targetZoom,
    y: -centerY * targetZoom,
  };
}

function zoomBy(delta: number) {
  const next = Math.max(0.25, Math.min(12, zoom.value + delta));
  const ratio = next / zoom.value;
  zoom.value = next;
  pan.value = {
    x: pan.value.x * ratio,
    y: pan.value.y * ratio,
  };
}

function onWheel(e: WheelEvent) {
  e.preventDefault();
  const vp = viewportRef.value;
  if (!vp) return;
  const rect = vp.getBoundingClientRect();
  const mx = e.clientX - rect.left - rect.width / 2;
  const my = e.clientY - rect.top - rect.height / 2;

  const factor = e.deltaY < 0 ? 1.15 : 1 / 1.15;
  const next = Math.max(0.25, Math.min(12, zoom.value * factor));
  const ratio = next / zoom.value;
  pan.value = {
    x: mx - (mx - pan.value.x) * ratio,
    y: my - (my - pan.value.y) * ratio,
  };
  zoom.value = next;
}

const DRAG_THRESHOLD = 5;
const isPanning = ref(false);
let isPointerDown = false;
let didDrag = false;
let pointerDownPos = { x: 0, y: 0 };

function startDrag(e: MouseEvent) {
  if (e.button !== 0) return;
  isPointerDown = true;
  didDrag = false;
  isPanning.value = false;
  pointerDownPos = { x: e.clientX, y: e.clientY };
  dragStart = { x: e.clientX - pan.value.x, y: e.clientY - pan.value.y };
  window.addEventListener('mousemove', onDrag);
  window.addEventListener('mouseup', stopDrag);
}

function onDrag(e: MouseEvent) {
  if (!isPointerDown) return;
  if (!didDrag) {
    const dist = Math.hypot(e.clientX - pointerDownPos.x, e.clientY - pointerDownPos.y);
    if (dist < DRAG_THRESHOLD) return;
    didDrag = true;
    isPanning.value = true;
    isDragging.value = true;
    tooltip.value.visible = false;
  }
  pan.value = {
    x: e.clientX - dragStart.x,
    y: e.clientY - dragStart.y,
  };
}

function stopDrag() {
  if (!isPointerDown) return;
  isPointerDown = false;
  isDragging.value = false;
  isPanning.value = false;
  window.removeEventListener('mousemove', onDrag);
  window.removeEventListener('mouseup', stopDrag);
  if (didDrag) {
    // Keep didDrag true for the click event fired right after mouseup
    window.setTimeout(() => {
      didDrag = false;
    }, 0);
  }
}

// Fit when variant/angle/root/depths change substantially
watch(
  [variant, angle, () => props.rootPersonId, ancestorDepth, descendantDepth],
  () => {
    nextTick(() => fitToScreen());
  }
);

let resizeObserver: ResizeObserver | null = null;
onMounted(() => {
  nextTick(() => fitToScreen());
  if (viewportRef.value && typeof ResizeObserver !== 'undefined') {
    resizeObserver = new ResizeObserver(() => {
      // Only keep centered if untouched; do not fight manual pan
    });
    resizeObserver.observe(viewportRef.value);
  }
});
onUnmounted(() => {
  resizeObserver?.disconnect();
  window.removeEventListener('mousemove', onDrag);
  window.removeEventListener('mouseup', stopDrag);
});

// --- Hover Highlighting (Path to Proband + Implex Duplicates) & Tooltip ---
const hoveredSegKey = ref<string | null>(null);
const hoveredPersonId = ref<string | null>(null);
const tooltip = ref<{
  visible: boolean;
  x: number;
  y: number;
  seg: FanSegment | null;
  partnerOverride: { name: string; dates: string; place: string; role: string } | null;
}>({
  visible: false,
  x: 0,
  y: 0,
  seg: null,
  partnerOverride: null,
});

const highlightedSegmentKeys = computed<Set<string>>(() => {
  const keys = new Set<string>();
  const sc = scene.value;
  if (!sc || !hoveredSegKey.value) return keys;
  const target = sc.segments.find(s => s.key === hoveredSegKey.value);
  if (!target) return keys;
  keys.add(target.key);
  for (const ak of target.ancestorKeys) keys.add(ak);
  if (target.personId && sc.implexPersonIds.has(target.personId)) {
    for (const seg of sc.segments) {
      if (seg.personId === target.personId) keys.add(seg.key);
    }
  }
  return keys;
});

function isImplexSibling(seg: FanSegment): boolean {
  if (!hoveredPersonId.value || !seg.personId) return false;
  if (seg.personId !== hoveredPersonId.value) return false;
  return Boolean(scene.value?.implexPersonIds.has(seg.personId));
}

function getSegmentOpacity(seg: FanSegment): number {
  if (!hoveredSegKey.value) return 1;
  return highlightedSegmentKeys.value.has(seg.key) ? 1 : 0.28;
}

function onSegmentEnter(e: MouseEvent, seg: FanSegment) {
  if (seg.isGap) {
    hoveredSegKey.value = null;
    hoveredPersonId.value = null;
    tooltip.value.visible = false;
    return;
  }
  hoveredSegKey.value = seg.key;
  hoveredPersonId.value = seg.personId;
  tooltip.value = {
    visible: true,
    x: e.clientX,
    y: e.clientY,
    seg,
    partnerOverride: null,
  };
}

function onSegmentMove(e: MouseEvent) {
  if (!tooltip.value.visible) return;
  tooltip.value.x = e.clientX;
  tooltip.value.y = e.clientY;
}

function onSegmentLeave() {
  hoveredSegKey.value = null;
  hoveredPersonId.value = null;
  tooltip.value.visible = false;
  tooltip.value.partnerOverride = null;
}

function onPartnerHover(
  e: MouseEvent,
  partner: Person,
  roleText: string
) {
  hoveredSegKey.value = null;
  hoveredPersonId.value = partner.id;
  tooltip.value = {
    visible: true,
    x: e.clientX,
    y: e.clientY,
    seg: null,
    partnerOverride: {
      name: [partner.given_name, partner.surname].filter(Boolean).join(' ') || partner.id,
      dates: formatPersonLifeDates(partner),
      place: getShortPlace(partner.birth_place),
      role: roleText,
    },
  };
}

function onSegmentClick(seg: FanSegment) {
  if (didDrag || seg.isGap || !seg.person) return;
  emit('select-person', seg.person);
  emit('open-details', seg.person.id);
}

function onPartnerClick(partner: Person) {
  if (didDrag) return;
  emit('select-person', partner);
  emit('open-details', partner.id);
}

function onSegmentDblClick(seg: FanSegment) {
  if (didDrag || seg.isGap || !seg.person || seg.branch === 'core') return;
  emit('update:rootPersonId', seg.person.id);
  emit('select-person', seg.person);
  emit('open-details', seg.person.id);
}

function onPartnerDblClick(partner: Person) {
  if (didDrag) return;
  emit('update:rootPersonId', partner.id);
  emit('select-person', partner);
  emit('open-details', partner.id);
}

function formatPersonName(p: Person | null): string {
  if (!p) return 'N.N.';
  return [p.given_name, p.surname].filter(Boolean).join(' ').trim() || p.id;
}

// --- Tooltip Position Clamping ---
const tooltipStyle = computed(() => {
  const pad = 16;
  const maxW = 280;
  let left = tooltip.value.x + pad;
  let top = tooltip.value.y + pad;
  if (typeof window !== 'undefined') {
    if (left + maxW > window.innerWidth - 12) {
      left = Math.max(12, tooltip.value.x - maxW - pad);
    }
    if (top + 160 > window.innerHeight - 12) {
      top = Math.max(12, tooltip.value.y - 140);
    }
  }
  return { left: `${left}px`, top: `${top}px` };
});

// --- Export Action ---
function getVariantLabel(v: FanChartVariant): string {
  if (v === 'ancestors') return t('fanchart_variant_ancestors');
  if (v === 'descendants') return t('fanchart_variant_descendants');
  return t('fanchart_variant_horizon');
}

async function runExport() {
  const sc = scene.value;
  if (!sc || isExporting.value) return;
  isExporting.value = true;
  exportFeedback.value = '';
  try {
    const legendLabels: Record<string, string> = {};
    for (const item of sc.legendItems) {
      const translated = t(item.labelKey);
      legendLabels[item.labelKey] = translated && translated !== item.labelKey ? translated : item.fallbackLabel;
    }

    const rootName = formatPersonName(sc.rootPerson);
    const titleText = `${t('fanchart_title')} – ${rootName}`;
    const depthMeta =
      sc.variant === 'horizon'
        ? `${t('fanchart_horizon_descendants_short')}: ${sc.descendantMaxDepth} · ${t('fanchart_horizon_ancestors_short')}: ${sc.ancestorMaxDepth}`
        : `${sc.variant === 'ancestors' ? t('fanchart_horizon_ancestors_short') : t('fanchart_horizon_descendants_short')}: ${sc.variant === 'ancestors' ? sc.ancestorMaxDepth : sc.descendantMaxDepth} · ${sc.angle}°`;
    const subtitleText = `${getVariantLabel(sc.variant)} · ${depthMeta} · ${sc.totalVisiblePersons} ${t('stats_persons_unit')}`;

    const ok = await exportFanChartFile(sc, {
      format: exportFormat.value,
      scale: exportScale.value,
      paperSize: exportPaperSize.value,
      includeTitle: exportIncludeTitle.value,
      includeLegend: exportIncludeLegend.value,
      titleText,
      subtitleText,
      horizonDescendantsLabel: t('fanchart_horizon_descendants_label'),
      horizonAncestorsLabel: t('fanchart_horizon_ancestors_label'),
      legendLabels,
      dialogTitle: t('fanchart_export_dialog_title', { format: exportFormat.value.toUpperCase() }),
      filterLabels: {
        svg: 'SVG (*.svg)',
        png: 'PNG (*.png)',
        pdf: 'PDF (*.pdf)',
      },
    });
    if (ok) {
      exportFeedback.value = t('fanchart_export_success');
      setTimeout(() => {
        exportFeedback.value = '';
        showExportPopover.value = false;
      }, 1200);
    }
  } catch (err) {
    console.error('Fan chart export failed:', err);
    exportFeedback.value = String(err);
  } finally {
    isExporting.value = false;
  }
}

const angleOptions: FanAngle[] = [180, 240, 270, 360];
const depthOptions = [1, 2, 3, 4, 5, 6, 7, 8];
</script>

<template>
  <div class="fanchart-shell" @click="closePopovers">
    <!-- Compact Fan Chart Control Bar -->
    <div class="fanchart-controls" @mousedown.stop @click.stop>
      <div class="fc-group">
        <button
          v-if="historyStack.length > 0"
          type="button"
          class="fc-btn fc-btn-back"
          :title="t('fanchart_back_tooltip')"
          @click="goBackHistory"
        >
          ← {{ t('fanchart_back_btn') }}
        </button>

        <div class="fc-segmented" role="group" :aria-label="t('fanchart_variant_aria')">
          <button
            type="button"
            :class="{ active: variant === 'ancestors' }"
            @click="variant = 'ancestors'"
          >
            {{ t('fanchart_variant_ancestors') }}
          </button>
          <button
            type="button"
            :class="{ active: variant === 'descendants' }"
            @click="variant = 'descendants'"
          >
            {{ t('fanchart_variant_descendants') }}
          </button>
          <button
            type="button"
            :class="{ active: variant === 'horizon' }"
            @click="variant = 'horizon'"
          >
            {{ t('fanchart_variant_horizon') }}
          </button>
        </div>

        <select
          v-if="variant !== 'horizon'"
          v-model.number="angle"
          class="fc-select"
          :title="t('fanchart_angle_tooltip')"
        >
          <option v-for="ang in angleOptions" :key="ang" :value="ang">{{ ang }}°</option>
        </select>

        <!-- Depth selectors -->
        <template v-if="variant === 'horizon'">
          <label class="fc-depth-label" :title="t('fanchart_desc_depth_tooltip')">
            <span class="depth-icon desc">▲</span>
            <select v-model.number="descendantDepth" class="fc-select fc-select-narrow">
              <option v-for="d in depthOptions" :key="'d' + d" :value="d">{{ d }}</option>
            </select>
          </label>
          <label class="fc-depth-label" :title="t('fanchart_anc_depth_tooltip')">
            <span class="depth-icon anc">▼</span>
            <select v-model.number="ancestorDepth" class="fc-select fc-select-narrow">
              <option v-for="d in depthOptions" :key="'a' + d" :value="d">{{ d }}</option>
            </select>
          </label>
        </template>
        <label
          v-else-if="variant === 'ancestors'"
          class="fc-depth-label"
          :title="t('fanchart_anc_depth_tooltip')"
        >
          <span>{{ t('fanchart_depth_label') }}</span>
          <select v-model.number="ancestorDepth" class="fc-select fc-select-narrow">
            <option v-for="d in depthOptions" :key="'as' + d" :value="d">{{ d }}</option>
          </select>
        </label>
        <label
          v-else
          class="fc-depth-label"
          :title="t('fanchart_desc_depth_tooltip')"
        >
          <span>{{ t('fanchart_depth_label') }}</span>
          <select v-model.number="descendantDepth" class="fc-select fc-select-narrow">
            <option v-for="d in depthOptions" :key="'ds' + d" :value="d">{{ d }}</option>
          </select>
        </label>

        <select
          v-model="colorScheme"
          class="fc-select"
          :title="t('fanchart_color_scheme_tooltip')"
        >
          <option value="lineage">{{ t('fanchart_color_lineage') }}</option>
          <option value="sex">{{ t('fanchart_color_sex') }}</option>
          <option value="implex_completeness">{{ t('fanchart_color_implex') }}</option>
          <option value="generation">{{ t('fanchart_color_generation') }}</option>
          <option value="print">{{ t('fanchart_color_print') }}</option>
        </select>
      </div>

      <div class="fc-group">
        <span v-if="scene && scene.implexDuplicateCount > 0 && variant !== 'descendants'" class="fc-implex-pill" :title="t('fanchart_implex_badge_tooltip')">
          Implex: {{ scene.implexDuplicateCount }}
        </span>

        <!-- Display Options Popover -->
        <div class="fc-popover-anchor">
          <button
            type="button"
            class="fc-btn"
            :class="{ active: showOptionsPopover }"
            @click="toggleOptionsPopover"
          >
            ⚙️ {{ t('fanchart_options_btn') }}
          </button>
          <div v-if="showOptionsPopover" class="fc-popover">
            <div class="fc-pop-section-title">{{ t('fanchart_opt_display') }}</div>
            <label v-if="variant !== 'descendants'" class="fc-check">
              <input type="checkbox" v-model="showGaps" />
              <span>{{ t('fanchart_opt_show_gaps') }}</span>
            </label>
            <label class="fc-check">
              <input type="checkbox" v-model="showCenterPartner" />
              <span>{{ t('fanchart_opt_center_partner') }}</span>
            </label>
            <label v-if="variant !== 'ancestors'" class="fc-check">
              <input type="checkbox" v-model="showDescendantPartners" />
              <span>{{ t('fanchart_opt_desc_partners') }}</span>
            </label>

            <div class="fc-pop-divider"></div>
            <div class="fc-pop-section-title">{{ t('fanchart_opt_labels') }}</div>
            <label class="fc-check">
              <input type="checkbox" v-model="labels.showYears" />
              <span>{{ t('fanchart_opt_show_years') }}</span>
            </label>
            <label class="fc-check">
              <input type="checkbox" v-model="labels.showBirthPlace" />
              <span>{{ t('fanchart_opt_show_birth_place') }}</span>
            </label>
            <label class="fc-check">
              <input type="checkbox" v-model="labels.showCode" />
              <span>{{ t('fanchart_opt_show_code') }}</span>
            </label>
          </div>
        </div>

        <!-- Export Popover -->
        <div class="fc-popover-anchor">
          <button
            type="button"
            class="fc-btn fc-btn-primary"
            :class="{ active: showExportPopover }"
            :disabled="!scene"
            @click="toggleExportPopover"
          >
            💾 {{ t('fanchart_export_btn') }}
          </button>
          <div v-if="showExportPopover" class="fc-popover fc-popover-right">
            <div class="fc-pop-section-title">{{ t('fanchart_export_title') }}</div>
            <div class="fc-segmented fc-segmented-full">
              <button type="button" :class="{ active: exportFormat === 'svg' }" @click="exportFormat = 'svg'">SVG</button>
              <button type="button" :class="{ active: exportFormat === 'png' }" @click="exportFormat = 'png'">PNG</button>
              <button type="button" :class="{ active: exportFormat === 'pdf' }" @click="exportFormat = 'pdf'">PDF</button>
            </div>

            <label v-if="exportFormat !== 'svg'" class="fc-pop-field">
              <span>{{ t('fanchart_export_scale') }}</span>
              <select v-model.number="exportScale" class="fc-select">
                <option :value="2">2× (Standard)</option>
                <option :value="3">3× (Hoch)</option>
                <option :value="4">4× (Poster)</option>
              </select>
            </label>

            <label v-if="exportFormat === 'pdf'" class="fc-pop-field">
              <span>{{ t('fanchart_export_paper') }}</span>
              <select v-model="exportPaperSize" class="fc-select">
                <option value="auto">Auto</option>
                <option value="a4">DIN A4</option>
                <option value="a3">DIN A3</option>
                <option value="a2">DIN A2</option>
                <option value="a1">DIN A1</option>
                <option value="a0">DIN A0</option>
              </select>
            </label>

            <label class="fc-check">
              <input type="checkbox" v-model="exportIncludeTitle" />
              <span>{{ t('fanchart_export_include_title') }}</span>
            </label>
            <label class="fc-check">
              <input type="checkbox" v-model="exportIncludeLegend" />
              <span>{{ t('fanchart_export_include_legend') }}</span>
            </label>

            <button
              type="button"
              class="fc-btn fc-btn-primary fc-btn-full"
              :disabled="isExporting"
              @click="runExport"
            >
              {{ isExporting ? '…' : t('fanchart_export_run_btn', { format: exportFormat.toUpperCase() }) }}
            </button>
            <div v-if="exportFeedback" class="fc-export-feedback">{{ exportFeedback }}</div>
          </div>
        </div>
      </div>
    </div>

    <!-- Interactive Canvas -->
    <div
      ref="viewportRef"
      class="fanchart-viewport"
      :class="{ dragging: isPanning }"
      @mousedown="startDrag"
      @wheel="onWheel"
    >
      <div v-if="!scene" class="fanchart-empty">
        <p>{{ t('fanchart_empty_hint') }}</p>
      </div>

      <svg
        v-else
        class="fanchart-svg"
        width="100%"
        height="100%"
      >
        <g
          :transform="`translate(${originX}, ${originY}) scale(${zoom})`"
        >
          <!-- Non-core segments -->
          <g class="fc-segments">
            <path
              v-for="seg in nonCoreSegments"
              :key="seg.key"
              :d="seg.pathD"
              :fill="seg.fill"
              :stroke="
                seg.personId && seg.personId === selectedPersonId && !seg.isGap
                  ? '#0f172a'
                  : isImplexSibling(seg)
                    ? '#e11d48'
                    : seg.stroke
              "
              :stroke-width="
                seg.personId && seg.personId === selectedPersonId && !seg.isGap
                  ? 2.4
                  : isImplexSibling(seg)
                    ? 2.2
                    : seg.strokeWidth
              "
              :stroke-dasharray="seg.strokeDasharray"
              :opacity="getSegmentOpacity(seg)"
              class="fc-wedge"
              :class="{ 'is-gap': seg.isGap, 'is-selected': seg.personId === selectedPersonId && !seg.isGap }"
              @mouseenter="onSegmentEnter($event, seg)"
              @mousemove="onSegmentMove"
              @mouseleave="onSegmentLeave"
              @click.stop="onSegmentClick(seg)"
              @dblclick.stop="onSegmentDblClick(seg)"
            />
          </g>

          <!-- Optional Descendant Partner Companion Arcs -->
          <g v-if="scene.companionArcs.length > 0" class="fc-companion-arcs">
            <path
              v-for="comp in scene.companionArcs"
              :key="comp.key"
              :d="comp.pathD"
              :fill="comp.fill"
              :stroke="comp.partnerId === selectedPersonId ? '#0f172a' : comp.stroke"
              :stroke-width="comp.partnerId === selectedPersonId ? 1.8 : 0.9"
              :stroke-dasharray="comp.isDivorced ? '3 2' : undefined"
              class="fc-wedge"
              @mouseenter="onPartnerHover($event, comp.partner, t('fanchart_partner_role'))"
              @mousemove="onSegmentMove"
              @mouseleave="onSegmentLeave"
              @click.stop="onPartnerClick(comp.partner)"
              @dblclick.stop="onPartnerDblClick(comp.partner)"
            />
          </g>

          <!-- Horizon Divider Line & Direction Labels -->
          <g v-if="scene.variant === 'horizon'" class="fc-horizon" pointer-events="none">
            <line
              :x1="-(scene.maxRadius + 108)"
              y1="0"
              :x2="-scene.coreRadius"
              y2="0"
              class="fc-horizon-line"
            />
            <line
              :x1="scene.coreRadius"
              y1="0"
              :x2="scene.maxRadius + 108"
              y2="0"
              class="fc-horizon-line"
            />
            <text
              :x="-(scene.maxRadius + 24)"
              y="-10"
              text-anchor="end"
              class="fc-horizon-label desc"
            >
              {{ t('fanchart_horizon_descendants_label') }}
            </text>
            <text
              :x="scene.maxRadius + 24"
              y="-10"
              text-anchor="start"
              class="fc-horizon-label desc"
            >
              {{ t('fanchart_horizon_descendants_label') }}
            </text>
            <text
              :x="-(scene.maxRadius + 24)"
              y="18"
              text-anchor="end"
              class="fc-horizon-label anc"
            >
              {{ t('fanchart_horizon_ancestors_label') }}
            </text>
            <text
              :x="scene.maxRadius + 24"
              y="18"
              text-anchor="start"
              class="fc-horizon-label anc"
            >
              {{ t('fanchart_horizon_ancestors_label') }}
            </text>
          </g>

          <!-- Core Proband Circle -->
          <g v-if="coreSegment" class="fc-core-group">
            <path
              :d="coreSegment.pathD"
              :fill="coreSegment.fill"
              :stroke="coreSegment.personId === selectedPersonId ? '#3b82f6' : coreSegment.stroke"
              :stroke-width="coreSegment.personId === selectedPersonId ? 3.2 : coreSegment.strokeWidth"
              class="fc-wedge fc-core"
              @mouseenter="onSegmentEnter($event, coreSegment)"
              @mousemove="onSegmentMove"
              @mouseleave="onSegmentLeave"
              @click.stop="onSegmentClick(coreSegment)"
            />
          </g>

        </g>

        <!-- Crisp Screen-Space Labels (progressively revealed & readable at every zoom level) -->
        <g class="fc-labels" pointer-events="none">
          <g
            v-for="item in liveSegmentLabels"
            :key="'lbl-' + item.seg.key"
            :transform="`translate(${(originX + item.layout.x * zoom).toFixed(2)}, ${(originY + item.layout.y * zoom).toFixed(2)}) rotate(${item.layout.rotateDeg.toFixed(2)})`"
            :opacity="getSegmentOpacity(item.seg)"
          >
            <text
              v-for="(ln, idx) in item.layout.lines"
              :key="idx"
              x="0"
              :y="ln.dy.toFixed(2)"
              text-anchor="middle"
              :font-size="ln.fontSize.toFixed(2)"
              :font-weight="ln.fontWeight"
              :fill="ln.fill"
            >
              {{ ln.text }}
            </text>
          </g>

          <g
            v-if="coreSegment && liveCoreLines.length > 0"
            :transform="`translate(${originX.toFixed(2)}, ${originY.toFixed(2)})`"
          >
            <text
              v-for="(ln, idx) in liveCoreLines"
              :key="'core-' + idx"
              x="0"
              :y="ln.dy.toFixed(2)"
              text-anchor="middle"
              :font-size="ln.fontSize.toFixed(2)"
              :font-weight="ln.fontWeight"
              :fill="ln.fill"
            >
              {{ ln.text }}
            </text>
          </g>
        </g>

        <!-- Optional Center Partner Badges rendered above segment labels -->
        <g
          v-if="scene.centerPartners.length > 0"
          class="fc-center-partners"
          :transform="`translate(${originX}, ${originY}) scale(${zoom})`"
        >
          <g
            v-for="bp in scene.centerPartners"
            :key="bp.partnerId"
            class="fc-partner-badge"
            @mouseenter="onPartnerHover($event, bp.partner, t('fanchart_partner_role'))"
            @mousemove="onSegmentMove"
            @mouseleave="onSegmentLeave"
            @click.stop="onPartnerClick(bp.partner)"
            @dblclick.stop="onPartnerDblClick(bp.partner)"
          >
            <rect
              :x="bp.x"
              :y="bp.y"
              :width="bp.width"
              :height="bp.height"
              rx="6"
              :fill="bp.partnerId === selectedPersonId ? '#eff6ff' : '#ffffff'"
              :stroke="bp.partnerId === selectedPersonId ? '#2563eb' : '#94a3b8'"
              stroke-width="1.2"
            />
            <text :x="bp.x + 7" :y="bp.y + 13" font-size="9.5" font-weight="600" fill="#0f172a">
              {{ bp.relationSymbol }} {{ bp.displayName }}
            </text>
            <text v-if="bp.yearsText" :x="bp.x + 7" :y="bp.y + 24" font-size="8.2" fill="#475569">
              {{ bp.yearsText }}
            </text>
          </g>
        </g>
      </svg>

      <!-- Floating Compact Legend (bottom-left) -->
      <div v-if="scene && scene.legendItems.length > 0" class="fc-floating-legend" @mousedown.stop>
        <span v-for="item in scene.legendItems" :key="item.labelKey" class="fc-legend-item">
          <i
            class="fc-legend-swatch"
            :style="{
              backgroundColor: item.color,
              borderColor: item.stroke || 'rgba(15,23,42,0.18)',
            }"
          ></i>
          <span>{{ t(item.labelKey) }}</span>
        </span>
      </div>

      <!-- Floating Zoom Controls (bottom-right) -->
      <div class="fc-floating-zoom" @mousedown.stop @wheel.stop>
        <button type="button" @click="zoomBy(-0.15)" :title="t('export_design_zoom_out')">➖</button>
        <span>{{ Math.round(zoom * 100) }}%</span>
        <button type="button" @click="zoomBy(0.15)" :title="t('export_design_zoom_in')">➕</button>
        <div class="divider"></div>
        <button type="button" class="fc-zoom-fit" @click="fitToScreen">
          ⊡ {{ t('fanchart_fit_btn') }}
        </button>
      </div>

      <!-- Dynamic Tooltip -->
      <Teleport to="body">
        <div v-if="tooltip.visible && (tooltip.seg || tooltip.partnerOverride)" class="fc-tooltip" :style="tooltipStyle">
          <template v-if="tooltip.partnerOverride">
            <div class="tt-title">{{ tooltip.partnerOverride.name }}</div>
            <div class="tt-meta">{{ tooltip.partnerOverride.role }}</div>
            <div v-if="tooltip.partnerOverride.dates" class="tt-row">{{ tooltip.partnerOverride.dates }}</div>
            <div v-if="tooltip.partnerOverride.place" class="tt-row">📍 {{ tooltip.partnerOverride.place }}</div>
          </template>
          <template v-else-if="tooltip.seg && tooltip.seg.person">
            <div class="tt-title">{{ formatPersonName(tooltip.seg.person) }}</div>
            <div class="tt-meta">
              <span v-if="tooltip.seg.branch === 'core'">{{ t('fanchart_core_label') }}</span>
              <span v-else-if="tooltip.seg.branch === 'ancestor'">
                {{ t('fanchart_gen_short', { n: tooltip.seg.depth }) }} · K {{ tooltip.seg.kekule }}
              </span>
              <span v-else>
                {{ t('fanchart_gen_short', { n: tooltip.seg.depth }) }}
                <template v-if="tooltip.seg.henryCode"> · [{{ tooltip.seg.henryCode }}]</template>
              </span>
              <span v-if="tooltip.seg.implexCount > 1" class="tt-implex">
                Implex ×{{ tooltip.seg.implexCount }}
              </span>
            </div>
            <div v-if="formatPersonLifeDates(tooltip.seg.person)" class="tt-row">
              {{ formatPersonLifeDates(tooltip.seg.person) }}
            </div>
            <div v-if="getShortPlace(tooltip.seg.person.birth_place)" class="tt-row">
              📍 {{ tooltip.seg.person.birth_place }}
            </div>
            <div v-if="tooltip.seg.partnerSummary" class="tt-row">
              ⚭ {{ tooltip.seg.partnerSummary }}
            </div>
            <div class="tt-hint">{{ t('fanchart_tooltip_hint') }}</div>
          </template>
        </div>
      </Teleport>
    </div>
  </div>
</template>

<style scoped>
.fanchart-shell {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  background: #f8fafc;
  position: relative;
}

.fanchart-controls {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 0.45rem 0.9rem;
  background: #ffffff;
  border-bottom: 1px solid #e2e8f0;
  z-index: 12;
  flex-shrink: 0;
}

.fc-group {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
}

.fc-segmented {
  display: inline-flex;
  background: #f1f5f9;
  border: 1px solid #cbd5e1;
  border-radius: 7px;
  padding: 2px;
  gap: 2px;
}

.fc-segmented-full {
  width: 100%;
  display: flex;
}

.fc-segmented-full button {
  flex: 1;
}

.fc-segmented button {
  border: none;
  background: transparent;
  color: #334155;
  font-size: 0.78rem;
  font-weight: 600;
  padding: 0.3rem 0.62rem;
  border-radius: 5px;
  cursor: pointer;
  transition: all 0.14s ease;
}

.fc-segmented button:hover:not(.active) {
  background: #e2e8f0;
}

.fc-segmented button.active {
  background: #2563eb;
  color: #ffffff;
  box-shadow: 0 1px 2px rgba(15, 23, 42, 0.15);
}

.fc-select {
  height: 30px;
  padding: 0 0.5rem;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  background: #ffffff;
  color: #1e293b;
  font-size: 0.78rem;
  font-weight: 500;
  cursor: pointer;
}

.fc-select-narrow {
  padding: 0 0.35rem;
  min-width: 48px;
}

.fc-depth-label {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: 0.76rem;
  font-weight: 600;
  color: #475569;
}

.depth-icon.desc {
  color: #15803d;
  font-size: 0.7rem;
}

.depth-icon.anc {
  color: #1d4ed8;
  font-size: 0.7rem;
}

.fc-btn {
  height: 30px;
  padding: 0 0.65rem;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  background: #f8fafc;
  color: #1e293b;
  font-size: 0.78rem;
  font-weight: 600;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  gap: 5px;
}

.fc-btn:hover:not(:disabled) {
  background: #eff6ff;
  border-color: #93c5fd;
  color: #1d4ed8;
}

.fc-btn.active {
  background: #eff6ff;
  border-color: #3b82f6;
  color: #1d4ed8;
}

.fc-btn-primary {
  background: #2563eb;
  border-color: #2563eb;
  color: #ffffff;
}

.fc-btn-primary:hover:not(:disabled) {
  background: #1d4ed8;
  border-color: #1d4ed8;
  color: #ffffff;
}

.fc-btn-back {
  background: #f1f5f9;
}

.fc-btn-full {
  width: 100%;
  justify-content: center;
  margin-top: 6px;
}

.fc-implex-pill {
  font-size: 0.72rem;
  font-weight: 700;
  padding: 3px 8px;
  border-radius: 999px;
  background: #ffe4e6;
  color: #be123c;
  border: 1px solid #fecdd3;
}

.fc-popover-anchor {
  position: relative;
}

.fc-popover {
  position: absolute;
  top: calc(100% + 6px);
  right: 0;
  min-width: 245px;
  background: #ffffff;
  border: 1px solid #cbd5e1;
  border-radius: 9px;
  padding: 10px 12px;
  box-shadow: 0 12px 28px rgba(15, 23, 42, 0.16);
  display: flex;
  flex-direction: column;
  gap: 7px;
  z-index: 60;
}

.fc-pop-section-title {
  font-size: 0.7rem;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: #64748b;
}

.fc-pop-divider {
  height: 1px;
  background: #e2e8f0;
  margin: 2px 0;
}

.fc-pop-field {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  font-size: 0.78rem;
  color: #334155;
}

.fc-check {
  display: flex;
  align-items: center;
  gap: 7px;
  font-size: 0.8rem;
  color: #1e293b;
  cursor: pointer;
}

.fc-export-feedback {
  font-size: 0.75rem;
  font-weight: 600;
  color: #15803d;
  text-align: center;
}

.fanchart-viewport {
  flex: 1;
  min-height: 0;
  position: relative;
  overflow: hidden;
  cursor: grab;
  background: radial-gradient(circle at center, #ffffff 0%, #f8fafc 70%, #f1f5f9 100%);
  user-select: none;
  -webkit-user-select: none;
}

.fanchart-viewport.dragging,
.fanchart-viewport.dragging .fc-wedge,
.fanchart-viewport.dragging .fc-partner-badge {
  cursor: grabbing;
}

.fanchart-svg {
  display: block;
}

.fanchart-empty {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100%;
  color: #64748b;
  font-size: 0.92rem;
}

.fc-wedge {
  cursor: pointer;
  transition: opacity 0.14s ease, filter 0.12s ease;
}

.fc-wedge:hover:not(.is-gap) {
  filter: brightness(0.95);
}

.fc-wedge.is-gap {
  cursor: default;
}

.fc-partner-badge {
  cursor: pointer;
}

.fc-partner-badge:hover rect {
  stroke: #2563eb;
  fill: #eff6ff;
}

.fc-horizon-line {
  stroke: #475569;
  stroke-width: 1.5;
  stroke-dasharray: 6 4;
}

.fc-horizon-label {
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.02em;
}

.fc-horizon-label.desc {
  fill: #15803d;
}

.fc-horizon-label.anc {
  fill: #1d4ed8;
}

.fc-floating-legend {
  position: absolute;
  left: 14px;
  bottom: 14px;
  max-width: calc(100% - 260px);
  display: flex;
  flex-wrap: wrap;
  gap: 8px 12px;
  padding: 6px 10px;
  background: rgba(255, 255, 255, 0.92);
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  box-shadow: 0 2px 8px rgba(15, 23, 42, 0.06);
  backdrop-filter: blur(4px);
  font-size: 0.72rem;
  color: #334155;
  z-index: 5;
}

.fc-legend-item {
  display: inline-flex;
  align-items: center;
  gap: 5px;
}

.fc-legend-swatch {
  width: 11px;
  height: 11px;
  border-radius: 3px;
  border: 1px solid transparent;
  display: inline-block;
  flex-shrink: 0;
}

.fc-floating-zoom {
  position: absolute;
  right: 14px;
  bottom: 14px;
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 4px 6px;
  background: rgba(255, 255, 255, 0.94);
  border: 1px solid #cbd5e1;
  border-radius: 8px;
  box-shadow: 0 2px 10px rgba(15, 23, 42, 0.08);
  font-size: 0.75rem;
  font-weight: 600;
  color: #334155;
  z-index: 5;
}

.fc-floating-zoom button {
  border: none;
  background: transparent;
  color: #1e293b;
  padding: 3px 6px;
  border-radius: 5px;
  cursor: pointer;
  font-size: 0.78rem;
  font-weight: 600;
}

.fc-floating-zoom button:hover {
  background: #e2e8f0;
}

.fc-floating-zoom .divider {
  width: 1px;
  height: 16px;
  background: #cbd5e1;
  margin: 0 2px;
}

.fc-zoom-fit {
  font-size: 0.74rem;
}

.fc-tooltip {
  position: fixed;
  z-index: 9999;
  pointer-events: none;
  max-width: 280px;
  padding: 8px 11px;
  border-radius: 8px;
  background: rgba(15, 23, 42, 0.95);
  color: #f8fafc;
  box-shadow: 0 10px 26px rgba(15, 23, 42, 0.28);
  font-size: 0.76rem;
  line-height: 1.4;
}

.tt-title {
  font-weight: 700;
  font-size: 0.84rem;
  margin-bottom: 2px;
}

.tt-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
  font-size: 0.7rem;
  color: #cbd5e1;
  margin-bottom: 4px;
}

.tt-implex {
  background: #e11d48;
  color: #ffffff;
  font-weight: 700;
  padding: 0 5px;
  border-radius: 4px;
}

.tt-row {
  color: #e2e8f0;
}

.tt-hint {
  margin-top: 5px;
  padding-top: 4px;
  border-top: 1px solid rgba(148, 163, 184, 0.28);
  font-size: 0.68rem;
  color: #94a3b8;
}
</style>
