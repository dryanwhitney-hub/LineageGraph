<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount, watch } from 'vue';
import * as d3 from 'd3';
import type {
  LivingCountMode,
  LivingFocusSummary,
  LivingPoint,
  LivingSeriesMeta,
  LivingStackMode,
} from '../../../composables/useStatistics';

const props = withDefaults(
  defineProps<{
    points: LivingPoint[];
    seriesMeta: LivingSeriesMeta[];
    seriesLabels?: Record<string, string>;
    stackMode: LivingStackMode;
    countMode: LivingCountMode;
    peak: { year: number; count: number } | null;
    focus: LivingFocusSummary | null;
    height?: number;
    emptyText?: string;
    totalLabel?: string;
    clickHint?: string;
  }>(),
  {
    seriesLabels: () => ({}),
    height: 280,
    emptyText: 'Keine Daten vorhanden',
    totalLabel: 'Gesamt',
    clickHint: 'Klick für Personenliste',
  }
);

const emit = defineEmits<{
  (e: 'select-year', year: number): void;
}>();

const containerRef = ref<HTMLDivElement | null>(null);
const tooltip = ref<{
  visible: boolean;
  x: number;
  y: number;
  year: number;
  total: number;
  lines: { label: string; color: string; value: number }[];
}>({
  visible: false,
  x: 0,
  y: 0,
  year: 0,
  total: 0,
  lines: [],
});

let resizeObserver: ResizeObserver | null = null;

function getSeriesLabel(sm: LivingSeriesMeta): string {
  return props.seriesLabels[sm.key] ?? sm.label;
}

