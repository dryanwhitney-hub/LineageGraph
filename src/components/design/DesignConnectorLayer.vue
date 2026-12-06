<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import type { DesignSceneGraph, SceneConnectorEdge } from '../../domain/design/sceneTypes';
import {
  getDraggableEdgeSegments,
  type DraggableEdgeSegment,
} from '../../domain/design/edgeRouter';

const { t } = useI18n();

const props = defineProps<{
  edges: SceneConnectorEdge[];
  bounds?: DesignSceneGraph['bounds'];
  selectedEdgeKey: string;
  selectedWaypoint?: { edgeKey: string; index: number } | null;
  highlightedPersonIds?: Set<string>;
  dragEdgeKey?: string;
  dragSegmentId?: string;
  dragDeltaX?: number;
  dragDeltaY?: number;
  snapGuide?: {
    axis: 'x' | 'y';
    coord: number;
    spanMin: number;
    spanMax: number;
    kind: 'same_edge' | 'foreign_disjoint' | 'foreign_parallel';
  } | null;
}>();

const SVG_MARGIN = 2400;
const svgLeft = computed(() => Math.floor((props.bounds?.minX ?? 0) - SVG_MARGIN));
const svgTop = computed(() => Math.floor((props.bounds?.minY ?? 0) - SVG_MARGIN));
const svgWidth = computed(() => Math.max(4800, Math.ceil((props.bounds?.width ?? 0) + SVG_MARGIN * 2)));
const svgHeight = computed(() => Math.max(4800, Math.ceil((props.bounds?.height ?? 0) + SVG_MARGIN * 2)));

const emit = defineEmits<{
  (e: 'select-edge', edgeKey: string): void;
  (e: 'segment-drag-start', edge: SceneConnectorEdge, segment: DraggableEdgeSegment, event: MouseEvent): void;
  (e: 'custom-waypoint-drag-start', edge: SceneConnectorEdge, index: number, event: MouseEvent): void;
  (e: 'custom-waypoint-insert-start', edge: SceneConnectorEdge, insertIndex: number, pt: [number, number], event: MouseEvent): void;
  (e: 'custom-waypoint-select', edge: SceneConnectorEdge, index: number): void;
  (e: 'custom-waypoint-remove', edge: SceneConnectorEdge, index: number): void;
  (e: 'reset-waypoint', edgeKey: string): void;
}>();

function isEdgeHighlighted(edge: SceneConnectorEdge, highlighted?: Set<string>): boolean {
  return Boolean(highlighted && highlighted.has(edge.parentPersonId));
}

function getEdgeDraggableSegments(edge: SceneConnectorEdge): DraggableEdgeSegment[] {
  return getDraggableEdgeSegments(edge);
}

function isSegmentActivelyDragged(edge: SceneConnectorEdge, seg: DraggableEdgeSegment): boolean {
  return props.dragEdgeKey === edge.edgeKey && props.dragSegmentId === seg.id;
}

function segPreviewCoords(edge: SceneConnectorEdge, seg: DraggableEdgeSegment) {
  const active = isSegmentActivelyDragged(edge, seg);
  const dx = active && seg.axis === 'x' ? props.dragDeltaX || 0 : 0;
  const dy = active && seg.axis === 'y' ? props.dragDeltaY || 0 : 0;
  return {
    active,
    dx,
    dy,
    x1: seg.x1 + dx,
    y1: seg.y1 + dy,
    x2: seg.x2 + dx,
    y2: seg.y2 + dy,
    cx: (seg.x1 + seg.x2) * 0.5 + dx,
    cy: (seg.y1 + seg.y2) * 0.5 + dy,
  };
}

function segmentTooltip(seg: DraggableEdgeSegment): string {
  if (seg.axis === 'x') return t('design_tt_edge_seg_x');
  if (seg.kind === 'bus') return t('design_tt_edge_bus_y');
  return t('design_tt_edge_trunk_y');
}

