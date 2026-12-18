<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount, watch } from 'vue';
import * as d3 from 'd3';
import type { CirclePackNodeData } from '../../../composables/useVisualStatistics';

const props = withDefaults(
  defineProps<{
    root: CirclePackNodeData | null;
    height?: number;
    emptyText?: string;
    personsUnit?: string;
  }>(),
  {
    height: 410,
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

const GROUP_COLORS = [
  '#dbeafe',
  '#d1fae5',
  '#ede9fe',
  '#fef3c7',
  '#ffe4e6',
  '#e0f2fe',
  '#f3e8ff',
  '#ffedd5',
];

const LEAF_COLORS = [
  '#2563eb',
  '#059669',
  '#7c3aed',
  '#d97706',
  '#e11d48',
  '#0284c7',
  '#9333ea',
  '#ea580c',
];

let resizeObserver: ResizeObserver | null = null;

function renderChart() {
  const container = containerRef.value;
  if (!container) return;

  d3.select(container).selectAll('svg').remove();
  if (!props.root || !props.root.children || props.root.children.length === 0) return;

  const width = Math.max(container.clientWidth || 460, 280);
  const height = props.height;
  const diameter = Math.min(width, height) - 12;

  const hierarchy = d3
    .hierarchy<CirclePackNodeData>(props.root)
    .sum((d) => (d.children && d.children.length > 0 ? 0 : d.value ?? 1))
    .sort((a, b) => (b.value ?? 0) - (a.value ?? 0));

  const pack = d3.pack<CirclePackNodeData>().size([diameter, diameter]).padding(6);
  const rootNode = pack(hierarchy);

  const svg = d3
    .select(container)
    .append('svg')
    .attr('width', width)
    .attr('height', height)
    .style('cursor', 'pointer');

  const g = svg.append('g').attr('transform', `translate(${width / 2},${height / 2})`);

  // Assign stable color index per level-1 group
  const groupIdxMap = new Map<string, number>();
  (rootNode.children ?? []).forEach((c, idx) => groupIdxMap.set(c.data.id, idx));

  let focus = rootNode;
  let view: [number, number, number] = [rootNode.x, rootNode.y, rootNode.r * 2];

  const nodes = rootNode.descendants().slice(1); // skip root background circle

  const circles = g
    .selectAll('circle')
    .data(nodes)
    .enter()
    .append('circle')
    .attr('fill', (d) => {
      if (d.depth === 1) {
        const idx = groupIdxMap.get(d.data.id) ?? 0;
        return GROUP_COLORS[idx % GROUP_COLORS.length];
      }
      const parentIdx = groupIdxMap.get(d.parent?.data.id ?? '') ?? 0;
      return LEAF_COLORS[parentIdx % LEAF_COLORS.length];
    })
    .attr('fill-opacity', (d) => (d.depth === 1 ? 0.72 : 0.85))
    .attr('stroke', (d) => {
      if (d.depth === 1) {
        const idx = groupIdxMap.get(d.data.id) ?? 0;
        return LEAF_COLORS[idx % LEAF_COLORS.length];
      }
      return '#ffffff';
    })
    .attr('stroke-width', (d) => (d.depth === 1 ? 1.5 : 1))
    .style('cursor', 'pointer');

  const labels = g
    .selectAll('text')
    .data(nodes)
    .enter()
    .append('text')
    .attr('text-anchor', 'middle')
    .attr('dy', '0.32em')
    .style('pointer-events', 'none')
    .style('font-weight', (d) => (d.depth === 1 ? '700' : '600'))
    .style('fill', (d) => (d.depth === 1 ? '#0f172a' : '#ffffff'))
    .style('font-size', (d) => (d.depth === 1 ? '11px' : '10px'))
    .text((d) => {
      const lbl = d.data.name;
      return lbl.length > 14 ? lbl.slice(0, 13) + '…' : lbl;
    });

  function zoomTo(v: [number, number, number]) {
    const k = diameter / v[2];
    view = v;
    circles
      .attr('transform', (d) => `translate(${(d.x - v[0]) * k},${(d.y - v[1]) * k})`)
      .attr('r', (d) => Math.max(2, d.r * k));
    labels
      .attr('transform', (d) => {
        const yOff = d.depth === 1 && focus === rootNode ? -d.r * k + 13 : 0;
        return `translate(${(d.x - v[0]) * k},${(d.y - v[1]) * k + yOff})`;
      })
      .style('display', (d) => {
        if (d.parent !== focus) return 'none';
        return d.r * k > 18 ? 'inline' : 'none';
      });
  }

  function zoom(target: d3.HierarchyCircularNode<CirclePackNodeData>) {
    focus = target;
    const transition = svg
      .transition()
      .duration(420)
      .tween('zoom', () => {
        const interp = d3.interpolateZoom(view, [focus.x, focus.y, focus.r * 2]);
        return (t) => zoomTo(interp(t));
      });
    void transition;
  }

  zoomTo(view);

  svg.on('click', () => {
    if (focus !== rootNode) zoom(rootNode);
  });

  circles
    .on('mouseenter', function (event, d) {
      d3.select(this).attr('stroke-width', 2.4);
      const count = d.data.personIds.length;
      const prefix = d.depth === 2 && d.parent ? `${d.parent.data.name} → ` : '';
      tooltip.value = {
        visible: true,
        x: event.offsetX + 12,
        y: event.offsetY - 12,
        text: `${prefix}${d.data.name}: ${count} ${props.personsUnit}`,
      };
    })
    .on('mousemove', (event) => {
      tooltip.value.x = event.offsetX + 12;
      tooltip.value.y = event.offsetY - 12;
    })
    .on('mouseleave', function (_, d) {
      d3.select(this).attr('stroke-width', d.depth === 1 ? 1.5 : 1);
      tooltip.value.visible = false;
    })
    .on('click', (event, d) => {
      event.stopPropagation();
      if (d.depth === 1) {
        if (focus === d) {
          emit('select', { label: d.data.name, personIds: d.data.personIds });
        } else {
          zoom(d);
        }
      } else {
        const lbl = d.parent ? `${d.parent.data.name} · ${d.data.name}` : d.data.name;
        emit('select', { label: lbl, personIds: d.data.personIds });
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

watch(() => props.root, renderChart, { deep: true });
</script>

<template>
  <div class="d3-chart-wrap" ref="containerRef">
    <div v-if="!root || !root.children || root.children.length === 0" class="chart-empty">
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
