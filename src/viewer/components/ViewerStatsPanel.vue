<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import * as d3 from 'd3';
import type { LgviewStatistics, ViewerNamedCountStat } from '../shared/viewerStatistics';
import { viewerT, type ViewerLocale } from '../shared/viewerI18n';

const props = defineProps<{
  stats: LgviewStatistics;
  lang: ViewerLocale;
  compactMode?: boolean;
  title?: string;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'jump-to-code', code: string): void;
}>();

const t = (key: string, params?: Record<string, string>) =>
  viewerT(props.lang, key, params);

const activeNameTab = ref<'given' | 'surname' | 'places'>('given');
const timelineHostRef = ref<HTMLDivElement | null>(null);
const hoverPoint = ref<{ x: number; y: number; year: number; count: number } | null>(null);
let resizeObserver: ResizeObserver | null = null;

const maxBranchCount = computed(() =>
  Math.max(1, ...props.stats.branchSizes.map(b => b.count))
);

const activeNamedList = computed<ViewerNamedCountStat[]>(() => {
  if (activeNameTab.value === 'surname') return props.stats.topSurnames;
  if (activeNameTab.value === 'places') return props.stats.topPlaces;
  return props.stats.topGivenNames;
});

const maxNamedCount = computed(() =>
  Math.max(1, ...activeNamedList.value.map(item => item.count))
);

function renderTimeline() {
  const host = timelineHostRef.value;
  if (!host) return;
  d3.select(host).selectAll('svg').remove();

  const pts = props.stats.livingTimeline;
  if (!pts || pts.length === 0) return;

  const width = Math.max(host.clientWidth || 420, 240);
  const height = props.compactMode ? 190 : 240;
  const margin = { top: 20, right: 16, bottom: 28, left: 40 };
  const innerW = Math.max(width - margin.left - margin.right, 100);
  const innerH = Math.max(height - margin.top - margin.bottom, 80);

  const minY = pts[0].year;
  const maxY = pts[pts.length - 1].year;
  const xDomain: [number, number] = minY === maxY ? [minY - 5, maxY + 5] : [minY, maxY];
  const maxVal = d3.max(pts, p => p.count) || 1;

  const x = d3.scaleLinear().domain(xDomain).range([0, innerW]);
  const y = d3.scaleLinear().domain([0, maxVal]).nice().range([innerH, 0]);

  const svg = d3
    .select(host)
    .append('svg')
    .attr('width', width)
    .attr('height', height)
    .style('display', 'block');

  const defs = svg.append('defs');
  const grad = defs
    .append('linearGradient')
    .attr('id', 'lgv-stats-area-grad')
    .attr('x1', '0%')
    .attr('y1', '0%')
    .attr('x2', '0%')
    .attr('y2', '100%');
  grad.append('stop').attr('offset', '0%').attr('stop-color', '#2563eb').attr('stop-opacity', 0.34);
  grad.append('stop').attr('offset', '100%').attr('stop-color', '#2563eb').attr('stop-opacity', 0.03);

  const g = svg.append('g').attr('transform', `translate(${margin.left},${margin.top})`);

  g.append('g')
    .call(d3.axisLeft(y).ticks(4).tickSize(-innerW).tickFormat(() => ''))
    .selectAll('line')
    .style('stroke', '#e2e8f0')
    .style('stroke-dasharray', '2,3');
  g.select('.domain').remove();

  const area = d3
    .area<{ year: number; count: number }>()
    .x(d => x(d.year))
    .y0(innerH)
    .y1(d => y(d.count))
    .curve(d3.curveMonotoneX);

  const line = d3
    .line<{ year: number; count: number }>()
    .x(d => x(d.year))
    .y(d => y(d.count))
    .curve(d3.curveMonotoneX);

  g.append('path').datum(pts).attr('fill', 'url(#lgv-stats-area-grad)').attr('d', area);
  g.append('path')
    .datum(pts)
    .attr('fill', 'none')
    .attr('stroke', '#2563eb')
    .attr('stroke-width', 2.4)
    .attr('d', line);

  g.append('g')
    .attr('transform', `translate(0,${innerH})`)
    .call(d3.axisBottom(x).ticks(props.compactMode ? 4 : 6).tickFormat(d3.format('d')))
    .selectAll('text')
    .style('font-size', '11px')
    .style('fill', '#475569');

  g.append('g')
    .call(d3.axisLeft(y).ticks(4).tickFormat(d3.format('d')))
    .selectAll('text')
    .style('font-size', '11px')
    .style('fill', '#475569');

  const peak = props.stats.livingTimelinePeak;
  if (peak) {
    g.append('circle')
      .attr('cx', x(peak.year))
      .attr('cy', y(peak.count))
      .attr('r', 4.5)
      .attr('fill', '#1d4ed8')
      .attr('stroke', '#ffffff')
      .attr('stroke-width', 1.8);
  }

  const bisect = d3.bisector<{ year: number; count: number }, number>(d => d.year).center;
  g.append('rect')
    .attr('width', innerW)
    .attr('height', innerH)
    .attr('fill', 'transparent')
    .on('pointermove', (event: PointerEvent) => {
      const [mx] = d3.pointer(event);
      const yr = x.invert(mx);
      const idx = bisect(pts, yr);
      const pt = pts[Math.max(0, Math.min(pts.length - 1, idx))];
      hoverPoint.value = {
        x: Math.min(Math.max(x(pt.year) + margin.left, 56), width - 56),
        y: Math.max(y(pt.count) + margin.top - 36, 4),
        year: pt.year,
        count: pt.count,
      };
    })
    .on('pointerleave', () => {
      hoverPoint.value = null;
    });
}