function renderChart() {
  const container = containerRef.value;
  if (!container) return;

  d3.select(container).selectAll('svg').remove();
  if (!props.points || props.points.length === 0) return;

  const width = Math.max(container.clientWidth || 560, 280);
  const height = props.height;
  const margin = { top: 24, right: 22, bottom: 32, left: 46 };
  const innerW = Math.max(width - margin.left - margin.right, 120);
  const innerH = Math.max(height - margin.top - margin.bottom, 100);

  const minY = props.points[0].year;
  const maxY = props.points[props.points.length - 1].year;
  const xDomain: [number, number] = minY === maxY ? [minY - 1, maxY + 1] : [minY, maxY];
  const maxVal = d3.max(props.points, (p) => p.total) || 1;

  const x = d3.scaleLinear().domain(xDomain).range([0, innerW]);
  const y = d3.scaleLinear().domain([0, maxVal]).nice().range([innerH, 0]);

  const svg = d3
    .select(container)
    .append('svg')
    .attr('width', width)
    .attr('height', height);

  const g = svg.append('g').attr('transform', `translate(${margin.left},${margin.top})`);

  // Horizontal grid lines
  g.append('g')
    .attr('class', 'grid-lines')
    .call(d3.axisLeft(y).ticks(5).tickSize(-innerW).tickFormat(() => ''))
    .selectAll('line')
    .style('stroke', '#f1f5f9');
  g.select('.grid-lines .domain').remove();

  // Focus person lifespan band (behind areas)
  if (props.focus && props.focus.birthYear !== null && props.focus.deathYear !== null) {
    const fStart = Math.max(xDomain[0], props.focus.birthYear);
    const fEnd = Math.min(xDomain[1], props.focus.deathYear);
    if (fEnd >= fStart) {
      const x1 = x(fStart);
      const x2 = x(fEnd);
      const bandG = g.append('g').attr('class', 'focus-band');

      bandG
        .append('rect')
        .attr('x', x1)
        .attr('y', 0)
        .attr('width', Math.max(2, x2 - x1))
        .attr('height', innerH)
        .attr('fill', '#f59e0b')
        .attr('fill-opacity', 0.12);

      bandG
        .append('line')
        .attr('x1', x1)
        .attr('x2', x1)
        .attr('y1', 0)
        .attr('y2', innerH)
        .attr('stroke', '#d97706')
        .attr('stroke-width', 1.2)
        .attr('stroke-dasharray', '4,3');

      bandG
        .append('line')
        .attr('x1', x2)
        .attr('x2', x2)
        .attr('y1', 0)
        .attr('y2', innerH)
        .attr('stroke', '#d97706')
        .attr('stroke-width', 1.2)
        .attr('stroke-dasharray', '4,3');

      const focusLbl =
        props.focus.name.length > 22 ? props.focus.name.slice(0, 21) + '…' : props.focus.name;
      bandG
        .append('text')
        .attr('x', Math.min(innerW - 4, Math.max(4, (x1 + x2) / 2)))
        .attr('y', -7)
        .attr('text-anchor', 'middle')
        .style('font-size', '10px')
        .style('font-weight', '700')
        .style('fill', '#b45309')
        .text(`${focusLbl} (${props.focus.birthYear}–${props.focus.deathYear})`);
    }
  }

  // Build stacked series
  const keys = props.seriesMeta.map((s) => s.key);
  const stackInput = props.points.map((pt) => {
    const row: Record<string, number> = { year: pt.year };
    for (const k of keys) {
      row[k] = pt.segments[k] ?? 0;
    }
    return row;
  });

  const stackGen = d3.stack<Record<string, number>>().keys(keys);
  const stacked = stackGen(stackInput);
  const metaByKey = new Map(props.seriesMeta.map((m) => [m.key, m]));

  const areaGen = d3
    .area<d3.SeriesPoint<Record<string, number>>>()
    .x((d) => x(d.data.year))
    .y0((d) => y(d[0]))
    .y1((d) => y(d[1]))
    .curve(d3.curveMonotoneX);

  const lineGen = d3
    .line<d3.SeriesPoint<Record<string, number>>>()
    .x((d) => x(d.data.year))
    .y((d) => y(d[1]))
    .curve(d3.curveMonotoneX);

  const layersG = g.append('g');
  for (const layer of stacked) {
    const meta = metaByKey.get(layer.key);
    const color = meta?.color ?? '#2563eb';
    const isDashed = Boolean(meta?.dashed);

    layersG
      .append('path')
      .datum(layer)
      .attr('d', areaGen)
      .attr('fill', color)
      .attr('fill-opacity', isDashed ? 0.42 : props.stackMode === 'total' ? 0.28 : 0.72);

    if (props.stackMode === 'total') {
      layersG
        .append('path')
        .datum(layer)
        .attr('d', lineGen)
        .attr('fill', 'none')
        .attr('stroke', isDashed ? '#3b82f6' : color)
        .attr('stroke-width', isDashed ? 1.6 : 2)
        .attr('stroke-dasharray', isDashed ? '5,3' : 'none');
    }
  }

  // Axes
  g.append('g')
    .attr('transform', `translate(0,${innerH})`)
    .call(d3.axisBottom(x).ticks(Math.min(10, props.points.length)).tickFormat((d) => String(Math.round(Number(d)))))
    .selectAll('text')
    .style('font-size', '11px')
    .style('fill', '#475569');

  g.append('g')
    .call(d3.axisLeft(y).ticks(5))
    .selectAll('text')
    .style('font-size', '11px')
    .style('fill', '#64748b');

  g.selectAll('.domain, .tick line').style('stroke', '#cbd5e1');

  // Peak marker
  if (props.peak && props.peak.count > 0) {
    const px = x(props.peak.year);
    const py = y(props.peak.count);
    const peakG = g.append('g').style('pointer-events', 'none');
    peakG
      .append('circle')
      .attr('cx', px)
      .attr('cy', py)
      .attr('r', 4.5)
      .attr('fill', '#1d4ed8')
      .attr('stroke', '#ffffff')
      .attr('stroke-width', 1.8);

    const anchor = px > innerW - 60 ? 'end' : px < 60 ? 'start' : 'middle';
    peakG
      .append('text')
      .attr('x', px)
      .attr('y', Math.max(10, py - 9))
      .attr('text-anchor', anchor)
      .style('font-size', '10px')
      .style('font-weight', '700')
      .style('fill', '#1e3a8a')
      .text(`${props.peak.year}: ${props.peak.count}`);
  }

  // Crosshair group
  const crosshairG = g.append('g').style('display', 'none').style('pointer-events', 'none');
  const crosshairLine = crosshairG
    .append('line')
    .attr('y1', 0)
    .attr('y2', innerH)
    .attr('stroke', '#0f172a')
    .attr('stroke-width', 1.2)
    .attr('stroke-dasharray', '3,3');

  const crosshairDot = crosshairG
    .append('circle')
    .attr('r', 4.5)
    .attr('fill', '#0f172a')
    .attr('stroke', '#ffffff')
    .attr('stroke-width', 1.6);

  const bisectYear = d3.bisector<LivingPoint, number>((d) => d.year).center;

  const findPoint = (event: MouseEvent): LivingPoint => {
    const [mx] = d3.pointer(event, g.node());
    const hoveredYear = x.invert(Math.max(0, Math.min(innerW, mx)));
    const idx = Math.max(0, Math.min(props.points.length - 1, bisectYear(props.points, hoveredYear)));
    return props.points[idx];
  };

  // Interactive invisible overlay rect
  g.append('rect')
    .attr('width', innerW)
    .attr('height', innerH)
    .attr('fill', 'transparent')
    .style('cursor', 'pointer')
    .on('mouseenter', () => {
      crosshairG.style('display', null);
    })
    .on('mousemove', (event) => {
      const pt = findPoint(event);
      const px = x(pt.year);
      const py = y(pt.total);
      crosshairLine.attr('x1', px).attr('x2', px);
      crosshairDot.attr('cx', px).attr('cy', py);

      const lines = props.seriesMeta
        .map((sm) => ({
          label: getSeriesLabel(sm),
          color: sm.color,
          value: pt.segments[sm.key] ?? 0,
        }))
        .filter((l) => l.value > 0 || props.stackMode === 'total');

      const tipX = Math.min(width - 190, Math.max(10, event.offsetX + 14));
      const tipY = Math.max(8, event.offsetY - 16);
      tooltip.value = {
        visible: true,
        x: tipX,
        y: tipY,
        year: pt.year,
        total: pt.total,
        lines,
      };
    })
    .on('mouseleave', () => {
      crosshairG.style('display', 'none');
      tooltip.value.visible = false;
    })
    .on('click', (event) => {
      const pt = findPoint(event);
      emit('select-year', pt.year);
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

watch(
  () => [props.points, props.seriesMeta, props.seriesLabels, props.stackMode, props.countMode, props.focus],
  renderChart,
  { deep: true }
);
</script>

<template>
  <div class="d3-chart-wrap" ref="containerRef">
    <div v-if="!points || points.length === 0" class="chart-empty">{{ emptyText }}</div>
    <div v-else-if="seriesMeta.length > 0" class="chart-legend">
      <span v-for="sm in seriesMeta" :key="sm.key" class="legend-item">
        <span
          class="legend-dot"
          :class="{ dashed: sm.dashed }"
          :style="{ backgroundColor: sm.color }"
        ></span>
        {{ getSeriesLabel(sm) }}
      </span>
    </div>

    <div
      v-if="tooltip.visible"
      class="chart-tooltip"
      :style="{ left: `${tooltip.x}px`, top: `${tooltip.y}px` }"
    >
      <div class="tt-head">
        <strong>{{ tooltip.year }}</strong>
        <span>{{ totalLabel }}: {{ tooltip.total }}</span>
      </div>
      <div v-for="line in tooltip.lines" :key="line.label" class="tt-row">
        <span class="tt-dot" :style="{ backgroundColor: line.color }"></span>
        <span class="tt-lbl">{{ line.label }}</span>
        <strong>{{ line.value }}</strong>
      </div>
      <div class="tt-hint">{{ clickHint }}</div>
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
  gap: 0.85rem;
  margin-bottom: 0.35rem;
  font-size: 0.76rem;
  color: #475569;
  font-weight: 600;
}

.legend-item {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
}

.legend-dot {
  width: 10px;
  height: 10px;
  border-radius: 3px;
}

.legend-dot.dashed {
  border: 1.5px dashed #1d4ed8;
}

.chart-tooltip {
  position: absolute;
  pointer-events: none;
  background: #0f172a;
  color: #f8fafc;
  font-size: 0.74rem;
  padding: 0.45rem 0.65rem;
  border-radius: 7px;
  min-width: 155px;
  z-index: 20;
  box-shadow: 0 6px 16px rgba(15, 23, 42, 0.32);
  display: flex;
  flex-direction: column;
  gap: 0.22rem;
}

.tt-head {
  display: flex;
  justify-content: space-between;
  gap: 0.75rem;
  border-bottom: 1px solid rgba(255, 255, 255, 0.14);
  padding-bottom: 0.2rem;
  margin-bottom: 0.1rem;
}

.tt-row {
  display: flex;
  align-items: center;
  gap: 0.38rem;
}

.tt-dot {
  width: 8px;
  height: 8px;
  border-radius: 2px;
  flex-shrink: 0;
}

.tt-lbl {
  flex: 1;
  color: #cbd5e1;
}

.tt-hint {
  margin-top: 0.18rem;
  font-size: 0.68rem;
  color: #93c5fd;
}
</style>
