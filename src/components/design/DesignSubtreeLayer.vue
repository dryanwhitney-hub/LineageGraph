<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import type {
  DesignSceneGraph,
  SceneBackgroundLayer,
  SceneConnectorEdge,
  ScenePersonCard,
  SceneSiblingGroup,
  SceneSubtreeFrame,
  SubtreeDisplayMode,
} from '../../domain/design/sceneTypes';
import { toCssMatrix } from '../../domain/design/affineTransform';
import { DOCKED_GROUP_GAP_X } from '../../domain/design/contourLayoutEngine';
import type { DraggableEdgeSegment } from '../../domain/design/edgeRouter';
import type { ResolvedLineageBranch } from '../../domain/lineage/branchHierarchy';
import DesignConnectorLayer from './DesignConnectorLayer.vue';
import DesignPersonCard from './DesignPersonCard.vue';

defineOptions({
  name: 'DesignSubtreeLayer',
});

const { t } = useI18n();

const props = defineProps<{
  scene: DesignSceneGraph;
  ownerDocumentId: string;
  activeDocumentId: string;
  visibleCards: ScenePersonCard[];
  selectedPersonId: string;
  selectedGroupKey: string;
  selectedEdgeKey: string;
  selectedWaypoint?: { edgeKey: string; index: number } | null;
  selectedSubtreeAnchorId: string;
  highlightedPathIds?: Set<string>;
  filterNeedsReviewOnly: boolean;
  activeDragKey: string;
  snapTargetClusterKey?: string;
  dragPreviewEdgeKey?: string;
  dragPreviewSegmentId?: string;
  dragPreviewDx?: number;
  dragPreviewDy?: number;
  dragPreviewSnapGuide?: {
    axis: 'x' | 'y';
    coord: number;
    spanMin: number;
    spanMax: number;
    kind: 'same_edge' | 'foreign_disjoint' | 'foreign_parallel';
  } | null;
  isBgMovable: (bg: SceneBackgroundLayer) => boolean;
  isCardInActiveDrag: (card: ScenePersonCard) => boolean;
  branchByAnchorId?: Map<string, ResolvedLineageBranch>;
  branchById?: Map<string, ResolvedLineageBranch>;
}>();

const emit = defineEmits<{
  (e: 'bg-mousedown', bg: SceneBackgroundLayer, ev: MouseEvent): void;
  (e: 'subtree-select', frame: SceneSubtreeFrame): void;
  (e: 'subtree-mousedown', frame: SceneSubtreeFrame, ev: MouseEvent): void;
  (e: 'enter-subtree', subDocumentId: string): void;
  (e: 'set-subtree-display-mode', anchorPersonId: string, mode: SubtreeDisplayMode): void;
  (e: 'unmount-subtree', anchorPersonId: string): void;
  (e: 'group-mousedown', group: SceneSiblingGroup, ev: MouseEvent): void;
  (e: 'group-select', group: SceneSiblingGroup): void;
  (e: 'select-edge', edgeKey: string): void;
  (e: 'segment-drag-start', edge: SceneConnectorEdge, segment: DraggableEdgeSegment, ev: MouseEvent): void;
  (e: 'custom-waypoint-drag-start', edge: SceneConnectorEdge, index: number, ev: MouseEvent): void;
  (e: 'custom-waypoint-insert-start', edge: SceneConnectorEdge, insertIndex: number, pt: [number, number], ev: MouseEvent): void;
  (e: 'custom-waypoint-select', edge: SceneConnectorEdge, index: number): void;
  (e: 'custom-waypoint-remove', edge: SceneConnectorEdge, index: number): void;
  (e: 'reset-waypoint', edgeKey: string): void;
  (e: 'card-select', card: ScenePersonCard, ev?: MouseEvent): void;
  (e: 'card-dblclick', card: ScenePersonCard, ev?: MouseEvent): void;
  (e: 'card-mousedown', card: ScenePersonCard, ev: MouseEvent): void;
  (e: 'resolve-review', personId: string): void;
}>();

const layerBackgrounds = computed(() =>
  props.scene.backgrounds.filter(b => b.ownerDocumentId === props.ownerDocumentId)
);

const layerGroups = computed(() =>
  props.scene.groups.filter(g => g.ownerDocumentId === props.ownerDocumentId)
);

