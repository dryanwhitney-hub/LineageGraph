<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import * as d3 from 'd3';
import type { BranchPersonSummary, IsolatedBranchDto } from '../../types/research';

const props = defineProps<{
  branch: IsolatedBranchDto;
  highlightedPersonId?: string | null;
}>();

const emit = defineEmits<{
  (e: 'open-details', personId: string): void;
  (e: 'navigate-tree', personId: string): void;
}>();

const { t } = useI18n();

const svgRef = ref<SVGSVGElement | null>(null);
const gRef = ref<SVGGElement | null>(null);
let zoomBehavior: d3.ZoomBehavior<SVGSVGElement, unknown> | null = null;

const MAX_RENDERED_NODES = 80;
const NODE_W = 148;
const NODE_H = 44;
const SPOUSE_GAP = 22;
const UNIT_GAP = 28;
const ROW_GAP = 54;
const PAD_LEFT = 68;
const PAD_TOP = 26;

function extractYearShort(d: string | null | undefined): string {
  if (!d) return '';
  const m = d.match(/\b(1\d{3}|20\d{2})\b/);
  return m ? m[1] : '';
}

function formatLifespan(p: BranchPersonSummary): string {
  const b = extractYearShort(p.birth_date);
  const d = extractYearShort(p.death_date);
  if (b && d) return `${b}–${d}`;
  if (b) return `*${b}`;
  if (d) return `†${d}`;
  return '';
}

function truncateName(name: string, maxLen = 19): string {
  if (name.length <= maxLen) return name;
  return name.slice(0, maxLen - 1) + '…';
}

interface PositionedNode {
  person: BranchPersonSummary;
  x: number;
  y: number;
  isRoot: boolean;
}

interface PositionedSpouseLine {
  key: string;
  x1: number;
  y1: number;
  x2: number;
  y2: number;
  mx: number;
  my: number;
}

interface PositionedChildPath {
  key: string;
  d: string;
}

