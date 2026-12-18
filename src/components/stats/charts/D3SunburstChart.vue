<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount, watch } from 'vue';
import * as d3 from 'd3';
import type { SunburstColorMode, SunburstNodeData } from '../../../composables/useVisualStatistics';

const props = withDefaults(
  defineProps<{
    root: SunburstNodeData | null;
    colorMode?: SunburstColorMode;
    halfCircle?: boolean;
    height?: number;
    emptyText?: string;
    gapLabel?: string;
    yearsUnit?: string;
  }>(),
  {
    colorMode: 'implex',
    halfCircle: false,
    height: 430,
    emptyText: 'Keine Daten vorhanden',
    gapLabel: 'Unbekannt',
    yearsUnit: 'J.',
  }
);

const emit = defineEmits<{
  (e: 'select', payload: { label: string; personIds: string[] }): void;
  (e: 'focus-person', personId: string): void;
}>();

const containerRef = ref<HTMLDivElement | null>(null);
const tooltip = ref<{ visible: boolean; x: number; y: number; text: string }>({
  visible: false,
  x: 0,
  y: 0,
  text: '',
});

const IMPLEX_ACCENTS = [
  '#e11d48',
  '#d97706',
  '#9333ea',
  '#059669',
  '#0284c7',
  '#ea580c',
  '#c026d3',
  '#16a34a',
];

const GEN_PALETTE = [
  '#1e3a8a',
  '#2563eb',
  '#3b82f6',
  '#60a5fa',
  '#0ea5e9',
  '#14b8a6',
  '#10b981',
  '#84cc16',
  '#eab308',
];

const COMPLETENESS_COLORS = ['#ef4444', '#f97316', '#eab308', '#84cc16', '#16a34a'];

let resizeObserver: ResizeObserver | null = null;

function nodeFill(d: SunburstNodeData): string {
  if (d.isGap) return '#e2e8f0';
  if (d.depth === 0) return '#0f172a';

  switch (props.colorMode) {
    case 'implex':
      if (d.implexGroup !== null) {
        return IMPLEX_ACCENTS[d.implexGroup % IMPLEX_ACCENTS.length];
      }
      return d.sex === 'F' ? '#93c5fd' : '#60a5fa';
    case 'completeness':
      return COMPLETENESS_COLORS[Math.min(4, Math.max(0, d.completeness))];
    case 'lifespan': {
      if (d.lifespan === null) return '#cbd5e1';
      const scale = d3.scaleSequential(d3.interpolateYlGnBu).domain([0, 90]);
      return scale(Math.min(90, Math.max(0, d.lifespan)));
    }
    case 'branch':
      return d.branchColor || '#94a3b8';
    case 'generation':
    default:
      return GEN_PALETTE[d.depth % GEN_PALETTE.length];
  }
}