const dockSeamFlagsByGroupKey = computed(() => {
  const flags = new Map<string, { left: boolean; right: boolean }>();
  const clusters = new Map<string, SceneSiblingGroup[]>();

  for (const grp of layerGroups.value) {
    if (!grp.isDocked) continue;
    const ck = `${grp.level}::${grp.dockClusterKey || grp.groupKey}`;
    const list = clusters.get(ck);
    if (list) list.push(grp);
    else clusters.set(ck, [grp]);
  }

  for (const list of clusters.values()) {
    if (list.length < 2) continue;
    const sorted = [...list].sort((a, b) => a.x - b.x);
    for (let i = 0; i < sorted.length - 1; i++) {
      const leftGrp = sorted[i];
      const rightGrp = sorted[i + 1];
      const gapX = rightGrp.x - (leftGrp.x + leftGrp.width);
      const verticalOverlap =
        Math.min(leftGrp.y + leftGrp.height, rightGrp.y + rightGrp.height) >
        Math.max(leftGrp.y, rightGrp.y);
      if (Math.abs(gapX - DOCKED_GROUP_GAP_X) <= 1.5 && verticalOverlap) {
        const lf = flags.get(leftGrp.groupKey) || { left: false, right: false };
        lf.right = true;
        flags.set(leftGrp.groupKey, lf);

        const rf = flags.get(rightGrp.groupKey) || { left: false, right: false };
        rf.left = true;
        flags.set(rightGrp.groupKey, rf);
      }
    }
  }

  return flags;
});

const layerEdges = computed(() =>
  props.scene.edges.filter(e => e.ownerDocumentId === props.ownerDocumentId)
);

const layerCards = computed(() =>
  props.visibleCards.filter(c => c.ownerDocumentId === props.ownerDocumentId)
);

const childSubtreeFrames = computed(() =>
  props.scene.subtreeFrames.filter(f => f.parentDocumentId === props.ownerDocumentId)
);

const layerBounds = computed(() => {
  if (props.ownerDocumentId === props.scene.documentId) {
    return props.scene.bounds;
  }
  const frame = props.scene.subtreeFrames.find(f => f.subDocumentId === props.ownerDocumentId);
  if (!frame) return props.scene.bounds;
  return {
    minX: frame.x - 400,
    minY: frame.y - 400,
    maxX: frame.x + frame.width + 400,
    maxY: frame.y + frame.height + 400,
    width: frame.width + 800,
    height: frame.height + 800,
  };
});

function subtreeFrameStyle(frame: SceneSubtreeFrame) {
  if (frame.displayMode === 'detached_panel') {
    return {
      left: `${frame.x}px`,
      top: `${frame.y}px`,
      width: `${frame.width}px`,
      height: `${frame.height}px`,
      '--panel-accent': frame.accentColor || '#2563eb',
    } as Record<string, string>;
  }
  return {
    left: `${frame.x - 10}px`,
    top: `${frame.y - 26}px`,
    width: `${frame.width + 20}px`,
    height: `${frame.height + 36}px`,
  };
}

function subtreeContainerTransform(frame: SceneSubtreeFrame): string | undefined {
  if (!frame.localMatrix) return undefined;
  return toCssMatrix(frame.localMatrix);
}
</script>

