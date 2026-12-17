<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import D3BarChart from '../charts/D3BarChart.vue';
import D3GroupedBarChart from '../charts/D3GroupedBarChart.vue';
import D3LineChart from '../charts/D3LineChart.vue';
import type {
  DeathSpike,
  GroupedSeriesBucket,
  LineSeries,
  OldestPersonEntry,
  StatBucket,
} from '../../../composables/useStatistics';

const props = defineProps<{
  demographics: {
    ageSampleSize: number;
    avgAge: number | null;
    medianAge: number | null;
    avgAgeMale: number | null;
    maleAgeN: number;
    avgAgeFemale: number | null;
    femaleAgeN: number;
    adultAgeSampleSize: number;
    avgAdultAge: number | null;
    medianAdultAge: number | null;
    avgAdultAgeMale: number | null;
    adultMaleAgeN: number;
    avgAdultAgeFemale: number | null;
    adultFemaleAgeN: number;
    oldestPersons: OldestPersonEntry[];
    birthDeathSeries: LineSeries[];
    birthYearN: number;
    deathYearN: number;
    deathSpikes: DeathSpike[];
    ageBuckets: StatBucket[];
    lifeExpectancyByCentury: GroupedSeriesBucket[];
    infantMortalityRate: number | null;
    infantTotalIds: string[];
    childMortalityRate: number | null;
    childTotalIds: string[];
    mortalitySeries: LineSeries[];
    sexBuckets: StatBucket[];
    birthMonths: StatBucket[];
    birthMonthN: number;
    deathMonths: StatBucket[];
    deathMonthN: number;
  };
  birthDeathBinSize: 10 | 25 | 50;
}>();

const emit = defineEmits<{
  (e: 'update:birthDeathBinSize', binSize: 10 | 25 | 50): void;
  (e: 'drilldown', payload: { title: string; personIds: string[] }): void;
}>();

const { t } = useI18n();

