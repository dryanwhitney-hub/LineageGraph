<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import type {
  DesignStudioStore,
  DesignDocumentSummaryDto,
} from '../../composables/useDesignStudioStore';
import type {
  DesignTargetZone,
  SceneBackgroundLayer,
  SceneConnectorEdge,
  SceneImplexBadge,
  ScenePersonCard,
  SceneSiblingGroup,
  SceneSubtreeFrame,
} from '../../domain/design/sceneTypes';
import { createDefaultLayoutOverride } from '../../domain/design/sceneTypes';
import {
  applyAffineToPoint,
  circleSectorToSvgPath,
  invertAffineDelta,
  normToWorld,
  worldToNorm,
} from '../../domain/design/affineTransform';
import DesignSubtreeLayer from './DesignSubtreeLayer.vue';
import { DOCKED_GROUP_GAP_X } from '../../domain/design/contourLayoutEngine';
import {
  EDGE_ALIGN_SNAP_PX,
  computeSegmentAlignSnap,
  simplifyOrthogonalPolylineWithSnap,
  type DraggableEdgeSegment,
} from '../../domain/design/edgeRouter';

const props = defineProps<{
  store: DesignStudioStore;
  pan: { x: number; y: number };
  zoom: number;
  isPanning: boolean;
  isDetailsOpen?: boolean;
  highlightedPathIds?: Set<string>;
  savedSubtreeList: DesignDocumentSummaryDto[];
  setViewportRef: (el: HTMLElement | null) => void;
  startCanvasPan: (e: MouseEvent) => void;
  onCanvasPan: (e: MouseEvent) => void;
  stopCanvasPan: (e: MouseEvent) => void;
  onViewportClick: (e: MouseEvent) => void;
  handleWheelZoom: (e: WheelEvent) => void;
  zoomStepCenter: (factor: number) => void;
  centerOnOrigin: () => void;
  fitToScreen: () => void;
}>();

const emit = defineEmits<{
  (e: 'select-person', personId: string): void;
  (e: 'open-details', personId: string): void;
}>();

const { t } = useI18n();
const ZONE_PALETTE = ['#c2410c', '#2563eb', '#0d9488', '#7c3aed', '#db2777', '#65a30d'];

const localViewportEl = ref<HTMLElement | null>(null);
const vpSize = ref({ w: 1200, h: 800 });
let resizeObserver: ResizeObserver | null = null;

function attachViewportRef(el: unknown) {
  const htmlEl = el instanceof HTMLElement ? el : null;
  localViewportEl.value = htmlEl;
  props.setViewportRef(htmlEl);
}

const selectedWaypoint = ref<{ edgeKey: string; index: number } | null>(null);
const saveNewSubtreeAsBranch = ref<boolean>(false);
const resolvedBranchByAnchorId = computed(() => props.store.resolvedBranchIndex.value?.branchByAnchorId);
const resolvedBranchById = computed(() => props.store.resolvedBranchIndex.value?.branchById);

function isEditableKeyboardTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  const tag = target.tagName;
  return tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || target.isContentEditable;
}

function clampWaypointToEdgeCorridor(
  edge: SceneConnectorEdge | undefined,
  pt: [number, number]
): [number, number] {
  if (!edge) return pt;
  const ys: number[] = [edge.parentPortY];
  if (edge.childArrows && edge.childArrows.length > 0) {
    for (const arr of edge.childArrows) ys.push(arr.y);
  } else {
    ys.push(edge.busY);
  }
  const minY = Math.min(...ys);
  const maxY = Math.max(...ys);
  if (maxY - minY >= 12) {
    const clampedY = Math.max(minY + 6, Math.min(maxY - 6, pt[1]));
    return [pt[0], clampedY];
  }
  return pt;
}

function onCanvasKeyDown(e: KeyboardEvent) {
  if (e.key === 'Escape') {
    if (selectedWaypoint.value) {
      selectedWaypoint.value = null;
    }
    if (props.store.activeZoneTool.value !== 'none') {
      cancelZoneDrawing();
      return;
    }
    if (props.store.isSplitToolActive.value) {
      props.store.setSplitToolActive(false);
    }
  } else if (e.key === 'Enter' && props.store.activeZoneTool.value === 'draw_polygon') {
    if (polyDraftPointsWorld.value.length >= 3) {
      e.preventDefault();
      finishPolygonDrawing();
    }
  } else if (
    (e.key === 'Delete' || e.key === 'Backspace') &&
    selectedWaypoint.value &&
    !isEditableKeyboardTarget(e.target)
  ) {
    e.preventDefault();
    const { edgeKey, index } = selectedWaypoint.value;
    selectedWaypoint.value = null;
    void props.store.removeEdgeCustomWaypoint(edgeKey, index);
  }
}

onMounted(() => {
  window.addEventListener('keydown', onCanvasKeyDown);
  if (localViewportEl.value) {
    vpSize.value = {
      w: localViewportEl.value.clientWidth || 1200,
      h: localViewportEl.value.clientHeight || 800,
    };
    resizeObserver = new ResizeObserver(entries => {
      for (const entry of entries) {
        vpSize.value = {
          w: entry.contentRect.width || 1200,
          h: entry.contentRect.height || 800,
        };
      }
    });
    resizeObserver.observe(localViewportEl.value);
  }
});

  onBeforeUnmount(() => {
  resizeObserver?.disconnect();
  if (dragRafId !== null) cancelAnimationFrame(dragRafId);
  window.removeEventListener('keydown', onCanvasKeyDown);
  window.removeEventListener('mousemove', onGlobalMouseMove);
  window.removeEventListener('mouseup', onGlobalMouseUp);
});

const scene = computed(() => props.store.sceneGraph.value);
const activeDoc = computed(() => props.store.activeDocument.value);
const selectedPersonId = computed(() => props.store.selectedPersonId.value);
const selectedGroupKey = computed(() => props.store.selectedGroupKey.value);
const selectedEdgeKey = computed(() => props.store.selectedEdgeKey.value);
const selectedZoneId = computed(() => props.store.selectedZoneId.value);
const selectedSubtreeAnchorId = computed(() => props.store.selectedSubtreeAnchorId.value);
const showLevelGrid = computed(() => props.store.showLevelGrid.value);
const showTargetZones = computed(() => props.store.showTargetZones.value);
const activeZoneTool = computed(() => props.store.activeZoneTool.value);
const isSplitToolActive = computed(() => props.store.isSplitToolActive.value);
const dragPreview = computed(() => props.store.dragPreview.value);
const isLoading = computed(() => props.store.isLoading.value);

const levelBandExtent = computed(() => {
  const b = scene.value?.bounds;
  if (!b) return { left: -1200, width: 2400 };
  const pad = 600;
  return {
    left: b.minX - pad,
    width: Math.max(2400, b.width + pad * 2),
  };
});

// Viewport-Culling für flüssige Darstellung bei > 2.000 Personen
const visibleWorldRect = computed(() => {
  const pad = 320;
  const minX = -props.pan.x / props.zoom - pad;
  const minY = -props.pan.y / props.zoom - pad;
  const maxX = (vpSize.value.w - props.pan.x) / props.zoom + pad;
  const maxY = (vpSize.value.h - props.pan.y) / props.zoom + pad;
  return { minX, minY, maxX, maxY };
});

const visibleCards = computed<ScenePersonCard[]>(() => {
  const sg = scene.value;
  if (!sg) return [];
  if (sg.cards.length <= 160) return sg.cards;
  const vr = visibleWorldRect.value;
  const selId = selectedPersonId.value;
  const selSubDocId = selectedSubtreeFrame.value?.subDocumentId;
  return sg.cards.filter(
    c =>
      c.personId === selId ||
      (selSubDocId && c.ownerDocumentId === selSubDocId) ||
      (c.worldAabb.maxX >= vr.minX &&
        c.worldAabb.minX <= vr.maxX &&
        c.worldAabb.maxY >= vr.minY &&
        c.worldAabb.minY <= vr.maxY)
  );
});

// Aktuell ausgewählte Karte & zugehörige Gruppe für die Floating Toolbar
const selectedCard = computed<ScenePersonCard | null>(() => {
  const sg = scene.value;
  const pid = selectedPersonId.value;
  if (!sg || !pid) return null;
  if (selectedGroupKey.value) {
    const byGroup = sg.cards.find(
      c => c.personId === pid && c.groupKey === selectedGroupKey.value
    );
    if (byGroup) return byGroup;
  }
  const activeId = activeDoc.value?.id;
  if (activeId) {
    const inActive = sg.cards.find(c => c.personId === pid && c.ownerDocumentId === activeId);
    if (inActive) return inActive;
  }
  return sg.cards.find(c => c.personId === pid) || null;
});

const selectedLevelBand = computed(() => {
  const card = selectedCard.value;
  if (!card || !scene.value) return null;
  return scene.value.levels.find(l => l.level === card.level) || null;
});

const selectedGroup = computed<SceneSiblingGroup | null>(() => {
  const sg = scene.value;
  if (!sg) return null;
  if (selectedGroupKey.value) {
    const byKey = sg.groups.find(g => g.groupKey === selectedGroupKey.value);
    if (byKey) return byKey;
  }
  if (selectedCard.value) {
    return sg.groups.find(g => g.groupKey === selectedCard.value!.groupKey) || null;
  }
  return null;
});

const selectedSubtreeFrame = computed<SceneSubtreeFrame | null>(() => {
  const sg = scene.value;
  const aid = selectedSubtreeAnchorId.value;
  if (!sg || !aid) return null;
  return sg.subtreeFrames.find(f => f.anchorPersonId === aid) || null;
});

const selectedTargetZone = computed<DesignTargetZone | null>(() => {
  const doc = activeDoc.value;
  const zid = selectedZoneId.value;
  if (!doc || !zid) return null;
  return doc.targetZones.find(z => z.id === zid) || null;
});

const selectedEdgeBar = computed(() => {
  const ek = selectedEdgeKey.value;
  if (!ek || !scene.value) return null;
  const edge = scene.value.edges.find(e => e.edgeKey === ek);
  if (!edge) return null;
  const pts = edge.polylinePoints;
  let anchorX = (edge.trunkX1 + edge.trunkX2) * 0.5;
  let anchorY = edge.trunkY - 18;
  if (pts && pts.length >= 2) {
    const mid = pts[Math.floor(pts.length / 2)];
    anchorX = mid[0];
    anchorY = mid[1] - 18;
  }
  return { edge, left: anchorX, top: anchorY };
});

const selectedMountRule = computed(() => {
  const doc = activeDoc.value;
  const card = selectedCard.value;
  if (!doc || !card) return null;
  return doc.subtreeMounts[card.personId] || null;
});

const isLockedSubtreeSelection = computed<boolean>(() => {
  const doc = activeDoc.value;
  const card = selectedCard.value;
  if (!doc || !card) return false;
  return card.ownerDocumentId !== doc.id;
});

const selectedPersonRule = computed(() => {
  const doc = activeDoc.value;
  const card = selectedCard.value;
  if (!doc || !card || card.ownerDocumentId !== doc.id) return null;
  return doc.personRules[card.personId] || null;
});

const availableExistingSubtrees = computed(() => {
  const doc = activeDoc.value;
  const card = selectedCard.value;
  return props.savedSubtreeList.filter(
    s => s.id !== doc?.id && (!card || s.root_person_id === card.personId)
  );
});

const canShiftClusterLevelDown = computed<boolean>(() => {
  const sg = scene.value;
  const doc = activeDoc.value;
  const grp = selectedGroup.value;
  if (!sg || !doc || !grp || grp.ownerDocumentId !== doc.id) return false;
  const clusterKey = grp.dockClusterKey || grp.groupKey;
  const clusterGroups = sg.groups.filter(
    g => g.ownerDocumentId === doc.id && (g.dockClusterKey || g.groupKey) === clusterKey
  );
  const groupsToCheck = clusterGroups.length > 0 ? clusterGroups : [grp];
  let hasAnyMember = false;
  for (const cg of groupsToCheck) {
    for (const mid of cg.memberIds) {
      hasAnyMember = true;
      if ((doc.personRules[mid]?.levelOffset || 0) <= 0) {
        return false;
      }
    }
  }
  return hasAnyMember;
});

const canDockLeftNeighbor = computed<boolean>(() => {
  const sg = scene.value;
  const doc = activeDoc.value;
  const grp = selectedGroup.value;
  if (!sg || !doc || !grp || grp.ownerDocumentId !== doc.id) return false;
  const myCluster = grp.dockClusterKey || grp.groupKey;
  const myGroups = sg.groups.filter(
    g => g.ownerDocumentId === doc.id && g.level === grp.level && (g.dockClusterKey || g.groupKey) === myCluster
  );
  if (myGroups.length === 0) return false;
  const myMinX = Math.min(...myGroups.map(g => g.x));
  return sg.groups.some(
    g =>
      g.ownerDocumentId === doc.id &&
      g.level === grp.level &&
      (g.dockClusterKey || g.groupKey) !== myCluster &&
      g.x + g.width <= myMinX + grp.width / 2
  );
});

const canDockRightNeighbor = computed<boolean>(() => {
  const sg = scene.value;
  const doc = activeDoc.value;
  const grp = selectedGroup.value;
  if (!sg || !doc || !grp || grp.ownerDocumentId !== doc.id) return false;
  const myCluster = grp.dockClusterKey || grp.groupKey;
  const myGroups = sg.groups.filter(
    g => g.ownerDocumentId === doc.id && g.level === grp.level && (g.dockClusterKey || g.groupKey) === myCluster
  );
  if (myGroups.length === 0) return false;
  const myMaxRight = Math.max(...myGroups.map(g => g.x + g.width));
  return sg.groups.some(
    g =>
      g.ownerDocumentId === doc.id &&
      g.level === grp.level &&
      (g.dockClusterKey || g.groupKey) !== myCluster &&
      g.x >= myMaxRight - grp.width / 2
  );
});

const selectedMemberIndex = computed<number>(() => {
  const card = selectedCard.value;
  const grp = selectedGroup.value;
  if (!card || !grp) return -1;
  return grp.memberIds.indexOf(card.personId);
});

const canMergeSplitSiblings = computed<boolean>(() => {
  const sg = scene.value;
  const doc = activeDoc.value;
  const grp = selectedGroup.value;
  if (!sg || !doc || !grp || isLockedSubtreeSelection.value || grp.ownerDocumentId !== doc.id) {
    return false;
  }
  const siblingParts = sg.groups.filter(
    g =>
      g.ownerDocumentId === doc.id &&
      g.anchorParentId === grp.anchorParentId &&
      (g.marriageIndex ?? null) === (grp.marriageIndex ?? null)
  );
  return siblingParts.some(part =>
    part.memberIds.some(mid => Boolean(doc.personRules[mid]?.customGroupKey))
  );
});

interface CanvasSplitSeam {
  id: string;
  kind: 'sibling_group' | 'dock_seam';
  groupKey: string;
  splitAfterIndex?: number;
  rightGroupKey?: string;
  x: number;
  y: number;
  height: number;
  label: string;
}

