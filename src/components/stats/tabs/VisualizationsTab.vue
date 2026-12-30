<script setup lang="ts">
import { computed, nextTick, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import D3SunburstChart from '../charts/D3SunburstChart.vue';
import D3ChordChart from '../charts/D3ChordChart.vue';
import D3SankeyChart from '../charts/D3SankeyChart.vue';
import D3CirclePackChart from '../charts/D3CirclePackChart.vue';
import D3PolarRoseChart, { type PolarRoseLayer } from '../charts/D3PolarRoseChart.vue';
import D3HeatmapChart from '../charts/D3HeatmapChart.vue';
import D3StreamgraphChart from '../charts/D3StreamgraphChart.vue';
import D3ForceNetworkChart from '../charts/D3ForceNetworkChart.vue';
import type { StatBucket } from '../../../composables/useStatistics';
import type {
  ChordData,
  ChordMode,
  CirclePackMode,
  CirclePackNodeData,
  ForceMode,
  ForceNetworkData,
  HeatmapData,
  SankeyData,
  SankeyMode,
  StreamgraphData,
  StreamMode,
  SunburstColorMode,
  SunburstMode,
  SunburstNodeData,
} from '../../../composables/useVisualStatistics';

const props = defineProps<{
  // Sunburst
  sunburstData: {
    root: SunburstNodeData | null;
    rootPersonName: string | null;
    implexDuplicateCount: number;
  };
  sunburstMode: SunburstMode;
  sunburstDepth: number;
  sunburstColorMode: SunburstColorMode;
  sunburstShowGaps: boolean;
  sunburstHalfCircle: boolean;
  sunburstFocusId: string | null;

  // Chord
  chordData: ChordData;
  chordMode: ChordMode;
  chordTopN: 6 | 10 | 14;

  // Sankey
  sankeyData: SankeyData;
  sankeyMode: SankeyMode;
  sankeyExcludeStayers: boolean;

  // Circle Pack
  circlePackData: CirclePackNodeData | null;
  circlePackMode: CirclePackMode;

  // Polar Rose
  polarRoseData: {
    birth: StatBucket[];
    birthN: number;
    marriage: StatBucket[];
    marriageN: number;
    death: StatBucket[];
    deathN: number;
  };
  polarScaleMode: 'absolute' | 'relative';
  polarLayers: { birth: boolean; marriage: boolean; death: boolean };

  // Heatmap
  heatmapData: HeatmapData;

  // Streamgraph
  streamgraphData: StreamgraphData;
  streamMode: StreamMode;
  streamGivenSex: 'all' | 'M' | 'F';

  // Force Network
  forceNetworkData: ForceNetworkData;
  forceMode: ForceMode;

  // Scroll target from cross-links
  targetSection?: string | null;
}>();

const emit = defineEmits<{
  (e: 'update:sunburstMode', v: SunburstMode): void;
  (e: 'update:sunburstDepth', v: number): void;
  (e: 'update:sunburstColorMode', v: SunburstColorMode): void;
  (e: 'update:sunburstShowGaps', v: boolean): void;
  (e: 'update:sunburstHalfCircle', v: boolean): void;
  (e: 'update:sunburstFocusId', v: string | null): void;
  (e: 'update:chordMode', v: ChordMode): void;
  (e: 'update:chordTopN', v: 6 | 10 | 14): void;
  (e: 'update:sankeyMode', v: SankeyMode): void;
  (e: 'update:sankeyExcludeStayers', v: boolean): void;
  (e: 'update:circlePackMode', v: CirclePackMode): void;
  (e: 'update:polarScaleMode', v: 'absolute' | 'relative'): void;
  (e: 'update:polarLayers', v: { birth: boolean; marriage: boolean; death: boolean }): void;
  (e: 'update:streamMode', v: StreamMode): void;
  (e: 'update:streamGivenSex', v: 'all' | 'M' | 'F'): void;
  (e: 'update:forceMode', v: ForceMode): void;
  (e: 'drilldown', payload: { title: string; personIds: string[] }): void;
  (e: 'clear-target-section'): void;
  (e: 'open-fan-chart', personId: string): void;
}>();

const { t } = useI18n();

const monthLabels = computed(() => [
  t('stats_month_1'),
  t('stats_month_2'),
  t('stats_month_3'),
  t('stats_month_4'),
  t('stats_month_5'),
  t('stats_month_6'),
  t('stats_month_7'),
  t('stats_month_8'),
  t('stats_month_9'),
  t('stats_month_10'),
  t('stats_month_11'),
  t('stats_month_12'),
]);

const polarLayerConfigs = computed<PolarRoseLayer[]>(() => [
  {
    key: 'birth',
    label: t('stats_vis_layer_births'),
    color: '#0ea5e9',
    buckets: props.polarRoseData.birth,
    total: props.polarRoseData.birthN,
    enabled: props.polarLayers.birth,
  },
  {
    key: 'marriage',
    label: t('stats_vis_layer_marriages'),
    color: '#f59e0b',
    buckets: props.polarRoseData.marriage,
    total: props.polarRoseData.marriageN,
    enabled: props.polarLayers.marriage,
  },
  {
    key: 'death',
    label: t('stats_vis_layer_deaths'),
    color: '#64748b',
    buckets: props.polarRoseData.death,
    total: props.polarRoseData.deathN,
    enabled: props.polarLayers.death,
  },
]);

const sankeyHeaders = computed(() =>
  props.sankeyMode === 'migration'
    ? [t('col_birth_place'), t('stats_vis_sankey_col_marriage'), t('col_death_place')]
    : [t('stats_vis_sankey_col_parent_occu'), t('stats_vis_sankey_col_child_occu')]
);

function togglePolarLayer(key: 'birth' | 'marriage' | 'death') {
  emit('update:polarLayers', {
    ...props.polarLayers,
    [key]: !props.polarLayers[key],
  });
}

watch(
  () => props.targetSection,
  async (sec) => {
    if (!sec) return;
    await nextTick();
    const el = document.getElementById(`vis-${sec}`);
    if (el) {
      el.scrollIntoView({ behavior: 'smooth', block: 'start' });
    }
    emit('clear-target-section');
  },
  { immediate: true }
);
</script>

<template>
  <div class="vis-grid">
    <!-- 1. Sunburst (Full Span) -->
    <section id="vis-sunburst" class="stat-card full-span">
      <div class="card-head">
        <div class="head-left">
          <h3>☀️ {{ t('stats_vis_sunburst_title') }}</h3>
          <span v-if="sunburstData.rootPersonName" class="sample-badge">
            {{ sunburstData.rootPersonName }}
          </span>
          <span v-if="sunburstMode === 'ancestors' && sunburstData.implexDuplicateCount > 0" class="accent-badge">
            Implex: {{ sunburstData.implexDuplicateCount }}
          </span>
        </div>

        <div class="card-controls">
          <div class="seg-toggle">
            <button
              :class="{ active: sunburstMode === 'ancestors' }"
              @click="emit('update:sunburstMode', 'ancestors')"
            >
              {{ t('stats_vis_sunburst_ancestors') }}
            </button>
            <button
              :class="{ active: sunburstMode === 'descendants' }"
              @click="emit('update:sunburstMode', 'descendants')"
            >
              {{ t('stats_vis_sunburst_descendants') }}
            </button>
          </div>

          <select
            class="ctrl-select"
            :value="sunburstColorMode"
            @change="emit('update:sunburstColorMode', ($event.target as HTMLSelectElement).value as SunburstColorMode)"
          >
            <option value="implex">{{ t('stats_vis_color_implex') }}</option>
            <option value="completeness">{{ t('stats_vis_color_completeness') }}</option>
            <option value="lifespan">{{ t('stats_vis_color_lifespan') }}</option>
            <option value="branch">{{ t('stats_vis_color_branch') }}</option>
            <option value="generation">{{ t('stats_vis_color_generation') }}</option>
          </select>

          <label class="ctrl-inline">
            <span>{{ t('stats_vis_depth') }}</span>
            <select
              class="ctrl-select"
              :value="sunburstDepth"
              @change="emit('update:sunburstDepth', Number(($event.target as HTMLSelectElement).value))"
            >
              <option v-for="d in [4, 5, 6, 7, 8]" :key="d" :value="d">{{ d }}</option>
            </select>
          </label>

          <label v-if="sunburstMode === 'ancestors'" class="ctrl-check">
            <input
              type="checkbox"
              :checked="sunburstShowGaps"
              @change="emit('update:sunburstShowGaps', ($event.target as HTMLInputElement).checked)"
            />
            <span>{{ t('stats_vis_show_gaps') }}</span>
          </label>

          <div class="seg-toggle">
            <button
              :class="{ active: !sunburstHalfCircle }"
              @click="emit('update:sunburstHalfCircle', false)"
            >
              360°
            </button>
            <button
              :class="{ active: sunburstHalfCircle }"
              @click="emit('update:sunburstHalfCircle', true)"
            >
              180°
            </button>
          </div>

          <button
            v-if="sunburstFocusId"
            class="mini-btn"
            @click="emit('update:sunburstFocusId', null)"
          >
            ↺ {{ t('stats_vis_reset_focus') }}
          </button>

          <button
            v-if="sunburstData.root?.personId"
            type="button"
            class="mini-btn"
            :title="t('fanchart_open_from_sunburst_tooltip')"
            @click="emit('open-fan-chart', sunburstData.root.personId!)"
          >
            🪭 {{ t('fanchart_open_from_sunburst_btn') }}
          </button>
        </div>
      </div>
      <p class="card-hint">{{ t('stats_vis_sunburst_hint') }}</p>
      <D3SunburstChart
        :root="sunburstData.root"
        :color-mode="sunburstColorMode"
        :half-circle="sunburstHalfCircle"
        :empty-text="t('stats_no_data')"
        :gap-label="t('stats_sex_unknown')"
        :years-unit="t('stats_years_unit')"
        @select="p => emit('drilldown', { title: `${t('stats_vis_sunburst_title')}: ${p.label}`, personIds: p.personIds })"
        @focus-person="pid => emit('update:sunburstFocusId', pid)"
      />
    </section>

    <!-- 2. Polar Rose (Windrose) + 3. Heatmap (2-col grid) -->
    <section id="vis-polar" class="stat-card">
      <div class="card-head">
        <h3>🧭 {{ t('stats_vis_polar_title') }}</h3>
        <div class="card-controls">
          <div class="seg-toggle">
            <button
              :class="{ active: polarScaleMode === 'relative' }"
              @click="emit('update:polarScaleMode', 'relative')"
            >
              %
            </button>
            <button
              :class="{ active: polarScaleMode === 'absolute' }"
              @click="emit('update:polarScaleMode', 'absolute')"
            >
              {{ t('stats_vis_scale_abs') }}
            </button>
          </div>
        </div>
      </div>

      <div class="layer-chips">
        <button
          class="layer-chip"
          :class="{ active: polarLayers.birth }"
          style="--chip-color: #0ea5e9"
          @click="togglePolarLayer('birth')"
        >
          <span class="chip-dot"></span>
          {{ t('stats_vis_layer_births') }} (n = {{ polarRoseData.birthN }})
        </button>
        <button
          class="layer-chip"
          :class="{ active: polarLayers.marriage }"
          style="--chip-color: #f59e0b"
          @click="togglePolarLayer('marriage')"
        >
          <span class="chip-dot"></span>
          {{ t('stats_vis_layer_marriages') }} (n = {{ polarRoseData.marriageN }})
        </button>
        <button
          class="layer-chip"
          :class="{ active: polarLayers.death }"
          style="--chip-color: #64748b"
          @click="togglePolarLayer('death')"
        >
          <span class="chip-dot"></span>
          {{ t('stats_vis_layer_deaths') }} (n = {{ polarRoseData.deathN }})
        </button>
      </div>

      <D3PolarRoseChart
        :layers="polarLayerConfigs"
        :month-labels="monthLabels"
        :scale-mode="polarScaleMode"
        :empty-text="t('stats_no_data')"
        @select="p => emit('drilldown', { title: p.label, personIds: p.personIds })"
      />
    </section>

    <section id="vis-heatmap" class="stat-card">
      <div class="card-head">
        <h3>🔥 {{ t('stats_vis_heatmap_title') }}</h3>
        <span class="sample-badge">n = {{ heatmapData.sampleSize }}</span>
      </div>
      <p class="card-hint">{{ t('stats_vis_heatmap_hint') }}</p>
      <D3HeatmapChart
        :data="heatmapData"
        :empty-text="t('stats_no_data')"
        :years-unit="t('stats_years_unit')"
        @select="p => emit('drilldown', { title: `${t('stats_vis_heatmap_title')}: ${p.label}`, personIds: p.personIds })"
      />
    </section>

    <!-- 4. Streamgraph (Full Span or 2-col - spans nicely) -->
    <section id="vis-stream" class="stat-card full-span">
      <div class="card-head">
        <div class="head-left">
          <h3>🌊 {{ t('stats_vis_stream_title') }}</h3>
          <span class="sample-badge">n = {{ streamgraphData.totalPoints }}</span>
        </div>

        <div class="card-controls">
          <div class="seg-toggle">
            <button
              :class="{ active: streamMode === 'surnames' }"
              @click="emit('update:streamMode', 'surnames')"
            >
              {{ t('col_surname') }}
            </button>
            <button
              :class="{ active: streamMode === 'given_names' }"
              @click="emit('update:streamMode', 'given_names')"
            >
              {{ t('col_given') }}
            </button>
            <button
              :class="{ active: streamMode === 'birth_places' }"
              @click="emit('update:streamMode', 'birth_places')"
            >
              {{ t('col_birth_place') }}
            </button>
          </div>

          <div v-if="streamMode === 'given_names'" class="seg-toggle">
            <button
              :class="{ active: streamGivenSex === 'all' }"
              @click="emit('update:streamGivenSex', 'all')"
            >
              {{ t('stats_filter_all') }}
            </button>
            <button
              :class="{ active: streamGivenSex === 'M' }"
              @click="emit('update:streamGivenSex', 'M')"
            >
              {{ t('stats_short_male') }}
            </button>
            <button
              :class="{ active: streamGivenSex === 'F' }"
              @click="emit('update:streamGivenSex', 'F')"
            >
              {{ t('stats_short_female') }}
            </button>
          </div>
        </div>
      </div>
      <D3StreamgraphChart
        :data="streamgraphData"
        :empty-text="t('stats_vis_stream_empty')"
        :persons-unit="t('stats_persons_unit')"
        @select="p => emit('drilldown', { title: `${t('stats_vis_stream_title')}: ${p.label}`, personIds: p.personIds })"
      />
    </section>

    <!-- 5. Sankey (Full Span) -->
    <section id="vis-sankey" class="stat-card full-span">
      <div class="card-head">
        <div class="head-left">
          <h3>🔀 {{ t('stats_vis_sankey_title') }}</h3>
          <span class="sample-badge">{{ sankeyData.totalFlows }} {{ t('stats_vis_flows_unit') }}</span>
        </div>

        <div class="card-controls">
          <div class="seg-toggle">
            <button
              :class="{ active: sankeyMode === 'migration' }"
              @click="emit('update:sankeyMode', 'migration')"
            >
              {{ t('stats_vis_sankey_migration') }}
            </button>
            <button
              :class="{ active: sankeyMode === 'occupation' }"
              @click="emit('update:sankeyMode', 'occupation')"
            >
              {{ t('stats_vis_sankey_occupation') }}
            </button>
          </div>

          <label v-if="sankeyMode === 'migration'" class="ctrl-check">
            <input
              type="checkbox"
              :checked="sankeyExcludeStayers"
              @change="emit('update:sankeyExcludeStayers', ($event.target as HTMLInputElement).checked)"
            />
            <span>{{ t('stats_vis_sankey_exclude_stayers') }}</span>
          </label>
        </div>
      </div>
      <D3SankeyChart
        :data="sankeyData"
        :column-headers="sankeyHeaders"
        :other-label="t('stats_vis_other_bucket')"
        :empty-text="t('stats_no_data')"
        :persons-unit="t('stats_persons_unit')"
        @select="p => emit('drilldown', { title: p.label, personIds: p.personIds })"
      />
    </section>

    <!-- 6. Chord Diagram (Full Span) -->
    <section id="vis-chord" class="stat-card full-span">
      <div class="card-head">
        <div class="head-left">
          <h3>💍 {{ t('stats_vis_chord_title') }}</h3>
          <span class="sample-badge">{{ chordData.totalLinks }} {{ t('stats_vis_marriages_unit') }}</span>
        </div>

        <div class="card-controls">
          <div class="seg-toggle">
            <button
              :class="{ active: chordMode === 'surnames' }"
              @click="emit('update:chordMode', 'surnames')"
            >
              {{ t('stats_vis_chord_surnames') }}
            </button>
            <button
              :class="{ active: chordMode === 'places' }"
              @click="emit('update:chordMode', 'places')"
            >
              {{ t('stats_vis_chord_places') }}
            </button>
          </div>

          <div class="seg-toggle">
            <button
              v-for="n in ([6, 10, 14] as const)"
              :key="n"
              :class="{ active: chordTopN === n }"
              @click="emit('update:chordTopN', n)"
            >
              Top {{ n }}
            </button>
          </div>
        </div>
      </div>
      <D3ChordChart
        :data="chordData"
        :empty-text="t('stats_no_data')"
        :marriages-unit="t('stats_vis_marriages_unit')"
        @select="p => emit('drilldown', { title: `${t('stats_vis_chord_title')}: ${p.label}`, personIds: p.personIds })"
      />
    </section>

    <!-- 7. Circle Packing (Full Span) -->
    <section id="vis-circlepack" class="stat-card full-span">
      <div class="card-head">
        <div class="head-left">
          <h3>🫧 {{ t('stats_vis_circlepack_title') }}</h3>
        </div>

        <div class="card-controls">
          <div class="seg-toggle">
            <button
              :class="{ active: circlePackMode === 'place_surname' }"
              @click="emit('update:circlePackMode', 'place_surname')"
            >
              {{ t('stats_vis_cp_place_surname') }}
            </button>
            <button
              :class="{ active: circlePackMode === 'surname_given' }"
              @click="emit('update:circlePackMode', 'surname_given')"
            >
              {{ t('stats_vis_cp_surname_given') }}
            </button>
          </div>
        </div>
      </div>
      <p class="card-hint">{{ t('stats_vis_circlepack_hint') }}</p>
      <D3CirclePackChart
        :root="circlePackData"
        :empty-text="t('stats_no_data')"
        :persons-unit="t('stats_persons_unit')"
        @select="p => emit('drilldown', { title: p.label, personIds: p.personIds })"
      />
    </section>

    <!-- 8. Force Network (Full Span) -->
    <section id="vis-network" class="stat-card full-span">
      <div class="card-head">
        <div class="head-left">
          <h3>🕸️ {{ t('stats_vis_network_title') }}</h3>
          <span class="sample-badge">
            {{ forceNetworkData.nodes.length }} {{ t('stats_vis_nodes_unit') }} · {{ forceNetworkData.links.length }} {{ t('stats_vis_links_unit') }}
          </span>
          <span v-if="forceNetworkData.capped" class="accent-badge">
            {{ t('stats_vis_network_capped') }}
          </span>
        </div>

        <div class="card-controls">
          <div class="seg-toggle">
            <button
              :class="{ active: forceMode === 'auto' }"
              @click="emit('update:forceMode', 'auto')"
            >
              Auto
            </button>
            <button
              :class="{ active: forceMode === 'surnames' }"
              @click="emit('update:forceMode', 'surnames')"
            >
              {{ t('stats_vis_network_surnames') }}
            </button>
            <button
              :class="{ active: forceMode === 'persons' }"
              @click="emit('update:forceMode', 'persons')"
            >
              {{ t('stats_vis_network_persons') }}
            </button>
          </div>
        </div>
      </div>
      <p class="card-hint">{{ t('stats_vis_network_hint') }}</p>
      <D3ForceNetworkChart
        :data="forceNetworkData"
        :empty-text="t('stats_no_data')"
        :persons-unit="t('stats_persons_unit')"
        :connections-unit="t('stats_vis_links_unit')"
        @select="p => emit('drilldown', { title: p.label, personIds: p.personIds })"
      />
    </section>
  </div>
</template>

<style scoped>
.vis-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(400px, 1fr));
  gap: 1rem;
}

