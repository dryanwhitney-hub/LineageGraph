<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount, watch } from 'vue';
import * as d3 from 'd3';
import type { HeatmapData } from '../../../composables/useVisualStatistics';

const props = withDefaults(
  defineProps<{
    data: HeatmapData;
    height?: number;
    emptyText?: string;
    yearsUnit?: string;
  }>(),
  {
    height: 300,
    emptyText: 'Keine Daten vorhanden',
    yearsUnit: 'J.',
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

let resizeObserver: ResizeObserver | null = null;

function renderChart() {
  const container = containerRef.value;
  if (!container) return;

  d3.select(container).selectAll('svg').remove();
  if (!props.data || props.data.rows.length === 0 || props.data.cols.length === 0) return;

  const width = Math.max(container.clientWidth || 400, 260);
  const rowH = 34;
  const margin = { top: 28, right: 16, bottom: 20, left: 54 };
  const dynamicHeight = Math.max(
    props.height,
    props.data.rows.length * rowH + margin.top + margin.bottom
  );
  const innerW = Math.max(width - margin.left - margin.right, 140);
  const innerH = dynamicHeight - margin.top - margin.bottom;

  const svg = d3
    .select(container)
    .append('svg')
    .attr('width', width)
    .attr('height', dynamicHeight);

  const g = svg.append('g').attr('transform', `translate(${margin.left},${margin.top})`);

  const x = d3
    .scaleBand()
    .domain(props.data.cols.map((c) => c.key))
    .range([0, innerW])
    .padding(0.06);

  const y = d3
    .scaleBand()
    .domain(props.data.rows.map((r) => r.key))
    .range([0, innerH])
    .padding(0.08);

  const maxPct = d3.max(props.data.cells, (c) => c.pct) || 1;
  const colorScale = d3.scaleSequential(d3.interpolateYlGnBu).domain([0, maxPct]);

  const colLabelMap = new Map(props.data.cols.map((c) => [c.key, c.label]));
  const rowLabelMap = new Map(props.data.rows.map((r) => [r.key, r.label]));

  g.append('g')
    .call(d3.axisTop(x).tickFormat((k) => colLabelMap.get(String(k)) ?? String(k)))
    .selectAll('text')
    .style('font-size', '10.5px')
    .style('font-weight', '600')
    .style('fill', '#475569');

  g.append('g')
    .call(d3.axisLeft(y).tickFormat((k) => rowLabelMap.get(String(k)) ?? String(k)))
    .selectAll('text')
    .style('font-size', '11px')
    .style('font-weight', '600')
    .style('fill', '#334155');

  g.selectAll('.domain, .tick line').style('stroke', 'none');

  const cellGroups = g
    .selectAll('g.hm-cell')
    .data(props.data.cells)
    .enter()
    .append('g')
    .attr('class', 'hm-cell');

  cellGroups
    .append('rect')
    .attr('x', (d) => x(d.colKey) ?? 0)
    .attr('y', (d) => y(d.rowKey) ?? 0)
    .attr('width', x.bandwidth())
    .attr('height', y.bandwidth())
    .attr('rx', 4)
    .attr('fill', (d) => (d.count === 0 ? '#f8fafc' : colorScale(d.pct)))
    .attr('stroke', '#e2e8f0')
    .attr('stroke-width', 0.8)
    .style('cursor', (d) => (d.count > 0 ? 'pointer' : 'default'))
    .on('mouseenter', function (event, d) {
      if (d.count > 0) d3.select(this).attr('stroke', '#0f172a').attr('stroke-width', 1.6);
      tooltip.value = {
        visible: true,
        x: event.offsetX + 12,
        y: event.offsetY - 12,
        text: `${d.rowLabel} · ${d.colLabel} ${props.yearsUnit}: ${d.pct.toFixed(1)}% (${d.count} / n = ${d.rowTotal})`,
      };
    })
    .on('mousemove', (event) => {
      tooltip.value.x = event.offsetX + 12;
      tooltip.value.y = event.offsetY - 12;
    })
    .on('mouseleave', function () {
      d3.select(this).attr('stroke', '#e2e8f0').attr('stroke-width', 0.8);
      tooltip.value.visible = false;
    })
    .on('click', (_, d) => {
      if (d.personIds.length === 0) return;
      emit('select', {
        label: `${d.rowLabel} · ${d.colLabel} ${props.yearsUnit}`,
        personIds: d.personIds,
      });
    });

  cellGroups
    .append('text')
    .attr('x', (d) => (x(d.colKey) ?? 0) + x.bandwidth() / 2)
    .attr('y', (d) => (y(d.rowKey) ?? 0) + y.bandwidth() / 2)
    .attr('text-anchor', 'middle')
    .attr('dy', '0.35em')
    .style('font-size', '10px')
    .style('font-weight', '600')
    .style('pointer-events', 'none')
    .style('fill', (d) => (d.pct > maxPct * 0.58 ? '#ffffff' : '#334155'))
    .text((d) => (d.count > 0 ? `${Math.round(d.pct)}%` : ''));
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

watch(() => props.data, renderChart, { deep: true });
</script>

<template>
  <div class="d3-chart-wrap" ref="containerRef">
    <div v-if="!data || data.rows.length === 0" class="chart-empty">{{ emptyText }}</div>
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
  min-height: 160px;
}

.chart-empty {
  padding: 2rem 1rem;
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
  padding: 0.3rem 0.55rem;
  border-radius: 6px;
  white-space: nowrap;
  z-index: 20;
  box-shadow: 0 4px 12px rgba(15, 23, 42, 0.25);
}
</style>