const visibleSplitSeams = computed<CanvasSplitSeam[]>(() => {
  const sg = scene.value;
  const doc = activeDoc.value;
  if (!sg || !doc) return [];

  let targetGroups: SceneSiblingGroup[] = [];
  if (isSplitToolActive.value) {
    targetGroups = sg.groups.filter(g => g.ownerDocumentId === doc.id);
  } else if (!isLockedSubtreeSelection.value && selectedGroup.value && selectedGroup.value.ownerDocumentId === doc.id) {
    const selClusterKey = selectedGroup.value.dockClusterKey || selectedGroup.value.groupKey;
    targetGroups = sg.groups.filter(
      g => g.ownerDocumentId === doc.id && (g.dockClusterKey || g.groupKey) === selClusterKey
    );
  } else {
    return [];
  }

  const cardById = new Map<string, ScenePersonCard>();
  for (const c of sg.cards) cardById.set(c.personId, c);
  const groupByKey = new Map<string, SceneSiblingGroup>();
  for (const g of sg.groups) groupByKey.set(g.groupKey, g);

  const seams: CanvasSplitSeam[] = [];

  for (const grp of targetGroups) {
    // A) Trennstellen innerhalb mehrteiliger Geschwistergruppen
    if (grp.memberIds.length > 1) {
      for (let i = 0; i < grp.memberIds.length - 1; i++) {
        const leftCard = cardById.get(grp.memberIds[i]);
        const rightCard = cardById.get(grp.memberIds[i + 1]);
        if (!leftCard || !rightCard) continue;

        const sameRow = leftCard.rowIndex === rightCard.rowIndex && Math.abs(leftCard.y - rightCard.y) < 10;
        const x = sameRow
          ? (leftCard.x + leftCard.width + rightCard.x) / 2
          : leftCard.x + leftCard.width + 6;
        const y = sameRow ? Math.min(leftCard.y, rightCard.y) - 6 : leftCard.y - 4;
        const height = sameRow
          ? Math.max(leftCard.height, rightCard.height) + 12
          : leftCard.height + 8;

        seams.push({
          id: `seam_sib_${grp.groupKey}_${i}`,
          kind: 'sibling_group',
          groupKey: grp.groupKey,
          splitAfterIndex: i,
          x,
          y,
          height,
          label: `Gruppe hier trennen: ${leftCard.givenName} | ${rightCard.givenName}`,
        });
      }
    }

    // B) Trennstellen zwischen angedockten Gruppen
    const dockTargetKey = doc.groupRules[grp.groupKey]?.dockTargetGroupKey ?? grp.dockTargetGroupKey ?? null;
    if (dockTargetKey) {
      const leftGrp = groupByKey.get(dockTargetKey);
      if (leftGrp && leftGrp.ownerDocumentId === doc.id) {
        const x = (leftGrp.x + leftGrp.width + grp.x) / 2;
        const y = Math.min(leftGrp.y, grp.y) - 8;
        const height = Math.max(leftGrp.height, grp.height) + 16;
        seams.push({
          id: `seam_dock_${dockTargetKey}_${grp.groupKey}`,
          kind: 'dock_seam',
          groupKey: grp.groupKey,
          rightGroupKey: grp.groupKey,
          x,
          y,
          height,
          label: 'Angedockte Gruppen an dieser Stelle trennen',
        });
      }
    }
  }

  return seams;
});

function onSplitSeamClick(seam: CanvasSplitSeam) {
  if (seam.kind === 'sibling_group' && seam.splitAfterIndex !== undefined) {
    props.store.splitSiblingGroupAtIndex(seam.groupKey, seam.splitAfterIndex);
  } else if (seam.kind === 'dock_seam' && seam.rightGroupKey) {
    props.store.splitDockedClusterAtGroup(seam.rightGroupKey);
  }
}

const floatingControlsPos = computed(() => {
  const card = selectedCard.value;
  if (!card) return null;
  const cx = (card.worldAabb.minX + card.worldAabb.maxX) / 2;
  const topY = card.ownerDocumentId === activeDoc.value?.id
    ? Math.min(card.worldAabb.minY - 10, (selectedGroup.value?.y ?? card.worldAabb.minY) - 10)
    : card.worldAabb.minY - 10;
  return {
    left: cx,
    top: topY,
  };
});

// ============================================================================
// Zielzonen SVG-Overlay, Handles & Interaktives Zeichnen
// ============================================================================

const ZONE_SVG_MARGIN = 2400;
const zoneSvgLeft = computed(() => Math.floor((scene.value?.bounds.minX ?? 0) - ZONE_SVG_MARGIN));
const zoneSvgTop = computed(() => Math.floor((scene.value?.bounds.minY ?? 0) - ZONE_SVG_MARGIN));
const zoneSvgWidth = computed(() =>
  Math.max(6000, Math.ceil((scene.value?.bounds.width ?? 0) + ZONE_SVG_MARGIN * 2))
);
const zoneSvgHeight = computed(() =>
  Math.max(6000, Math.ceil((scene.value?.bounds.height ?? 0) + ZONE_SVG_MARGIN * 2))
);

const polyDraftPointsWorld = ref<[number, number][]>([]);
const polyCursorWorld = ref<[number, number] | null>(null);
const shapeDraftPreview = ref<{
  tool: 'draw_circle' | 'draw_fan';
  svgPath?: string;
} | null>(null);

function clientToWorld(clientX: number, clientY: number): [number, number] {
  const rect = localViewportEl.value?.getBoundingClientRect();
  const vx = clientX - (rect?.left ?? 0);
  const vy = clientY - (rect?.top ?? 0);
  const z = props.zoom || 1;
  return [(vx - props.pan.x) / z, (vy - props.pan.y) / z];
}

function zonePaletteColor(idx: number): string {
  return ZONE_PALETTE[idx % ZONE_PALETTE.length];
}

const polyDraftSvgPath = computed(() => {
  const pts = polyDraftPointsWorld.value;
  if (pts.length === 0) return '';
  const all = polyCursorWorld.value ? [...pts, polyCursorWorld.value] : pts;
  return `M ${all.map(([x, y]) => `${x.toFixed(1)} ${y.toFixed(1)}`).join(' L ')}`;
});

const selectedZoneHandles = computed(() => {
  const zone = selectedTargetZone.value;
  const refRect = scene.value?.zoneReferenceRect;
  if (!zone || !refRect || activeZoneTool.value !== 'none') return null;

  const baseDim = Math.min(refRect.width, refRect.height);
  if (zone.shape.kind === 'polygon') {
    const vertices = zone.shape.points.map(([u, v], idx) => ({
      idx,
      pos: normToWorld(refRect, u, v),
    }));
    const midpoints =
      vertices.length >= 2
        ? vertices.map((v, i) => {
            const next = vertices[(i + 1) % vertices.length];
            return {
              insertAfterIdx: i,
              pos: [(v.pos[0] + next.pos[0]) / 2, (v.pos[1] + next.pos[1]) / 2] as [number, number],
            };
          })
        : [];
    return {
      kind: 'polygon' as const,
      zoneId: zone.id,
      vertices,
      midpoints,
    };
  }

  if (zone.shape.kind === 'circle_sector') {
    const s = zone.shape;
    const center = normToWorld(refRect, s.cx, s.cy);
    const isFullCircle = Math.abs(s.endAngleDeg - s.startAngleDeg) >= 359.5;
    const midDeg = isFullCircle ? 0 : (s.startAngleDeg + s.endAngleDeg) / 2;
    const midRad = (midDeg * Math.PI) / 180;
    const rOutPx = s.outerRadius * baseDim;
    const rInPx = s.innerRadius * baseDim;
    const outerPt: [number, number] = [
      center[0] + rOutPx * Math.cos(midRad),
      center[1] + rOutPx * Math.sin(midRad),
    ];
    const innerPt: [number, number] | null =
      !isFullCircle || s.innerRadius > 0.005
        ? [center[0] + rInPx * Math.cos(midRad), center[1] + rInPx * Math.sin(midRad)]
        : null;
    const startRad = (s.startAngleDeg * Math.PI) / 180;
    const endRad = (s.endAngleDeg * Math.PI) / 180;
    const startPt: [number, number] | null = !isFullCircle
      ? [center[0] + rOutPx * Math.cos(startRad), center[1] + rOutPx * Math.sin(startRad)]
      : null;
    const endPt: [number, number] | null = !isFullCircle
      ? [center[0] + rOutPx * Math.cos(endRad), center[1] + rOutPx * Math.sin(endRad)]
      : null;

    return {
      kind: 'circle_sector' as const,
      zoneId: zone.id,
      center,
      outerPt,
      innerPt,
      startPt,
      endPt,
    };
  }

  return {
    kind: 'svg_path' as const,
    zoneId: zone.id,
  };
});

// ============================================================================
// Subbaum-Container OBB Transform Gizmo
// ============================================================================

const selectedSubtreeGizmo = computed(() => {
  const frame = selectedSubtreeFrame.value;
  if (!frame) return null;
  const corners = frame.obbCornersWorld;
  const polygonPoints = corners.map(([x, y]) => `${x.toFixed(1)},${y.toFixed(1)}`).join(' ');
  const pivotWorld = applyAffineToPoint(frame.worldMatrix, frame.pivotX, frame.pivotY);
  const ovr = activeDoc.value?.subtreeMounts[frame.anchorPersonId]?.layoutOverride;

  return {
    frame,
    corners,
    polygonPoints,
    pivotWorld,
    barLeft: (frame.worldAabb.minX + frame.worldAabb.maxX) / 2,
    barTop: frame.worldAabb.minY - 12,
    offsetX: Math.round(ovr?.offsetX ?? 0),
    offsetY: Math.round(ovr?.offsetY ?? 0),
    scale: Number((ovr?.scale ?? 1).toFixed(2)),
    targetZoneId: frame.targetZoneId ?? '',
  };
});

// ============================================================================
// 60fps Drag-Handling (Cluster horizontal mit Magnet-Andocken, Hintergrund & Wegpunkte)
// ============================================================================

const DOCK_SNAP_THRESHOLD_PX = 26;

type ActiveDragState =
  | {
      kind: 'group';
      groupKey: string;
      personId?: string;
      anchorParentId: string | null;
      startClientX: number;
      startClientY: number;
      latestClientX: number;
      latestClientY: number;
      startRelX: number;
      startOffsetY: number;
      isDetached2D: boolean;
      undoPushed: boolean;
      moved: boolean;
    }
  | {
      kind: 'card';
      personId: string;
      startClientX: number;
      startClientY: number;
      latestClientX: number;
      latestClientY: number;
      startOffsetX: number;
      startOffsetY: number;
      undoPushed: boolean;
      moved: boolean;
    }
  | {
      kind: 'bg';
      startClientX: number;
      startClientY: number;
      latestClientX: number;
      latestClientY: number;
      startBgX: number;
      startBgY: number;
      undoPushed: boolean;
      moved: boolean;
    }
  | {
      kind: 'edge';
      edge: SceneConnectorEdge;
      segment: DraggableEdgeSegment;
      startClientX: number;
      startClientY: number;
      altPressed: boolean;
    }
  | {
      kind: 'edge_custom_wp';
      edgeKey: string;
      parentPersonId: string;
      waypointIndex: number;
      startClientX: number;
      startClientY: number;
      latestClientX: number;
      latestClientY: number;
      undoPushed: boolean;
      moved: boolean;
    }
  | {
      kind: 'level_gap';
      lowerLevel: number;
      startClientY: number;
      latestClientY: number;
      startDeltaY: number;
      undoPushed: boolean;
      moved: boolean;
    }
  | {
      kind: 'subtree_move';
      anchorPersonId: string;
      frame: SceneSubtreeFrame;
      startClientX: number;
      startClientY: number;
      latestClientX: number;
      latestClientY: number;
      startOffsetX: number;
      startOffsetY: number;
      undoPushed: boolean;
      moved: boolean;
    }
  | {
      kind: 'subtree_scale';
      anchorPersonId: string;
      pivotWorld: [number, number];
      startDist: number;
      startScale: number;
      latestClientX: number;
      latestClientY: number;
      undoPushed: boolean;
      moved: boolean;
    }
  | {
      kind: 'zone_handle';
      zoneId: string;
      handleType:
        | 'poly_vertex'
        | 'circle_center'
        | 'circle_outer'
        | 'circle_inner'
        | 'circle_start_angle'
        | 'circle_end_angle';
      index: number;
      latestClientX: number;
      latestClientY: number;
      undoPushed: boolean;
      moved: boolean;
    }
  | {
      kind: 'zone_create';
      tool: 'draw_circle' | 'draw_fan';
      startWorld: [number, number];
      currentWorld: [number, number];
    }
  | null;

let activeDrag: ActiveDragState = null;
let dragRafId: number | null = null;
const activeDragKey = ref<string>('');
const snapTarget = ref<{
  sourceGroupKey: string;
  targetGroupKey: string;
  side: 'left' | 'right';
  clusterKey: string;
} | null>(null);

function isCardInActiveDrag(card: ScenePersonCard): boolean {
  if (!activeDragKey.value) return false;
  const grp = scene.value?.groups.find(g => g.groupKey === card.groupKey);
  const clusterKey = grp?.dockClusterKey || card.groupKey;
  return clusterKey === activeDragKey.value || card.groupKey === activeDragKey.value;
}

function updateSnapTarget(draggedGroupKey: string) {
  const sg = scene.value;
  const doc = activeDoc.value;
  if (!sg || !doc) {
    snapTarget.value = null;
    return;
  }
  const draggedGrp = sg.groups.find(g => g.groupKey === draggedGroupKey);
  if (!draggedGrp || draggedGrp.ownerDocumentId !== doc.id) {
    snapTarget.value = null;
    return;
  }

  const dragClusterKey = draggedGrp.dockClusterKey || draggedGrp.groupKey;
  const sameLevel = sg.groups.filter(
    g => g.ownerDocumentId === doc.id && g.level === draggedGrp.level
  );
  const dragCluster = sameLevel.filter(
    g => (g.dockClusterKey || g.groupKey) === dragClusterKey
  );
  if (dragCluster.length === 0) {
    snapTarget.value = null;
    return;
  }

  const dragMinX = Math.min(...dragCluster.map(g => g.x));
  const dragMaxRight = Math.max(...dragCluster.map(g => g.x + g.width));

  const otherClusters = new Map<string, SceneSiblingGroup[]>();
  for (const g of sameLevel) {
    const ck = g.dockClusterKey || g.groupKey;
    if (ck === dragClusterKey) continue;
    if (!otherClusters.has(ck)) otherClusters.set(ck, []);
    otherClusters.get(ck)!.push(g);
  }

  let best: {
    dist: number;
    targetGroupKey: string;
    side: 'left' | 'right';
    clusterKey: string;
  } | null = null;

  for (const [ck, grpList] of otherClusters.entries()) {
    const sorted = [...grpList].sort((a, b) => a.x - b.x);
    const leftMost = sorted[0];
    const rightMost = sorted[sorted.length - 1];
    const neighborMinX = leftMost.x;
    const neighborMaxRight = Math.max(...sorted.map(g => g.x + g.width));

    const distLeft = Math.abs(dragMinX - (neighborMaxRight + DOCKED_GROUP_GAP_X));
    if (distLeft <= DOCK_SNAP_THRESHOLD_PX && (!best || distLeft < best.dist)) {
      best = { dist: distLeft, targetGroupKey: rightMost.groupKey, side: 'left', clusterKey: ck };
    }

    const distRight = Math.abs(dragMaxRight + DOCKED_GROUP_GAP_X - neighborMinX);
    if (distRight <= DOCK_SNAP_THRESHOLD_PX && (!best || distRight < best.dist)) {
      best = { dist: distRight, targetGroupKey: leftMost.groupKey, side: 'right', clusterKey: ck };
    }
  }

  snapTarget.value = best
    ? {
        sourceGroupKey: draggedGroupKey,
        targetGroupKey: best.targetGroupKey,
        side: best.side,
        clusterKey: best.clusterKey,
      }
    : null;
}