.full-span {
  grid-column: 1 / -1;
}

.stat-card {
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 10px;
  padding: 0.95rem 1.05rem;
  display: flex;
  flex-direction: column;
  gap: 0.6rem;
}

.card-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.6rem;
  flex-wrap: wrap;
}

.head-left {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  flex-wrap: wrap;
}

.card-head h3 {
  margin: 0;
  font-size: 0.94rem;
  font-weight: 700;
  color: #1e293b;
}

.card-hint {
  margin: 0;
  font-size: 0.76rem;
  color: #64748b;
}

.card-controls {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  flex-wrap: wrap;
}

.sample-badge {
  font-size: 0.72rem;
  font-weight: 600;
  color: #475569;
  background: #f1f5f9;
  padding: 0.15rem 0.48rem;
  border-radius: 999px;
}

.accent-badge {
  font-size: 0.72rem;
  font-weight: 600;
  color: #be123c;
  background: #ffe4e6;
  padding: 0.15rem 0.48rem;
  border-radius: 999px;
}

.seg-toggle {
  display: inline-flex;
  background: #f1f5f9;
  border-radius: 6px;
  padding: 2px;
}

.seg-toggle button {
  border: none;
  background: transparent;
  padding: 0.22rem 0.52rem;
  font-size: 0.73rem;
  font-weight: 600;
  color: #64748b;
  border-radius: 5px;
  cursor: pointer;
}

