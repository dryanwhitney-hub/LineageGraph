<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import D3BarChart from '../charts/D3BarChart.vue';
import type { LineSeries, StatBucket } from '../../../composables/useStatistics';

defineProps<{
  namesPlaces: {
    uniqueSurnames: number;
    uniqueGivenNames: number;
    topSurnames: StatBucket[];
    topGivenNames: StatBucket[];
    surnameTrends: LineSeries[];
    givenNameTrends: LineSeries[];
    topBirthPlaces: StatBucket[];
    topDeathPlaces: StatBucket[];
    topMarriagePlaces: StatBucket[];
    topOccupations: StatBucket[];
    occupationN: number;
    mobility: {
      sampleSize: number;
      stayedCount: number;
      movedCount: number;
      stayedPct: number | null;
      movedPct: number | null;
      stayedIds: string[];
      movedIds: string[];
      topRoutes: StatBucket[];
    };
  };
  givenNameSex: 'all' | 'M' | 'F';
}>();

const emit = defineEmits<{
  (e: 'update:givenNameSex', sex: 'all' | 'M' | 'F'): void;
  (e: 'drilldown', payload: { title: string; personIds: string[] }): void;
  (e: 'open-visual', section?: string): void;
}>();

const { t } = useI18n();
</script>

<template>
  <div class="tab-grid">
    <!-- Top Nachnamen -->
    <section class="stat-card">
      <div class="card-head">
        <h3>{{ t('stats_top_surnames') }}</h3>
        <span class="sample-badge">{{ namesPlaces.uniqueSurnames }} {{ t('stats_unique_label') }}</span>
      </div>
      <D3BarChart
        :data="namesPlaces.topSurnames"
        orientation="horizontal"
        color="#2563eb"
        :empty-text="t('stats_no_data')"
        @select="b => emit('drilldown', { title: `${t('col_surname')}: ${b.label}`, personIds: b.personIds })"
      />
    </section>

    <!-- Top Vornamen -->
    <section class="stat-card">
      <div class="card-head">
        <div class="head-left">
          <h3>{{ t('stats_top_given_names') }}</h3>
          <span class="sample-badge">{{ namesPlaces.uniqueGivenNames }} {{ t('stats_unique_label') }}</span>
        </div>
        <div class="seg-toggle">
          <button
            :class="{ active: givenNameSex === 'all' }"
            @click="emit('update:givenNameSex', 'all')"
          >
            {{ t('stats_filter_all') }}
          </button>
          <button
            :class="{ active: givenNameSex === 'M' }"
            @click="emit('update:givenNameSex', 'M')"
          >
            {{ t('stats_short_male') }}
          </button>
          <button
            :class="{ active: givenNameSex === 'F' }"
            @click="emit('update:givenNameSex', 'F')"
          >
            {{ t('stats_short_female') }}
          </button>
        </div>
      </div>
      <D3BarChart
        :data="namesPlaces.topGivenNames"
        orientation="horizontal"
        color="#7c3aed"
        :empty-text="t('stats_no_data')"
        @select="b => emit('drilldown', { title: `${t('col_given')}: ${b.label}`, personIds: b.personIds })"
      />
    </section>

    <!-- Querverweis zum Namens- & Orts-Streamgraph -->
    <div class="visual-banner full-span">
      <span>🌊 {{ t('stats_vis_stream_banner') }}</span>
      <button class="vis-link-btn" @click="emit('open-visual', 'stream')">
        {{ t('stats_vis_open_stream_btn') }} →
      </button>
    </div>

    <!-- Geburtsorte -->
    <section class="stat-card">
      <div class="card-head">
        <h3>{{ t('stats_top_birth_places') }}</h3>
      </div>
      <D3BarChart
        :data="namesPlaces.topBirthPlaces"
        orientation="horizontal"
        color="#0ea5e9"
        :empty-text="t('stats_no_data')"
        @select="b => emit('drilldown', { title: `${t('col_birth_place')}: ${b.label}`, personIds: b.personIds })"
      />
    </section>

    <!-- Sterbeorte -->
    <section class="stat-card">
      <div class="card-head">
        <h3>{{ t('stats_top_death_places') }}</h3>
      </div>
      <D3BarChart
        :data="namesPlaces.topDeathPlaces"
        orientation="horizontal"
        color="#64748b"
        :empty-text="t('stats_no_data')"
        @select="b => emit('drilldown', { title: `${t('col_death_place')}: ${b.label}`, personIds: b.personIds })"
      />
    </section>

    <!-- Heiratsorte -->
    <section class="stat-card">
      <div class="card-head">
        <h3>{{ t('stats_top_marriage_places') }}</h3>
      </div>
      <D3BarChart
        :data="namesPlaces.topMarriagePlaces"
        orientation="horizontal"
        color="#f59e0b"
        :empty-text="t('stats_no_data')"
        @select="b => emit('drilldown', { title: `${t('stats_top_marriage_places')}: ${b.label}`, personIds: b.personIds })"
      />
    </section>

    <!-- Berufe -->
    <section class="stat-card">
      <div class="card-head">
        <h3>{{ t('stats_top_occupations') }}</h3>
        <span class="sample-badge">n = {{ namesPlaces.occupationN }}</span>
      </div>
      <D3BarChart
        :data="namesPlaces.topOccupations"
        orientation="horizontal"
        color="#10b981"
        :empty-text="t('stats_no_data')"
        @select="b => emit('drilldown', { title: `${t('col_occu')}: ${b.label}`, personIds: b.personIds })"
      />
    </section>

    <!-- Ortsmobilität (Geburts- vs. Sterbeort) -->
    <section class="stat-card full-span">
      <div class="card-head">
        <div class="head-left">
          <h3>{{ t('stats_place_mobility') }}</h3>
          <span class="sample-badge">n = {{ namesPlaces.mobility.sampleSize }}</span>
        </div>
        <div class="head-right">
          <span class="mobility-hint">{{ t('stats_mobility_hint') }}</span>
          <button class="vis-link-btn" @click="emit('open-visual', 'sankey')">
            🔀 {{ t('stats_vis_open_sankey_btn') }} →
          </button>
        </div>
      </div>

      <div v-if="namesPlaces.mobility.sampleSize === 0" class="empty-inline">
        {{ t('stats_no_data') }}
      </div>
      <div v-else class="mobility-layout">
        <div class="mobility-summary">
          <div
            class="mobility-kpi clickable"
            @click="emit('drilldown', { title: t('stats_mobility_stayed'), personIds: namesPlaces.mobility.stayedIds })"
          >
            <span class="mobility-kpi-label">{{ t('stats_mobility_stayed') }}</span>
            <strong class="mobility-kpi-val stayed">
              {{ namesPlaces.mobility.stayedPct !== null ? `${namesPlaces.mobility.stayedPct.toFixed(1)}%` : '—' }}
            </strong>
            <span class="mobility-kpi-sub">{{ namesPlaces.mobility.stayedCount }} / {{ namesPlaces.mobility.sampleSize }}</span>
          </div>
          <div
            class="mobility-kpi clickable"
            @click="emit('drilldown', { title: t('stats_mobility_moved'), personIds: namesPlaces.mobility.movedIds })"
          >
            <span class="mobility-kpi-label">{{ t('stats_mobility_moved') }}</span>
            <strong class="mobility-kpi-val moved">
              {{ namesPlaces.mobility.movedPct !== null ? `${namesPlaces.mobility.movedPct.toFixed(1)}%` : '—' }}
            </strong>
            <span class="mobility-kpi-sub">{{ namesPlaces.mobility.movedCount }} / {{ namesPlaces.mobility.sampleSize }}</span>
          </div>
        </div>
        <div class="mobility-routes">
          <h4 class="routes-title">{{ t('stats_top_migration_routes') }}</h4>
          <D3BarChart
            :data="namesPlaces.mobility.topRoutes"
            orientation="horizontal"
            color="#0284c7"
            :height="210"
            :empty-text="t('stats_no_data')"
            @select="b => emit('drilldown', { title: b.label, personIds: b.personIds })"
          />
        </div>
      </div>
    </section>
  </div>
