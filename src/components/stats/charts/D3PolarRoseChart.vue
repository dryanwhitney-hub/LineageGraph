<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount, watch, computed } from 'vue';
import * as d3 from 'd3';
import type { StatBucket } from '../../../composables/useStatistics';

export interface PolarRoseLayer {
  key: 'birth' | 'marriage' | 'death';
  label: string;
  color: string;
  buckets: StatBucket[];
  total: number;
  enabled: boolean;
}

const props = withDefaults(
  defineProps<{
    layers: PolarRoseLayer[];
    monthLabels: string[];
    scaleMode?: 'absolute' | 'relative';
    height?: number;
    emptyText?: string;
  }>(),
  {
    scaleMode: 'relative',
    height: 320,
    emptyText: 'Keine Daten vorhanden',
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

const activeLayers = computed(() =>
  props.layers.filter((l) => l.enabled && l.total > 0 && l.buckets.length === 12)
);

let resizeObserver: ResizeObserver | null = null;

function renderChart() {
  const container = containerRef.value;
  if (!container) return;

  d3.select(container).selectAll('svg').remove();
  if (activeLayers.value.length === 0) return;

  const width = Math.max(container.clientWidth || 360, 240);
  const height = props.height;
  const maxR = Math.min(width, height) / 2 - 34;
  const innerR = 16;

  const getVal = (layer: PolarRoseLayer, idx: number): number => {
    const raw = layer.buckets[idx]?.value ?? 0;
    if (props.scaleMode === 'relative') {
      return layer.total > 0 ? (raw / layer.total) * 100 : 0;
    }
    return raw;
  };

  let maxVal = 0;
  for (const layer of activeLayers.value) {
    for (let i = 0; i < 12; i++) {
      maxVal = Math.max(maxVal, getVal(layer, i));
    }
  }
  if (maxVal <= 0) maxVal = 1;

  const rScale = d3.scaleLinear().domain([0, maxVal]).range([innerR, maxR]);

  const svg = d3
    .select(container)
    .append('svg')
    .attr('width', width)
    .attr('height', height);

  const g = svg.append('g').attr('transform', `translate(${width / 2},${height / 2})`);

  // Concentric grid circles
  const gridTicks = [0.25, 0.5, 0.75, 1];
  for (const frac of gridTicks) {
    const r = innerR + (maxR - innerR) * frac;
    g.append('circle')
      .attr('r', r)
      .attr('fill', 'none')
      .attr('stroke', '#e2e8f0')
      .attr('stroke-dasharray', frac < 1 ? '3,3' : 'none');

    const tickVal = maxVal * frac;
    g.append('text')
      .attr('x', 4)
      .attr('y', -r + 10)
      .style('font-size', '9px')
      .style('fill', '#94a3b8')
      .text(props.scaleMode === 'relative' ? `${tickVal.toFixed(0)}%` : String(Math.round(tickVal)));
  }

  // Month spokes & labels
  const step = (2 * Math.PI) / 12;
  for (let i = 0; i < 12; i++) {
    const angle = i * step - Math.PI / 2;
    const x2 = Math.cos(angle) * maxR;
    const y2 = Math.sin(angle) * maxR;
    g.append('line')
      .attr('x1', 0)
      .attr('y1', 0)
      .attr('x2', x2)
      .attr('y2', y2)
      .attr('stroke', '#f1f5f9');

    const midAngle = (i + 0.5) * step - Math.PI / 2;
    const lx = Math.cos(midAngle) * (maxR + 16);
    const ly = Math.sin(midAngle) * (maxR + 16);
    g.append('text')
      .attr('x', lx)
      .attr('y', ly)
      .attr('text-anchor', 'middle')
      .attr('dy', '0.35em')
      .style('font-size', '10px')
      .style('font-weight', '600')
      .style('fill', '#475569')
      .text(props.monthLabels[i] ?? String(i + 1));
  }

  // Draw petals per layer (sliced side-by-side inside each month wedge when multiple layers active)
  const layerCount = activeLayers.value.length;
  const pad = 0.03;
  const subStep = (step - pad * 2) / layerCount;

  activeLayers.value.forEach((layer, lIdx) => {
    const arcGen = d3
      .arc<number>()
      .innerRadius(innerR)
      .outerRadius((i) => rScale(getVal(layer, i)))
      .startAngle((i) => i * step + pad + lIdx * subStep)
      .endAngle((i) => i * step + pad + (lIdx + 1) * subStep - 0.01);

    g.selectAll(`path.petal-${layer.key}`)
      .data(d3.range(12))
      .enter()
      .append('path')
      .attr('class', `petal-${layer.key}`)
      .attr('d', (i) => arcGen(i) || '')
      .attr('fill', layer.color)
      .attr('fill-opacity', 0.72)
      .attr('stroke', '#ffffff')
      .attr('stroke-width', 0.8)
      .style('cursor', 'pointer')
      .on('mouseenter', function (event, i) {
        d3.select(this).attr('fill-opacity', 0.95);
        const bucket = layer.buckets[i];
        const rawCount = bucket?.value ?? 0;
        const pct = layer.total > 0 ? (rawCount / layer.total) * 100 : 0;
        const mLbl = props.monthLabels[i] ?? String(i + 1);
        tooltip.value = {
          visible: true,
          x: event.offsetX + 12,
          y: event.offsetY - 12,
          text: `${layer.label} (${mLbl}): ${rawCount} (${pct.toFixed(1)}%)`,
        };
      })
      .on('mousemove', (event) => {
        tooltip.value.x = event.offsetX + 12;
        tooltip.value.y = event.offsetY - 12;
      })
      .on('mouseleave', function () {
        d3.select(this).attr('fill-opacity', 0.72);
        tooltip.value.visible = false;
      })
      .on('click', (_, i) => {
        const bucket = layer.buckets[i];
        if (!bucket || bucket.personIds.length === 0) return;
        const mLbl = props.monthLabels[i] ?? String(i + 1);
        emit('select', { label: `${layer.label}: ${mLbl}`, personIds: bucket.personIds });
      });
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

watch(() => [props.layers, props.scaleMode, props.monthLabels], renderChart, { deep: true });
</script>

<template>
  <div class="d3-chart-wrap" ref="containerRef">
    <div v-if="activeLayers.length === 0" class="chart-empty">{{ emptyText }}</div>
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