<template>
  <!-- Hintergrundbilder dieser Ebene -->
  <div v-if="layerBackgrounds.length > 0" class="design-backgrounds-layer">
    <img
      v-for="bg in layerBackgrounds"
      :key="bg.id"
      :src="bg.dataUrl"
      :alt="bg.title || 'Hintergrund'"
      class="design-bg-image"
      :class="{ 'is-movable': isBgMovable(bg) }"
      :style="{
        left: bg.x + 'px',
        top: bg.y + 'px',
        width: bg.width + 'px',
        height: bg.height + 'px',
        opacity: bg.opacity,
      }"
      @mousedown="e => emit('bg-mousedown', bg, e)"
    />
  </div>

  <!-- Geschwister- / Ehegruppen dieser Ebene -->
  <div v-if="layerGroups.length > 0" class="design-groups-layer">
    <div
      v-for="grp in layerGroups"
      :key="grp.groupKey"
      class="sibling-group-container"
      :class="{
        'is-multi': grp.memberIds.length > 1,
        'is-wrapped': grp.rowCount > 1,
        'is-selected': grp.groupKey === selectedGroupKey,
        'is-dragging': activeDragKey === (grp.dockClusterKey || grp.groupKey),
        'is-docked': grp.isDocked,
        'is-docked-left': Boolean(dockSeamFlagsByGroupKey.get(grp.groupKey)?.left),
        'is-docked-right': Boolean(dockSeamFlagsByGroupKey.get(grp.groupKey)?.right),
        'is-snap-target': snapTargetClusterKey === (grp.dockClusterKey || grp.groupKey),
        'is-locked': grp.ownerDocumentId !== activeDocumentId,
      }"
      :style="{
        left: grp.x - 5 + 'px',
        top: grp.y - 4 + 'px',
        width: grp.width + 10 + 'px',
        height: grp.height + 8 + 'px',
      }"
      @mousedown.stop="e => emit('group-mousedown', grp, e)"
      @click.stop="emit('group-select', grp)"
    >
      <span
        v-if="grp.marriageLabel"
        class="group-marriage-tag"
        :title="t('design_tt_group_marriage_tag')"
      >
        {{ grp.marriageLabel }}
      </span>
      <span
        v-if="grp.rowCount > 1"
        class="group-wrap-tag"
        :title="t('design_tt_group_wrap_tag')"
      >
        ⊞ {{ grp.columnCount }} Sp. × {{ grp.rowCount }} R.
      </span>
    </div>
  </div>

  <!-- Verbindungslinien dieser Ebene -->
  <DesignConnectorLayer
    v-if="layerEdges.length > 0"
    :edges="layerEdges"
    :bounds="layerBounds"
    :selected-edge-key="selectedEdgeKey"
    :selected-waypoint="selectedWaypoint"
    :highlighted-person-ids="highlightedPathIds"
    :drag-edge-key="dragPreviewEdgeKey"
    :drag-segment-id="dragPreviewSegmentId"
    :drag-delta-x="dragPreviewDx"
    :drag-delta-y="dragPreviewDy"
    :snap-guide="dragPreviewSnapGuide"
    @select-edge="key => emit('select-edge', key)"
    @segment-drag-start="(edge, seg, ev) => emit('segment-drag-start', edge, seg, ev)"
    @custom-waypoint-drag-start="(edge, idx, ev) => emit('custom-waypoint-drag-start', edge, idx, ev)"
    @custom-waypoint-insert-start="(edge, idx, pt, ev) => emit('custom-waypoint-insert-start', edge, idx, pt, ev)"
    @custom-waypoint-select="(edge, idx) => emit('custom-waypoint-select', edge, idx)"
    @custom-waypoint-remove="(edge, idx) => emit('custom-waypoint-remove', edge, idx)"
    @reset-waypoint="key => emit('reset-waypoint', key)"
  />

  <!-- Personenkacheln dieser Ebene -->
  <DesignPersonCard
    v-for="card in layerCards"
    :key="card.ownerDocumentId + '::' + card.personId + '::' + card.groupKey"
    :card="card"
    :is-selected="card.personId === selectedPersonId"
    :is-highlighted="Boolean((highlightedPathIds && highlightedPathIds.has(card.personId)) || (filterNeedsReviewOnly && card.needsReview))"
    :is-dimmed="Boolean((highlightedPathIds && highlightedPathIds.size > 0 && !highlightedPathIds.has(card.personId)) || (filterNeedsReviewOnly && !card.needsReview))"
    :is-group-dragging="isCardInActiveDrag(card)"
    :is-locked-in-parent="card.ownerDocumentId !== activeDocumentId"
    :branch-anchor="branchByAnchorId?.get(card.personId)"
    :branch-by-id="branchById"
    @select="(_pid, ev) => emit('card-select', card, ev)"
    @card-dblclick="(_pid, ev) => emit('card-dblclick', card, ev)"
    @enter-subtree="subId => emit('enter-subtree', subId)"
    @card-mousedown="e => emit('card-mousedown', card, e)"
    @resolve-review="pid => emit('resolve-review', pid)"
  />

  <!-- Rekursive Sub-Baum-Container dieser Ebene -->
  <div
    v-for="frame in childSubtreeFrames"
    :key="'sc-' + frame.subDocumentId + '-' + frame.anchorPersonId"
    class="design-subtree-transform-layer"
    :style="{
      transformOrigin: '0 0',
      transform: subtreeContainerTransform(frame),
    }"
  >
    <div
      v-if="frame.displayMode === 'inline' || frame.displayMode === 'detached_panel'"
      class="design-subtree-frame"
      :class="{
        'is-detached-panel': frame.displayMode === 'detached_panel',
        'is-selected': frame.anchorPersonId === selectedSubtreeAnchorId,
        'is-pinned': frame.isPinned,
      }"
      :style="subtreeFrameStyle(frame)"
      @mousedown.stop="e => emit('subtree-mousedown', frame, e)"
      @click.stop="emit('subtree-select', frame)"
      @dblclick.stop="emit('enter-subtree', frame.subDocumentId)"
    >
      <div
        v-if="frame.displayMode === 'detached_panel'"
        class="detached-panel-accent"
      ></div>
      <div
        class="subtree-frame-header"
        :class="{ 'is-detached-header': frame.displayMode === 'detached_panel' }"
        :title="t('design_tt_subtree_frame_hint')"
        @mousedown.stop="e => emit('subtree-mousedown', frame, e)"
      >
        <div class="subtree-frame-title-group">
          <span
            v-if="frame.displayMode === 'detached_panel' && frame.branchShortCode"
            class="panel-short-badge"
          >
            {{ frame.branchShortCode }}
          </span>
          <span class="subtree-frame-badge">
            {{ frame.isPinned ? '📌 ' : '' }}{{ frame.displayMode === 'detached_panel' ? '🧩 ' : '🌿 ' }}{{ frame.subDocumentName }} · {{ frame.personCount }} Pers.
          </span>
        </div>
        <div class="subtree-frame-actions" @mousedown.stop>
          <div
            v-if="frame.displayMode === 'detached_panel' && frame.panelQrSvg"
            class="panel-qr-thumb"
            :title="frame.panelQrUrl"
            v-html="frame.panelQrSvg"
          ></div>
          <button
            type="button"
            class="sf-btn"
            :title="t('design_tt_subtree_select_btn')"
            @click.stop="emit('subtree-select', frame)"
          >
            ⤢
          </button>
          <button
            type="button"
            class="sf-btn"
            :title="t('design_tt_subtree_open_isolated')"
            @click.stop="emit('enter-subtree', frame.subDocumentId)"
          >
            ✏️ Öffnen
          </button>
          <button
            v-if="frame.displayMode === 'detached_panel'"
            type="button"
            class="sf-btn"
            :title="t('design_tafel_mode_inline')"
            @click.stop="emit('set-subtree-display-mode', frame.anchorPersonId, 'inline')"
          >
            🌿 Inline
          </button>
          <button
            v-else
            type="button"
            class="sf-btn"
            :title="t('design_tafel_mode_panel')"
            @click.stop="emit('set-subtree-display-mode', frame.anchorPersonId, 'detached_panel')"
          >
            🧩 {{ t('design_tafel_short_label') }}
          </button>
          <button
            type="button"
            class="sf-btn"
            :title="t('design_tt_subtree_capsule_btn')"
            @click.stop="emit('set-subtree-display-mode', frame.anchorPersonId, 'capsule')"
          >
            📁 Kapsel
          </button>
          <button
            type="button"
            class="sf-btn is-danger"
            :title="t('design_tt_subtree_unmount')"
            @click.stop="emit('unmount-subtree', frame.anchorPersonId)"
          >
            ✕
          </button>
        </div>
      </div>
    </div>

    <DesignSubtreeLayer
      :scene="scene"
      :owner-document-id="frame.subDocumentId"
      :active-document-id="activeDocumentId"
      :visible-cards="visibleCards"
      :selected-person-id="selectedPersonId"
      :selected-group-key="selectedGroupKey"
      :selected-edge-key="selectedEdgeKey"
      :selected-waypoint="selectedWaypoint"
      :selected-subtree-anchor-id="selectedSubtreeAnchorId"
      :highlighted-path-ids="highlightedPathIds"
      :filter-needs-review-only="filterNeedsReviewOnly"
      :active-drag-key="activeDragKey"
      :snap-target-cluster-key="snapTargetClusterKey"
      :drag-preview-edge-key="dragPreviewEdgeKey"
      :drag-preview-segment-id="dragPreviewSegmentId"
      :drag-preview-dx="dragPreviewDx"
      :drag-preview-dy="dragPreviewDy"
      :drag-preview-snap-guide="dragPreviewSnapGuide"
      :is-bg-movable="isBgMovable"
      :is-card-in-active-drag="isCardInActiveDrag"
      :branch-by-anchor-id="branchByAnchorId"
      :branch-by-id="branchById"
      @bg-mousedown="(bg, ev) => emit('bg-mousedown', bg, ev)"
      @subtree-select="f => emit('subtree-select', f)"
      @subtree-mousedown="(f, ev) => emit('subtree-mousedown', f, ev)"
      @enter-subtree="id => emit('enter-subtree', id)"
      @set-subtree-display-mode="(aid, mode) => emit('set-subtree-display-mode', aid, mode)"
      @unmount-subtree="aid => emit('unmount-subtree', aid)"
      @group-mousedown="(g, ev) => emit('group-mousedown', g, ev)"
      @group-select="g => emit('group-select', g)"
      @select-edge="key => emit('select-edge', key)"
      @segment-drag-start="(edge, seg, ev) => emit('segment-drag-start', edge, seg, ev)"
      @custom-waypoint-drag-start="(edge, idx, ev) => emit('custom-waypoint-drag-start', edge, idx, ev)"
      @custom-waypoint-insert-start="(edge, idx, pt, ev) => emit('custom-waypoint-insert-start', edge, idx, pt, ev)"
      @custom-waypoint-select="(edge, idx) => emit('custom-waypoint-select', edge, idx)"
      @custom-waypoint-remove="(edge, idx) => emit('custom-waypoint-remove', edge, idx)"
      @reset-waypoint="key => emit('reset-waypoint', key)"
      @card-select="(c, ev) => emit('card-select', c, ev)"
      @card-dblclick="(c, ev) => emit('card-dblclick', c, ev)"
      @card-mousedown="(c, ev) => emit('card-mousedown', c, ev)"
      @resolve-review="pid => emit('resolve-review', pid)"
    />
  </div>