const graphData = computed(() => {
  const isCapped = props.branch.persons.length > MAX_RENDERED_NODES;
  const visiblePersons = isCapped
    ? props.branch.persons.slice(0, MAX_RENDERED_NODES)
    : props.branch.persons;
  const visibleIds = new Set(visiblePersons.map(p => p.id));
  const rootIds = new Set(props.branch.root_ancestors.map(r => r.id));

  // Spouse adjacency within visible persons
  const spouseAdj = new Map<string, Set<string>>();
  for (const e of props.branch.edges) {
    if (e.kind === 'spouse' && visibleIds.has(e.from_id) && visibleIds.has(e.to_id)) {
      if (!spouseAdj.has(e.from_id)) spouseAdj.set(e.from_id, new Set());
      if (!spouseAdj.has(e.to_id)) spouseAdj.set(e.to_id, new Set());
      spouseAdj.get(e.from_id)!.add(e.to_id);
      spouseAdj.get(e.to_id)!.add(e.from_id);
    }
  }

  // Group persons by generation_in_branch
  const byGen = new Map<number, BranchPersonSummary[]>();
  for (const p of visiblePersons) {
    const g = p.generation_in_branch ?? 0;
    if (!byGen.has(g)) byGen.set(g, []);
    byGen.get(g)!.push(p);
  }
  const gens = Array.from(byGen.keys()).sort((a, b) => a - b);

  // Pair spouses in the same generation into adjacent visual units
  const posMap = new Map<string, PositionedNode>();
  const rowLabels: Array<{ gen: number; y: number }> = [];
  let maxRowWidth = 0;

  gens.forEach((gen, rowIdx) => {
    const rowPersons = byGen.get(gen) || [];
    const placed = new Set<string>();
    const units: BranchPersonSummary[][] = [];

    for (const p of rowPersons) {
      if (placed.has(p.id)) continue;
      const unit: BranchPersonSummary[] = [p];
      placed.add(p.id);
      const sps = spouseAdj.get(p.id);
      if (sps) {
        for (const spId of sps) {
          if (placed.has(spId)) continue;
          const spObj = rowPersons.find(cand => cand.id === spId);
          if (spObj) {
            unit.push(spObj);
            placed.add(spObj.id);
          }
        }
      }
      units.push(unit);
    }

    const rowWidth = units.reduce((acc, u, idx) => {
      const uw = u.length * NODE_W + Math.max(0, u.length - 1) * SPOUSE_GAP;
      return acc + uw + (idx > 0 ? UNIT_GAP : 0);
    }, 0);
    maxRowWidth = Math.max(maxRowWidth, rowWidth);

    const y = PAD_TOP + rowIdx * (NODE_H + ROW_GAP);
    rowLabels.push({ gen, y: y + NODE_H / 2 });

    let cursorX = PAD_LEFT;
    for (const u of units) {
      u.forEach((p, idxInUnit) => {
        posMap.set(p.id, {
          person: p,
          x: cursorX,
          y,
          isRoot: rootIds.has(p.id),
        });
        cursorX += NODE_W + (idxInUnit < u.length - 1 ? SPOUSE_GAP : 0);
      });
      cursorX += UNIT_GAP;
    }
  });

  // Center narrower rows relative to widest row
  for (const gen of gens) {
    const rowPersons = byGen.get(gen) || [];
    if (rowPersons.length === 0) continue;
    let minX = Infinity;
    let maxX = -Infinity;
    for (const p of rowPersons) {
      const pos = posMap.get(p.id);
      if (pos) {
        minX = Math.min(minX, pos.x);
        maxX = Math.max(maxX, pos.x + NODE_W);
      }
    }
    const rowW = maxX - minX;
    const shift = Math.max(0, (maxRowWidth - rowW) / 2);
    if (shift > 1) {
      for (const p of rowPersons) {
        const pos = posMap.get(p.id);
        if (pos) pos.x += shift;
      }
    }
  }

  // Spouse horizontal bars & couple midpoint map
  const spouseLines: PositionedSpouseLine[] = [];
  const coupleMidpoint = new Map<string, { x: number; y: number }>();

  for (const e of props.branch.edges) {
    if (e.kind !== 'spouse') continue;
    const a = posMap.get(e.from_id);
    const b = posMap.get(e.to_id);
    if (!a || !b) continue;
    const left = a.x <= b.x ? a : b;
    const right = a.x <= b.x ? b : a;
    const x1 = left.x + NODE_W;
    const y1 = left.y + NODE_H / 2;
    const x2 = right.x;
    const y2 = right.y + NODE_H / 2;
    const mx = (x1 + x2) / 2;
    const my = (y1 + y2) / 2;
    spouseLines.push({ key: `${e.from_id}_${e.to_id}`, x1, y1, x2, y2, mx, my });
    const ck = e.from_id < e.to_id ? `${e.from_id}|${e.to_id}` : `${e.to_id}|${e.from_id}`;
    coupleMidpoint.set(ck, { x: mx, y: my });
  }

  // Group parents per child so children with two parents branch cleanly from couple midpoint
  const parentsByChild = new Map<string, string[]>();
  for (const e of props.branch.edges) {
    if (e.kind !== 'parent_child') continue;
    if (!posMap.has(e.from_id) || !posMap.has(e.to_id)) continue;
    if (!parentsByChild.has(e.to_id)) parentsByChild.set(e.to_id, []);
    parentsByChild.get(e.to_id)!.push(e.from_id);
  }

  const childPaths: PositionedChildPath[] = [];
  parentsByChild.forEach((parents, childId) => {
    const childPos = posMap.get(childId);
    if (!childPos) return;
    const cx = childPos.x + NODE_W / 2;
    const cy = childPos.y;

    let origin: { x: number; y: number } | null = null;
    if (parents.length >= 2) {
      const p1 = parents[0];
      const p2 = parents[1];
      const ck = p1 < p2 ? `${p1}|${p2}` : `${p2}|${p1}`;
      const mid = coupleMidpoint.get(ck);
      if (mid) {
        origin = mid;
      }
    }

    if (origin) {
      const midY = origin.y + (cy - origin.y) * 0.55;
      childPaths.push({
        key: `couple_${childId}`,
        d: `M ${origin.x} ${origin.y} V ${midY} H ${cx} V ${cy}`,
      });
    } else {
      for (const pid of parents) {
        const pPos = posMap.get(pid);
        if (!pPos) continue;
        const px = pPos.x + NODE_W / 2;
        const py = pPos.y + NODE_H;
        const midY = py + (cy - py) * 0.5;
        childPaths.push({
          key: `${pid}_${childId}`,
          d: `M ${px} ${py} V ${midY} H ${cx} V ${cy}`,
        });
      }
    }
  });

  const contentW = Math.max(420, PAD_LEFT + maxRowWidth + 32);
  const contentH = Math.max(150, PAD_TOP + gens.length * (NODE_H + ROW_GAP) - ROW_GAP + 28);

  return {
    isCapped,
    totalCount: props.branch.persons.length,
    nodes: Array.from(posMap.values()),
    rowLabels,
    spouseLines,
    childPaths,
    contentW,
    contentH,
  };
});

