<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount, watch } from 'vue';
import * as d3 from 'd3';
import type { SankeyData, SankeyNodeData } from '../../../composables/useVisualStatistics';

const props = withDefaults(
  defineProps<{
    data: SankeyData;
    columnHeaders: string[];
    otherLabel?: string;
    height?: number;
    emptyText?: string;
    personsUnit?: string;
  }>(),
  {
    otherLabel: 'Weitere',
    height: 380,
    emptyText: 'Keine Daten vorhanden',
    personsUnit: 'Personen',
  }
);

const emit = defineEmits<{
  (e: 'select', payload: { label: string; personIds: string[] }): void;
}>();

const containerRef = ref<HTMLDivElement | null>(null);
const tooltip = ref<{ visible: boolean; x: number; y: number; text: string }>({
  visible: false,
  x: 0,
  y: 0,
  text: '',
});

const COL_COLORS = ['#2563eb', '#f59e0b', '#10b981'];

let resizeObserver: ResizeObserver | null = null;

function resolveLabel(raw: string, isOther?: boolean): string {
  return isOther || raw === '__other__' ? props.otherLabel : raw;
}

function renderChart() {
  const container = containerRef.value;
  if (!container) return;

  d3.select(container).selectAll('svg').remove();
  if (!props.data || props.data.nodes.length === 0 || props.data.links.length === 0) return;

  const width = Math.max(container.clientWidth || 620, 340);
  const height = props.height;
  const margin = { top: 28, right: 120, bottom: 16, left: 120 };
  const innerW = Math.max(width - margin.left - margin.right, 140);
  const innerH = Math.max(height - margin.top - margin.bottom, 160);
  const nodeWidth = 14;
  const nodePadding = 10;

  const numCols = Math.max(2, props.data.columns);
  const colX = (col: number) =>
    numCols === 1 ? 0 : (col / (numCols - 1)) * (innerW - nodeWidth);

  // Group nodes by column and compute deterministic vertical layout
  const byCol: SankeyNodeData[][] = Array.from({ length: numCols }, () => []);
  for (const n of props.data.nodes) {
    if (n.column >= 0 && n.column < numCols) byCol[n.column].push(n);
  }

  // Scale factor k = pixels per unit value across all columns so ribbons match heights
  let k = Infinity;
  for (let c = 0; c < numCols; c++) {
    const colNodes = byCol[c];
    if (colNodes.length === 0) continue;
    const sumVal = colNodes.reduce((acc, n) => acc + n.value, 0);
    const availH = Math.max(20, innerH - Math.max(0, colNodes.length - 1) * nodePadding);
    if (sumVal > 0) {
      k = Math.min(k, availH / sumVal);
    }
  }
  if (!Number.isFinite(k) || k <= 0) k = 1;

  interface LayoutNode extends SankeyNodeData {
    x0: number;
    x1: number;
    y0: number;
    y1: number;
    outOffset: number;
    inOffset: number;
  }

  const layoutNodeMap = new Map<string, LayoutNode>();
  const layoutNodes: LayoutNode[] = [];

  for (let c = 0; c < numCols; c++) {
    const colNodes = byCol[c];
    const totalHeight =
      colNodes.reduce((acc, n) => acc + Math.max(4, n.value * k), 0) +
      Math.max(0, colNodes.length - 1) * nodePadding;
    let yCursor = Math.max(0, (innerH - totalHeight) / 2);
    const x0 = colX(c);
    for (const n of colNodes) {
      const h = Math.max(4, n.value * k);
      const ln: LayoutNode = {
        ...n,
        x0,
        x1: x0 + nodeWidth,
        y0: yCursor,
        y1: yCursor + h,
        outOffset: 0,
        inOffset: 0,
      };
      layoutNodeMap.set(n.id, ln);
      layoutNodes.push(ln);
      yCursor += h + nodePadding;
    }
  }

  // Compute ribbon coordinates sorted by target y0 to minimize crossings
  const sortedLinks = [...props.data.links].sort((a, b) => {
    const sa = layoutNodeMap.get(a.source);
    const sb = layoutNodeMap.get(b.source);
    const ta = layoutNodeMap.get(a.target);
    const tb = layoutNodeMap.get(b.target);
    return (sa?.y0 ?? 0) - (sb?.y0 ?? 0) || (ta?.y0 ?? 0) - (tb?.y0 ?? 0);
  });

  interface LayoutLink {
    source: LayoutNode;
    target: LayoutNode;
    value: number;
    strokeWidth: number;
    sy: number;
    ty: number;
    personIds: string[];
    sourceLabel: string;
    targetLabel: string;
  }

  const layoutLinks: LayoutLink[] = [];
  for (const l of sortedLinks) {
    const src = layoutNodeMap.get(l.source);
    const tgt = layoutNodeMap.get(l.target);
    if (!src || !tgt) continue;
    const w = Math.max(1.5, l.value * k);
    const sy = Math.min(src.y1 - w / 2, src.y0 + src.outOffset + w / 2);
    const ty = Math.min(tgt.y1 - w / 2, tgt.y0 + tgt.inOffset + w / 2);
    src.outOffset += w;
    tgt.inOffset += w;
    layoutLinks.push({
      source: src,
      target: tgt,
      value: l.value,
      strokeWidth: w,
      sy,
      ty,
      personIds: l.personIds,
      sourceLabel: resolveLabel(l.sourceLabel, src.isOther),
      targetLabel: resolveLabel(l.targetLabel, tgt.isOther),
    });
  }

  const svg = d3
    .select(container)
    .append('svg')
    .attr('width', width)
    .attr('height', height);

  const g = svg.append('g').attr('transform', `translate(${margin.left},${margin.top})`);

  // Column headers
  for (let c = 0; c < numCols; c++) {
    const hdr = props.columnHeaders[c] ?? '';
    g.append('text')
      .attr('x', colX(c) + nodeWidth / 2)
      .attr('y', -10)
      .attr('text-anchor', 'middle')
      .style('font-size', '11px')
      .style('font-weight', '700')
      .style('fill', '#475569')
      .text(hdr);
  }

  const linkGen = d3
    .linkHorizontal<LayoutLink, { x: number; y: number }>()
    .source((d) => ({ x: d.source.x1, y: d.sy }))
    .target((d) => ({ x: d.target.x0, y: d.ty }))
    .x((p) => p.x)
    .y((p) => p.y);

  const linkPaths = g
    .append('g')
    .selectAll('path')
    .data(layoutLinks)
    .enter()
    .append('path')
    .attr('d', (d) => linkGen(d) || '')
    .attr('fill', 'none')
    .attr('stroke', (d) => COL_COLORS[d.source.column % COL_COLORS.length])
    .attr('stroke-opacity', 0.34)
    .attr('stroke-width', (d) => d.strokeWidth)
    .style('cursor', 'pointer');

  const nodeRects = g
    .append('g')
    .selectAll('rect')
    .data(layoutNodes)
    .enter()
    .append('rect')
    .attr('x', (d) => d.x0)
    .attr('y', (d) => d.y0)
    .attr('width', nodeWidth)
    .attr('height', (d) => Math.max(4, d.y1 - d.y0))
    .attr('rx', 3)
    .attr('fill', (d) => (d.isOther ? '#94a3b8' : COL_COLORS[d.column % COL_COLORS.length]))
    .style('cursor', 'pointer');

  // Node labels
  g.append('g')
    .selectAll('text')
    .data(layoutNodes)
    .enter()
    .append('text')
    .attr('x', (d) => {
      if (d.column === 0) return d.x0 - 6;
      if (d.column === numCols - 1) return d.x1 + 6;
      return d.x1 + 6;
    })
    .attr('y', (d) => (d.y0 + d.y1) / 2)
    .attr('dy', '0.35em')
    .attr('text-anchor', (d) => (d.column === 0 ? 'end' : 'start'))
    .style('font-size', '11px')
    .style('font-weight', '600')
    .style('fill', '#334155')
    .style('pointer-events', 'none')
    .text((d) => {
      const lbl = resolveLabel(d.label, d.isOther);
      const short = lbl.length > 15 ? lbl.slice(0, 14) + '…' : lbl;
      return `${short} (${d.value})`;
    });

  // Hover & click interactions
  linkPaths
    .on('mouseenter', (event, d) => {
      linkPaths.attr('stroke-opacity', (l) => (l === d ? 0.8 : 0.1));
      tooltip.value = {
        visible: true,
        x: event.offsetX + 12,
        y: event.offsetY - 12,
        text: `${d.sourceLabel} → ${d.targetLabel}: ${d.value} ${props.personsUnit}`,
      };
    })
    .on('mousemove', (event) => {
      tooltip.value.x = event.offsetX + 12;
      tooltip.value.y = event.offsetY - 12;
    })
    .on('mouseleave', () => {
      linkPaths.attr('stroke-opacity', 0.34);
      tooltip.value.visible = false;
    })
    .on('click', (_, d) => {
      emit('select', { label: `${d.sourceLabel} → ${d.targetLabel}`, personIds: d.personIds });
    });

  nodeRects
    .on('mouseenter', (event, d) => {
      linkPaths.attr('stroke-opacity', (l) =>
        l.source.id === d.id || l.target.id === d.id ? 0.78 : 0.1
      );
      const lbl = resolveLabel(d.label, d.isOther);
      tooltip.value = {
        visible: true,
        x: event.offsetX + 12,
        y: event.offsetY - 12,
        text: `${lbl}: ${d.personIds.length} ${props.personsUnit}`,
      };
    })
    .on('mousemove', (event) => {
      tooltip.value.x = event.offsetX + 12;
      tooltip.value.y = event.offsetY - 12;
    })
    .on('mouseleave', () => {
      linkPaths.attr('stroke-opacity', 0.34);
      tooltip.value.visible = false;
    })
    .on('click', (_, d) => {
      const lbl = resolveLabel(d.label, d.isOther);
      emit('select', { label: lbl, personIds: d.personIds });
    });
}