</template>

<style scoped>
.design-backgrounds-layer {
  position: absolute;
  top: 0;
  left: 0;
  pointer-events: none;
  z-index: 2;
}

.design-bg-image {
  position: absolute;
  object-fit: contain;
  pointer-events: none;
}

.design-bg-image.is-movable {
  pointer-events: auto;
  cursor: move;
  outline: 2px dashed rgba(59, 130, 246, 0.75);
  outline-offset: 2px;
}

.design-groups-layer {
  position: absolute;
  top: 0;
  left: 0;
  z-index: 5;
}

.sibling-group-container {
  position: absolute;
  box-sizing: border-box;
  border-radius: 9px;
  border: 1px solid transparent;
  pointer-events: auto;
  transition: border-color 0.12s ease, background-color 0.12s ease;
}

.sibling-group-container.is-docked-right {
  border-top-right-radius: 0;
  border-bottom-right-radius: 0;
}

.sibling-group-container.is-docked-left {
  border-top-left-radius: 0;
  border-bottom-left-radius: 0;
}

.sibling-group-container.is-multi {
  border-color: rgba(148, 163, 184, 0.35);
  background: rgba(255, 255, 255, 0.25);
}

.sibling-group-container.is-wrapped {
  border-style: dashed;
  border-color: rgba(59, 130, 246, 0.45);
}