function onCardMouseDown(card: ScenePersonCard, e: MouseEvent) {
  if (e.button !== 0 || activeZoneTool.value !== 'none') return;
  const doc = activeDoc.value;
  if (!doc) return;
  const isEmbeddedSubtreeCard = card.ownerDocumentId !== doc.id;
  if (isEmbeddedSubtreeCard) {
    if (e.altKey) {
      // Alt+Ziehen ermöglicht direktes Feintuning dieser einzelnen Subbaum-Kachel
      const curOff = props.store.getCardManualOffset(card.personId);
      activeDrag = {
        kind: 'card',
        personId: card.personId,
        startClientX: e.clientX,
        startClientY: e.clientY,
        latestClientX: e.clientX,
        latestClientY: e.clientY,
        startOffsetX: curOff.x,
        startOffsetY: curOff.y,
        undoPushed: false,
        moved: false,
      };
      window.addEventListener('mousemove', onGlobalMouseMove);
      window.addEventListener('mouseup', onGlobalMouseUp);
      return;
    }
    const frame = scene.value?.subtreeFrames.find(f => f.subDocumentId === card.ownerDocumentId);
    if (frame) {
      onSubtreeMouseDown(frame, e);
    }
    return;
  }

  const grp = scene.value?.groups.find(g => g.groupKey === card.groupKey);
  if (grp && grp.ownerDocumentId !== doc.id) {
    return;
  }
  if (e.altKey) {
    const curOff = props.store.getCardManualOffset(card.personId);
    activeDrag = {
      kind: 'card',
      personId: card.personId,
      startClientX: e.clientX,
      startClientY: e.clientY,
      latestClientX: e.clientX,
      latestClientY: e.clientY,
      startOffsetX: curOff.x,
      startOffsetY: curOff.y,
      undoPushed: false,
      moved: false,
    };
  } else {
    const grpRule = doc.groupRules[card.groupKey];
    const isDetached2D = Boolean(grpRule?.detachFromLevelBand && grpRule?.autoTransform);
    activeDrag = {
      kind: 'group',
      groupKey: card.groupKey,
      personId: card.personId,
      anchorParentId: grp?.anchorParentId ?? null,
      startClientX: e.clientX,
      startClientY: e.clientY,
      latestClientX: e.clientX,
      latestClientY: e.clientY,
      startRelX: props.store.getGroupRelativeX(card.groupKey),
      startOffsetY: props.store.getGroupOffsetY(card.groupKey),
      isDetached2D,
      undoPushed: false,
      moved: false,
    };
  }
  window.addEventListener('mousemove', onGlobalMouseMove);
  window.addEventListener('mouseup', onGlobalMouseUp);
}

function onGroupMouseDown(groupKey: string, anchorParentId: string | null, e: MouseEvent) {
  if (e.button !== 0) return;
  const doc = activeDoc.value;
  const grp = scene.value?.groups.find(g => g.groupKey === groupKey);
  if (!doc || !grp || grp.ownerDocumentId !== doc.id) {
    return;
  }
  const grpRule = doc.groupRules[groupKey];
  const isDetached2D = Boolean(grpRule?.detachFromLevelBand && grpRule?.autoTransform);
  activeDrag = {
    kind: 'group',
    groupKey,
    anchorParentId,
    startClientX: e.clientX,
    startClientY: e.clientY,
    latestClientX: e.clientX,
    latestClientY: e.clientY,
    startRelX: props.store.getGroupRelativeX(groupKey),
    startOffsetY: props.store.getGroupOffsetY(groupKey),
    isDetached2D,
    undoPushed: false,
    moved: false,
  };
  window.addEventListener('mousemove', onGlobalMouseMove);
  window.addEventListener('mouseup', onGlobalMouseUp);
}

function onBackgroundMouseDown(bg: SceneBackgroundLayer, e: MouseEvent) {
  if (e.button !== 0) return;
  if (!activeDoc.value || bg.ownerDocumentId !== activeDoc.value.id || activeDoc.value.bgConfig?.locked !== false) {
    return;
  }
  e.stopPropagation();
  e.preventDefault();
  const cfg = activeDoc.value.bgConfig;
  activeDrag = {
    kind: 'bg',
    startClientX: e.clientX,
    startClientY: e.clientY,
    latestClientX: e.clientX,
    latestClientY: e.clientY,
    startBgX: cfg.x || 0,
    startBgY: cfg.y || 0,
    undoPushed: false,
    moved: false,
  };
  window.addEventListener('mousemove', onGlobalMouseMove);
  window.addEventListener('mouseup', onGlobalMouseUp);
}

function onSegmentDragStart(
  edge: SceneConnectorEdge,
  segment: DraggableEdgeSegment,
  e: MouseEvent
) {
  if (e.button !== 0) return;
  props.store.selectedEdgeKey.value = edge.edgeKey;
  activeDrag = {
    kind: 'edge',
    edge,
    segment,
    startClientX: e.clientX,
    startClientY: e.clientY,
    altPressed: e.altKey,
  };
  window.addEventListener('mousemove', onGlobalMouseMove);
  window.addEventListener('mouseup', onGlobalMouseUp);
}

function onCustomWaypointDragStart(edge: SceneConnectorEdge, wpIndex: number, e: MouseEvent) {
  if (e.button !== 0) return;
  props.store.selectedEdgeKey.value = edge.edgeKey;
  selectedWaypoint.value = { edgeKey: edge.edgeKey, index: wpIndex };
  activeDrag = {
    kind: 'edge_custom_wp',
    edgeKey: edge.edgeKey,
    parentPersonId: edge.parentPersonId,
    waypointIndex: wpIndex,
    startClientX: e.clientX,
    startClientY: e.clientY,
    latestClientX: e.clientX,
    latestClientY: e.clientY,
    undoPushed: false,
    moved: false,
  };
  window.addEventListener('mousemove', onGlobalMouseMove);
  window.addEventListener('mouseup', onGlobalMouseUp);
}

function onCustomWaypointInsertStart(
  edge: SceneConnectorEdge,
  insertIndex: number,
  worldPt: [number, number],
  e: MouseEvent
) {
  if (e.button !== 0) return;
  props.store.selectedEdgeKey.value = edge.edgeKey;
  props.store.beginInteractiveDrag();
  const next = [...(edge.customWaypoints || [])];
  const safeIdx = Math.max(0, Math.min(next.length, insertIndex));
  next.splice(safeIdx, 0, clampWaypointToEdgeCorridor(edge, worldPt));
  props.store.setEdgeCustomWaypointsLive(edge.edgeKey, edge.parentPersonId, next);
  selectedWaypoint.value = { edgeKey: edge.edgeKey, index: safeIdx };
  activeDrag = {
    kind: 'edge_custom_wp',
    edgeKey: edge.edgeKey,
    parentPersonId: edge.parentPersonId,
    waypointIndex: safeIdx,
    startClientX: e.clientX,
    startClientY: e.clientY,
    latestClientX: e.clientX,
    latestClientY: e.clientY,
    undoPushed: true,
    moved: true,
  };
  window.addEventListener('mousemove', onGlobalMouseMove);
  window.addEventListener('mouseup', onGlobalMouseUp);
}

function onCustomWaypointSelect(edge: SceneConnectorEdge, wpIndex: number) {
  props.store.selectedEdgeKey.value = edge.edgeKey;
  selectedWaypoint.value = { edgeKey: edge.edgeKey, index: wpIndex };
}

function onCustomWaypointRemove(edge: SceneConnectorEdge, wpIndex: number) {
  if (selectedWaypoint.value?.edgeKey === edge.edgeKey) {
    selectedWaypoint.value = null;
  }
  void props.store.removeEdgeCustomWaypoint(edge.edgeKey, wpIndex);
}

function isBgMovable(bg: SceneBackgroundLayer): boolean {
  return Boolean(
    activeDoc.value &&
      bg.ownerDocumentId === activeDoc.value.id &&
      activeDoc.value.bgConfig?.locked === false
  );
}

function selectZone(zoneId: string) {
  props.store.selectedZoneId.value = zoneId;
  props.store.selectedSubtreeAnchorId.value = '';
  props.store.selectedGroupKey.value = '';
  props.store.selectedEdgeKey.value = '';
}

function selectSubtree(frame: SceneSubtreeFrame) {
  props.store.selectedSubtreeAnchorId.value = frame.anchorPersonId;
  props.store.selectedZoneId.value = '';
  props.store.selectedEdgeKey.value = '';
}

function selectSubtreeContainerForCard(card: ScenePersonCard) {
  const frame = scene.value?.subtreeFrames.find(f => f.subDocumentId === card.ownerDocumentId);
  if (frame) {
    selectSubtree(frame);
  }
}

function onSubtreeMouseDown(frame: SceneSubtreeFrame, e: MouseEvent) {
  if (e.button !== 0 || activeZoneTool.value !== 'none') return;
  selectSubtree(frame);
  const ovr =
    activeDoc.value?.subtreeMounts[frame.anchorPersonId]?.layoutOverride ||
    createDefaultLayoutOverride();
  activeDrag = {
    kind: 'subtree_move',
    anchorPersonId: frame.anchorPersonId,
    frame,
    startClientX: e.clientX,
    startClientY: e.clientY,
    latestClientX: e.clientX,
    latestClientY: e.clientY,
    startOffsetX: ovr.offsetX || 0,
    startOffsetY: ovr.offsetY || 0,
    undoPushed: false,
    moved: false,
  };
  window.addEventListener('mousemove', onGlobalMouseMove);
  window.addEventListener('mouseup', onGlobalMouseUp);
}

function startSubtreeScale(frame: SceneSubtreeFrame, e: MouseEvent) {
  if (e.button !== 0) return;
  const pivotWorld = applyAffineToPoint(frame.worldMatrix, frame.pivotX, frame.pivotY);
  const [mx, my] = clientToWorld(e.clientX, e.clientY);
  const ovr =
    activeDoc.value?.subtreeMounts[frame.anchorPersonId]?.layoutOverride ||
    createDefaultLayoutOverride();
  activeDrag = {
    kind: 'subtree_scale',
    anchorPersonId: frame.anchorPersonId,
    pivotWorld,
    startDist: Math.max(12, Math.hypot(mx - pivotWorld[0], my - pivotWorld[1])),
    startScale: ovr.scale || 1,
    latestClientX: e.clientX,
    latestClientY: e.clientY,
    undoPushed: false,
    moved: false,
  };
  window.addEventListener('mousemove', onGlobalMouseMove);
  window.addEventListener('mouseup', onGlobalMouseUp);
}

function startZoneHandleDrag(
  zoneId: string,
  handleType:
    | 'poly_vertex'
    | 'circle_center'
    | 'circle_outer'
    | 'circle_inner'
    | 'circle_start_angle'
    | 'circle_end_angle',
  index: number,
  e: MouseEvent
) {
  if (e.button !== 0) return;
  if (handleType === 'poly_vertex' && e.altKey) {
    const zone = activeDoc.value?.targetZones.find(z => z.id === zoneId);
    if (zone && zone.shape.kind === 'polygon' && zone.shape.points.length > 3) {
      props.store.upsertTargetZone({
        ...zone,
        shape: {
          kind: 'polygon',
          points: zone.shape.points.filter((_, idx) => idx !== index),
        },
      });
    }
    return;
  }
  activeDrag = {
    kind: 'zone_handle',
    zoneId,
    handleType,
    index,
    latestClientX: e.clientX,
    latestClientY: e.clientY,
    undoPushed: false,
    moved: false,
  };
  window.addEventListener('mousemove', onGlobalMouseMove);
  window.addEventListener('mouseup', onGlobalMouseUp);
}

function onPolygonMidpointDown(zoneId: string, insertAfterIdx: number, e: MouseEvent) {
  if (e.button !== 0) return;
  const refRect = scene.value?.zoneReferenceRect;
  const zone = activeDoc.value?.targetZones.find(z => z.id === zoneId);
  if (!refRect || !zone || zone.shape.kind !== 'polygon') return;
  const [wx, wy] = clientToWorld(e.clientX, e.clientY);
  const normPt = worldToNorm(refRect, wx, wy);
  const newIdx = insertAfterIdx + 1;
  props.store.beginInteractiveDrag();
  props.store.updateTargetZoneLive(zoneId, z => {
    if (z.shape.kind !== 'polygon') return;
    z.shape.points.splice(newIdx, 0, normPt);
  });
  activeDrag = {
    kind: 'zone_handle',
    zoneId,
    handleType: 'poly_vertex',
    index: newIdx,
    latestClientX: e.clientX,
    latestClientY: e.clientY,
    undoPushed: true,
    moved: true,
  };
  window.addEventListener('mousemove', onGlobalMouseMove);
  window.addEventListener('mouseup', onGlobalMouseUp);
}

function cancelZoneDrawing() {
  polyDraftPointsWorld.value = [];
  polyCursorWorld.value = null;
  shapeDraftPreview.value = null;
  props.store.activeZoneTool.value = 'none';
}

async function finishPolygonDrawing() {
  const pts = polyDraftPointsWorld.value;
  const doc = activeDoc.value;
  const refRect = scene.value?.zoneReferenceRect;
  if (!doc || !refRect || pts.length < 3) {
    cancelZoneDrawing();
    return;
  }
  const normPts = pts.map(([wx, wy]) => worldToNorm(refRect, wx, wy));
  const zoneId = `zone_${Date.now()}_${Math.random().toString(36).slice(2, 6)}`;
  const idx = doc.targetZones.length + 1;
  cancelZoneDrawing();
  await props.store.upsertTargetZone({
    id: zoneId,
    name: `Polygon ${idx}`,
    sortOrder: doc.targetZones.length,
    shape: { kind: 'polygon', points: normPts },
    guideAxis: null,
    allowAutoRotation: true,
    targetFillRatio: 0.72,
  });
  props.store.selectedZoneId.value = zoneId;
}