onMounted(() => {
  renderTimeline();
  if (timelineHostRef.value && typeof ResizeObserver !== 'undefined') {
    resizeObserver = new ResizeObserver(() => renderTimeline());
    resizeObserver.observe(timelineHostRef.value);
  }
});

onBeforeUnmount(() => {
  resizeObserver?.disconnect();
  resizeObserver = null;
});

watch(
  () => [props.stats, props.compactMode, props.lang],
  () => renderTimeline(),
  { deep: true }
);
</script>

<template>
  <div class="lgv-stats-backdrop" @click.self="emit('close')">
    <div class="lgv-stats-modal" :class="{ compact: compactMode }" role="dialog" aria-modal="true">
      <header class="lgv-stats-head">
        <div>
          <h2>📊 {{ t('statsTitle') }}</h2>
          <p v-if="title" class="lgv-stats-sub">{{ title }}</p>
        </div>
        <button type="button" class="lgv-stats-close" @click="emit('close')">✕</button>
      </header>

      <div v-if="stats.privacyLevel !== 'full'" class="lgv-stats-privacy-banner">
        🛡️ {{ t('statsPrivacyHint') }}
      </div>

      <div class="lgv-stats-scroll">
        <!-- KPI Cards -->
        <div class="lgv-stats-kpis">
          <div class="lgv-kpi-card">
            <span class="lgv-kpi-val">{{ stats.totalPersons }}</span>
            <span class="lgv-kpi-lbl">{{ t('statsKpiPersons') }}</span>
          </div>
          <div class="lgv-kpi-card">
            <span class="lgv-kpi-val">{{ stats.totalFamilies }}</span>
            <span class="lgv-kpi-lbl">{{ t('statsKpiFamilies') }}</span>
          </div>
          <div class="lgv-kpi-card">
            <span class="lgv-kpi-val">{{ stats.maxGenerations }}</span>
            <span class="lgv-kpi-lbl">{{ t('statsKpiGenerations') }}</span>
          </div>
          <div class="lgv-kpi-card accent">
            <span class="lgv-kpi-val">
              {{ stats.livingTimelinePeak ? stats.livingTimelinePeak.year : '—' }}
            </span>
            <span class="lgv-kpi-lbl">
              {{
                stats.livingTimelinePeak
                  ? t('statsKpiPeak', { count: String(stats.livingTimelinePeak.count) })
                  : t('statsKpiPeak', { count: '0' })
              }}
            </span>
          </div>
        </div>

        <!-- 2x2 Responsive Grid -->
        <div class="lgv-stats-grid">
          <!-- Card 1: Living Relatives Timeline -->
          <section class="lgv-stats-card">
            <div class="lgv-card-head">
              <h3>📈 {{ t('statsTimelineTitle') }}</h3>
              <span v-if="stats.livingTimelinePeak" class="lgv-peak-pill">
                {{
                  t('statsTimelinePeakLabel', {
                    year: String(stats.livingTimelinePeak.year),
                    count: String(stats.livingTimelinePeak.count),
                  })
                }}
              </span>
            </div>
            <div v-if="stats.livingTimeline.length > 0" class="lgv-chart-wrap">
              <div ref="timelineHostRef" class="lgv-chart-host"></div>
              <div
                v-if="hoverPoint"
                class="lgv-chart-tooltip"
                :style="{ left: hoverPoint.x + 'px', top: hoverPoint.y + 'px' }"
              >
                <strong>{{ hoverPoint.year }}</strong>: {{ hoverPoint.count }}
              </div>
            </div>
            <p v-else class="lgv-stats-empty">{{ t('statsTimelineEmpty') }}</p>
          </section>

          <!-- Card 2: Branch Sizes -->
          <section class="lgv-stats-card">
            <div class="lgv-card-head">
              <h3>🌿 {{ t('statsBranchesTitle') }}</h3>
            </div>
            <div v-if="stats.branchSizes.length > 0" class="lgv-bar-list">
              <button
                v-for="br in stats.branchSizes"
                :key="br.id"
                type="button"
                class="lgv-bar-row clickable"
                @click="emit('jump-to-code', br.henryCode)"
              >
                <div class="lgv-bar-label-row">
                  <span class="lgv-branch-name">
                    <span class="lgv-swatch" :style="{ background: br.color }"></span>
                    {{ br.name }}
                  </span>
                  <strong>{{ br.count }}</strong>
                </div>
                <div class="lgv-bar-track">
                  <div
                    class="lgv-bar-fill"
                    :style="{
                      width: Math.max(4, Math.round((br.count / maxBranchCount) * 100)) + '%',
                      background: br.color,
                    }"
                  ></div>
                </div>
              </button>
            </div>
            <p v-else class="lgv-stats-empty">{{ t('statsBranchesEmpty') }}</p>
          </section>

          <!-- Card 3: Records -->
          <section class="lgv-stats-card">
            <div class="lgv-card-head">
              <h3>🏆 {{ t('statsRecordsTitle') }}</h3>
            </div>
            <div class="lgv-records-split">
              <div>
                <h4>{{ t('statsOldestTitle') }}</h4>
                <div v-if="stats.oldestPersons.length > 0" class="lgv-rank-list">
                  <button
                    v-for="(p, idx) in stats.oldestPersons"
                    :key="p.henryCode + '-' + idx"
                    type="button"
                    class="lgv-rank-row"
                    @click="emit('jump-to-code', p.henryCode)"
                  >
                    <span class="lgv-rank-num">{{ idx + 1 }}</span>
                    <span class="lgv-rank-name">{{ p.name }}</span>
                    <strong class="lgv-rank-val">{{ p.age }} {{ t('statsYearsUnit') }}</strong>
                  </button>
                </div>
                <p v-else class="lgv-stats-empty">{{ t('statsNoData') }}</p>
              </div>
              <div>
                <h4>{{ t('statsLargestFamiliesTitle') }}</h4>
                <div v-if="stats.largestFamilies.length > 0" class="lgv-rank-list">
                  <button
                    v-for="(fam, idx) in stats.largestFamilies"
                    :key="fam.henryCode + '-' + idx"
                    type="button"
                    class="lgv-rank-row"
                    @click="emit('jump-to-code', fam.henryCode)"
                  >
                    <span class="lgv-rank-num">{{ idx + 1 }}</span>
                    <span class="lgv-rank-name">{{ fam.label }}</span>
                    <strong class="lgv-rank-val">{{ fam.childCount }} {{ t('statsChildrenUnit') }}</strong>
                  </button>
                </div>
                <p v-else class="lgv-stats-empty">{{ t('statsNoData') }}</p>
              </div>
            </div>
          </section>

          <!-- Card 4: Names & Places -->
          <section class="lgv-stats-card">
            <div class="lgv-card-head">
              <h3>🏷️ {{ t('statsNamesPlacesTitle') }}</h3>
              <div class="lgv-tab-pills">
                <button
                  type="button"
                  :class="{ active: activeNameTab === 'given' }"
                  @click="activeNameTab = 'given'"
                >
                  {{ t('statsTabGivenNames') }}
                </button>
                <button
                  type="button"
                  :class="{ active: activeNameTab === 'surname' }"
                  @click="activeNameTab = 'surname'"
                >
                  {{ t('statsTabSurnames') }}
                </button>
                <button
                  type="button"
                  :class="{ active: activeNameTab === 'places' }"
                  @click="activeNameTab = 'places'"
                >
                  {{ t('statsTabPlaces') }}
                </button>
              </div>
            </div>
            <div v-if="activeNamedList.length > 0" class="lgv-bar-list">
              <div v-for="item in activeNamedList" :key="item.label" class="lgv-bar-row">
                <div class="lgv-bar-label-row">
                  <span class="lgv-truncate">{{ item.label }}</span>
                  <strong>{{ item.count }}</strong>
                </div>
                <div class="lgv-bar-track">
                  <div
                    class="lgv-bar-fill neutral"
                    :style="{
                      width: Math.max(5, Math.round((item.count / maxNamedCount) * 100)) + '%',
                    }"
                  ></div>
                </div>
              </div>
            </div>
            <p v-else class="lgv-stats-empty">{{ t('statsNoData') }}</p>
          </section>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.lgv-stats-backdrop {
  position: fixed;
  inset: 0;
  background: rgba(15, 23, 42, 0.56);
  z-index: 120;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 16px;
}