function fitToView() {
  if (!svgRef.value || !zoomBehavior) return;
  const svgEl = svgRef.value;
  const rect = svgEl.getBoundingClientRect();
  const vw = Math.max(300, rect.width || 620);
  const vh = Math.max(180, rect.height || 240);
  const { contentW, contentH } = graphData.value;

  const scale = Math.min(1.05, Math.min((vw - 20) / contentW, (vh - 16) / contentH));
  const tx = (vw - contentW * scale) / 2;
  const ty = Math.max(8, (vh - contentH * scale) / 2);

  d3.select(svgEl).call(zoomBehavior.transform, d3.zoomIdentity.translate(tx, ty).scale(scale));
}

onMounted(() => {
  if (!svgRef.value || !gRef.value) return;
  const svgSel = d3.select(svgRef.value);
  const gSel = d3.select(gRef.value);

  zoomBehavior = d3
    .zoom<SVGSVGElement, unknown>()
    .scaleExtent([0.35, 2.2])
    .on('zoom', event => {
      gSel.attr('transform', event.transform.toString());
    });

  svgSel.call(zoomBehavior);
  requestAnimationFrame(fitToView);
});

watch(
  () => props.branch.id,
  () => {
    requestAnimationFrame(fitToView);
  }
);

onBeforeUnmount(() => {
  if (svgRef.value) {
    d3.select(svgRef.value).on('.zoom', null);
  }
});
</script>