.sibling-group-container.is-selected {
  border-color: #f59e0b;
  background: rgba(254, 243, 199, 0.18);
}

.sibling-group-container.is-dragging {
  border-color: #ea580c;
  background: rgba(255, 237, 213, 0.35);
}

.sibling-group-container.is-docked {
  border-color: rgba(14, 165, 233, 0.55);
  background: rgba(224, 242, 254, 0.25);
}

.sibling-group-container.is-snap-target {
  border-color: #10b981;
  border-style: solid;
  border-width: 2px;
  background: rgba(209, 250, 229, 0.35);
  box-shadow: 0 0 0 3px rgba(16, 185, 129, 0.28);
}

.sibling-group-container.is-locked {
  cursor: pointer;
}

.group-marriage-tag,
.group-wrap-tag {
  position: absolute;
  top: -11px;
  font-size: 9px;
  font-weight: 700;
  padding: 1px 6px;
  border-radius: 999px;
  pointer-events: none;
}

.group-marriage-tag {
  left: 8px;
  background: #eff6ff;
  color: #1d4ed8;
  border: 1px solid #bfdbfe;
}

.group-wrap-tag {
  right: 8px;
  background: #f1f5f9;
  color: #475569;
  border: 1px solid #cbd5e1;
}

.design-subtree-transform-layer {
  position: absolute;
  left: 0;
  top: 0;
  width: 0;
  height: 0;
  overflow: visible;
  pointer-events: none;
}