.seg-toggle button.active {
  background: #ffffff;
  color: #0f172a;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.08);
}

.ctrl-select {
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  padding: 0.22rem 0.45rem;
  font-size: 0.75rem;
  background: #ffffff;
  color: #0f172a;
}

.ctrl-inline {
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
  font-size: 0.74rem;
  font-weight: 600;
  color: #475569;
}

.ctrl-check {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  font-size: 0.75rem;
  font-weight: 600;
  color: #334155;
  cursor: pointer;
}

.mini-btn {
  border: 1px solid #cbd5e1;
  background: #ffffff;
  color: #334155;
  font-size: 0.73rem;
  font-weight: 600;
  padding: 0.22rem 0.5rem;
  border-radius: 6px;
  cursor: pointer;
}

.mini-btn:hover {
  background: #f1f5f9;
}

.layer-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 0.45rem;
}

.layer-chip {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  border: 1px solid #cbd5e1;
  background: #f8fafc;
  color: #64748b;
  font-size: 0.74rem;
  font-weight: 600;
  padding: 0.24rem 0.55rem;
  border-radius: 999px;
  cursor: pointer;
  transition: all 0.15s;
}

.layer-chip .chip-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--chip-color);
  opacity: 0.35;
}

.layer-chip.active {
  border-color: var(--chip-color);
  background: #ffffff;
  color: #0f172a;
}

.layer-chip.active .chip-dot {
  opacity: 1;
}
</style>