function onZoneOverlayMouseDown(e: MouseEvent) {
  if (e.button !== 0 || activeZoneTool.value === 'none') return;
  const worldPt = clientToWorld(e.clientX, e.clientY);
  if (activeZoneTool.value === 'draw_polygon') {
    const existing = polyDraftPointsWorld.value;
    if (existing.length >= 3) {
      const first = existing[0];
      const distScreen = Math.hypot(worldPt[0] - first[0], worldPt[1] - first[1]) * (props.zoom || 1);
      if (distScreen <= 12) {
        finishPolygonDrawing();
        return;
      }
    }
    polyDraftPointsWorld.value = [...existing, worldPt];
    polyCursorWorld.value = worldPt;
    return;
  }

  activeDrag = {
    kind: 'zone_create',
    tool: activeZoneTool.value,
    startWorld: worldPt,
    currentWorld: worldPt,
  };
  window.addEventListener('mousemove', onGlobalMouseMove);
  window.addEventListener('mouseup', onGlobalMouseUp);
}

function onZoneOverlayMouseMove(e: MouseEvent) {
  if (activeZoneTool.value === 'draw_polygon' && polyDraftPointsWorld.value.length > 0) {
    polyCursorWorld.value = clientToWorld(e.clientX, e.clientY);
  }
}

function onZoneOverlayDblClick() {
  if (activeZoneTool.value === 'draw_polygon' && polyDraftPointsWorld.value.length >= 3) {
    finishPolygonDrawing();
  }
}

function startLevelGapDrag(lowerLevel: number, e: MouseEvent) {
  if (e.button !== 0) return;
  activeDrag = {
    kind: 'level_gap',
    lowerLevel,
    startClientY: e.clientY,
    latestClientY: e.clientY,
    startDeltaY: props.store.getLevelGapDelta(lowerLevel),
    undoPushed: false,
    moved: false,
  };
  window.addEventListener('mousemove', onGlobalMouseMove);
  window.addEventListener('mouseup', onGlobalMouseUp);
}

function flushDragFrame() {
  dragRafId = null;
  if (!activeDrag) return;
  const z = props.zoom || 1;
  if (activeDrag.kind === 'group') {
    if (!activeDrag.undoPushed) {
      props.store.beginInteractiveDrag();
      activeDrag.undoPushed = true;
      if (activeDrag.personId) {
        props.store.selectedPersonId.value = activeDrag.personId;
      }
      props.store.selectedGroupKey.value = activeDrag.groupKey;
    }
    const worldDx = (activeDrag.latestClientX - activeDrag.startClientX) / z;
    if (activeDrag.isDetached2D) {
      const worldDy = (activeDrag.latestClientY - activeDrag.startClientY) / z;
      props.store.setGroup2DOffsetLive(
        activeDrag.groupKey,
        activeDrag.startRelX + worldDx,
        activeDrag.startOffsetY + worldDy,
        activeDrag.anchorParentId,
        activeDrag.personId
      );
    } else {
      props.store.setGroupRelativeXLive(
        activeDrag.groupKey,
        activeDrag.startRelX + worldDx,
        activeDrag.anchorParentId,
        activeDrag.personId
      );
      updateSnapTarget(activeDrag.groupKey);
    }
  } else if (activeDrag.kind === 'card') {
    if (!activeDrag.undoPushed) {
      props.store.beginInteractiveDrag();
      activeDrag.undoPushed = true;
      props.store.selectedPersonId.value = activeDrag.personId;
    }
    const worldDx = (activeDrag.latestClientX - activeDrag.startClientX) / z;
    const worldDy = (activeDrag.latestClientY - activeDrag.startClientY) / z;
    props.store.setCardManualOffset(
      activeDrag.personId,
      activeDrag.startOffsetX + worldDx,
      activeDrag.startOffsetY + worldDy
    );
  } else if (activeDrag.kind === 'bg') {
    if (!activeDrag.undoPushed) {
      props.store.beginInteractiveDrag();
      activeDrag.undoPushed = true;
    }
    const worldDx = (activeDrag.latestClientX - activeDrag.startClientX) / z;
    const worldDy = (activeDrag.latestClientY - activeDrag.startClientY) / z;
    props.store.updateBackgroundConfig(
      {
        x: Math.round(activeDrag.startBgX + worldDx),
        y: Math.round(activeDrag.startBgY + worldDy),
      },
      false
    );
  } else if (activeDrag.kind === 'level_gap') {
    if (!activeDrag.undoPushed) {
      props.store.beginInteractiveDrag();
      activeDrag.undoPushed = true;
    }
    const worldDy = (activeDrag.latestClientY - activeDrag.startClientY) / z;
    props.store.setLevelGapLive(activeDrag.lowerLevel, activeDrag.startDeltaY + worldDy);
  } else if (activeDrag.kind === 'subtree_move') {
    if (!activeDrag.undoPushed) {
      props.store.beginInteractiveDrag();
      activeDrag.undoPushed = true;
    }
    const worldDx = (activeDrag.latestClientX - activeDrag.startClientX) / z;
    const worldDy = (activeDrag.latestClientY - activeDrag.startClientY) / z;
    const [localDx, localDy] = invertAffineDelta(
      activeDrag.frame.parentWorldMatrix,
      worldDx,
      worldDy
    );
    props.store.setSubtreeTransformLive(activeDrag.anchorPersonId, {
      offsetX: activeDrag.startOffsetX + localDx,
      offsetY: activeDrag.startOffsetY + localDy,
      isPinned: true,
    });
  } else if (activeDrag.kind === 'subtree_scale') {
    if (!activeDrag.undoPushed) {
      props.store.beginInteractiveDrag();
      activeDrag.undoPushed = true;
    }
    const [mx, my] = clientToWorld(activeDrag.latestClientX, activeDrag.latestClientY);
    const distNow = Math.hypot(mx - activeDrag.pivotWorld[0], my - activeDrag.pivotWorld[1]);
    const nextScale = Math.max(0.2, Math.min(4, activeDrag.startScale * (distNow / activeDrag.startDist)));
    props.store.setSubtreeTransformLive(activeDrag.anchorPersonId, {
      scale: nextScale,
      isPinned: true,
    });
  } else if (activeDrag.kind === 'zone_handle') {
    const refRect = scene.value?.zoneReferenceRect;
    if (!refRect) return;
    if (!activeDrag.undoPushed) {
      props.store.beginInteractiveDrag();
      activeDrag.undoPushed = true;
    }
    const dragState = activeDrag;
    const [wx, wy] = clientToWorld(dragState.latestClientX, dragState.latestClientY);
    const [u, v] = worldToNorm(refRect, wx, wy);
    const baseDim = Math.max(1, Math.min(refRect.width, refRect.height));

    props.store.updateTargetZoneLive(dragState.zoneId, zone => {
      if (dragState.handleType === 'poly_vertex' && zone.shape.kind === 'polygon') {
        if (dragState.index < zone.shape.points.length) {
          zone.shape.points[dragState.index] = [u, v];
        }
        return;
      }
      if (zone.shape.kind === 'circle_sector') {
        const s = zone.shape;
        const [cx, cy] = normToWorld(refRect, s.cx, s.cy);
        if (dragState.handleType === 'circle_center') {
          s.cx = u;
          s.cy = v;
        } else if (dragState.handleType === 'circle_outer') {
          const rNorm = Math.max(s.innerRadius + 0.02, Math.hypot(wx - cx, wy - cy) / baseDim);
          s.outerRadius = Math.min(2, rNorm);
        } else if (dragState.handleType === 'circle_inner') {
          const rNorm = Math.max(0, Math.min(s.outerRadius - 0.02, Math.hypot(wx - cx, wy - cy) / baseDim));
          s.innerRadius = rNorm;
        } else if (dragState.handleType === 'circle_start_angle') {
          s.startAngleDeg = Math.round((Math.atan2(wy - cy, wx - cx) * 180) / Math.PI);
        } else if (dragState.handleType === 'circle_end_angle') {
          s.endAngleDeg = Math.round((Math.atan2(wy - cy, wx - cx) * 180) / Math.PI);
        }
      }
    });
  } else if (activeDrag.kind === 'edge_custom_wp') {
    if (!activeDrag.undoPushed) {
      props.store.beginInteractiveDrag();
      activeDrag.undoPushed = true;
    }
    const edgeKey = activeDrag.edgeKey;
    const curEdge = scene.value?.edges.find(ed => ed.edgeKey === edgeKey);
    const prevWps = [...(curEdge?.customWaypoints || [])];
    if (activeDrag.waypointIndex >= 0 && activeDrag.waypointIndex < prevWps.length) {
      const worldPt = clientToWorld(activeDrag.latestClientX, activeDrag.latestClientY);
      prevWps[activeDrag.waypointIndex] = clampWaypointToEdgeCorridor(curEdge, worldPt);
      props.store.setEdgeCustomWaypointsLive(edgeKey, activeDrag.parentPersonId, prevWps);
    }
  }
}

function onGlobalMouseMove(e: MouseEvent) {
  if (!activeDrag) return;
  const z = props.zoom || 1;
  if (activeDrag.kind === 'group') {
    const rawDx = e.clientX - activeDrag.startClientX;
    const rawDy = e.clientY - activeDrag.startClientY;
    const dist = activeDrag.isDetached2D ? Math.hypot(rawDx, rawDy) : Math.abs(rawDx);
    if (!activeDrag.moved && dist < 4) return;
    activeDrag.moved = true;
    activeDrag.latestClientX = e.clientX;
    activeDrag.latestClientY = e.clientY;
    const dragGroupKey = activeDrag.groupKey;
    const grp = scene.value?.groups.find(g => g.groupKey === dragGroupKey);
    activeDragKey.value = grp?.dockClusterKey || dragGroupKey;
    if (dragRafId === null) dragRafId = requestAnimationFrame(flushDragFrame);
  } else if (activeDrag.kind === 'card') {
    const rawDx = e.clientX - activeDrag.startClientX;
    const rawDy = e.clientY - activeDrag.startClientY;
    if (!activeDrag.moved && Math.hypot(rawDx, rawDy) < 3) return;
    activeDrag.moved = true;
    activeDrag.latestClientX = e.clientX;
    activeDrag.latestClientY = e.clientY;
    if (dragRafId === null) dragRafId = requestAnimationFrame(flushDragFrame);
  } else if (activeDrag.kind === 'bg') {
    const rawDx = e.clientX - activeDrag.startClientX;
    const rawDy = e.clientY - activeDrag.startClientY;
    if (!activeDrag.moved && Math.hypot(rawDx, rawDy) < 3) return;
    activeDrag.moved = true;
    activeDrag.latestClientX = e.clientX;
    activeDrag.latestClientY = e.clientY;
    if (dragRafId === null) dragRafId = requestAnimationFrame(flushDragFrame);
  } else if (activeDrag.kind === 'edge') {
    const seg = activeDrag.segment;
    activeDrag.altPressed = e.altKey;
    const allEdges = scene.value?.edges || [];
    const lineSpacing = activeDoc.value?.placementSettings?.edgeLineSpacingPx ?? 8;

    if (seg.axis === 'y') {
      const rawDy = (e.clientY - activeDrag.startClientY) / z;
      const clampedRawY = clampWaypointToEdgeCorridor(activeDrag.edge, [
        seg.x1,
        seg.y1 + rawDy,
      ])[1];
      const snap = computeSegmentAlignSnap(
        activeDrag.edge,
        seg,
        clampedRawY,
        allEdges,
        lineSpacing,
        e.altKey
      );
      const finalY = clampWaypointToEdgeCorridor(activeDrag.edge, [
        seg.x1,
        snap.snappedCoord,
      ])[1];
      const dy = Math.round((finalY - seg.y1) * 10) / 10;
      const snappedVisible = snap.snapped && Math.abs(finalY - snap.snappedCoord) < 1.0;
      props.store.dragPreview.value = {
        kind: 'edge',
        key: activeDrag.edge.edgeKey,
        dx: 0,
        dy,
        segmentId: seg.id,
        snapGuide: snappedVisible
          ? {
              axis: 'y',
              coord: finalY,
              spanMin: snap.guideSpanMin,
              spanMax: snap.guideSpanMax,
              kind: snap.snapKind,
            }
          : null,
      };
    } else {
      const rawDx = (e.clientX - activeDrag.startClientX) / z;
      const rawTargetX = seg.x1 + rawDx;
      const snap = computeSegmentAlignSnap(
        activeDrag.edge,
        seg,
        rawTargetX,
        allEdges,
        lineSpacing,
        e.altKey
      );
      const dx = Math.round((snap.snappedCoord - seg.x1) * 10) / 10;
      props.store.dragPreview.value = {
        kind: 'edge',
        key: activeDrag.edge.edgeKey,
        dx,
        dy: 0,
        segmentId: seg.id,
        snapGuide: snap.snapped
          ? {
              axis: 'x',
              coord: snap.snappedCoord,
              spanMin: snap.guideSpanMin,
              spanMax: snap.guideSpanMax,
              kind: snap.snapKind,
            }
          : null,
      };
    }
  } else if (activeDrag.kind === 'level_gap') {
    const rawDy = e.clientY - activeDrag.startClientY;
    if (!activeDrag.moved && Math.abs(rawDy) < 2) return;
    activeDrag.moved = true;
    activeDrag.latestClientY = e.clientY;
    if (dragRafId === null) dragRafId = requestAnimationFrame(flushDragFrame);
  } else if (activeDrag.kind === 'subtree_move') {
    const rawDx = e.clientX - activeDrag.startClientX;
    const rawDy = e.clientY - activeDrag.startClientY;
    if (!activeDrag.moved && Math.hypot(rawDx, rawDy) < 3) return;
    activeDrag.moved = true;
    activeDrag.latestClientX = e.clientX;
    activeDrag.latestClientY = e.clientY;
    if (dragRafId === null) dragRafId = requestAnimationFrame(flushDragFrame);
  } else if (activeDrag.kind === 'edge_custom_wp') {
    const rawDx = e.clientX - activeDrag.startClientX;
    const rawDy = e.clientY - activeDrag.startClientY;
    // Drag-Schwellwert >= 3 px verhindert versehentlichen Drag bei Klick / Doppelklick zum Löschen
    if (!activeDrag.moved && Math.hypot(rawDx, rawDy) < 3) return;
    activeDrag.moved = true;
    activeDrag.latestClientX = e.clientX;
    activeDrag.latestClientY = e.clientY;
    if (dragRafId === null) dragRafId = requestAnimationFrame(flushDragFrame);
  } else if (
    activeDrag.kind === 'subtree_scale' ||
    activeDrag.kind === 'zone_handle'
  ) {
    activeDrag.moved = true;
    activeDrag.latestClientX = e.clientX;
    activeDrag.latestClientY = e.clientY;
    if (dragRafId === null) dragRafId = requestAnimationFrame(flushDragFrame);
  } else if (activeDrag.kind === 'zone_create') {
    const cur = clientToWorld(e.clientX, e.clientY);
    activeDrag.currentWorld = cur;
    const [sx, sy] = activeDrag.startWorld;
    const r = Math.hypot(cur[0] - sx, cur[1] - sy);
    if (activeDrag.tool === 'draw_circle') {
      shapeDraftPreview.value = {
        tool: 'draw_circle',
        svgPath: circleSectorToSvgPath(sx, sy, 0, Math.max(4, r), 0, 360),
      };
    } else if (activeDrag.tool === 'draw_fan') {
      const deg = (Math.atan2(cur[1] - sy, cur[0] - sx) * 180) / Math.PI;
      const rOut = Math.max(8, r);
      shapeDraftPreview.value = {
        tool: 'draw_fan',
        svgPath: circleSectorToSvgPath(sx, sy, rOut * 0.35, rOut, deg - 45, deg + 45),
      };
    }
  }
}