.lgv-stats-modal {
  background: #f8fafc;
  width: min(1080px, 100%);
  max-height: min(90dvh, 880px);
  border-radius: 16px;
  border: 1px solid #cbd5e1;
  box-shadow: 0 24px 60px rgba(15, 23, 42, 0.28);
  display: flex;
  flex-direction: column;
  overflow: hidden;
  color: #0f172a;
}

.lgv-stats-head {
  background: #ffffff;
  border-bottom: 1px solid #e2e8f0;
  padding: 14px 18px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.lgv-stats-head h2 {
  margin: 0;
  font-size: 18px;
  font-weight: 800;
}

.lgv-stats-sub {
  margin: 2px 0 0 0;
  font-size: 12.5px;
  color: #64748b;
}

.lgv-stats-close {
  border: none;
  background: #f1f5f9;
  color: #475569;
  width: 34px;
  height: 34px;
  border-radius: 999px;
  cursor: pointer;
  font-size: 15px;
  flex-shrink: 0;
}

.lgv-stats-close:hover {
  background: #e2e8f0;
  color: #0f172a;
}

.lgv-stats-privacy-banner {
  background: #eff6ff;
  border-bottom: 1px solid #bfdbfe;
  color: #1e40af;
  font-size: 12px;
  padding: 8px 18px;
}

.lgv-stats-scroll {
  overflow-y: auto;
  padding: 16px 18px 20px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.lgv-stats-kpis {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 10px;
}

.lgv-kpi-card {
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 12px;
  padding: 12px 14px;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.lgv-kpi-card.accent {
  background: linear-gradient(135deg, #eff6ff, #dbeafe);
  border-color: #93c5fd;
}

.lgv-kpi-val {
  font-size: 24px;
  font-weight: 800;
  color: #0f172a;
  line-height: 1.1;
}

.lgv-kpi-lbl {
  font-size: 12px;
  color: #475569;
}

.lgv-stats-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 14px;
}

.lgv-stats-card {
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 12px;
  padding: 14px 16px;
  display: flex;
  flex-direction: column;
  gap: 10px;
  min-width: 0;
}

.lgv-card-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 8px;
}

.lgv-card-head h3 {
  margin: 0;
  font-size: 14.5px;
  font-weight: 700;
}

.lgv-peak-pill {
  font-size: 11px;
  font-weight: 600;
  background: #eff6ff;
  color: #1d4ed8;
  border: 1px solid #bfdbfe;
  padding: 2px 8px;
  border-radius: 999px;
}

.lgv-chart-wrap {
  position: relative;
  width: 100%;
}

.lgv-chart-host {
  width: 100%;
  min-height: 190px;
}

.lgv-chart-tooltip {
  position: absolute;
  transform: translateX(-50%);
  pointer-events: none;
  background: rgba(15, 23, 42, 0.92);
  color: #ffffff;
  padding: 4px 8px;
  border-radius: 6px;
  font-size: 11.5px;
  white-space: nowrap;
}

.lgv-bar-list {
  display: flex;
  flex-direction: column;
  gap: 7px;
}

.lgv-bar-row {
  display: flex;
  flex-direction: column;
  gap: 3px;
  border: none;
  background: transparent;
  padding: 0;
  text-align: left;
  width: 100%;
  color: inherit;
}

.lgv-bar-row.clickable {
  cursor: pointer;
  padding: 3px 4px;
  border-radius: 6px;
}

.lgv-bar-row.clickable:hover {
  background: #f1f5f9;
}

.lgv-bar-label-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 8px;
  font-size: 12.5px;
}

.lgv-branch-name {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.lgv-swatch {
  width: 10px;
  height: 10px;
  border-radius: 3px;
  flex-shrink: 0;
}

.lgv-bar-track {
  width: 100%;
  height: 7px;
  border-radius: 999px;
  background: #f1f5f9;
  overflow: hidden;
}

.lgv-bar-fill {
  height: 100%;
  border-radius: 999px;
}

.lgv-bar-fill.neutral {
  background: #3b82f6;
}

.lgv-records-split {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
}

.lgv-records-split h4 {
  margin: 0 0 6px 0;
  font-size: 12px;
  font-weight: 700;
  color: #475569;
  text-transform: uppercase;
  letter-spacing: 0.03em;
}

.lgv-rank-list {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.lgv-rank-row {
  display: grid;
  grid-template-columns: 20px minmax(0, 1fr) auto;
  align-items: center;
  gap: 6px;
  border: 1px solid #f1f5f9;
  background: #f8fafc;
  border-radius: 7px;
  padding: 5px 7px;
  font-size: 12px;
  cursor: pointer;
  text-align: left;
  color: inherit;
}

.lgv-rank-row:hover {
  background: #eff6ff;
  border-color: #bfdbfe;
}

.lgv-rank-num {
  width: 18px;
  height: 18px;
  border-radius: 999px;
  background: #e2e8f0;
  color: #334155;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: 10.5px;
  font-weight: 700;
}

.lgv-rank-name,
.lgv-truncate {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.lgv-rank-val {
  color: #1d4ed8;
  white-space: nowrap;
}

.lgv-tab-pills {
  display: inline-flex;
  gap: 3px;
  background: #f1f5f9;
  padding: 3px;
  border-radius: 8px;
}

.lgv-tab-pills button {
  border: none;
  background: transparent;
  padding: 4px 8px;
  border-radius: 6px;
  font-size: 11.5px;
  font-weight: 600;
  color: #475569;
  cursor: pointer;
}

.lgv-tab-pills button.active {
  background: #ffffff;
  color: #1d4ed8;
  box-shadow: 0 1px 2px rgba(15, 23, 42, 0.08);
}

.lgv-stats-empty {
  margin: 4px 0;
  font-size: 12.5px;
  color: #64748b;
  font-style: italic;
}

.lgv-stats-modal.compact .lgv-stats-kpis {
  grid-template-columns: repeat(2, minmax(0, 1fr));
}

.lgv-stats-modal.compact .lgv-stats-grid,
.lgv-stats-modal.compact .lgv-records-split {
  grid-template-columns: 1fr;
}

@media (max-width: 780px) {
  .lgv-stats-kpis {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  .lgv-stats-grid,
  .lgv-records-split {
    grid-template-columns: 1fr;
  }
}
</style>
