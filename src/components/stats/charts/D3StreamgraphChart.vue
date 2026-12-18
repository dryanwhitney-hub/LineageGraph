<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount, watch } from 'vue';
import * as d3 from 'd3';
import type { StreamgraphData } from '../../../composables/useVisualStatistics';

const props = withDefaults(
  defineProps<{
    data: StreamgraphData;
    height?: number;
    emptyText?: string;
    personsUnit?: string;
  }>(),
  {
    height: 300,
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

const PALETTE = [
  '#2563eb',
  '#0f766e',
  '#7c3aed',
  '#d97706',
  '#e11d48',
  '#16a34a',
  '#0284c7',
  '#ea580c',
];

let resizeObserver: ResizeObserver | null = null;

function renderChart() {
  const container = containerRef.value;
  if (!container) return;

  d3.select(container).selectAll('svg').remove();
  if (!props.data || props.data.xKeys.length < 2 || props.data.seriesKeys.length === 0) return;

  const width = Math.max(container.clientWidth || 440, 260);
  const height = props.height;
  const margin = { top: 14, right: 16, bottom: 28, left: 16 };
  const innerW = Math.max(width - margin.left - margin.right, 140);
  const innerH = Math.max(height - margin.top - margin.bottom, 120);

  const stackGen = d3
    .stack<Record<string, number | string>>()
    .keys(props.data.seriesKeys)
    .offset(d3.stackOffsetWiggle)
    .order(d3.stackOrderInsideOut);

  const stacked = stackGen(props.data.rows);
  const yMin = d3.min(stacked, (layer) => d3.min(layer, (d) => d[0])) ?? 0;
  const yMax = d3.max(stacked, (layer) => d3.max(layer, (d) => d[1])) ?? 1;

  const x = d3.scalePoint().domain(props.data.xKeys).range([0, innerW]);
  const y = d3.scaleLinear().domain([yMin, yMax]).range([innerH, 0]);

  const areaGen = d3
    .area<d3.SeriesPoint<Record<string, number | string>>>()
    .x((d) => x(String(d.data.xKey)) ?? 0)
    .y0((d) => y(d[0]))
    .y1((d) => y(d[1]))
    .curve(d3.curveCatmullRom.alpha(0.5));

  const svg = d3
    .select(container)
    .append('svg')
    .attr('width', width)
    .attr('height', height);

  const g = svg.append('g').attr('transform', `translate(${margin.left},${margin.top})`);

  const xLabelMap = new Map(props.data.xKeys.map((k, idx) => [k, props.data.xLabels[idx] ?? k]));
  g.append('g')
    .attr('transform', `translate(0,${innerH})`)
    .call(d3.axisBottom(x).tickFormat((k) => xLabelMap.get(String(k)) ?? String(k)))
    .selectAll('text')
    .style('font-size', '11px')
    .style('fill', '#475569');

  g.selectAll('.domain, .tick line').style('stroke', '#e2e8f0');

  const paths = g
    .selectAll('path.stream-layer')
    .data(stacked)
    .enter()
    .append('path')
    .attr('class', 'stream-layer')
    .attr('d', areaGen)
    .attr('fill', (_, idx) => PALETTE[idx % PALETTE.length])
    .attr('fill-opacity', 0.85)
    .attr('stroke', '#ffffff')
    .attr('stroke-width', 0.6)
    .style('cursor', 'pointer');

  const findNearestXKey = (mouseX: number): string => {
    let bestKey = props.data.xKeys[0];
    let bestDist = Infinity;
    for (const k of props.data.xKeys) {
      const px = x(k) ?? 0;
      const dist = Math.abs(px - mouseX);
      if (dist < bestDist) {
        bestDist = dist;
        bestKey = k;
      }
    }
    return bestKey;
  };

  paths
    .on('mouseenter', function (event, layer) {
      paths.attr('fill-opacity', (l) => (l.key === layer.key ? 0.96 : 0.25));
      const [mx] = d3.pointer(event, g.node());
      const xKey = findNearestXKey(mx);
      const ids = props.data.cellPersonIds[xKey]?.[layer.key] ?? [];
      const lbl = props.data.seriesLabels[layer.key] ?? layer.key;
      const xLbl = xLabelMap.get(xKey) ?? xKey;
      tooltip.value = {
        visible: true,
        x: event.offsetX + 12,
        y: event.offsetY - 12,
        text: `${lbl} (${xLbl}): ${ids.length} ${props.personsUnit}`,
      };
    })
    .on('mousemove', (event, layer) => {
      const [mx] = d3.pointer(event, g.node());
      const xKey = findNearestXKey(mx);
      const ids = props.data.cellPersonIds[xKey]?.[layer.key] ?? [];
      const lbl = props.data.seriesLabels[layer.key] ?? layer.key;
      const xLbl = xLabelMap.get(xKey) ?? xKey;
      tooltip.value.x = event.offsetX + 12;
      tooltip.value.y = event.offsetY - 12;
      tooltip.value.text = `${lbl} (${xLbl}): ${ids.length} ${props.personsUnit}`;
    })
    .on('mouseleave', () => {
      paths.attr('fill-opacity', 0.85);
      tooltip.value.visible = false;
    })
    .on('click', (event, layer) => {
      const [mx] = d3.pointer(event, g.node());
      const xKey = findNearestXKey(mx);
      const ids = props.data.cellPersonIds[xKey]?.[layer.key] ?? [];
      const lbl = props.data.seriesLabels[layer.key] ?? layer.key;
      const xLbl = xLabelMap.get(xKey) ?? xKey;
      if (ids.length > 0) {
        emit('select', { label: `${lbl} (${xLbl})`, personIds: ids });
      }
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

watch(() => props.data, renderChart, { deep: true });
</script>

<template>
  <div class="d3-chart-wrap" ref="containerRef">
    <div v-if="!data || data.xKeys.length < 2 || data.seriesKeys.length === 0" class="chart-empty">
      {{ emptyText }}
    </div>
    <div v-else class="chart-legend">
      <span v-for="(sKey, idx) in data.seriesKeys" :key="sKey" class="legend-item">
        <span class="legend-dot" :style="{ backgroundColor: PALETTE[idx % PALETTE.length] }"></span>
        {{ data.seriesLabels[sKey] || sKey }}
      </span>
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
  min-height: 160px;
}

.chart-empty {
  padding: 2rem 1rem;
  text-align: center;
  color: #94a3b8;
  font-size: 0.85rem;
}

.chart-legend {
  display: flex;
  flex-wrap: wrap;
  gap: 0.75rem;
  margin-bottom: 0.35rem;
  font-size: 0.75rem;
  color: #475569;
  font-weight: 600;
}

.legend-item {
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
}

.legend-dot {
  width: 10px;
  height: 10px;
  border-radius: 3px;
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