function onGlobalMouseUp() {
  window.removeEventListener('mousemove', onGlobalMouseMove);
  window.removeEventListener('mouseup', onGlobalMouseUp);
  if (dragRafId !== null) {
    cancelAnimationFrame(dragRafId);
    flushDragFrame();
  }
  if (!activeDrag) return;

  const preview = props.store.dragPreview.value;
  if (activeDrag.kind === 'group' && activeDrag.moved) {
    if (snapTarget.value) {
      props.store.dockGroupCluster(
        snapTarget.value.sourceGroupKey,
        snapTarget.value.targetGroupKey,
        snapTarget.value.side,
        true
      );
    } else {
      props.store.finishInteractiveDrag();
    }
  } else if (activeDrag.kind === 'card' && activeDrag.moved) {
    props.store.finishInteractiveDrag();
  } else if (activeDrag.kind === 'bg' && activeDrag.moved) {
    props.store.finishInteractiveDrag();
  } else if (activeDrag.kind === 'level_gap' && activeDrag.moved) {
    props.store.finishInteractiveDrag();
  } else if (
    (activeDrag.kind === 'subtree_move' || activeDrag.kind === 'subtree_scale') &&
    activeDrag.moved
  ) {
    const anchorId = activeDrag.anchorPersonId;
    props.store.finishInteractiveDrag();
    void props.store.commitSubtreeTransform(anchorId);
  } else if (activeDrag.kind === 'zone_handle' && activeDrag.moved) {
    const zoneId = activeDrag.zoneId;
    props.store.finishInteractiveDrag();
    void props.store.commitTargetZone(zoneId);
  } else if (activeDrag.kind === 'edge_custom_wp') {
    const ek = activeDrag.edgeKey;
    if (activeDrag.moved) {
      props.store.finishInteractiveDrag();
      void props.store.commitEdgeWaypoint(ek);
    }
  } else if (activeDrag.kind === 'zone_create') {
    const dragCreate = activeDrag;
    shapeDraftPreview.value = null;
    const doc = activeDoc.value;
    const refRect = scene.value?.zoneReferenceRect;
    if (doc && refRect) {
      const [sx, sy] = dragCreate.startWorld;
      const [ex, ey] = dragCreate.currentWorld;
      const dist = Math.hypot(ex - sx, ey - sy);
      const baseDim = Math.max(1, Math.min(refRect.width, refRect.height));
      if (dragCreate.tool === 'draw_circle' && dist >= 10) {
        const [cx, cy] = worldToNorm(refRect, sx, sy);
        const rNorm = Math.max(0.03, dist / baseDim);
        const zoneId = `zone_${Date.now()}_${Math.random().toString(36).slice(2, 6)}`;
        props.store.activeZoneTool.value = 'none';
        void props.store.upsertTargetZone({
          id: zoneId,
          name: `Kreis ${doc.targetZones.length + 1}`,
          sortOrder: doc.targetZones.length,
          shape: {
            kind: 'circle_sector',
            cx,
            cy,
            innerRadius: 0,
            outerRadius: rNorm,
            startAngleDeg: 0,
            endAngleDeg: 360,
          },
          guideAxis: null,
          allowAutoRotation: false,
          targetFillRatio: 0.72,
        });
        props.store.selectedZoneId.value = zoneId;
      } else if (dragCreate.tool === 'draw_fan' && dist >= 12) {
        const [cx, cy] = worldToNorm(refRect, sx, sy);
        const rNorm = Math.max(0.04, dist / baseDim);
        const deg = Math.round((Math.atan2(ey - sy, ex - sx) * 180) / Math.PI);
        const zoneId = `zone_${Date.now()}_${Math.random().toString(36).slice(2, 6)}`;
        props.store.activeZoneTool.value = 'none';
        void props.store.upsertTargetZone({
          id: zoneId,
          name: `Fächer ${doc.targetZones.length + 1}`,
          sortOrder: doc.targetZones.length,
          shape: {
            kind: 'circle_sector',
            cx,
            cy,
            innerRadius: rNorm * 0.35,
            outerRadius: rNorm,
            startAngleDeg: deg - 45,
            endAngleDeg: deg + 45,
          },
          guideAxis: null,
          allowAutoRotation: false,
          targetFillRatio: 0.72,
        });
        props.store.selectedZoneId.value = zoneId;
      }
    }
  } else if (activeDrag.kind === 'edge' && preview && preview.kind === 'edge') {
    const seg = activeDrag.segment;
    const edge = activeDrag.edge;
    if (seg.kind === 'trunk' && Math.abs(preview.dy) >= 0.5) {
      props.store.updateEdgeWaypoint(edge.edgeKey, edge.parentPersonId, preview.dy, 0);
    } else if (seg.kind === 'bus' && Math.abs(preview.dy) >= 0.5) {
      props.store.updateEdgeBusOffset(edge.edgeKey, edge.parentPersonId, preview.dy);
    } else if (
      seg.kind === 'poly_segment' &&
      seg.segIndex !== undefined &&
      (Math.abs(preview.dx) >= 0.5 || Math.abs(preview.dy) >= 0.5)
    ) {
      const pts: [number, number][] = (edge.polylinePoints || []).map(p => [p[0], p[1]]);
      if (seg.segIndex >= 1 && seg.segIndex + 1 < pts.length - 1) {
        if (seg.axis === 'y') {
          const nextY = clampWaypointToEdgeCorridor(edge, [
            pts[seg.segIndex][0],
            pts[seg.segIndex][1] + preview.dy,
          ])[1];
          pts[seg.segIndex][1] = nextY;
          pts[seg.segIndex + 1][1] = nextY;
        } else {
          pts[seg.segIndex][0] += preview.dx;
          pts[seg.segIndex + 1][0] += preview.dx;
        }
        const cleaned = simplifyOrthogonalPolylineWithSnap(
          pts,
          activeDrag.altPressed ? 0.8 : EDGE_ALIGN_SNAP_PX
        );
        const nextCustomWps = cleaned.length > 2 ? cleaned.slice(1, cleaned.length - 1) : [];
        props.store.applyEdgeSegmentShift(
          edge.edgeKey,
          edge.parentPersonId,
          nextCustomWps,
          nextCustomWps.length === 0 ? 0 : undefined
        );
      }
    }
  }
  props.store.dragPreview.value = null;
  snapTarget.value = null;
  activeDragKey.value = '';
  activeDrag = null;
}

function selectIndividualCard(card: ScenePersonCard) {
  props.store.selectedSubtreeAnchorId.value = '';
  props.store.selectedPersonId.value = card.personId;
  props.store.selectedGroupKey.value = card.groupKey;
  props.store.selectedEdgeKey.value = '';
  props.store.selectedZoneId.value = '';
  emit('select-person', card.personId);
}

function handleCardSelect(card: ScenePersonCard, ev?: MouseEvent) {
  const doc = activeDoc.value;
  const isEmbeddedSubtreeCard = Boolean(doc && card.ownerDocumentId !== doc.id);
  if (isEmbeddedSubtreeCard && !ev?.altKey) {
    // Standard-Selektion im Master: Einfacher Klick selektiert den Subbaum-Container
    const frame = scene.value?.subtreeFrames.find(f => f.subDocumentId === card.ownerDocumentId);
    if (frame) {
      props.store.selectedPersonId.value = '';
      selectSubtree(frame);
      return;
    }
  }
  selectIndividualCard(card);
}

function handleCardDblClick(card: ScenePersonCard) {
  // Doppelklick selektiert gezielt die einzelne Personenkarte im Subbaum
  selectIndividualCard(card);
}

function handleGroupSelect(group: SceneSiblingGroup) {
  props.store.selectedGroupKey.value = group.groupKey;
  if (!selectedPersonId.value || !group.memberIds.includes(selectedPersonId.value)) {
    props.store.selectedPersonId.value = group.memberIds[0] || '';
  }
  props.store.selectedEdgeKey.value = '';
  props.store.selectedZoneId.value = '';
}

function handleSwitchImplex(badge: SceneImplexBadge) {
  props.store.switchImplexBranchParent(badge.affectedChildIds, badge.chosenParentIdIfClicked);
}

function onCanvasDragOver(e: DragEvent) {
  e.preventDefault();
}

function onCanvasDrop(e: DragEvent) {
  e.preventDefault();
  const file = e.dataTransfer?.files?.[0];
  if (file && file.type.startsWith('image/')) {
    props.store.uploadBackgroundAsset(file);
  }
}

function onMountExistingChange(ev: Event) {
  const select = ev.target as HTMLSelectElement;
  const subDocId = select.value;
  if (subDocId && selectedCard.value) {
    props.store.mountExistingSubtree(selectedCard.value.personId, subDocId);
    select.value = '';
  }
}
</script>