onMounted(() => {
  renderChart();
  if (containerRef.value && typeof ResizeObserver !== 'undefined') {
    resizeObserver = new ResizeObserver(() => renderChart());
    resizeObserver.observe(containerRef.value);
  }
});

onBeforeUnmount(() => {
  resizeObserver?.disconnect();
});

watch(() => [props.data, props.columnHeaders, props.otherLabel], renderChart, { deep: true });
</script>

<template>
  <div class="d3-chart-wrap" ref="containerRef">
    <div v-if="!data || data.nodes.length === 0 || data.links.length === 0" class="chart-empty">
      {{ emptyText }}
    </div>
    <div
      v-if="tooltip.visible"
      class="chart-tooltip"
      :style="{ left: `${tooltip.x}px`, top: `${tooltip.y}px` }"
    >
      {{ tooltip.text }}
    </div>
  </div>
</template>

<style scoped>
.d3-chart-wrap {
  position: relative;
  width: 100%;
  min-height: 180px;
}

.chart-empty {
  padding: 2.2rem 1rem;
  text-align: center;
  color: #94a3b8;
  font-size: 0.85rem;
}

.chart-tooltip {
  position: absolute;
  pointer-events: none;
  background: #0f172a;
  color: #f8fafc;
  font-size: 0.76rem;
  font-weight: 600;
  padding: 0.32rem 0.6rem;
  border-radius: 6px;
  white-space: nowrap;
  z-index: 20;
  box-shadow: 0 4px 12px rgba(15, 23, 42, 0.25);
}
</style>