const monthNames = computed(() => [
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

const localizedSexBuckets = computed(() =>
  props.demographics.sexBuckets.map((b) => ({
    ...b,
    label:
      b.key === 'M'
        ? t('stats_sex_male')
        : b.key === 'F'
          ? t('stats_sex_female')
          : b.key === 'X'
            ? t('stats_sex_x')
            : t('stats_sex_unknown'),
  }))
);

const localizedBirthMonths = computed(() =>
  props.demographics.birthMonths.map((b, idx) => ({
    ...b,
    label: monthNames.value[idx] ?? b.label,
  }))
);

const localizedDeathMonths = computed(() =>
  props.demographics.deathMonths.map((b, idx) => ({
    ...b,
    label: monthNames.value[idx] ?? b.label,
  }))
);

const localizedMortalitySeries = computed<LineSeries[]>(() =>
  props.demographics.mortalitySeries.map((s) => ({
    ...s,
    label:
      s.key === 'infant'
        ? t('stats_infant_mortality_label')
        : t('stats_child_mortality_label'),
  }))
);

const localizedBirthDeathSeries = computed<LineSeries[]>(() =>
  props.demographics.birthDeathSeries.map((s) => ({
    ...s,
    label: s.key === 'births' ? t('stats_births_label') : t('stats_deaths_label'),
  }))
);

function fmtNum(val: number | null, decimals = 1): string {
  return val === null ? '—' : val.toFixed(decimals);
}
</script>

<template>
  <div class="tab-grid">
    <!-- Mini-KPIs -->
    <div class="mini-kpi-row full-span">
      <div class="mini-kpi">
        <span class="mini-kpi-label">{{ t('stats_avg_lifespan') }}</span>
        <strong class="mini-kpi-val">{{ fmtNum(demographics.avgAge) }} {{ t('stats_years_unit') }}</strong>
        <span class="mini-kpi-sub">Median: {{ fmtNum(demographics.medianAge) }} · n = {{ demographics.ageSampleSize }}</span>
      </div>
      <div class="mini-kpi">
        <span class="mini-kpi-label">{{ t('stats_adult_lifespan') }}</span>
        <strong class="mini-kpi-val">{{ fmtNum(demographics.avgAdultAge) }} {{ t('stats_years_unit') }}</strong>
        <span class="mini-kpi-sub">
          Median: {{ fmtNum(demographics.medianAdultAge) }} · ♂ {{ fmtNum(demographics.avgAdultAgeMale) }} · ♀ {{ fmtNum(demographics.avgAdultAgeFemale) }} (n = {{ demographics.adultAgeSampleSize }})
        </span>
      </div>
      <div class="mini-kpi">
        <span class="mini-kpi-label">{{ t('stats_lifespan_male') }}</span>
        <strong class="mini-kpi-val">{{ fmtNum(demographics.avgAgeMale) }} {{ t('stats_years_unit') }}</strong>
        <span class="mini-kpi-sub">n = {{ demographics.maleAgeN }}</span>
      </div>
      <div class="mini-kpi">
        <span class="mini-kpi-label">{{ t('stats_lifespan_female') }}</span>
        <strong class="mini-kpi-val">{{ fmtNum(demographics.avgAgeFemale) }} {{ t('stats_years_unit') }}</strong>
        <span class="mini-kpi-sub">n = {{ demographics.femaleAgeN }}</span>
      </div>
      <div
        class="mini-kpi clickable"
        @click="emit('drilldown', { title: t('stats_infant_mortality'), personIds: demographics.infantTotalIds })"
      >
        <span class="mini-kpi-label">{{ t('stats_infant_mortality') }}</span>
        <strong class="mini-kpi-val">{{ fmtNum(demographics.infantMortalityRate) }}%</strong>
        <span class="mini-kpi-sub">{{ demographics.infantTotalIds.length }} / {{ demographics.ageSampleSize }}</span>
      </div>
      <div
        class="mini-kpi clickable"
        @click="emit('drilldown', { title: t('stats_child_mortality'), personIds: demographics.childTotalIds })"
      >
        <span class="mini-kpi-label">{{ t('stats_child_mortality') }}</span>
        <strong class="mini-kpi-val">{{ fmtNum(demographics.childMortalityRate) }}%</strong>
        <span class="mini-kpi-sub">{{ demographics.childTotalIds.length }} / {{ demographics.ageSampleSize }}</span>
      </div>
    </div>

    <!-- Geburts- & Sterbejahre im Zeitverlauf -->
    <section class="stat-card full-span">
      <div class="card-head">
        <div class="head-left">
          <h3>{{ t('stats_birth_death_timeline') }}</h3>
          <span class="sample-badge">
            {{ t('stats_births_label') }}: {{ demographics.birthYearN }} · {{ t('stats_deaths_label') }}: {{ demographics.deathYearN }}
          </span>
        </div>
        <div class="bin-toggle">
          <button
            v-for="bin in ([10, 25, 50] as const)"
            :key="bin"
            :class="{ active: birthDeathBinSize === bin }"
            @click="emit('update:birthDeathBinSize', bin)"
          >
            {{ bin }} {{ t('stats_years_unit') }}
          </button>
        </div>
      </div>
      <D3LineChart
        :series="localizedBirthDeathSeries"
        :palette="['#0ea5e9', '#64748b']"
        :height="250"
        :empty-text="t('stats_no_data')"
        @select="p => emit('drilldown', { title: `${t('stats_birth_death_timeline')}: ${p.label}`, personIds: p.personIds })"
      />
      <div v-if="demographics.deathSpikes.length > 0" class="spikes-bar">
        <span class="spikes-title">{{ t('stats_death_spikes_label') }}:</span>
        <button
          v-for="spike in demographics.deathSpikes"
          :key="spike.year"
          class="spike-chip"
          :title="t('stats_death_spike_tooltip', { count: spike.count, baseline: spike.baseline.toFixed(1) })"
          @click="emit('drilldown', { title: `${t('stats_death_spikes_label')}: ${spike.year}`, personIds: spike.personIds })"
        >
          {{ spike.year }} <strong>({{ spike.count }})</strong>
        </button>
      </div>
    </section>

    <!-- Altersverteilung -->
    <section class="stat-card">
      <div class="card-head">
        <h3>{{ t('stats_age_distribution') }}</h3>
        <span class="sample-badge">n = {{ demographics.ageSampleSize }}</span>
      </div>
      <D3BarChart
        :data="demographics.ageBuckets"
        color="#2563eb"
        :empty-text="t('stats_no_data')"
        @select="b => emit('drilldown', { title: `${t('stats_age_distribution')}: ${b.label}`, personIds: b.personIds })"
      />
    </section>

    <!-- Lebenserwartung nach Jahrhundert & Geschlecht -->
    <section class="stat-card">
      <div class="card-head">
        <h3>{{ t('stats_lifespan_by_century') }}</h3>
        <span class="sample-badge">n = {{ demographics.ageSampleSize }}</span>
      </div>
      <D3GroupedBarChart
        :data="demographics.lifeExpectancyByCentury"
        :series-labels="{ M: t('stats_sex_male'), F: t('stats_sex_female') }"
        :value-suffix="` ${t('stats_years_unit')}`"
        :empty-text="t('stats_no_data')"
        @select="p => emit('drilldown', { title: `${t('stats_lifespan_by_century')}: ${p.label}`, personIds: p.personIds })"
      />
    </section>

    <!-- Kindersterblichkeit im Zeitverlauf -->
    <section class="stat-card">
      <div class="card-head">
        <h3>{{ t('stats_mortality_trend') }}</h3>
        <span class="sample-badge">n = {{ demographics.ageSampleSize }}</span>
      </div>
      <D3LineChart
        :series="localizedMortalitySeries"
        :palette="['#ef4444', '#f59e0b']"
        value-suffix="%"
        :empty-text="t('stats_no_data')"
        @select="p => emit('drilldown', { title: `${t('stats_mortality_trend')}: ${p.label}`, personIds: p.personIds })"
      />
    </section>

    <!-- Geschlechterverteilung -->
    <section class="stat-card">
      <div class="card-head">
        <h3>{{ t('stats_sex_distribution') }}</h3>
      </div>
      <D3BarChart
        :data="localizedSexBuckets"
        color="#6366f1"
        :empty-text="t('stats_no_data')"
        @select="b => emit('drilldown', { title: `${t('stats_sex_distribution')}: ${b.label}`, personIds: b.personIds })"
      />
    </section>

    <!-- Geburtsmonate -->
    <section class="stat-card">
      <div class="card-head">
        <h3>{{ t('stats_birth_months') }}</h3>
        <span class="sample-badge">n = {{ demographics.birthMonthN }}</span>
      </div>
      <D3BarChart
        :data="localizedBirthMonths"
        color="#0ea5e9"
        :empty-text="t('stats_no_data')"
        @select="b => emit('drilldown', { title: `${t('stats_birth_months')}: ${b.label}`, personIds: b.personIds })"
      />
    </section>

    <!-- Sterbemonate -->
    <section class="stat-card">
      <div class="card-head">
        <h3>{{ t('stats_death_months') }}</h3>
        <span class="sample-badge">n = {{ demographics.deathMonthN }}</span>
      </div>
      <D3BarChart
        :data="localizedDeathMonths"
        color="#64748b"
        :empty-text="t('stats_no_data')"
        @select="b => emit('drilldown', { title: `${t('stats_death_months')}: ${b.label}`, personIds: b.personIds })"
      />
    </section>

    <!-- Top-10 älteste Personen -->
    <section class="stat-card full-span">
      <div class="card-head">
        <h3>{{ t('stats_oldest_persons') }}</h3>
        <span class="sample-badge">n = {{ demographics.ageSampleSize }}</span>
      </div>
      <div v-if="demographics.oldestPersons.length === 0" class="empty-inline">{{ t('stats_no_data') }}</div>
      <table v-else class="compact-table">
        <thead>
          <tr>
            <th>#</th>
            <th>{{ t('stats_person_name') }}</th>
            <th>{{ t('stats_lifespan_dates') }}</th>
            <th>{{ t('stats_age_reached') }}</th>
          </tr>
        </thead>
        <tbody>
          <tr
            v-for="(entry, idx) in demographics.oldestPersons"
            :key="entry.personId"
            class="clickable-row"
            @click="emit('drilldown', { title: entry.name, personIds: [entry.personId] })"
          >
            <td>{{ idx + 1 }}</td>
            <td>{{ entry.name }}</td>
            <td class="muted-cell">{{ entry.birthYear ?? '?' }} – {{ entry.deathYear ?? '?' }}</td>
            <td><strong>{{ entry.age.toFixed(1) }} {{ t('stats_years_unit') }}</strong></td>
          </tr>
        </tbody>
      </table>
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

.mini-kpi-row {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(160px, 1fr));
  gap: 0.75rem;
}

.mini-kpi {
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 10px;
  padding: 0.75rem 0.9rem;
  display: flex;
  flex-direction: column;
  gap: 0.2rem;
}

.mini-kpi.clickable {
  cursor: pointer;
  transition: border-color 0.15s;
}

.mini-kpi.clickable:hover {
  border-color: #2563eb;
}

.mini-kpi-label {
  font-size: 0.76rem;
  color: #64748b;
  font-weight: 600;
}

.mini-kpi-val {
  font-size: 1.25rem;
  color: #0f172a;
}

.mini-kpi-sub {
  font-size: 0.72rem;
  color: #94a3b8;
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
  gap: 0.55rem;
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

.bin-toggle {
  display: inline-flex;
  background: #f1f5f9;
  border-radius: 6px;
  padding: 2px;
}

.bin-toggle button {
  border: none;
  background: transparent;
  padding: 0.22rem 0.55rem;
  font-size: 0.74rem;
  font-weight: 600;
  color: #64748b;
  border-radius: 5px;
  cursor: pointer;
}

.bin-toggle button.active {
  background: #ffffff;
  color: #0f172a;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.08);
}

.spikes-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.4rem;
  padding-top: 0.35rem;
  border-top: 1px solid #f1f5f9;
}

.spikes-title {
  font-size: 0.76rem;
  font-weight: 600;
  color: #b91c1c;
}

.spike-chip {
  border: 1px solid #fecaca;
  background: #fef2f2;
  color: #991b1b;
  border-radius: 999px;
  padding: 0.16rem 0.55rem;
  font-size: 0.74rem;
  cursor: pointer;
  transition: background 0.15s;
}

.spike-chip:hover {
  background: #fee2e2;
}

.compact-table {
  width: 100%;
  border-collapse: collapse;
  font-size: 0.82rem;
}

.compact-table th,
.compact-table td {
  padding: 0.45rem 0.6rem;
  border-bottom: 1px solid #f1f5f9;
  text-align: left;
}

.compact-table th {
  color: #64748b;
  font-weight: 600;
  font-size: 0.75rem;
}

.clickable-row {
  cursor: pointer;
}

.clickable-row:hover {
  background: #f8fafc;
}

.muted-cell {
  color: #64748b;
}

.empty-inline {
  color: #94a3b8;
  font-size: 0.84rem;
  padding: 0.75rem 0;
}
</style>
