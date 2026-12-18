<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount, watch } from 'vue';
import * as d3 from 'd3';
import type { ChordData } from '../../../composables/useVisualStatistics';

const props = withDefaults(
  defineProps<{
    data: ChordData;
    height?: number;
    emptyText?: string;
    marriagesUnit?: string;
  }>(),
  {
    height: 410,
    emptyText: 'Keine Daten vorhanden',
    marriagesUnit: 'Ehen',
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
  '#9333ea',
  '#ea580c',
  '#4f46e5',
  '#059669',
  '#be123c',
  '#0891b2',
  '#ca8a04',
];

let resizeObserver: ResizeObserver | null = null;

function renderChart() {
  const container = containerRef.value;
  if (!container) return;

  d3.select(container).selectAll('svg').remove();
  if (!props.data || props.data.labels.length === 0 || props.data.totalLinks === 0) return;

  const width = Math.max(container.clientWidth || 460, 280);
  const height = props.height;
  const outerRadius = Math.min(width, height) / 2 - 76;
  const innerRadius = Math.max(40, outerRadius - 18);

  const svg = d3
    .select(container)
    .append('svg')
    .attr('width', width)
    .attr('height', height);

  const g = svg.append('g').attr('transform', `translate(${width / 2},${height / 2})`);

  const chordLayout = d3.chord().padAngle(0.05).sortSubgroups(d3.descending);
  const chords = chordLayout(props.data.matrix);

  const arcGen = d3.arc<d3.ChordGroup>().innerRadius(innerRadius).outerRadius(outerRadius);
  const ribbonGen = d3.ribbon<d3.Chord, d3.ChordSubgroup>().radius(innerRadius - 2);

  const color = (idx: number) => PALETTE[idx % PALETTE.length];

  const ribbons = g
    .append('g')
    .selectAll('path')
    .data(chords)
    .enter()
    .append('path')
    .attr('d', (d) => String(ribbonGen(d) ?? ''))
    .attr('fill', (d) => color(d.source.index))
    .attr('fill-opacity', 0.65)
    .attr('stroke', '#ffffff')
    .attr('stroke-width', 0.6)
    .style('cursor', 'pointer');

  const groupNodes = g
    .append('g')
    .selectAll('g')
    .data(chords.groups)
    .enter()
    .append('g');

  const groupArcs = groupNodes
    .append('path')
    .attr('d', (d) => arcGen(d) || '')
    .attr('fill', (d) => color(d.index))
    .attr('stroke', '#ffffff')
    .attr('stroke-width', 1)
    .style('cursor', 'pointer');

  groupNodes
    .append('text')
    .each((d) => {
      (d as d3.ChordGroup & { angle?: number }).angle = (d.startAngle + d.endAngle) / 2;
    })
    .attr('dy', '0.35em')
    .attr('transform', (d) => {
      const angle = (d.startAngle + d.endAngle) / 2;
      return `rotate(${(angle * 180) / Math.PI - 90}) translate(${outerRadius + 10})${
        angle > Math.PI ? ' rotate(180)' : ''
      }`;
    })
    .attr('text-anchor', (d) => ((d.startAngle + d.endAngle) / 2 > Math.PI ? 'end' : 'start'))
    .style('font-size', '11px')
    .style('font-weight', '600')
    .style('fill', '#334155')
    .text((d) => {
      const lbl = props.data.labels[d.index] ?? '';
      return lbl.length > 16 ? lbl.slice(0, 15) + '…' : lbl;
    });

  // Hover highlight for arcs
  groupArcs
    .on('mouseenter', (event, d) => {
      ribbons.attr('fill-opacity', (r) =>
        r.source.index === d.index || r.target.index === d.index ? 0.85 : 0.12
      );
      groupArcs.attr('opacity', (a) => (a.index === d.index ? 1 : 0.4));
      const lbl = props.data.labels[d.index];
      tooltip.value = {
        visible: true,
        x: event.offsetX + 12,
        y: event.offsetY - 12,
        text: `${lbl}: ${d.value} ${props.marriagesUnit}`,
      };
    })
    .on('mousemove', (event) => {
      tooltip.value.x = event.offsetX + 12;
      tooltip.value.y = event.offsetY - 12;
    })
    .on('mouseleave', () => {
      ribbons.attr('fill-opacity', 0.65);
      groupArcs.attr('opacity', 1);
      tooltip.value.visible = false;
    })
    .on('click', (_, d) => {
      const lbl = props.data.labels[d.index];
      const ids = props.data.groupPersonIds[d.index] ?? [];
      if (ids.length > 0) emit('select', { label: lbl, personIds: ids });
    });

  // Hover highlight for ribbons
  ribbons
    .on('mouseenter', (event, d) => {
      ribbons.attr('fill-opacity', (r) => (r === d ? 0.9 : 0.12));
      groupArcs.attr('opacity', (a) =>
        a.index === d.source.index || a.index === d.target.index ? 1 : 0.35
      );
      const sLbl = props.data.labels[d.source.index];
      const tLbl = props.data.labels[d.target.index];
      tooltip.value = {
        visible: true,
        x: event.offsetX + 12,
        y: event.offsetY - 12,
        text: `${sLbl} × ${tLbl}: ${d.source.value} ${props.marriagesUnit}`,
      };
    })
    .on('mousemove', (event) => {
      tooltip.value.x = event.offsetX + 12;
      tooltip.value.y = event.offsetY - 12;
    })
    .on('mouseleave', () => {
      ribbons.attr('fill-opacity', 0.65);
      groupArcs.attr('opacity', 1);
      tooltip.value.visible = false;
    })
    .on('click', (_, d) => {
      const sLbl = props.data.labels[d.source.index];
      const tLbl = props.data.labels[d.target.index];
      const ids = props.data.pairPersonIds[d.source.index]?.[d.target.index] ?? [];
      if (ids.length > 0) emit('select', { label: `${sLbl} × ${tLbl}`, personIds: ids });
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
    <div v-if="!data || data.labels.length === 0 || data.totalLinks === 0" class="chart-empty">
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