function getEdgeSegmentMidpoints(
  edge: SceneConnectorEdge
): { insertIdx: number; x: number; y: number; isSecondary: boolean }[] {
  const pts = edge.polylinePoints;
  if (!pts || pts.length < 2) return [];
  const customWps = edge.customWaypoints || [];
  const dragSegs = getEdgeDraggableSegments(edge);

  const farFromDragHandle = (x: number, y: number): boolean =>
    dragSegs.every(s => Math.hypot(x - (s.x1 + s.x2) * 0.5, y - (s.y1 + s.y2) * 0.5) >= 24);

  // Primär-UX ohne manuelle Wegpunkte: max. ein dezenter sekundärer (+) Punkt, klar abgesetzt vom (↕)-Griff
  if (customWps.length === 0) {
    const hSeg = dragSegs.find(s => s.kind === 'trunk') || dragSegs.find(s => s.axis === 'y');
    if (hSeg) {
      const barMinX = Math.min(hSeg.x1, hSeg.x2);
      const barMaxX = Math.max(hSeg.x1, hSeg.x2);
      const barLen = barMaxX - barMinX;
      if (barLen >= 88) {
        return [
          {
            insertIdx: 0,
            x: barMinX + barLen * 0.22,
            y: hSeg.y1,
            isSecondary: true,
          },
        ];
      }
    }
    let bestV: { x: number; y: number; len: number } | null = null;
    for (let i = 0; i < pts.length - 1; i++) {
      const a = pts[i];
      const b = pts[i + 1];
      if (Math.abs(a[0] - b[0]) < 1) {
        const len = Math.abs(b[1] - a[1]);
        const mx = (a[0] + b[0]) * 0.5;
        const my = (a[1] + b[1]) * 0.5;
        if (len >= 64 && farFromDragHandle(mx, my) && (!bestV || len > bestV.len)) {
          bestV = { x: mx, y: my, len };
        }
      }
    }
    if (bestV) {
      return [{ insertIdx: 0, x: bestV.x, y: bestV.y, isSecondary: true }];
    }
    return [];
  }

  const res: { insertIdx: number; x: number; y: number; isSecondary: boolean }[] = [];
  for (let i = 0; i < pts.length - 1; i++) {
    const a = pts[i];
    const b = pts[i + 1];
    const len = Math.hypot(b[0] - a[0], b[1] - a[1]);
    if (len < 68) continue;
    // Bei ziehbaren Segmenten (+) dezent auf 25%-Position versetzen, weg vom mittigen (↕)/(↔)-Griff
    const isDragSeg = dragSegs.some(s => s.segIndex === i);
    const frac = isDragSeg ? 0.24 : 0.5;
    const midX = a[0] + (b[0] - a[0]) * frac;
    const midY = a[1] + (b[1] - a[1]) * frac;
    if (!farFromDragHandle(midX, midY)) continue;
    let insertIdx = customWps.length;
    for (let j = 0; j < customWps.length; j++) {
      const wpIdxInPoly = pts.findIndex(
        p => Math.hypot(p[0] - customWps[j][0], p[1] - customWps[j][1]) <= 2
      );
      if (wpIdxInPoly >= 0 && wpIdxInPoly > i) {
        insertIdx = j;
        break;
      }
    }
    res.push({ insertIdx, x: midX, y: midY, isSecondary: true });
  }
  return res;
}
</script>