<template>
  <div class="mini-graph-container">
    <div class="mini-graph-bar">
      <span class="mini-graph-title">
        🌳 {{ t('research.miniGraphTitle', 'Struktur-Vorschau der Verwandtschafts-Insel') }}
      </span>
      <div class="mini-graph-controls">
        <span v-if="graphData.isCapped" class="mini-graph-cap-hint">
          {{ t('research.miniGraphCapped', { shown: MAX_RENDERED_NODES, total: graphData.totalCount }) }}
        </span>
        <button
          type="button"
          class="btn-mini-fit"
          @click="fitToView"
          :title="t('research.miniGraphFit', 'Ansicht einpassen')"
        >
          ⊡ {{ t('research.miniGraphFit', 'Einpassen') }}
        </button>
        <button
          v-if="graphData.isCapped"
          type="button"
          class="btn-mini-fit"
          @click="emit('navigate-tree', branch.root_ancestors[0]?.id || branch.persons[0]?.id)"
        >
          🌳 {{ t('research.jumpTree', 'Im Baum zeigen') }}
        </button>
      </div>
    </div>

    <div class="mini-graph-canvas-wrap">
      <svg ref="svgRef" class="mini-graph-svg">
        <g ref="gRef">
          <!-- Generation row guides -->
          <g class="gen-labels">
            <g v-for="rl in graphData.rowLabels" :key="rl.gen">
              <line
                :x1="PAD_LEFT - 10"
                :x2="graphData.contentW - 12"
                :y1="rl.y"
                :y2="rl.y"
                class="gen-guide-line"
              />
              <text x="10" :y="rl.y + 4" class="gen-label-text">
                {{ t('research.miniGraphGenShort', { gen: rl.gen + 1 }) }}
              </text>
            </g>
          </g>

          <!-- Parent-child orthogonal connectors -->
          <g class="edges-pc">
            <path
              v-for="cp in graphData.childPaths"
              :key="cp.key"
              :d="cp.d"
              class="pc-path"
            />
          </g>

          <!-- Spouse connectors -->
          <g class="edges-spouse">
            <g v-for="sl in graphData.spouseLines" :key="sl.key">
              <line :x1="sl.x1" :y1="sl.y1" :x2="sl.x2" :y2="sl.y2" class="spouse-line" />
              <circle :cx="sl.mx" :cy="sl.my" r="7" class="spouse-pill-bg" />
              <text :x="sl.mx" :y="sl.my + 3.5" text-anchor="middle" class="spouse-pill-icon">∞</text>
            </g>
          </g>

          <!-- Person cards -->
          <g class="nodes-persons">
            <g
              v-for="node in graphData.nodes"
              :key="node.person.id"
              class="person-node"
              :class="{
                'is-root': node.isRoot,
                'is-married-in': node.person.is_married_in,
                'is-highlighted': highlightedPersonId === node.person.id,
              }"
              :transform="`translate(${node.x}, ${node.y})`"
              @click.stop="emit('open-details', node.person.id)"
            >
              <title>{{ node.person.name }} ({{ node.person.id }})</title>
              <!-- Missing parents subtle indicator on apex roots -->
              <g v-if="node.isRoot" :transform="`translate(${NODE_W / 2}, -9)`">
                <circle r="7" class="missing-parent-dot" />
                <text y="3" text-anchor="middle" class="missing-parent-q">?</text>
              </g>
              <rect
                :width="NODE_W"
                :height="NODE_H"
                rx="7"
                class="node-rect"
              />
              <circle
                cx="13"
                cy="16"
                r="4"
                class="sex-dot"
                :class="node.person.sex === 'F' ? 'sex-f' : node.person.sex === 'M' ? 'sex-m' : 'sex-u'"
              />
              <text x="23" y="19" class="node-name">
                {{ truncateName(node.person.name) }}
              </text>
              <text x="23" y="34" class="node-meta">
                {{ formatLifespan(node.person) || node.person.id }}
              </text>
            </g>
          </g>
        </g>
      </svg>
    </div>

    <div class="mini-graph-legend">
      <span><i class="lg-box lg-root"></i> {{ t('research.rootAncestorsShort', 'Spitzenahn (Eltern offen ?)') }}</span>
      <span><i class="lg-box lg-married"></i> {{ t('research.marriedInShort', 'Angeheiratet') }}</span>
      <span v-if="highlightedPersonId"><i class="lg-box lg-hi"></i> {{ t('research.highlightedCandidate', 'Kandidat im Fokus') }}</span>
      <span class="mini-graph-hint-right">{{ t('research.miniGraphPanZoomHint', 'Ziehen & Scrollen zum Zoomen · Klick öffnet Details') }}</span>
    </div>
  </div>
</template>

<style scoped>
.mini-graph-container {
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  background: #ffffff;
  overflow: hidden;
}

.mini-graph-bar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 8px;
  padding: 6px 10px;
  background: #f8fafc;
  border-bottom: 1px solid #e2e8f0;
  flex-wrap: wrap;
}