.design-subtree-transform-layer :deep(.design-bg-image),
.design-subtree-transform-layer :deep(.sibling-group-container),
.design-subtree-transform-layer :deep(.design-person-card),
.design-subtree-transform-layer :deep(.design-subtree-frame),
.design-subtree-transform-layer :deep(.design-edge-hit) {
  pointer-events: auto;
}

.design-subtree-frame {
  position: absolute;
  border: 1.5px dashed rgba(13, 148, 136, 0.55);
  border-radius: 10px;
  background: rgba(240, 253, 250, 0.25);
  cursor: grab;
  transition: border-color 0.15s ease, background 0.15s ease;
}

.design-subtree-frame:hover {
  border-color: rgba(13, 148, 136, 0.85);
}

.design-subtree-frame.is-selected {
  border-style: solid;
  border-width: 2px;
  border-color: #0d9488;
  background: rgba(204, 251, 241, 0.28);
}

.design-subtree-frame.is-pinned .subtree-frame-badge {
  background: #0f766e;
  color: #fff;
}

.subtree-frame-header {
  position: absolute;
  top: 3px;
  left: 8px;
  right: 8px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  cursor: grab;
}

.subtree-frame-badge {
  font-size: 11px;
  font-weight: 700;
  padding: 2px 7px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.9);
  color: #115e59;
  border: 1px solid rgba(13, 148, 136, 0.35);
  white-space: nowrap;
}

.subtree-frame-actions {
  display: inline-flex;
  align-items: center;
  gap: 4px;
}

.sf-btn {
  padding: 2px 6px;
  font-size: 10.5px;
  font-weight: 600;
  border-radius: 5px;
  border: 1px solid rgba(13, 148, 136, 0.35);
  background: rgba(255, 255, 255, 0.94);
  color: #115e59;
  cursor: pointer;
}

.sf-btn:hover {
  background: #ccfbf1;
}

.sf-btn.is-danger {
  color: #b91c1c;
  border-color: rgba(185, 28, 28, 0.35);
}

.design-subtree-frame.is-detached-panel {
  background: rgba(255, 255, 255, 0.96);
  border: 2px solid var(--panel-accent, #2563eb);
  border-radius: 12px;
  box-shadow: 0 10px 28px rgba(15, 23, 42, 0.1);
  overflow: hidden;
}

.design-subtree-frame.is-detached-panel.is-selected {
  box-shadow: 0 0 0 3px rgba(37, 99, 235, 0.28), 0 12px 32px rgba(15, 23, 42, 0.14);
}

.detached-panel-accent {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  height: 7px;
  background: var(--panel-accent, #2563eb);
}

.subtree-frame-header.is-detached-header {
  top: 12px;
  left: 14px;
  right: 14px;
  min-height: 44px;
  border-bottom: 1px solid #e2e8f0;
  padding-bottom: 6px;
}

.subtree-frame-title-group {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
}

.panel-short-badge {
  display: inline-flex;
  align-items: center;
  padding: 2px 7px;
  border-radius: 999px;
  font-size: 10px;
  font-weight: 800;
  color: #ffffff;
  background: var(--panel-accent, #2563eb);
}

.panel-qr-thumb {
  width: 36px;
  height: 36px;
  background: #ffffff;
  border: 1px solid #cbd5e1;
  border-radius: 4px;
  padding: 1px;
  flex: 0 0 36px;
}

.panel-qr-thumb :deep(svg) {
  width: 100%;
  height: 100%;
  display: block;
}
</style>