<template>
  <svg
    class="design-edges-svg"
    :style="{
      left: `${svgLeft}px`,
      top: `${svgTop}px`,
      width: `${svgWidth}px`,
      height: `${svgHeight}px`,
    }"
    :width="svgWidth"
    :height="svgHeight"
    :viewBox="`${svgLeft} ${svgTop} ${svgWidth} ${svgHeight}`"
  >
    <g
      v-for="edge in edges"
      :key="edge.edgeKey"
      class="design-edge-group"
    >
      <!-- Sichtbare Verbindungslinie -->
      <path
        :d="edge.svgPath"
        class="design-edge-line"
        :class="{
          'is-subtree': edge.isSubtreeEdge,
          'is-highlighted': isEdgeHighlighted(edge, highlightedPersonIds),
          'is-selected': edge.edgeKey === selectedEdgeKey,
        }"
      />

      <!-- Anker-Halbkreis direkt an der Eltern-Kachelkante -->
      <path
        v-if="edge.parentAnchor"
        :d="edge.parentAnchor.d"
        class="design-edge-anchor"
        :class="{
          'is-subtree': edge.isSubtreeEdge,
          'is-highlighted': isEdgeHighlighted(edge, highlightedPersonIds),
          'is-selected': edge.edgeKey === selectedEdgeKey,
        }"
      />

      <!-- Eingehende Pfeilspitzen direkt an den Kind-Kachelkanten -->
      <polygon
        v-for="(arrow, idx) in edge.childArrows || []"
        :key="idx"
        :points="arrow.points"
        class="design-edge-arrow"
        :class="{
          'is-subtree': edge.isSubtreeEdge,
          'is-highlighted': isEdgeHighlighted(edge, highlightedPersonIds),
          'is-selected': edge.edgeKey === selectedEdgeKey,
        }"
      />

      <!-- Unsichtbare Trefferfläche für Selektion & Doppelklick-Reset -->
      <path
        :d="edge.svgPath"
        class="design-edge-hit"
        @mousedown.stop
        @click.stop="emit('select-edge', edge.edgeKey)"
        @dblclick.stop="emit('reset-waypoint', edge.edgeKey)"
      >
        <title>{{ t('design_tt_edge_line') }}</title>
      </path>

      <!-- Ehe-Verbindungs-Badge [I], [II], ... bei geteilten Kindgruppen -->
      <g
        v-if="edge.marriageBadgeText && edge.marriageBadgePos"
        class="design-marriage-badge"
      >
        <rect
          :x="edge.marriageBadgePos.x - 13"
          :y="edge.marriageBadgePos.y - 8"
          width="26"
          height="16"
          rx="8"
          class="badge-bg"
        />
        <text
          :x="edge.marriageBadgePos.x"
          :y="edge.marriageBadgePos.y + 3.5"
          text-anchor="middle"
          class="badge-text"
        >
          {{ edge.marriageBadgeText }}
        </text>
      </g>

      <!-- Interaktive Linien- & Wegpunkt-Griffe für die selektierte Kante -->
      <template v-if="edge.edgeKey === selectedEdgeKey">
        <!-- Primär-UX: Direktes 1D-Ziehen aller inneren horizontalen (↕, inkl. Stamm & Bus) und vertikalen (↔) Segmente -->
        <g
          v-for="seg in getEdgeDraggableSegments(edge)"
          :key="'seg-' + seg.id"
          class="waypoint-handle segment-drag-group design-edge-hit"
          :class="{ 'is-active-drag': isSegmentActivelyDragged(edge, seg) }"
          @mousedown.stop="e => emit('segment-drag-start', edge, seg, e)"
          @click.stop
          @dblclick.stop="emit('reset-waypoint', edge.edgeKey)"
        >
          <title>{{ segmentTooltip(seg) }}</title>
          <template v-for="p in [segPreviewCoords(edge, seg)]" :key="'p-' + seg.id">
            <!-- Breite unsichtbare Greiffläche direkt auf dem Segment -->
            <line
              :x1="p.x1"
              :y1="p.y1"
              :x2="p.x2"
              :y2="p.y2"
              class="waypoint-bar-hit"
              :class="seg.axis === 'x' ? 'ew' : 'ns'"
            />
            <!-- Gestrichelte Vorschau-Führungslinie & Dehnungs-Schenkel beim Ziehen -->
            <line
              :x1="p.x1"
              :y1="p.y1"
              :x2="p.x2"
              :y2="p.y2"
              class="waypoint-guide-line"
            />
            <template v-if="p.active && (p.dx !== 0 || p.dy !== 0)">
              <line
                :x1="seg.x1"
                :y1="seg.y1"
                :x2="p.x1"
                :y2="p.y1"
                class="waypoint-guide-line"
              />
              <line
                :x1="seg.x2"
                :y1="seg.y2"
                :x2="p.x2"
                :y2="p.y2"
                class="waypoint-guide-line"
              />
            </template>
            <rect
              :x="p.cx - (seg.axis === 'x' ? 11 : 12)"
              :y="p.cy - 7.5"
              :width="seg.axis === 'x' ? 22 : 24"
              height="15"
              rx="7.5"
              class="waypoint-pill"
              :class="[seg.axis === 'x' ? 'ew' : 'ns', { 'is-bus': seg.kind === 'bus' }]"
            />
            <text
              :x="p.cx"
              :y="p.cy + 3.2"
              text-anchor="middle"
              class="waypoint-icon"
            >
              {{ seg.axis === 'x' ? '↔' : '↕' }}
            </text>
          </template>
        </g>

        <!-- Sekundär-UX: Dezenter (+) Punkt für optionale manuelle A*-Wegpunkte -->
        <g
          v-for="segMid in getEdgeSegmentMidpoints(edge)"
          :key="'mid-' + segMid.insertIdx + '-' + Math.round(segMid.x)"
          class="waypoint-handle design-edge-hit"
          :class="{ 'waypoint-add-secondary': segMid.isSecondary }"
          @mousedown.stop="e => emit('custom-waypoint-insert-start', edge, segMid.insertIdx, [segMid.x, segMid.y], e)"
          @click.stop
        >
          <title>{{ t('design_tt_edge_wp_add') }}</title>
          <circle
            :cx="segMid.x"
            :cy="segMid.y"
            r="5.5"
            class="waypoint-add-dot"
          />
          <text
            :x="segMid.x"
            :y="segMid.y + 3"
            text-anchor="middle"
            class="waypoint-add-plus"
          >
            +
          </text>
        </g>

        <!-- Vorhandene manuelle Wegpunkte (Ziehen zum Verschieben, Klick zum Selektieren, Doppelklick / Entf / Alt+Klick zum Entfernen) -->
        <g
          v-for="(cwp, wpIdx) in edge.customWaypoints || []"
          :key="'cwp-' + wpIdx"
          class="waypoint-handle design-edge-hit"
          :class="{
            'is-selected':
              selectedWaypoint?.edgeKey === edge.edgeKey && selectedWaypoint?.index === wpIdx,
          }"
          @mousedown.stop="e => e.altKey ? emit('custom-waypoint-remove', edge, wpIdx) : emit('custom-waypoint-drag-start', edge, wpIdx, e)"
          @click.stop="emit('custom-waypoint-select', edge, wpIdx)"
          @dblclick.stop="emit('custom-waypoint-remove', edge, wpIdx)"
        >
          <title>{{ t('design_tt_edge_wp_handle') }}</title>
          <circle
            v-if="selectedWaypoint?.edgeKey === edge.edgeKey && selectedWaypoint?.index === wpIdx"
            :cx="cwp[0]"
            :cy="cwp[1]"
            r="11"
            class="waypoint-selected-ring"
          />
          <polygon
            :points="`${cwp[0]},${cwp[1] - 7} ${cwp[0] + 7},${cwp[1]} ${cwp[0]},${cwp[1] + 7} ${cwp[0] - 7},${cwp[1]}`"
            class="waypoint-custom-diamond"
            :class="{
              'is-selected':
                selectedWaypoint?.edgeKey === edge.edgeKey && selectedWaypoint?.index === wpIdx,
            }"
          />
        </g>
      </template>
    </g>

    <!-- Dezente Magnet-Führungslinie beim Snap-to-Align während des 1D-Ziehens -->
    <line
      v-if="snapGuide"
      :x1="snapGuide.axis === 'y' ? snapGuide.spanMin : snapGuide.coord"
      :y1="snapGuide.axis === 'y' ? snapGuide.coord : snapGuide.spanMin"
      :x2="snapGuide.axis === 'y' ? snapGuide.spanMax : snapGuide.coord"
      :y2="snapGuide.axis === 'y' ? snapGuide.coord : snapGuide.spanMax"
      class="edge-snap-guide"
      :class="'is-' + snapGuide.kind"
    />
  </svg>