.mini-graph-title {
  font-size: 0.78rem;
  font-weight: 700;
  color: #334155;
}

.mini-graph-controls {
  display: flex;
  align-items: center;
  gap: 6px;
}

.mini-graph-cap-hint {
  font-size: 0.72rem;
  color: #b45309;
  background: #fef3c7;
  padding: 1px 6px;
  border-radius: 4px;
}

.btn-mini-fit {
  padding: 2px 8px;
  font-size: 0.72rem;
  font-weight: 600;
  color: #334155;
  background: #ffffff;
  border: 1px solid #cbd5e1;
  border-radius: 4px;
  cursor: pointer;
}
.btn-mini-fit:hover {
  background: #f1f5f9;
}

.mini-graph-canvas-wrap {
  width: 100%;
  height: 235px;
  background: radial-gradient(circle at 1px 1px, #e2e8f0 1px, transparent 0);
  background-size: 18px 18px;
  background-color: #fcfdff;
}

.mini-graph-svg {
  width: 100%;
  height: 100%;
  display: block;
  cursor: grab;
}
.mini-graph-svg:active {
  cursor: grabbing;
}

.gen-guide-line {
  stroke: #f1f5f9;
  stroke-width: 1;
}

.gen-label-text {
  font-size: 10px;
  font-weight: 700;
  fill: #94a3b8;
}

.pc-path {
  fill: none;
  stroke: #94a3b8;
  stroke-width: 1.6;
}

.spouse-line {
  stroke: #d97706;
  stroke-width: 1.8;
}

.spouse-pill-bg {
  fill: #fffbeb;
  stroke: #f59e0b;
  stroke-width: 1;
}

.spouse-pill-icon {
  font-size: 10px;
  font-weight: 700;
  fill: #b45309;
}

.person-node {
  cursor: pointer;
}

.node-rect {
  fill: #ffffff;
  stroke: #cbd5e1;
  stroke-width: 1.5;
  transition: stroke 0.15s ease, fill 0.15s ease;
}

.person-node:hover .node-rect {
  stroke: #2563eb;
  fill: #f8fafc;
}

.person-node.is-root .node-rect {
  fill: #fefce8;
  stroke: #eab308;
  stroke-width: 1.8;
}

.person-node.is-married-in .node-rect {
  fill: #f8fafc;
  stroke: #94a3b8;
  stroke-dasharray: 4 2;
}

.person-node.is-highlighted .node-rect {
  fill: #eff6ff;
  stroke: #2563eb;
  stroke-width: 2.6;
}

.missing-parent-dot {
  fill: #fef3c7;
  stroke: #d97706;
  stroke-width: 1;
}
.missing-parent-q {
  font-size: 9px;
  font-weight: 800;
  fill: #b45309;
}

.sex-dot.sex-m { fill: #3b82f6; }
.sex-dot.sex-f { fill: #ec4899; }
.sex-dot.sex-u { fill: #94a3b8; }

.node-name {
  font-size: 11px;
  font-weight: 700;
  fill: #0f172a;
  pointer-events: none;
}

.node-meta {
  font-size: 9.5px;
  fill: #64748b;
  pointer-events: none;
}

.mini-graph-legend {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 12px;
  padding: 5px 10px;
  background: #f8fafc;
  border-top: 1px solid #f1f5f9;
  font-size: 0.71rem;
  color: #64748b;
}

.mini-graph-hint-right {
  margin-left: auto;
  font-style: italic;
}

.lg-box {
  display: inline-block;
  width: 10px;
  height: 10px;
  border-radius: 3px;
  vertical-align: -1px;
  margin-right: 3px;
}
.lg-root { background: #fefce8; border: 1.5px solid #eab308; }
.lg-married { background: #f8fafc; border: 1.5px dashed #94a3b8; }
.lg-hi { background: #eff6ff; border: 2px solid #2563eb; }
</style>
