<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount, watch } from 'vue';
import * as d3 from 'd3';
import type { ForceNetworkData, ForceNodeData, ForceLinkData } from '../../../composables/useVisualStatistics';

const props = withDefaults(
  defineProps<{
    data: ForceNetworkData;
    height?: number;
    emptyText?: string;
    personsUnit?: string;
    connectionsUnit?: string;
  }>(),
  {
    height: 430,
    emptyText: 'Keine Daten vorhanden',
    personsUnit: 'Personen',
    connectionsUnit: 'Verbindungen',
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

interface SimNode extends ForceNodeData, d3.SimulationNodeDatum {
  radius: number;
}

interface SimLink extends d3.SimulationLinkDatum<SimNode> {
  weight: number;
  kind: ForceLinkData['kind'];
  personIds: string[];
}

let simulation: d3.Simulation<SimNode, SimLink> | null = null;
let resizeObserver: ResizeObserver | null = null;

function stopSimulation() {
  if (simulation) {
    simulation.stop();
    simulation = null;
  }
}

function renderChart() {
  stopSimulation();
  const container = containerRef.value;
  if (!container) return;

  d3.select(container).selectAll('svg').remove();
  if (!props.data || props.data.nodes.length === 0) return;

  const width = Math.max(container.clientWidth || 620, 300);
  const height = props.height;

  const maxCount = d3.max(props.data.nodes, (n) => n.count) || 1;
  const rScale = d3
    .scaleSqrt()
    .domain([1, Math.max(2, maxCount)])
    .range(props.data.effectiveMode === 'persons' ? [6, 9] : [8, 26]);

  const nodes: SimNode[] = props.data.nodes.map((n) => ({
    ...n,
    radius: rScale(n.count),
  }));

  const links: SimLink[] = props.data.links.map((l) => ({
    source: l.source,
    target: l.target,
    weight: l.weight,
    kind: l.kind,
    personIds: l.personIds,
  }));

  // Neighbor lookup for hover highlight
  const neighborMap = new Map<string, Set<string>>();
  for (const l of props.data.links) {
    if (!neighborMap.has(l.source)) neighborMap.set(l.source, new Set());
    if (!neighborMap.has(l.target)) neighborMap.set(l.target, new Set());
    neighborMap.get(l.source)!.add(l.target);
    neighborMap.get(l.target)!.add(l.source);
  }

  const svg = d3
    .select(container)
    .append('svg')
    .attr('width', width)
    .attr('height', height)
    .style('cursor', 'grab');

  const zoomLayer = svg.append('g');

  const zoom = d3
    .zoom<SVGSVGElement, unknown>()
    .scaleExtent([0.35, 3.5])
    .on('zoom', (event) => {
      zoomLayer.attr('transform', event.transform);
    });
  svg.call(zoom);

  const linkElems = zoomLayer
    .append('g')
    .selectAll('line')
    .data(links)
    .enter()
    .append('line')
    .attr('stroke', (d) => (d.kind === 'marriage' ? '#f59e0b' : d.kind === 'parent' ? '#94a3b8' : '#6366f1'))
    .attr('stroke-opacity', 0.55)
    .attr('stroke-width', (d) => Math.min(6, 1 + Math.sqrt(d.weight)))
    .style('cursor', 'pointer');

  const nodeGroups = zoomLayer
    .append('g')
    .selectAll('g')
    .data(nodes)
    .enter()
    .append('g')
    .style('cursor', 'pointer');

  const nodeCircles = nodeGroups
    .append('circle')
    .attr('r', (d) => d.radius)
    .attr('fill', (d) => d.color)
    .attr('stroke', '#ffffff')
    .attr('stroke-width', 1.6);

  const nodeLabels = nodeGroups
    .append('text')
    .attr('dy', (d) => d.radius + 11)
    .attr('text-anchor', 'middle')
    .style('font-size', '10px')
    .style('font-weight', '600')
    .style('fill', '#334155')
    .style('pointer-events', 'none')
    .text((d) => (d.label.length > 16 ? d.label.slice(0, 15) + '…' : d.label));

  // Drag behavior
  const drag = d3
    .drag<SVGGElement, SimNode>()
    .on('start', (event, d) => {
      if (!event.active && simulation) simulation.alphaTarget(0.25).restart();
      d.fx = d.x;
      d.fy = d.y;
    })
    .on('drag', (event, d) => {
      d.fx = event.x;
      d.fy = event.y;
    })
    .on('end', (event, d) => {
      if (!event.active && simulation) simulation.alphaTarget(0);
      d.fx = null;
      d.fy = null;
    });

  nodeGroups.call(drag);

  // Hover & click interactions
  nodeGroups
    .on('mouseenter', (event, d) => {
      const neighbors = neighborMap.get(d.id) ?? new Set<string>();
      nodeCircles.attr('opacity', (n) => (n.id === d.id || neighbors.has(n.id) ? 1 : 0.16));
      nodeLabels.attr('opacity', (n) => (n.id === d.id || neighbors.has(n.id) ? 1 : 0.16));
      linkElems.attr('stroke-opacity', (l) => {
        const sId = typeof l.source === 'string' ? l.source : (l.source as SimNode).id;
        const tId = typeof l.target === 'string' ? l.target : (l.target as SimNode).id;
        return sId === d.id || tId === d.id ? 0.9 : 0.08;
      });
      tooltip.value = {
        visible: true,
        x: event.offsetX + 12,
        y: event.offsetY - 12,
        text:
          props.data.effectiveMode === 'surnames'
            ? `${d.label}: ${d.count} ${props.personsUnit} · ${neighbors.size} ${props.connectionsUnit}`
            : `${d.label} (${d.group})`,
      };
    })
    .on('mousemove', (event) => {
      tooltip.value.x = event.offsetX + 12;
      tooltip.value.y = event.offsetY - 12;
    })
    .on('mouseleave', () => {
      nodeCircles.attr('opacity', 1);
      nodeLabels.attr('opacity', 1);
      linkElems.attr('stroke-opacity', 0.55);
      tooltip.value.visible = false;
    })
    .on('click', (event, d) => {
      event.stopPropagation();
      emit('select', { label: d.label, personIds: d.personIds });
    });

  linkElems
    .on('mouseenter', (event, d) => {
      const sNode = d.source as SimNode;
      const tNode = d.target as SimNode;
      tooltip.value = {
        visible: true,
        x: event.offsetX + 12,
        y: event.offsetY - 12,
        text: `${sNode.label} ↔ ${tNode.label} (${d.weight})`,
      };
    })
    .on('mousemove', (event) => {
      tooltip.value.x = event.offsetX + 12;
      tooltip.value.y = event.offsetY - 12;
    })
    .on('mouseleave', () => {
      tooltip.value.visible = false;
    })
    .on('click', (event, d) => {
      event.stopPropagation();
      const sNode = d.source as SimNode;
      const tNode = d.target as SimNode;
      emit('select', { label: `${sNode.label} ↔ ${tNode.label}`, personIds: d.personIds });
    });

  simulation = d3
    .forceSimulation<SimNode>(nodes)
    .force(
      'link',
      d3
        .forceLink<SimNode, SimLink>(links)
        .id((d) => d.id)
        .distance(props.data.effectiveMode === 'persons' ? 52 : 82)
    )
    .force('charge', d3.forceManyBody().strength(props.data.effectiveMode === 'persons' ? -110 : -240))
    .force('center', d3.forceCenter(width / 2, height / 2))
    .force('collide', d3.forceCollide<SimNode>((d) => d.radius + 10))
    .on('tick', () => {
      linkElems
        .attr('x1', (d) => (d.source as SimNode).x ?? 0)
        .attr('y1', (d) => (d.source as SimNode).y ?? 0)
        .attr('x2', (d) => (d.target as SimNode).x ?? 0)
        .attr('y2', (d) => (d.target as SimNode).y ?? 0);

      nodeGroups.attr('transform', (d) => `translate(${d.x ?? 0},${d.y ?? 0})`);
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
  stopSimulation();
  resizeObserver?.disconnect();
});

watch(() => props.data, renderChart, { deep: true });
</script>

<template>
  <div class="d3-chart-wrap" ref="containerRef">
    <div v-if="!data || data.nodes.length === 0" class="chart-empty">{{ emptyText }}</div>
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
  min-height: 200px;
  border: 1px solid #f1f5f9;
  border-radius: 8px;
  background: #fcfdff;
  overflow: hidden;
}

.chart-empty {
  padding: 2.5rem 1rem;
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