</template>

<style scoped>
.design-edges-svg {
  position: absolute;
  z-index: 6;
  pointer-events: none;
  overflow: visible;
}

.design-edge-anchor,
.design-edge-arrow {
  fill: #334155;
  pointer-events: none;
  transition: fill 0.12s ease;
}

.design-edge-anchor.is-subtree,
.design-edge-arrow.is-subtree {
  fill: #7c3aed;
}

.design-edge-anchor.is-highlighted,
.design-edge-arrow.is-highlighted {
  fill: #ea580c;
}

.design-edge-anchor.is-selected,
.design-edge-arrow.is-selected {
  fill: #d97706;
}

.design-edge-line {
  fill: none;
  stroke: #334155;
  stroke-width: 1.8px;
  stroke-linecap: round;
  stroke-linejoin: round;
  transition: stroke 0.12s ease, stroke-width 0.12s ease;
}

.design-edge-line.is-subtree {
  stroke: #7c3aed;
}

.design-edge-line.is-highlighted {
  stroke: #ea580c;
  stroke-width: 2.8px;
}

.design-edge-line.is-selected {
  stroke: #d97706;
  stroke-width: 3px;
}

.design-edge-hit {
  fill: none;
  stroke: transparent;
  stroke-width: 12px;
  pointer-events: stroke;
  cursor: pointer;
}