<template>
  <div
    :ref="attachViewportRef"
    class="design-canvas-viewport"
    :class="{ 'is-panning': isPanning }"
    @mousedown="startCanvasPan"
    @mousemove="onCanvasPan"
    @mouseup="stopCanvasPan"
    @mouseleave="stopCanvasPan"
    @click="onViewportClick"
    @wheel.prevent="handleWheelZoom"
    @dragover="onCanvasDragOver"
    @drop="onCanvasDrop"
  >
    <!-- Welt-Transform Layer -->
    <div
      v-if="scene"
      class="design-world-stage"
      :style="{
        transform: `translate(${pan.x}px, ${pan.y}px) scale(${zoom})`,
        transformOrigin: '0 0',
      }"
    >
      <!-- 1. Synchronisierte Generationsebenen (visuelles Hilfsraster) -->
      <div v-if="showLevelGrid" class="design-level-bands-layer">
        <div
          v-for="(lvl, idx) in scene.levels"
          :key="'lvl-' + lvl.level"
          class="design-level-band"
          :class="{ 'is-odd': idx % 2 === 1, 'is-overlapped': (lvl.gapAboveDelta ?? 0) < -40 }"
          :style="{
            left: levelBandExtent.left + 'px',
            top: lvl.topY + 'px',
            width: levelBandExtent.width + 'px',
            height: lvl.height + 'px',
          }"
        >
          <div class="design-level-label-row">
            <span class="design-level-label">{{ lvl.label }}</span>
            <div
              v-if="lvl.gapAboveLowerLevel !== undefined"
              class="design-level-gap-controls"
              @mousedown.stop
              @click.stop
            >
              <button
                type="button"
                class="lvl-gap-drag"
                :data-tooltip="t('design_tt_level_drag')"
                @mousedown.stop="startLevelGapDrag(lvl.gapAboveLowerLevel!, $event)"
              >
                ↕
              </button>
              <button
                type="button"
                class="lvl-gap-btn"
                :data-tooltip="t('design_tt_level_gap_dec')"
                @click="store.adjustLevelGap(lvl.gapAboveLowerLevel!, -16)"
              >
                −
              </button>
              <button
                type="button"
                class="lvl-gap-btn"
                :data-tooltip="t('design_tt_level_gap_inc')"
                @click="store.adjustLevelGap(lvl.gapAboveLowerLevel!, 16)"
              >
                +
              </button>
              <button
                v-if="lvl.gapAboveDelta"
                type="button"
                class="lvl-gap-reset"
                :data-tooltip="t('design_tt_level_gap_reset', { delta: `${lvl.gapAboveDelta > 0 ? '+' : ''}${Math.round(lvl.gapAboveDelta)}` })"
                @click="store.resetLevelGap(lvl.gapAboveLowerLevel!)"
              >
                {{ lvl.gapAboveDelta > 0 ? '+' : '' }}{{ Math.round(lvl.gapAboveDelta) }}px ↺
              </button>
            </div>
          </div>
        </div>
      </div>

      <!-- 2. Wurzel-Ebene + Rekursiv transformierbare Sub-Baum-Container -->
      <DesignSubtreeLayer
        :scene="scene"
        :owner-document-id="scene.documentId"
        :active-document-id="activeDoc?.id || scene.documentId"
        :visible-cards="visibleCards"
        :selected-person-id="selectedPersonId"
        :selected-group-key="selectedGroupKey"
        :selected-edge-key="selectedEdgeKey"
        :selected-waypoint="selectedWaypoint"
        :selected-subtree-anchor-id="selectedSubtreeAnchorId"
        :highlighted-path-ids="highlightedPathIds"
        :filter-needs-review-only="Boolean(store.filterNeedsReviewOnly.value)"
        :active-drag-key="activeDragKey"
        :snap-target-cluster-key="snapTarget?.clusterKey"
        :drag-preview-edge-key="dragPreview?.kind === 'edge' ? dragPreview.key : undefined"
        :drag-preview-segment-id="dragPreview?.kind === 'edge' ? dragPreview.segmentId : undefined"
        :drag-preview-dx="dragPreview?.kind === 'edge' ? dragPreview.dx : 0"
        :drag-preview-dy="dragPreview?.kind === 'edge' ? dragPreview.dy : 0"
        :drag-preview-snap-guide="dragPreview?.kind === 'edge' ? dragPreview.snapGuide : null"
        :is-bg-movable="isBgMovable"
        :is-card-in-active-drag="isCardInActiveDrag"
        :branch-by-anchor-id="resolvedBranchByAnchorId"
        :branch-by-id="resolvedBranchById"
        @bg-mousedown="(bg, ev) => onBackgroundMouseDown(bg, ev)"
        @subtree-select="selectSubtree"
        @subtree-mousedown="(frame, ev) => onSubtreeMouseDown(frame, ev)"
        @enter-subtree="subId => store.enterSubtree(subId)"
        @set-subtree-display-mode="(aid, mode) => store.setSubtreeDisplayMode(aid, mode)"
        @unmount-subtree="aid => store.unmountSubtree(aid)"
        @group-mousedown="(grp, ev) => onGroupMouseDown(grp.groupKey, grp.anchorParentId, ev)"
        @group-select="handleGroupSelect"
        @select-edge="key => { store.selectedEdgeKey.value = key; if (selectedWaypoint?.edgeKey !== key) selectedWaypoint = null; }"
        @segment-drag-start="onSegmentDragStart"
        @custom-waypoint-drag-start="onCustomWaypointDragStart"
        @custom-waypoint-insert-start="onCustomWaypointInsertStart"
        @custom-waypoint-select="onCustomWaypointSelect"
        @custom-waypoint-remove="onCustomWaypointRemove"
        @reset-waypoint="key => { if (selectedWaypoint?.edgeKey === key) selectedWaypoint = null; store.resetEdgeWaypoint(key); }"
        @card-select="handleCardSelect"
        @card-dblclick="handleCardDblClick"
        @card-mousedown="onCardMouseDown"
        @resolve-review="pid => store.resolvePersonReview(pid)"
      />

      <!-- 3. Zielzonen & Interaktive Masken-Handles SVG-Overlay -->
      <svg
        v-if="showTargetZones || activeZoneTool !== 'none'"
        class="design-zones-overlay"
        :class="{ 'is-drawing': activeZoneTool !== 'none' }"
        :style="{
          left: `${zoneSvgLeft}px`,
          top: `${zoneSvgTop}px`,
          width: `${zoneSvgWidth}px`,
          height: `${zoneSvgHeight}px`,
        }"
        :width="zoneSvgWidth"
        :height="zoneSvgHeight"
        :viewBox="`${zoneSvgLeft} ${zoneSvgTop} ${zoneSvgWidth} ${zoneSvgHeight}`"
        @mousedown="onZoneOverlayMouseDown"
        @mousemove="onZoneOverlayMouseMove"
        @dblclick="onZoneOverlayDblClick"
      >
        <rect
          v-if="activeZoneTool !== 'none'"
          :x="zoneSvgLeft"
          :y="zoneSvgTop"
          :width="zoneSvgWidth"
          :height="zoneSvgHeight"
          fill="rgba(255,255,255,0.01)"
          class="zone-draw-capture"
          @mousedown.stop="onZoneOverlayMouseDown"
        />

        <!-- Vorhandene Zielzonen -->
        <g v-if="showTargetZones" class="design-target-zones-group">
          <g
            v-for="(zone, zIdx) in scene.targetZones"
            :key="zone.id"
            class="design-zone-item"
            :class="{ 'is-selected': zone.id === selectedZoneId }"
          >
            <path
              :d="zone.svgPath"
              :transform="zone.pathTransform || undefined"
              class="design-zone-path"
              :style="{
                '--zone-color': zonePaletteColor(zIdx),
              }"
              @mousedown.stop
              @click.stop="selectZone(zone.id)"
            >
              <title>{{ zone.name }}</title>
            </path>
            <text
              :x="zone.centerWorld[0]"
              :y="zone.centerWorld[1]"
              text-anchor="middle"
              dominant-baseline="middle"
              class="design-zone-label"
            >
              {{ zone.name }}
            </text>
          </g>
        </g>

        <!-- Edit-Handles für selektierte Zielzone -->
        <g v-if="showTargetZones && selectedZoneHandles" class="design-zone-handles">
          <template v-if="selectedZoneHandles.kind === 'polygon'">
            <circle
              v-for="mid in selectedZoneHandles.midpoints"
              :key="'mid-' + mid.insertAfterIdx"
              :cx="mid.pos[0]"
              :cy="mid.pos[1]"
              r="5"
              class="zone-handle midpoint"
              @mousedown.stop="onPolygonMidpointDown(selectedZoneHandles.zoneId, mid.insertAfterIdx, $event)"
            >
              <title>{{ t('design_tt_zone_midpoint') }}</title>
            </circle>
            <circle
              v-for="v in selectedZoneHandles.vertices"
              :key="'v-' + v.idx"
              :cx="v.pos[0]"
              :cy="v.pos[1]"
              r="6.5"
              class="zone-handle vertex"
              @mousedown.stop="startZoneHandleDrag(selectedZoneHandles.zoneId, 'poly_vertex', v.idx, $event)"
            >
              <title>{{ t('design_tt_zone_vertex') }}</title>
            </circle>
          </template>

          <template v-else-if="selectedZoneHandles.kind === 'circle_sector'">
            <circle
              :cx="selectedZoneHandles.center[0]"
              :cy="selectedZoneHandles.center[1]"
              r="7"
              class="zone-handle center"
              @mousedown.stop="startZoneHandleDrag(selectedZoneHandles.zoneId, 'circle_center', 0, $event)"
            >
              <title>{{ t('design_tt_zone_center') }}</title>
            </circle>
            <circle
              :cx="selectedZoneHandles.outerPt[0]"
              :cy="selectedZoneHandles.outerPt[1]"
              r="6.5"
              class="zone-handle radius"
              @mousedown.stop="startZoneHandleDrag(selectedZoneHandles.zoneId, 'circle_outer', 0, $event)"
            >
              <title>{{ t('design_tt_zone_outer_radius') }}</title>
            </circle>
            <circle
              v-if="selectedZoneHandles.innerPt"
              :cx="selectedZoneHandles.innerPt[0]"
              :cy="selectedZoneHandles.innerPt[1]"
              r="5.5"
              class="zone-handle inner-radius"
              @mousedown.stop="startZoneHandleDrag(selectedZoneHandles.zoneId, 'circle_inner', 0, $event)"
            >
              <title>{{ t('design_tt_zone_inner_radius') }}</title>
            </circle>
            <circle
              v-if="selectedZoneHandles.startPt"
              :cx="selectedZoneHandles.startPt[0]"
              :cy="selectedZoneHandles.startPt[1]"
              r="6"
              class="zone-handle angle"
              @mousedown.stop="startZoneHandleDrag(selectedZoneHandles.zoneId, 'circle_start_angle', 0, $event)"
            >
              <title>{{ t('design_tt_zone_angle') }}</title>
            </circle>
            <circle
              v-if="selectedZoneHandles.endPt"
              :cx="selectedZoneHandles.endPt[0]"
              :cy="selectedZoneHandles.endPt[1]"
              r="6"
              class="zone-handle angle"
              @mousedown.stop="startZoneHandleDrag(selectedZoneHandles.zoneId, 'circle_end_angle', 0, $event)"
            >
              <title>{{ t('design_tt_zone_angle') }}</title>
            </circle>
          </template>
        </g>

        <!-- Zeichen-Vorschau beim aktiven Authoring -->
        <g v-if="activeZoneTool === 'draw_polygon' && polyDraftPointsWorld.length > 0" class="zone-draft-preview">
          <path :d="polyDraftSvgPath" class="zone-draft-path" />
          <circle
            v-for="(pt, idx) in polyDraftPointsWorld"
            :key="'dp-' + idx"
            :cx="pt[0]"
            :cy="pt[1]"
            :r="idx === 0 ? 7 : 5"
            class="zone-draft-point"
          />
        </g>
        <g v-if="shapeDraftPreview" class="zone-draft-preview">
          <path v-if="shapeDraftPreview.svgPath" :d="shapeDraftPreview.svgPath" class="zone-draft-path" />
        </g>
      </svg>

      <!-- 4. Sub-Baum OBB Transform-Gizmo SVG-Overlay -->
      <svg
        v-if="selectedSubtreeGizmo"
        class="subtree-transform-controls"
        :style="{
          left: `${zoneSvgLeft}px`,
          top: `${zoneSvgTop}px`,
          width: `${zoneSvgWidth}px`,
          height: `${zoneSvgHeight}px`,
        }"
        :width="zoneSvgWidth"
        :height="zoneSvgHeight"
        :viewBox="`${zoneSvgLeft} ${zoneSvgTop} ${zoneSvgWidth} ${zoneSvgHeight}`"
      >
        <polygon
          :points="selectedSubtreeGizmo.polygonPoints"
          class="subtree-obb-outline"
        />
        <circle
          :cx="selectedSubtreeGizmo.pivotWorld[0]"
          :cy="selectedSubtreeGizmo.pivotWorld[1]"
          r="4.5"
          class="subtree-pivot-dot"
        >
          <title>{{ t('design_tt_subtree_pivot') }}</title>
        </circle>
        <rect
          v-for="(corner, cIdx) in selectedSubtreeGizmo.corners"
          :key="'sc-corner-' + cIdx"
          :x="corner[0] - 6"
          :y="corner[1] - 6"
          width="12"
          height="12"
          rx="2.5"
          class="subtree-scale-handle"
          @mousedown.stop="startSubtreeScale(selectedSubtreeGizmo.frame, $event)"
        >
          <title>{{ t('design_tt_subtree_scale_handle') }}</title>
        </rect>
      </svg>

      <!-- Schwebende Transformations-Leiste für selektierten Sub-Baum -->
      <div
        v-if="selectedSubtreeGizmo"
        class="subtree-transform-bar"
        :style="{
          left: `${selectedSubtreeGizmo.barLeft}px`,
          top: `${selectedSubtreeGizmo.barTop}px`,
        }"
        @mousedown.stop
        @click.stop
      >
        <span class="stb-title" :title="t('design_tt_subtree_frame_hint')">
          🌿 {{ selectedSubtreeGizmo.frame.subDocumentName }}
        </span>
        <span class="stb-metrics" :title="t('design_tt_subtree_frame_hint')">
          Δ({{ selectedSubtreeGizmo.offsetX }}, {{ selectedSubtreeGizmo.offsetY }}) · {{ selectedSubtreeGizmo.scale }}×
        </span>
        <button
          type="button"
          class="f-btn"
          :class="{ active: selectedSubtreeGizmo.frame.isPinned }"
          :title="t('design_tt_subtree_pin_toggle')"
          @click="store.toggleSubtreePinned(selectedSubtreeGizmo.frame.anchorPersonId)"
        >
          {{ selectedSubtreeGizmo.frame.isPinned ? '📌 Pin' : '📍 Anpinnen' }}
        </button>
        <select
          v-if="activeDoc && activeDoc.targetZones.length > 0"
          class="f-select"
          :title="t('design_tt_subtree_zone_select')"
          :value="selectedSubtreeGizmo.targetZoneId"
          @change="e => store.setSubtreeTargetZone(selectedSubtreeGizmo!.frame.anchorPersonId, (e.target as HTMLSelectElement).value || null)"
        >
          <option value="">{{ t('design_dock_zone_unassigned') }}</option>
          <option v-for="z in activeDoc.targetZones" :key="z.id" :value="z.id">{{ z.name }}</option>
        </select>
        <button
          type="button"
          class="f-btn"
          :title="t('design_subtree_reset')"
          @click="store.resetSubtreeTransform(selectedSubtreeGizmo.frame.anchorPersonId)"
        >
          ↺ Reset
        </button>
        <button
          type="button"
          class="f-btn is-accent"
          :title="t('design_tt_subtree_open_isolated')"
          @click="store.enterSubtree(selectedSubtreeGizmo.frame.subDocumentId)"
        >
          ✏️ {{ t('design_subtree_open') }}
        </button>
      </div>

      <!-- Schwebende Kanten-Aktionsleiste für selektierte Verbindungslinie -->
      <div
        v-if="selectedEdgeBar && !selectedSubtreeGizmo"
        class="subtree-transform-bar edge-floating-bar"
        :style="{
          left: `${selectedEdgeBar.left}px`,
          top: `${selectedEdgeBar.top}px`,
        }"
        @mousedown.stop
        @click.stop
      >
        <span class="stb-title" :title="t('design_tt_edge_line')">🔗 {{ t('design_edge_selected_label') }}</span>
        <span class="stb-metrics" :title="t('design_tt_edge_metrics')">
          {{ selectedEdgeBar.edge.isGlobalRouted ? t('design_edge_global_badge') : t('design_edge_local_badge') }}
          · {{ selectedEdgeBar.edge.customWaypoints?.length || 0 }} WP
          <template v-if="selectedEdgeBar.edge.bridgeArcs.length > 0">
            · {{ selectedEdgeBar.edge.bridgeArcs.length }} Brücke(n)
          </template>
        </span>
        <button
          type="button"
          class="f-btn"
          :class="{ active: selectedEdgeBar.edge.isPinned }"
          :title="t('design_tt_edge_pin_toggle')"
          @click="store.toggleEdgePinned(selectedEdgeBar.edge.edgeKey, selectedEdgeBar.edge.parentPersonId)"
        >
          {{ selectedEdgeBar.edge.isPinned ? '📌 Pin' : '📍 Pin' }}
        </button>
        <button
          type="button"
          class="f-btn"
          :title="t('design_tt_edge_reset')"
          @click="store.resetEdgeWaypoint(selectedEdgeBar.edge.edgeKey)"
        >
          ↺ {{ t('design_edge_waypoints_reset') }}
        </button>
      </div>

      <!-- 6b. Interaktive Gruppen- & Andock-Trennstellen -->
      <div v-if="visibleSplitSeams.length > 0" class="design-split-seams-layer">
        <div
          v-for="seam in visibleSplitSeams"
          :key="seam.id"
          class="split-seam-marker"
          :class="{ 'is-dock-seam': seam.kind === 'dock_seam' }"
          :style="{
            left: seam.x + 'px',
            top: seam.y + 'px',
            height: seam.height + 'px',
          }"
        >
          <div class="split-seam-line"></div>
          <button
            type="button"
            class="split-seam-handle"
            :title="seam.label"
            @mousedown.stop
            @click.stop="onSplitSeamClick(seam)"
          >
            ✂️
          </button>
        </div>
      </div>

      <!-- 7. Schwebende Aktionsleiste für selektierte Kachel / Gruppe -->
      <div
        v-if="selectedCard && floatingControlsPos"
        class="group-floating-controls"
        :style="{
          left: floatingControlsPos.left + 'px',
          top: floatingControlsPos.top + 'px',
        }"
        @mousedown.stop
        @click.stop
      >
        <div class="floating-header">
          <span class="floating-name">{{ selectedCard.fullName }}</span>
          <span v-if="selectedCard.henryCode" class="floating-code">[{{ selectedCard.henryCode }}]</span>
          <button
            type="button"
            class="f-btn floating-details-btn"
            :class="{ 'is-active': isDetailsOpen }"
            :data-tooltip="t('design_tt_open_person_details')"
            @click="emit('open-details', selectedCard.personId)"
          >
            ℹ️ Details
          </button>
        </div>

        <!-- Einzelkarte innerhalb eines eingebetteten Sub-Baums (via Alt+Klick / Doppelklick) -->
        <div v-if="isLockedSubtreeSelection" class="floating-actions-row">
          <span class="floating-locked-note" :title="t('design_tt_card_locked_in_master')">
            🌿 Einzelkarte im Sub-Baum (Alt+Ziehen: Offset)
          </span>
          <button
            type="button"
            class="f-btn"
            :title="t('design_tt_card_to_container')"
            @click="selectSubtreeContainerForCard(selectedCard)"
          >
            ⤢ Container
          </button>
          <button
            v-if="selectedCard.subDocumentId || selectedMountRule?.subDocumentId"
            type="button"
            class="f-btn is-accent"
            :title="t('design_tt_subtree_open_isolated')"
            @click="store.enterSubtree(selectedCard.subDocumentId || selectedMountRule!.subDocumentId)"
          >
            ✏️ Isoliert im Sub-Baum öffnen
          </button>
          <button
            v-if="selectedCard.needsReview"
            type="button"
            class="f-btn is-review-ok"
            :title="t('design_tt_review_resolve_one')"
            @click="store.resolvePersonReview(selectedCard.personId)"
          >
            ✓ Prüfung erledigt
          </button>
          <button
            type="button"
            class="f-btn"
            :class="{ active: selectedCard.isPinned }"
            :title="t('design_tt_card_pin_toggle')"
            @click="store.togglePersonPinned(selectedCard.personId)"
          >
            {{ selectedCard.isPinned ? '📌 Gepinnt' : '📍 Anpinnen' }}
          </button>
          <button
            v-if="store.hasManualOffset(selectedCard.personId, null)"
            type="button"
            class="f-btn"
            :title="t('design_tt_card_reset_offset')"
            @click="store.resetManualOffset(selectedCard.personId, null)"
          >
            ↺ Reset
          </button>
          <template v-if="selectedMountRule">
            <button
              type="button"
              class="f-btn"
              :class="{ active: selectedMountRule.displayMode === 'inline' }"
              :title="t('design_tafel_mode_inline')"
              @click="store.setSubtreeDisplayMode(selectedCard.personId, 'inline')"
            >
              🌿 Inline
            </button>
            <button
              type="button"
              class="f-btn"
              :class="{ active: selectedMountRule.displayMode === 'capsule' }"
              :title="t('design_tt_subtree_display_mode')"
              @click="store.setSubtreeDisplayMode(selectedCard.personId, 'capsule')"
            >
              📁 Kapsel
            </button>
            <button
              type="button"
              class="f-btn"
              :class="{ active: selectedMountRule.displayMode === 'detached_panel' }"
              :title="t('design_tafel_mode_panel')"
              @click="store.setSubtreeDisplayMode(selectedCard.personId, 'detached_panel')"
            >
              🧩 {{ t('design_tafel_short_label') }}
            </button>
            <button
              v-if="!resolvedBranchByAnchorId?.has(selectedCard.personId) && selectedCard.personId !== store.effectiveRootId.value"
              type="button"
              class="f-btn"
              :title="t('design_branches_save_central_btn')"
              @click="
                store.saveSubtreeAnchorAsCentralBranch(
                  selectedCard.personId,
                  store.documentsById.value[selectedMountRule.subDocumentId]?.name
                )
              "
            >
              🌿 + {{ t('design_branch_short_label') }}
            </button>
            <button
              type="button"
              class="f-btn is-danger"
              :title="t('design_tt_subtree_unmount')"
              @click="store.unmountSubtree(selectedCard.personId)"
            >
              Aushängen
            </button>
          </template>
        </div>

        <div v-else class="floating-actions-row">
          <!-- Gruppen-Wrapping (Spalten pro Reihe – auch mehrstufig 1..6) -->
          <div v-if="selectedGroup && selectedGroup.memberIds.length > 1" class="floating-chip-group">
            <span class="chip-label">Spalten:</span>
            <button
              v-for="cols in [null, 1, 2, 3, 4, 5, 6]"
              :key="String(cols)"
              type="button"
              class="f-btn"
              :class="{ active: (selectedGroup.maxColumnsPerRow ?? null) === cols }"
              @click="store.setGroupMaxColumns(selectedGroup.groupKey, cols, selectedGroup.anchorParentId)"
            >
              {{ cols === null ? 'Auto' : cols }}
            </button>
          </div>

          <!-- Ebene anpassen (immer für die gesamte Gruppe bzw. den gesamten angedockten Verbund) -->
          <div v-if="selectedGroup" class="floating-chip-group">
            <span class="chip-label">Ebene {{ selectedCard.level }}:</span>
            <button
              type="button"
              class="f-btn"
              :data-tooltip="t('design_tt_group_level_fwd')"
              @click="store.shiftGroupLevel(selectedGroup.groupKey, selectedGroup.memberIds, 1)"
            >
              +1
            </button>
            <button
              type="button"
              class="f-btn"
              :data-tooltip="t('design_tt_group_level_back')"
              :disabled="!canShiftClusterLevelDown"
              @click="store.shiftGroupLevel(selectedGroup.groupKey, selectedGroup.memberIds, -1)"
            >
              -1
            </button>
          </div>

          <!-- Ebenenabstand manuell anpassen (inkl. Übereinanderschieben von Sub-Ebenen) -->
          <div
            v-if="selectedLevelBand && selectedLevelBand.gapAboveLowerLevel !== undefined"
            class="floating-chip-group"
          >
            <span class="chip-label">Abstand:</span>
            <button
              type="button"
              class="f-btn"
              :data-tooltip="t('design_tt_band_gap_dec')"
              @click="store.adjustLevelGap(selectedLevelBand.gapAboveLowerLevel!, -16)"
            >
              −
            </button>
            <button
              type="button"
              class="f-btn"
              :data-tooltip="t('design_tt_band_gap_inc')"
              @click="store.adjustLevelGap(selectedLevelBand.gapAboveLowerLevel!, 16)"
            >
              +
            </button>
            <button
              v-if="selectedLevelBand.gapAboveDelta"
              type="button"
              class="f-btn"
              :data-tooltip="t('design_tt_band_gap_reset', { delta: `${selectedLevelBand.gapAboveDelta > 0 ? '+' : ''}${Math.round(selectedLevelBand.gapAboveDelta)}` })"
              @click="store.resetLevelGap(selectedLevelBand.gapAboveLowerLevel!)"
            >
              ↺ {{ selectedLevelBand.gapAboveDelta > 0 ? '+' : '' }}{{ Math.round(selectedLevelBand.gapAboveDelta) }}
            </button>
          </div>

          <!-- Magnet-Andocken zum Minimieren der Tafel-Breite -->
          <div
            v-if="selectedGroup && (canDockLeftNeighbor || canDockRightNeighbor || selectedGroup.isDocked)"
            class="floating-chip-group"
          >
            <span class="chip-label">Andocken:</span>
            <button
              type="button"
              class="f-btn"
              :data-tooltip="t('design_tt_dock_left')"
              :disabled="!canDockLeftNeighbor"
              @click="store.dockClusterToNeighbor(selectedGroup.groupKey, 'left')"
            >
              🧲 ←
            </button>
            <button
              type="button"
              class="f-btn"
              :data-tooltip="t('design_tt_dock_right')"
              :disabled="!canDockRightNeighbor"
              @click="store.dockClusterToNeighbor(selectedGroup.groupKey, 'right')"
            >
              → 🧲
            </button>
            <button
              v-if="selectedGroup.isDocked"
              type="button"
              class="f-btn"
              :data-tooltip="t('design_tt_undock')"
              @click="store.undockGroup(selectedGroup.groupKey)"
            >
              🔓 Abdocken
            </button>
          </div>

          <!-- Gruppe an Zielstelle auftrennen / Teilgruppen zusammenführen -->
          <div
            v-if="selectedGroup && selectedGroup.memberIds.length > 1 && !selectedCard.isCapsule"
            class="floating-chip-group"
          >
            <span class="chip-label">Trennen:</span>
            <button
              v-if="selectedMemberIndex > 0"
              type="button"
              class="f-btn"
              :data-tooltip="t('design_tt_split_left')"
              @click="store.splitSiblingGroupAtIndex(selectedGroup.groupKey, selectedMemberIndex - 1)"
            >
              ✂️ | Links
            </button>
            <button
              v-if="selectedMemberIndex >= 0 && selectedMemberIndex < selectedGroup.memberIds.length - 1"
              type="button"
              class="f-btn"
              :data-tooltip="t('design_tt_split_right')"
              @click="store.splitSiblingGroupAtIndex(selectedGroup.groupKey, selectedMemberIndex)"
            >
              Rechts | ✂️
            </button>
            <button
              v-if="selectedGroup.memberIds.length > 2"
              type="button"
              class="f-btn"
              :data-tooltip="t('design_tt_isolate_card')"
              @click="store.detachCardFromSiblingGroup(selectedCard.personId)"
            >
              ✂️ Einzelkachel
            </button>
          </div>
          <button
            v-if="canMergeSplitSiblings && selectedGroup"
            type="button"
            class="f-btn"
            :data-tooltip="t('design_tt_rejoin_siblings')"
            @click="store.mergeSplitSiblingGroups(selectedGroup.groupKey)"
          >
            🔗 Teilgruppen vereinen
          </button>
          <button
            v-else-if="selectedPersonRule?.customGroupKey"
            type="button"
            class="f-btn"
            :data-tooltip="t('design_tt_rejoin_card')"
            @click="store.reattachCardToSiblingGroup(selectedCard.personId)"
          >
            🔗 Zurück in Gruppe
          </button>

          <!-- Mehrere Ehen -> Kinder nach Ehe trennen -->
          <button
            v-if="selectedCard.spouses.length > 1"
            type="button"
            class="f-btn"
            :class="{ active: Boolean(selectedPersonRule?.splitChildrenByMarriage) }"
            :data-tooltip="t('design_tt_split_children_marriage')"
            @click="store.toggleSplitChildrenByMarriage(selectedCard.personId)"
          >
            ⚮ Ehen [I]/[II]
          </button>

          <!-- Implex-Anknüpfung umschalten (nur in der Floating-Leiste, nicht in der Kachel) -->
          <button
            v-for="badge in selectedCard.implexBadges.filter(b => !b.isBranchAttachedHere)"
            :key="'imp-' + badge.partnerId"
            type="button"
            class="f-btn"
            :data-tooltip="t('design_tt_switch_implex', { partner: badge.partnerName, code: badge.partnerCode })"
            @click="handleSwitchImplex(badge)"
          >
            ⚡ Kinder → {{ badge.partnerCode || badge.partnerName }}
          </button>

          <!-- Sub-Baum einhängen / kapseln / öffnen -->
          <template v-if="selectedMountRule">
            <button
              type="button"
              class="f-btn is-accent"
              :title="t('design_tt_subtree_open_isolated')"
              @click="store.enterSubtree(selectedMountRule.subDocumentId)"
            >
              🌿 Sub-Baum öffnen
            </button>
            <button
              type="button"
              class="f-btn"
              :title="t('design_tt_subtree_display_mode')"
              @click="
                store.setSubtreeDisplayMode(
                  selectedCard.personId,
                  selectedMountRule.displayMode === 'inline' ? 'capsule' : 'inline'
                )
              "
            >
              {{ selectedMountRule.displayMode === 'inline' ? '📁 Als Kapsel' : '🌿 Inline' }}
            </button>
            <button
              v-if="!resolvedBranchByAnchorId?.has(selectedCard.personId) && selectedCard.personId !== store.effectiveRootId.value"
              type="button"
              class="f-btn"
              :title="t('design_branches_save_central_btn')"
              @click="
                store.saveSubtreeAnchorAsCentralBranch(
                  selectedCard.personId,
                  store.documentsById.value[selectedMountRule.subDocumentId]?.name
                )
              "
            >
              🌿 + {{ t('design_branch_short_label') }}
            </button>
            <button
              type="button"
              class="f-btn is-danger"
              :title="t('design_tt_subtree_unmount')"
              @click="store.unmountSubtree(selectedCard.personId)"
            >
              Aushängen
            </button>
          </template>
          <template v-else-if="selectedCard.personId !== activeDoc?.rootPersonId">
            <button
              type="button"
              class="f-btn is-accent"
              :data-tooltip="t('design_tt_offload_subtree')"
              @click="
                store.createAndMountSubtree(selectedCard.personId, undefined, {
                  saveAsCentralBranch: saveNewSubtreeAsBranch,
                })
              "
            >
              🌿 + Sub-Baum
            </button>
            <label
              v-if="!resolvedBranchByAnchorId?.has(selectedCard.personId) && selectedCard.personId !== store.effectiveRootId.value"
              class="f-check-inline"
              :title="t('design_save_as_central_branch_cb')"
            >
              <input type="checkbox" v-model="saveNewSubtreeAsBranch" />
              <span>{{ t('design_save_as_central_branch_short') }}</span>
            </label>
            <select
              v-if="availableExistingSubtrees.length > 0"
              class="f-select"
              :data-tooltip="t('design_tt_mount_subtree')"
              @change="onMountExistingChange"
            >
              <option value="">Sub-Baum einbinden…</option>
              <option v-for="sub in availableExistingSubtrees" :key="sub.id" :value="sub.id">
                {{
                  store.getPersonHenryCode(sub.root_person_id)
                    ? `[${store.getPersonHenryCode(sub.root_person_id)}] ${sub.name}`
                    : sub.name
                }}
              </option>
            </select>
          </template>

          <!-- Review-Bestätigung, Pinning & Drehung (Lebende Dokumente & Non-Destructive Overrides) -->
          <button
            v-if="selectedCard.needsReview"
            type="button"
            class="f-btn is-review-ok"
            :title="t('design_tt_review_resolve_one')"
            @click="store.resolvePersonReview(selectedCard.personId)"
          >
            ✓ Prüfung erledigt
          </button>
          <button
            v-else
            type="button"
            class="f-btn"
            :data-tooltip="t('design_tt_mark_review')"
            @click="store.flagPersonForReview(selectedCard.personId)"
          >
            🚩 Prüfen
          </button>

          <button
            type="button"
            class="f-btn"
            :class="{ active: selectedCard.isPinned }"
            :title="t('design_tt_card_pin_toggle')"
            @click="store.togglePersonPinned(selectedCard.personId)"
          >
            {{ selectedCard.isPinned ? '📌 Gepinnt' : '📍 Anpinnen' }}
          </button>

          <!-- Manuelle Position zurücksetzen -->
          <button
            v-if="store.hasManualOffset(selectedCard.personId, selectedGroup?.groupKey)"
            type="button"
            class="f-btn"
            :title="t('design_tt_card_reset_offset')"
            @click="store.resetManualOffset(selectedCard.personId, selectedGroup?.groupKey)"
          >
            ↺ Position zurücksetzen
          </button>

          <!-- Ausblenden (außer Wurzel) -->
          <button
            v-if="selectedCard.personId !== activeDoc?.rootPersonId"
            type="button"
            class="f-btn is-danger"
            :data-tooltip="t('design_tt_hide_card')"
            @click="store.togglePersonHidden(selectedCard.personId)"
          >
            👁️ Ausblenden
          </button>
        </div>
      </div>
    </div>

    <!-- Lade- oder Leerzustand -->
    <div v-else class="canvas-empty-overlay">
      <div v-if="isLoading" class="canvas-status-card">Lade Stammbaum-Szene…</div>
      <div v-else class="canvas-status-card">
        Bitte wählen Sie oben einen Spitzenahn aus, um das Design Studio zu starten.
      </div>
    </div>

    <!-- Aktiv-Banner für Gruppen-Trennwerkzeug -->
    <div v-if="isSplitToolActive" class="split-tool-banner" @mousedown.stop @click.stop>
      <span>✂️ <strong>Trenn-Werkzeug aktiv</strong> – Klicken Sie auf eine Scheren-Trennstelle zwischen Kacheln oder angedockten Gruppen</span>
      <button type="button" class="split-banner-close" @click="store.setSplitToolActive(false)">
        Fertig (Esc)
      </button>
    </div>

    <!-- Aktiv-Banner für Zielzonen-Zeichenwerkzeug -->
    <div v-if="activeZoneTool !== 'none'" class="zone-tool-banner" @mousedown.stop @click.stop>
      <span>🎯 {{ t('design_zone_drawing_hint') }}</span>
      <button
        v-if="activeZoneTool === 'draw_polygon' && polyDraftPointsWorld.length >= 3"
        type="button"
        class="split-banner-close is-confirm"
        @click="finishPolygonDrawing"
      >
        ✓ {{ t('design_zone_finish_btn') }}
      </button>
      <button type="button" class="split-banner-close" @click="cancelZoneDrawing">
        {{ t('design_zone_cancel_btn') }}
      </button>
    </div>

    <!-- Zoom & Navigations-Steuerung unten rechts -->
    <div class="design-zoom-controls" @mousedown.stop @click.stop>
      <span v-if="scene" class="zoom-stats" :data-tooltip="t('design_tt_zoom_stats')">
        {{ scene.cards.length }} Kacheln ·
        {{ scene.growthDirection === 'bottom_up' ? '↑ Unten→Oben' : '↓ Oben→Unten' }}
      </span>
      <button type="button" class="z-btn" :data-tooltip="t('design_tt_zoom_out')" @click="zoomStepCenter(0.85)">−</button>
      <span class="zoom-pct">{{ Math.round(zoom * 100) }}%</span>
      <button type="button" class="z-btn" :data-tooltip="t('design_tt_zoom_in')" @click="zoomStepCenter(1.18)">+</button>
      <button type="button" class="z-btn" :data-tooltip="t('design_tt_center_root')" @click="centerOnOrigin">
        🎯
      </button>
      <button type="button" class="z-btn" :data-tooltip="t('design_tt_fit_tree')" @click="fitToScreen">
        ⛶ Fit
      </button>
    </div>
  </div>
