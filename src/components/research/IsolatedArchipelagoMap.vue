<script setup lang="ts">
import { computed, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import type { IsolatedBranchDto, IsolatedBranchesResultDto } from '../../types/research';

const props = defineProps<{
  data: IsolatedBranchesResultDto;
  visibleBranches: IsolatedBranchDto[];
  selectedBranchId: number | null;
  formatBranchName: (branch: IsolatedBranchDto) => string;
}>();

const emit = defineEmits<{
  (e: 'select-branch', branchId: number): void;
}>();

const { t } = useI18n();

const hoveredId = ref<string | null>(null);

interface MapNode {
  key: string;
  branchId: number | null;
  kind: 'main' | 'configured' | 'branch' | 'singleton' | 'singleton_cluster' | 'resolved';
  label: string;
  sublabel: string;
  count: number;
  x: number;
  y: number;
  r: number;
  selected: boolean;
  bestScore: number;
}

interface MapBridge {
  key: string;
  fromKey: string;
  toKey: string;
  x1: number;
  y1: number;
  x2: number;
  y2: number;
  kind: 'association' | 'duplicate' | 'relationship';
  score: number;
  branchId: number;
}

const SVG_W = 860;
const SVG_H = 300;
const CX = SVG_W / 2;
const CY = SVG_H / 2;

const layout = computed(() => {
  const nodes: MapNode[] = [];
  const mainCount = Math.max(1, props.data.main_tree_person_count);
  const mainPct =
    props.data.total_persons > 0
      ? Math.round((props.data.main_tree_person_count / props.data.total_persons) * 100)
      : 100;
  const mainR = Math.min(54, Math.max(36, 26 + Math.sqrt(mainCount) * 1.4));

  const mainNode: MapNode = {
    key: 'main',
    branchId: null,
    kind: 'main',
    label: t('research.statMainTree', 'Hauptstamm'),
    sublabel: `${props.data.main_tree_person_count} (${mainPct}%)`,
    count: props.data.main_tree_person_count,
    x: CX,
    y: CY,
    r: mainR,
    selected: false,
    bestScore: 0,
  };
  nodes.push(mainNode);

  // Separate multi-person branches / suggested singletons from large pools of plain singletons
  const directNodes: IsolatedBranchDto[] = [];
  const plainSingletons: IsolatedBranchDto[] = [];

  for (const b of props.visibleBranches) {
    if (b.person_count > 1 || b.is_configured_tree || b.suggested_connections.length > 0 || b.id === props.selectedBranchId) {
      directNodes.push(b);
    } else {
      plainSingletons.push(b);
    }
  }

  // Show individual plain singletons if few; otherwise cluster remaining ones cleanly
  const MAX_INDIVIDUAL_NODES = 24;
  const extraSpace = Math.max(0, MAX_INDIVIDUAL_NODES - directNodes.length);
  const shownBranches = [...directNodes, ...plainSingletons.slice(0, extraSpace)];
  const clusteredSingletons = plainSingletons.slice(extraSpace);

  const itemsToPlace: Array<{ branch?: IsolatedBranchDto; cluster?: IsolatedBranchDto[] }> =
    shownBranches.map(b => ({ branch: b }));
  if (clusteredSingletons.length > 0) {
    itemsToPlace.push({ cluster: clusteredSingletons });
  }

  // Deterministic concentric elliptical layout around main tree (inner ring: items with suggestions)
  const innerRing = itemsToPlace.filter(
    item => item.branch && item.branch.suggested_connections.length > 0
  );
  const outerRing = itemsToPlace.filter(
    item => !(item.branch && item.branch.suggested_connections.length > 0)
  );

  const placeRing = (
    items: typeof itemsToPlace,
    rx: number,
    ry: number,
    angleOffset: number
  ) => {
    const n = items.length;
    if (n === 0) return;
    items.forEach((item, idx) => {
      const angle = angleOffset + (idx / n) * Math.PI * 2;
      const x = Math.max(58, Math.min(SVG_W - 58, CX + Math.cos(angle) * rx));
      const y = Math.max(40, Math.min(SVG_H - 40, CY + Math.sin(angle) * ry));

      if (item.branch) {
        const b = item.branch;
        const r = Math.min(30, Math.max(15, 13 + Math.sqrt(b.person_count) * 3.1));
        const kind: MapNode['kind'] = b.is_configured_tree
          ? 'configured'
          : b.status === 'ignored' || b.status === 'separate'
            ? 'resolved'
            : b.person_count === 1
              ? 'singleton'
              : 'branch';
        const rawLabel = props.formatBranchName(b);
        const shortLabel = rawLabel.length > 18 ? rawLabel.slice(0, 17) + '…' : rawLabel;
        nodes.push({
          key: `b_${b.id}`,
          branchId: b.id,
          kind,
          label: shortLabel,
          sublabel: `${b.person_count}`,
          count: b.person_count,
          x,
          y,
          r,
          selected: b.id === props.selectedBranchId,
          bestScore: b.best_confidence_score,
        });
      } else if (item.cluster) {
        const cnt = item.cluster.length;
        nodes.push({
          key: 'singleton_cluster',
          branchId: item.cluster[0]?.id ?? null,
          kind: 'singleton_cluster',
          label: `+${cnt} ${t('research.statIsolatedIndividuals', 'Einzelpersonen')}`,
          sublabel: String(cnt),
          count: cnt,
          x,
          y,
          r: 22,
          selected: false,
          bestScore: 0,
        });
      }
    });
  };

  if (innerRing.length > 0 && outerRing.length > 0) {
    placeRing(innerRing, 185, 86, -Math.PI / 2);
    placeRing(outerRing, 335, 114, -Math.PI / 2 + 0.35);
  } else if (innerRing.length > 0) {
    placeRing(innerRing, 240, 102, -Math.PI / 2);
  } else {
    placeRing(outerRing, 260, 104, -Math.PI / 2);
  }

  // Light iterative repulsion so no two bubbles overlap
  for (let iter = 0; iter < 18; iter++) {
    for (let i = 1; i < nodes.length; i++) {
      for (let j = i + 1; j < nodes.length; j++) {
        const a = nodes[i];
        const b = nodes[j];
        const dx = b.x - a.x;
        const dy = b.y - a.y;
        const dist = Math.hypot(dx, dy) || 0.1;
        const minDist = a.r + b.r + 18;
        if (dist < minDist) {
          const push = (minDist - dist) * 0.5;
          const ux = dx / dist;
          const uy = dy / dist;
          a.x = Math.max(a.r + 18, Math.min(SVG_W - a.r - 18, a.x - ux * push));
          a.y = Math.max(a.r + 16, Math.min(SVG_H - a.r - 22, a.y - uy * push));
          b.x = Math.max(b.r + 18, Math.min(SVG_W - b.r - 18, b.x + ux * push));
          b.y = Math.max(b.r + 16, Math.min(SVG_H - b.r - 22, b.y + uy * push));
        }
      }
      // Also keep clear of main node
      const a = nodes[i];
      const dx = a.x - mainNode.x;
      const dy = a.y - mainNode.y;
      const dist = Math.hypot(dx, dy) || 0.1;
      const minDist = a.r + mainNode.r + 28;
      if (dist < minDist) {
        const push = minDist - dist;
        a.x = Math.max(a.r + 18, Math.min(SVG_W - a.r - 18, a.x + (dx / dist) * push));
        a.y = Math.max(a.r + 16, Math.min(SVG_H - a.r - 22, a.y + (dy / dist) * push));
      }
    }
  }

  const nodeByKey = new Map<string, MapNode>(nodes.map(n => [n.key, n]));

  // Build dashed bridge edges for best suggestion per target pair
  const bridges: MapBridge[] = [];
  const seenBridgeKeys = new Set<string>();

  for (const b of shownBranches) {
    const fromNode = nodeByKey.get(`b_${b.id}`);
    if (!fromNode) continue;

    // Best main-tree suggestion
    const mainBest = b.suggested_connections.find(c => c.target_scope !== 'isolated_branch');
    if (mainBest) {
      const k = `b_${b.id}__main`;
      if (!seenBridgeKeys.has(k)) {
        seenBridgeKeys.add(k);
        const kind =
          mainBest.suggestion_kind === 'association'
            ? 'association'
            : mainBest.suggestion_kind === 'duplicate'
              ? 'duplicate'
              : 'relationship';
        bridges.push({
          key: k,
          fromKey: fromNode.key,
          toKey: 'main',
          x1: fromNode.x,
          y1: fromNode.y,
          x2: mainNode.x,
          y2: mainNode.y,
          kind,
          score: mainBest.confidence_score,
          branchId: b.id,
        });
      }
    }

    // Island-to-island suggestions
    for (const c of b.suggested_connections) {
      if (c.target_scope === 'isolated_branch' && c.target_branch_id) {
        const targetNode = nodeByKey.get(`b_${c.target_branch_id}`);
        if (!targetNode) continue;
        const lo = Math.min(b.id, c.target_branch_id);
        const hi = Math.max(b.id, c.target_branch_id);
        const k = `b_${lo}__b_${hi}`;
        if (!seenBridgeKeys.has(k)) {
          seenBridgeKeys.add(k);
          const kind =
            c.suggestion_kind === 'association'
              ? 'association'
              : c.suggestion_kind === 'duplicate'
                ? 'duplicate'
                : 'relationship';
          bridges.push({
            key: k,
            fromKey: fromNode.key,
            toKey: targetNode.key,
            x1: fromNode.x,
            y1: fromNode.y,
            x2: targetNode.x,
            y2: targetNode.y,
            kind,
            score: c.confidence_score,
            branchId: b.id,
          });
        }
      }
    }
  }

  return { nodes, bridges };
});

function bridgeStroke(kind: MapBridge['kind']) {
  if (kind === 'association') return '#7c3aed';
  if (kind === 'duplicate') return '#2563eb';
  return '#16a34a';
}

function handleNodeClick(node: MapNode) {
  if (node.branchId !== null) {
    emit('select-branch', node.branchId);
  }
}
</script>

<template>
  <div class="archipelago-wrap">
    <svg
      class="archipelago-svg"
      :viewBox="`0 0 ${SVG_W} ${SVG_H}`"
      preserveAspectRatio="xMidYMid meet"
      role="img"
      :aria-label="t('research.archipelagoTitle', 'Archipel-Übersichtskarte')"
    >
      <!-- Subtle concentric rings background -->
      <ellipse :cx="CX" :cy="CY" rx="185" ry="86" class="ring-guide" />
      <ellipse :cx="CX" :cy="CY" rx="335" ry="114" class="ring-guide" />

      <!-- Dashed suggestion bridges -->
      <g class="bridges-layer">
        <g
          v-for="br in layout.bridges"
          :key="br.key"
          class="bridge-group"
          @click="emit('select-branch', br.branchId)"
        >
          <line
            :x1="br.x1"
            :y1="br.y1"
            :x2="br.x2"
            :y2="br.y2"
            :stroke="bridgeStroke(br.kind)"
            :stroke-width="br.branchId === selectedBranchId ? 2.6 : 1.7"
            :stroke-opacity="br.branchId === selectedBranchId ? 0.95 : 0.6"
            stroke-dasharray="5 4"
          />
          <rect
            :x="(br.x1 + br.x2) / 2 - 17"
            :y="(br.y1 + br.y2) / 2 - 8"
            width="34"
            height="16"
            rx="8"
            fill="#ffffff"
            :stroke="bridgeStroke(br.kind)"
            stroke-width="1"
          />
          <text
            :x="(br.x1 + br.x2) / 2"
            :y="(br.y1 + br.y2) / 2 + 3.5"
            text-anchor="middle"
            class="bridge-label"
            :fill="bridgeStroke(br.kind)"
          >
            {{ br.score }}%
          </text>
        </g>
      </g>

      <!-- Component bubbles -->
      <g class="nodes-layer">
        <g
          v-for="node in layout.nodes"
          :key="node.key"
          class="map-node"
          :class="[`node-${node.kind}`, { 'is-selected': node.selected, 'is-clickable': node.branchId !== null }]"
          @click="handleNodeClick(node)"
          @mouseenter="hoveredId = node.key"
          @mouseleave="hoveredId = null"
        >
          <circle
            v-if="node.selected"
            :cx="node.x"
            :cy="node.y"
            :r="node.r + 5"
            class="selection-halo"
          />
          <circle
            :cx="node.x"
            :cy="node.y"
            :r="node.r"
            class="node-circle"
          />
          <text
            :x="node.x"
            :y="node.y + (node.kind === 'main' ? -2 : 4)"
            text-anchor="middle"
            class="node-count"
          >
            {{ node.kind === 'main' ? node.label : node.sublabel }}
          </text>
          <text
            v-if="node.kind === 'main'"
            :x="node.x"
            :y="node.y + 13"
            text-anchor="middle"
            class="node-sub"
          >
            {{ node.sublabel }}
          </text>
          <text
            v-else
            :x="node.x"
            :y="node.y + node.r + 13"
            text-anchor="middle"
            class="node-caption"
          >
            {{ node.label }}
          </text>
        </g>
      </g>
    </svg>

    <div class="archipelago-legend">
      <span class="legend-item"><i class="dot dot-main"></i> {{ t('research.statMainTree', 'Hauptstamm') }}</span>
      <span class="legend-item"><i class="dot dot-branch"></i> {{ t('research.statIsolatedBranches', 'Isolierte Zweige') }}</span>
      <span class="legend-item"><i class="dot dot-singleton"></i> {{ t('research.statIsolatedIndividuals', 'Einzelpersonen') }}</span>
      <span class="legend-item"><i class="dot dot-configured"></i> {{ t('research.configuredOtherTreeBadge', 'Weiterer Stammbaum') }}</span>
      <span class="legend-sep">|</span>
      <span class="legend-item"><i class="line-swatch line-dup"></i> {{ t('research.kindDuplicate', 'Duplikat') }}</span>
      <span class="legend-item"><i class="line-swatch line-rel"></i> {{ t('research.kindRelationship', 'Verwandtschaft') }}</span>
      <span class="legend-item"><i class="line-swatch line-assoc"></i> {{ t('research.kindAssociation', 'Assoziation') }}</span>
    </div>
  </div>
</template>

<style scoped>
.archipelago-wrap {
  background: linear-gradient(180deg, #f8fafc 0%, #ffffff 100%);
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  padding: 8px 12px 6px 12px;
  margin-bottom: 12px;
}

.archipelago-svg {
  width: 100%;
  height: 230px;
  display: block;
}

.ring-guide {
  fill: none;
  stroke: #e2e8f0;
  stroke-width: 1;
  stroke-dasharray: 3 5;
}

.bridge-group {
  cursor: pointer;
}

.bridge-label {
  font-size: 9px;
  font-weight: 700;
  pointer-events: none;
}

.map-node.is-clickable {
  cursor: pointer;
}

.selection-halo {
  fill: none;
  stroke: #2563eb;
  stroke-width: 2.2;
  stroke-dasharray: 4 3;
}

.node-circle {
  transition: transform 0.15s ease, filter 0.15s ease;
}

.map-node.is-clickable:hover .node-circle {
  filter: brightness(0.95);
}

.node-main .node-circle {
  fill: #dcfce7;
  stroke: #16a34a;
  stroke-width: 2.4;
}
.node-main .node-count {
  font-size: 11px;
  font-weight: 800;
  fill: #14532d;
}
.node-main .node-sub {
  font-size: 10px;
  font-weight: 600;
  fill: #15803d;
}

.node-branch .node-circle {
  fill: #fef3c7;
  stroke: #d97706;
  stroke-width: 2;
}
.node-branch .node-count {
  font-size: 11px;
  font-weight: 800;
  fill: #92400e;
}

.node-singleton .node-circle,
.node-singleton_cluster .node-circle {
  fill: #dbeafe;
  stroke: #2563eb;
  stroke-width: 1.8;
}
.node-singleton .node-count,
.node-singleton_cluster .node-count {
  font-size: 10.5px;
  font-weight: 700;
  fill: #1e40af;
}

.node-configured .node-circle {
  fill: #ccfbf1;
  stroke: #0d9488;
  stroke-width: 2;
  stroke-dasharray: 4 2;
}
.node-configured .node-count {
  font-size: 11px;
  font-weight: 800;
  fill: #115e59;
}

.node-resolved .node-circle {
  fill: #f1f5f9;
  stroke: #94a3b8;
  stroke-width: 1.5;
}
.node-resolved .node-count {
  font-size: 10.5px;
  font-weight: 700;
  fill: #475569;
}

.node-caption {
  font-size: 10px;
  font-weight: 600;
  fill: #334155;
  pointer-events: none;
}

.archipelago-legend {
  display: flex;
  align-items: center;
  justify-content: center;
  flex-wrap: wrap;
  gap: 12px;
  padding-top: 6px;
  border-top: 1px solid #f1f5f9;
  font-size: 0.72rem;
  color: #475569;
}

.legend-item {
  display: inline-flex;
  align-items: center;
  gap: 5px;
}

.legend-sep {
  color: #cbd5e1;
}

.dot {
  display: inline-block;
  width: 9px;
  height: 9px;
  border-radius: 50%;
}
.dot-main { background: #dcfce7; border: 1.5px solid #16a34a; }
.dot-branch { background: #fef3c7; border: 1.5px solid #d97706; }
.dot-singleton { background: #dbeafe; border: 1.5px solid #2563eb; }
.dot-configured { background: #ccfbf1; border: 1.5px solid #0d9488; }

.line-swatch {
  display: inline-block;
  width: 16px;
  height: 0;
  border-top: 2px dashed;
}
.line-dup { border-color: #2563eb; }
.line-rel { border-color: #16a34a; }
.line-assoc { border-color: #7c3aed; }
</style>