function renderChart() {
  const container = containerRef.value;
  if (!container) return;

  d3.select(container).selectAll('svg').remove();
  if (!props.root) return;

  const width = Math.max(container.clientWidth || 520, 280);
  const height = props.halfCircle ? Math.min(props.height, Math.round(width * 0.56)) : props.height;
  const radius = props.halfCircle
    ? Math.min(width / 2 - 16, height - 24)
    : Math.min(width, height) / 2 - 16;

  const hierarchy = d3
    .hierarchy<SunburstNodeData>(props.root)
    .sum((d) => (d.children && d.children.length > 0 ? 0 : d.value ?? 1));

  const angleSpan = props.halfCircle ? Math.PI : 2 * Math.PI;
  const partition = d3.partition<SunburstNodeData>().size([angleSpan, radius]);
  const rootNode = partition(hierarchy);

  const startOffset = props.halfCircle ? -Math.PI / 2 : 0;

  const arc = d3
    .arc<d3.HierarchyRectangularNode<SunburstNodeData>>()
    .startAngle((d) => d.x0 + startOffset)
    .endAngle((d) => d.x1 + startOffset)
    .padAngle((d) => Math.min((d.x1 - d.x0) / 2, 0.006))
    .padRadius(radius / 2)
    .innerRadius((d) => Math.max(0, d.y0))
    .outerRadius((d) => Math.max(d.y0, d.y1 - 1.5));

  const svg = d3
    .select(container)
    .append('svg')
    .attr('width', width)
    .attr('height', height);

  const cx = width / 2;
  const cy = props.halfCircle ? height - 14 : height / 2;
  const g = svg.append('g').attr('transform', `translate(${cx},${cy})`);

  const nodes = rootNode.descendants();

  g.selectAll('path')
    .data(nodes)
    .enter()
    .append('path')
    .attr('d', arc)
    .attr('fill', (d) => nodeFill(d.data))
    .attr('stroke', '#ffffff')
    .attr('stroke-width', 1)
    .style('cursor', (d) => (d.data.isGap ? 'default' : 'pointer'))
    .on('mouseenter', function (event, d) {
      if (!d.data.isGap) d3.select(this).attr('opacity', 0.82);
      const infoParts: string[] = [
        d.data.isGap ? `${props.gapLabel} (Gen. ${d.data.depth})` : `${d.data.name} (Gen. ${d.data.depth})`,
      ];
      if (!d.data.isGap) {
        if (d.data.lifespan !== null) infoParts.push(`${d.data.lifespan.toFixed(1)} ${props.yearsUnit}`);
        infoParts.push(`${d.data.completeness}/4`);
        if (d.data.implexCount > 1) infoParts.push(`Implex ×${d.data.implexCount}`);
        if (d.data.branchName) infoParts.push(d.data.branchName);
      }
      tooltip.value = {
        visible: true,
        x: event.offsetX + 12,
        y: event.offsetY - 12,
        text: infoParts.join(' · '),
      };
    })
    .on('mousemove', (event) => {
      tooltip.value.x = event.offsetX + 12;
      tooltip.value.y = event.offsetY - 12;
    })
    .on('mouseleave', function () {
      d3.select(this).attr('opacity', 1);
      tooltip.value.visible = false;
    })
    .on('click', (_, d) => {
      if (d.data.isGap || d.data.personIds.length === 0) return;
      emit('select', { label: d.data.name, personIds: d.data.personIds });
    })
    .on('dblclick', (event, d) => {
      event.stopPropagation();
      if (d.data.personId) {
        emit('focus-person', d.data.personId);
      }
    });

  // Labels for sufficiently large arcs
  g.selectAll('text')
    .data(
      nodes.filter((d) => {
        if (d.depth === 0 || d.data.isGap) return false;
        const angle = d.x1 - d.x0;
        const radial = d.y1 - d.y0;
        return angle * ((d.y0 + d.y1) / 2) > 26 && radial > 16;
      })
    )
    .enter()
    .append('text')
    .attr('transform', (d) => {
      const midAngle = (d.x0 + d.x1) / 2 + startOffset;
      const midR = (d.y0 + d.y1) / 2;
      const deg = (midAngle * 180) / Math.PI - 90;
      const flip = midAngle > Math.PI && !props.halfCircle ? 180 : 0;
      return `rotate(${deg}) translate(${midR},0) rotate(${flip})`;
    })
    .attr('dy', '0.32em')
    .attr('text-anchor', 'middle')
    .style('font-size', '10px')
    .style('font-weight', '600')
    .style('fill', '#0f172a')
    .style('pointer-events', 'none')
    .text((d) => {
      const lbl = d.data.name;
      return lbl.length > 14 ? lbl.slice(0, 13) + '…' : lbl;
    });

  // Center label
  g.append('text')
    .attr('text-anchor', 'middle')
    .attr('dy', props.halfCircle ? '-0.6em' : '0.35em')
    .style('font-size', '11px')
    .style('font-weight', '700')
    .style('fill', '#ffffff')
    .style('pointer-events', 'none')
    .text(() => {
      const lbl = props.root?.name || '';
      return lbl.length > 14 ? lbl.slice(0, 13) + '…' : lbl;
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

watch(() => [props.root, props.colorMode, props.halfCircle], renderChart, { deep: true });
</script>

<template>
  <div class="d3-chart-wrap" ref="containerRef">
    <div v-if="!root" class="chart-empty">{{ emptyText }}</div>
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