.badge-bg {
  fill: #ffffff;
  stroke: #475569;
  stroke-width: 1.2px;
}

.badge-text {
  font-size: 9.5px;
  font-weight: 700;
  fill: #1e293b;
}

.waypoint-handle {
  pointer-events: all;
}

.waypoint-bar-hit {
  stroke: transparent;
  stroke-width: 14px;
  pointer-events: stroke;
  cursor: ns-resize;
}

.waypoint-bar-hit.ns {
  cursor: ns-resize;
}

.waypoint-bar-hit.ew {
  cursor: ew-resize;
}

.segment-drag-group .waypoint-pill {
  opacity: 0.85;
  transition: opacity 0.12s ease, fill 0.12s ease, stroke 0.12s ease;
}

.segment-drag-group:hover .waypoint-pill,
.segment-drag-group.is-active-drag .waypoint-pill {
  opacity: 1;
  fill: #fde68a;
  stroke: #b45309;
}

.waypoint-pill.is-bus {
  fill: #e0f2fe;
  stroke: #0284c7;
}

.segment-drag-group:hover .waypoint-pill.is-bus,
.segment-drag-group.is-active-drag .waypoint-pill.is-bus {
  fill: #bae6fd;
  stroke: #0369a1;
}

.edge-snap-guide {
  fill: none;
  stroke: #0284c7;
  stroke-width: 1.4px;
  stroke-dasharray: 5 3;
  opacity: 0.85;
  pointer-events: none;
}

.edge-snap-guide.is-foreign_parallel {
  stroke: #10b981;
}

.waypoint-add-secondary {
  opacity: 0.42;
  transition: opacity 0.14s ease;
}

.waypoint-add-secondary:hover {
  opacity: 1;
}

.waypoint-guide-line {
  stroke: #f59e0b;
  stroke-width: 1.5px;
  stroke-dasharray: 4 3;
  opacity: 0.75;
}

.waypoint-pill {
  fill: #fef3c7;
  stroke: #d97706;
  stroke-width: 1.4px;
}

.waypoint-pill.ns {
  cursor: ns-resize;
}

.waypoint-pill.ew {
  cursor: ew-resize;
}

.waypoint-icon {
  font-size: 9.5px;
  font-weight: 800;
  fill: #92400e;
  pointer-events: none;
}

.waypoint-add-dot {
  fill: #ffffff;
  stroke: #d97706;
  stroke-width: 1.5px;
  cursor: copy;
}

.waypoint-add-dot:hover {
  fill: #fef3c7;
}

.waypoint-add-plus {
  font-size: 10px;
  font-weight: 800;
  fill: #b45309;
  pointer-events: none;
}

.waypoint-selected-ring {
  fill: rgba(234, 88, 12, 0.16);
  stroke: #0f172a;
  stroke-width: 1.5px;
  stroke-dasharray: 3 2;
  pointer-events: none;
}

.waypoint-custom-diamond {
  fill: #ea580c;
  stroke: #ffffff;
  stroke-width: 1.8px;
  cursor: move;
  transition: fill 0.12s ease, stroke 0.12s ease, stroke-width 0.12s ease;
}

.waypoint-handle:hover .waypoint-custom-diamond {
  fill: #c2410c;
  stroke: #fef3c7;
  stroke-width: 2.3px;
}

.waypoint-custom-diamond.is-selected {
  fill: #dc2626;
  stroke: #0f172a;
  stroke-width: 2.2px;
}
</style>