</template>

<style scoped>
.design-canvas-viewport {
  position: relative;
  flex: 1;
  width: 100%;
  height: 100%;
  overflow: hidden;
  background-color: #f8fafc;
  background-image: radial-gradient(#cbd5e1 1px, transparent 1px);
  background-size: 24px 24px;
  cursor: grab;
  user-select: none;
}

.design-canvas-viewport.is-panning {
  cursor: grabbing;
}

.design-world-stage {
  position: absolute;
  top: 0;
  left: 0;
  width: 1px;
  height: 1px;
}

/* Ebenenraster */
.design-level-bands-layer {
  position: absolute;
  top: 0;
  left: 0;
  pointer-events: none;
  z-index: 1;
}

.design-level-band {
  position: absolute;
  border-top: 1px dashed rgba(148, 163, 184, 0.38);
  border-bottom: 1px dashed rgba(148, 163, 184, 0.2);
  background: rgba(241, 245, 249, 0.35);
}

.design-level-band.is-odd {
  background: rgba(255, 255, 255, 0.38);
}

.design-level-band.is-overlapped {
  border-top-color: rgba(245, 158, 11, 0.65);
}

.design-level-label-row {
  position: sticky;
  left: 16px;
  top: 8px;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  margin: 6px 14px;
}

.design-level-label {
  display: inline-block;
  padding: 2px 8px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.85);
  border: 1px solid #cbd5e1;
  font-size: 10px;
  font-weight: 700;
  color: #64748b;
}