</template>

<style scoped>
.tab-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(380px, 1fr));
  gap: 1rem;
}

.full-span {
  grid-column: 1 / -1;
}

.stat-card {
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 10px;
  padding: 0.9rem 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.6rem;
}

.card-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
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
  font-size: 0.92rem;
  font-weight: 700;
  color: #1e293b;
}

.sample-badge {
  font-size: 0.72rem;
  font-weight: 600;
  color: #475569;
  background: #f1f5f9;
  padding: 0.15rem 0.45rem;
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
  padding: 0.2rem 0.5rem;
  font-size: 0.72rem;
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

.mobility-hint {
  font-size: 0.73rem;
  color: #64748b;
}

.head-right {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  flex-wrap: wrap;
}

.visual-banner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  flex-wrap: wrap;
  background: #f0f9ff;
  border: 1px solid #bae6fd;
  border-radius: 9px;
  padding: 0.55rem 0.9rem;
  font-size: 0.8rem;
  color: #0369a1;
  font-weight: 500;
}

.vis-link-btn {
  border: 1px solid #bfdbfe;
  background: #ffffff;
  color: #1d4ed8;
  font-size: 0.76rem;
  font-weight: 600;
  padding: 0.28rem 0.65rem;
  border-radius: 6px;
  cursor: pointer;
  white-space: nowrap;
}

.vis-link-btn:hover {
  background: #eff6ff;
  border-color: #93c5fd;
}

.mobility-layout {
  display: grid;
  grid-template-columns: minmax(200px, 260px) 1fr;
  gap: 1rem;
  align-items: start;
}

@media (max-width: 720px) {
  .mobility-layout {
    grid-template-columns: 1fr;
  }
}

.mobility-summary {
  display: flex;
  flex-direction: column;
  gap: 0.65rem;
}

.mobility-kpi {
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  padding: 0.7rem 0.85rem;
  display: flex;
  flex-direction: column;
  gap: 0.15rem;
}

.mobility-kpi.clickable {
  cursor: pointer;
  transition: border-color 0.15s;
}

.mobility-kpi.clickable:hover {
  border-color: #2563eb;
}

.mobility-kpi-label {
  font-size: 0.76rem;
  font-weight: 600;
  color: #475569;
}

.mobility-kpi-val {
  font-size: 1.25rem;
}

.mobility-kpi-val.stayed {
  color: #059669;
}

.mobility-kpi-val.moved {
  color: #0284c7;
}

.mobility-kpi-sub {
  font-size: 0.72rem;
  color: #94a3b8;
}

.mobility-routes {
  min-width: 0;
}

.routes-title {
  margin: 0 0 0.35rem;
  font-size: 0.8rem;
  font-weight: 600;
  color: #475569;
}

.empty-inline {
  color: #94a3b8;
  font-size: 0.84rem;
  padding: 0.75rem 0;
}
</style>