.design-level-gap-controls {
  pointer-events: auto;
  display: inline-flex;
  align-items: center;
  gap: 2px;
  padding: 1px 4px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.92);
  border: 1px solid #cbd5e1;
  box-shadow: 0 1px 3px rgba(15, 23, 42, 0.08);
}

.lvl-gap-drag,
.lvl-gap-btn,
.lvl-gap-reset {
  border: none;
  background: transparent;
  color: #475569;
  font-size: 10px;
  font-weight: 700;
  line-height: 1.2;
  padding: 1px 4px;
  border-radius: 999px;
  cursor: pointer;
}

.lvl-gap-drag {
  cursor: var(--cursor-ns-resize, ns-resize);
  color: #2563eb;
}

.lvl-gap-drag:hover,
.lvl-gap-btn:hover,
.lvl-gap-reset:hover {
  background: #e2e8f0;
  color: #0f172a;
}

.lvl-gap-reset {
  color: #b45309;
  background: #fef3c7;
}

/* Hintergrundbilder */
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

/* Inline Sub-Baum Rahmen */
.design-subtree-frame {
  position: absolute;
  border: 2px dashed #8b5cf6;
  border-radius: 12px;
  background: rgba(245, 243, 255, 0.36);
  pointer-events: none;
}

.subtree-frame-header {
  position: absolute;
  top: -13px;
  left: 12px;
  right: 12px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  pointer-events: auto;
}

.subtree-frame-badge {
  background: #ede9fe;
  color: #5b21b6;
  border: 1px solid #c4b5fd;
  padding: 2px 9px;
  border-radius: 999px;
  font-size: 10.5px;
  font-weight: 700;
  box-shadow: 0 1px 4px rgba(91, 33, 182, 0.14);
}

.subtree-frame-actions {
  display: flex;
  gap: 4px;
}

.sf-btn {
  background: #ffffff;
  color: #4c1d95;
  border: 1px solid #c4b5fd;
  border-radius: 5px;
  padding: 2px 7px;
  font-size: 10px;
  font-weight: 600;
  cursor: pointer;
}
.sf-btn:hover {
  background: #7c3aed;
  color: #ffffff;
}
.sf-btn.is-danger:hover {
  background: #dc2626;
  border-color: #dc2626;
  color: #ffffff;
}

.floating-locked-note {
  font-size: 10.5px;
  color: #ddd6fe;
  font-weight: 600;
  padding-right: 4px;
}

/* Schwebende Selektions-Aktionsleiste */
.group-floating-controls {
  position: absolute;
  transform: translate(-50%, -100%);
  z-index: 60;
  background: #0f172a;
  color: #f8fafc;
  border-radius: 9px;
  padding: 6px 10px;
  box-shadow: 0 10px 28px rgba(15, 23, 42, 0.35);
  display: flex;
  flex-direction: column;
  gap: 5px;
  min-width: 280px;
  max-width: 620px;
  pointer-events: auto;
}

.floating-header {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 11px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.14);
  padding-bottom: 3px;
}

.floating-name {
  font-weight: 700;
}

.floating-details-btn {
  margin-left: auto;
}

.floating-code {
  color: #fbbf24;
  font-family: monospace;
  font-size: 10.5px;
}

.floating-actions-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 5px;
}

.floating-chip-group {
  display: flex;
  align-items: center;
  gap: 2px;
  background: rgba(255, 255, 255, 0.08);
  padding: 2px 4px;
  border-radius: 5px;
}

.chip-label {
  font-size: 10px;
  color: #cbd5e1;
  margin-right: 3px;
}

.f-btn {
  border: 1px solid rgba(255, 255, 255, 0.2);
  background: rgba(255, 255, 255, 0.1);
  color: #f8fafc;
  border-radius: 4px;
  padding: 2px 6px;
  font-size: 10.5px;
  font-weight: 600;
  cursor: pointer;
}
.f-btn:hover:not(:disabled) {
  background: rgba(255, 255, 255, 0.24);
}
.f-btn:disabled {
  opacity: 0.35;
  cursor: not-allowed;
}
.f-btn.active {
  background: #2563eb;
  border-color: #60a5fa;
}
.f-btn.is-accent {
  background: #7c3aed;
  border-color: #a78bfa;
}
.f-btn.is-review-ok {
  background: #16a34a;
  border-color: #4ade80;
  color: #ffffff;
}
.f-btn.is-review-ok:hover {
  background: #15803d;
}
.f-btn.is-danger:hover {
  background: #dc2626;
  border-color: #f87171;
}

.f-select {
  background: #1e293b;
  color: #f8fafc;
  border: 1px solid rgba(255, 255, 255, 0.25);
  border-radius: 4px;
  padding: 2px 5px;
  font-size: 10.5px;
}

/* Zoom & Overlay */
.canvas-empty-overlay {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  pointer-events: none;
}

.canvas-status-card {
  background: #ffffff;
  border: 1px solid #cbd5e1;
  border-radius: 10px;
  padding: 18px 26px;
  color: #334155;
  font-weight: 600;
  box-shadow: 0 8px 24px rgba(15, 23, 42, 0.1);
}

.design-zoom-controls {
  position: absolute;
  right: 16px;
  bottom: 16px;
  z-index: 50;
  display: flex;
  align-items: center;
  gap: 4px;
  background: rgba(255, 255, 255, 0.94);
  border: 1px solid #cbd5e1;
  border-radius: 8px;
  padding: 5px 8px;
  box-shadow: 0 4px 14px rgba(15, 23, 42, 0.12);
}

.zoom-stats {
  font-size: 11px;
  font-weight: 600;
  color: #475569;
  padding-right: 6px;
  border-right: 1px solid #e2e8f0;
  margin-right: 2px;
}

.z-btn {
  border: 1px solid #cbd5e1;
  background: #f8fafc;
  color: #0f172a;
  border-radius: 5px;
  padding: 3px 8px;
  font-size: 11.5px;
  font-weight: 700;
  cursor: pointer;
}
.z-btn:hover {
  background: #e2e8f0;
}
.f-check-inline {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: 11px;
  font-weight: 600;
  color: #334155;
  padding: 2px 6px;
  border-radius: 5px;
  background: #f8fafc;
  border: 1px solid #cbd5e1;
  cursor: pointer;
  user-select: none;
}

.zoom-pct {
  min-width: 40px;
  text-align: center;
  font-size: 11.5px;
  font-weight: 700;
  color: #1e293b;
}

/* Zielstellen-Marker (Trenn-Werkzeug) */
.design-split-seams-layer {
  position: absolute;
  top: 0;
  left: 0;
  pointer-events: none;
  z-index: 35;
}

.split-seam-marker {
  position: absolute;
  transform: translateX(-50%);
  width: 28px;
  display: flex;
  align-items: center;
  justify-content: center;
  pointer-events: none;
}

.split-seam-line {
  position: absolute;
  top: 0;
  bottom: 0;
  left: 50%;
  width: 0;
  transform: translateX(-50%);
  border-left: 2px dashed #d97706;
  opacity: 0.82;
}

.split-seam-marker.is-dock-seam .split-seam-line {
  border-left-color: #0284c7;
}

.split-seam-handle {
  position: relative;
  z-index: 2;
  pointer-events: auto;
  width: 24px;
  height: 24px;
  border-radius: 999px;
  border: 1.5px solid #d97706;
  background: #fffbeb;
  color: #92400e;
  font-size: 11px;
  line-height: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  box-shadow: 0 2px 8px rgba(15, 23, 42, 0.22);
  transition: transform 0.12s ease, background-color 0.12s ease, box-shadow 0.12s ease;
}

.split-seam-marker.is-dock-seam .split-seam-handle {
  border-color: #0284c7;
  background: #f0f9ff;
  color: #0369a1;
}

.split-seam-handle:hover {
  transform: scale(1.16);
  background: #fef3c7;
  box-shadow: 0 4px 12px rgba(217, 119, 6, 0.35);
}

.split-seam-marker.is-dock-seam .split-seam-handle:hover {
  background: #e0f2fe;
  box-shadow: 0 4px 12px rgba(2, 132, 199, 0.35);
}

.split-tool-banner {
  position: absolute;
  top: 14px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 55;
  display: flex;
  align-items: center;
  gap: 10px;
  background: #fffbeb;
  color: #78350f;
  border: 1px solid #f59e0b;
  border-radius: 999px;
  padding: 5px 12px;
  font-size: 11.5px;
  box-shadow: 0 6px 20px rgba(15, 23, 42, 0.14);
}

.split-banner-close {
  border: 1px solid #d97706;
  background: #ffffff;
  color: #92400e;
  border-radius: 999px;
  padding: 2px 9px;
  font-size: 11px;
  font-weight: 700;
  cursor: pointer;
}
.split-banner-close:hover {
  background: #fef3c7;
}

.split-banner-close.is-confirm {
  background: #059669;
  border-color: #059669;
  color: #fff;
}

.zone-tool-banner {
  position: absolute;
  top: 14px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 56;
  display: flex;
  align-items: center;
  gap: 8px;
  background: #fff7ed;
  color: #9a3412;
  border: 1px solid #fb923c;
  border-radius: 999px;
  padding: 5px 12px;
  font-size: 11.5px;
  box-shadow: 0 6px 20px rgba(15, 23, 42, 0.14);
}

/* Zielzonen SVG Layer */
.design-zones-overlay {
  position: absolute;
  pointer-events: none;
  z-index: 12;
  overflow: visible;
}

.design-zones-overlay.is-drawing {
  pointer-events: auto;
  cursor: crosshair;
  z-index: 44;
}

.zone-draw-capture {
  pointer-events: all;
  cursor: crosshair;
}

.design-zone-path {
  fill: var(--zone-color, #c2410c);
  fill-opacity: 0.12;
  stroke: var(--zone-color, #c2410c);
  stroke-width: 2;
  stroke-dasharray: 7 4;
  pointer-events: auto;
  cursor: pointer;
  transition: fill-opacity 0.15s ease;
}

.design-zone-item.is-selected .design-zone-path,
.design-zone-path:hover {
  fill-opacity: 0.22;
  stroke-width: 2.8;
  stroke-dasharray: none;
}

.design-zone-label {
  font-size: 12px;
  font-weight: 700;
  fill: #431407;
  paint-order: stroke;
  stroke: rgba(255, 255, 255, 0.9);
  stroke-width: 3px;
  pointer-events: none;
}

.zone-handle {
  pointer-events: auto;
  cursor: move;
  stroke: #fff;
  stroke-width: 2;
}

.zone-handle.vertex,
.zone-handle.radius {
  fill: #ea580c;
}

.zone-handle.midpoint {
  fill: #fb923c;
  fill-opacity: 0.78;
  cursor: copy;
}

.zone-handle.center {
  fill: #0f172a;
}

.zone-handle.inner-radius {
  fill: #2563eb;
}

.zone-handle.angle {
  fill: #7c3aed;
}

.zone-draft-path {
  fill: rgba(234, 88, 12, 0.14);
  stroke: #ea580c;
  stroke-width: 2;
  stroke-dasharray: 6 4;
}

.zone-draft-point {
  fill: #ea580c;
  stroke: #fff;
  stroke-width: 2;
}

/* Sub-Baum OBB Transform Gizmo */
.subtree-transform-controls {
  position: absolute;
  pointer-events: none;
  z-index: 48;
  overflow: visible;
}

.subtree-obb-outline {
  fill: none;
  stroke: #0d9488;
  stroke-width: 2;
  stroke-dasharray: 5 3;
}

.subtree-pivot-dot {
  fill: #0f766e;
  stroke: #fff;
  stroke-width: 1.5;
}

.subtree-scale-handle {
  pointer-events: auto;
  cursor: nwse-resize;
  fill: #fff;
  stroke: #0d9488;
  stroke-width: 2.2;
}

.subtree-transform-bar {
  position: absolute;
  transform: translate(-50%, -100%);
  z-index: 62;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 5px 9px;
  border-radius: 8px;
  background: #0f172a;
  color: #f8fafc;
  box-shadow: 0 10px 26px rgba(15, 23, 42, 0.35);
  font-size: 11px;
  white-space: nowrap;
  pointer-events: auto;
}

.stb-title {
  font-weight: 700;
  color: #5eead4;
}

.stb-metrics {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  color: #cbd5e1;
  font-size: 10.5px;
}
</style>
