<script setup lang="ts">
import { computed, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import D3BarChart from '../charts/D3BarChart.vue';
import D3GroupedBarChart from '../charts/D3GroupedBarChart.vue';
import D3LineChart from '../charts/D3LineChart.vue';
import D3LivingTimelineChart from '../charts/D3LivingTimelineChart.vue';
import type {
  DeathSpike,
  GroupedSeriesBucket,
  LineSeries,
  LivingCountMode,
  LivingPersonEntry,
  LivingPopulationData,
  LivingStackMode,
  LivingStepSize,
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
  livingPopulation: LivingPopulationData;
  livingStepSize: LivingStepSize;
  livingCountMode: LivingCountMode;
  livingStackMode: LivingStackMode;
  livingFocusPersonId: string | null;
  livingMaxDegree: number | null;
  livingIncludeSpouses: boolean;
}>();

const emit = defineEmits<{
  (e: 'update:birthDeathBinSize', binSize: 10 | 25 | 50): void;
  (e: 'update:livingStepSize', step: LivingStepSize): void;
  (e: 'update:livingCountMode', mode: LivingCountMode): void;
  (e: 'update:livingStackMode', mode: LivingStackMode): void;
  (e: 'update:livingFocusPersonId', id: string | null): void;
  (e: 'update:livingMaxDegree', deg: number | null): void;
  (e: 'update:livingIncludeSpouses', inc: boolean): void;
  (e: 'drilldown', payload: { title: string; personIds: string[]; metaById?: Record<string, string> }): void;
  (e: 'open-visual', section?: string): void;
}>();

const { t } = useI18n();

// Focus person searchable picker state
const focusPickerQuery = ref('');
const focusPickerOpen = ref(false);

const filteredFocusCandidates = computed(() => {
  const q = focusPickerQuery.value.trim().toLowerCase();
  const list = props.livingPopulation.candidates;
  if (!q) return list.slice(0, 40);
  return list
    .filter(
      (c) =>
        c.name.toLowerCase().includes(q) ||
        (c.birthDate ?? '').toLowerCase().includes(q) ||
        (c.deathDate ?? '').toLowerCase().includes(q)
    )
    .slice(0, 40);
});

function selectFocusCandidate(id: string) {
  emit('update:livingFocusPersonId', id);
  focusPickerOpen.value = false;
  focusPickerQuery.value = '';
}

function resetFocusCandidate() {
  emit('update:livingFocusPersonId', null);
  emit('update:livingMaxDegree', null);
  focusPickerOpen.value = false;
  focusPickerQuery.value = '';
}

function closeFocusPickerDelayed() {
  setTimeout(() => {
    focusPickerOpen.value = false;
  }, 160);
}

const livingSeriesLabels = computed<Record<string, string>>(() => ({
  verified: t('stats_living_series_verified'),
  estimated: t('stats_living_series_estimated'),
  M: t('stats_sex_male'),
  F: t('stats_sex_female'),
  X: t('stats_sex_x'),
  U: t('stats_sex_unknown'),
  child: t('stats_living_age_child'),
  adult: t('stats_living_age_adult'),
  senior: t('stats_living_age_senior'),
  __unassigned__: t('stats_branch_vorlauf_only'),
}));

function formatEntryMeta(entry: LivingPersonEntry): string {
  const parts: string[] = [];
  if (entry.ageAtYear !== null) {
    parts.push(`${entry.ageAtYear} ${t('stats_years_unit')}`);
  }
  if (entry.status === 'assumed_alive') {
    parts.push(t('stats_living_meta_assumed_alive'));
  } else if (entry.status === 'estimated' && entry.reason) {
    const r = entry.reason;
    if (r.kind === 'est_death') {
      const src =
        r.source === 'century'
          ? t('stats_living_src_century')
          : r.source === 'overall'
            ? t('stats_living_src_overall')
            : t('stats_living_src_fallback');
      parts.push(t('stats_living_meta_est_death', { src, age: r.age }));
    } else if (r.kind === 'est_birth') {
      const src =
        r.source === 'century'
          ? t('stats_living_src_century')
          : r.source === 'overall'
            ? t('stats_living_src_overall')
            : t('stats_living_src_fallback');
      parts.push(t('stats_living_meta_est_birth', { src, age: r.age }));
    } else if (r.kind === 'death_bef') {
      parts.push(t('stats_living_meta_death_bef', { year: r.year }));
    } else if (r.kind === 'death_aft') {
      parts.push(t('stats_living_meta_death_aft', { year: r.year }));
    } else if (r.kind === 'death_bet') {
      parts.push(t('stats_living_meta_death_bet', { min: r.min, max: r.max }));
    } else if (r.kind === 'birth_bef') {
      parts.push(t('stats_living_meta_birth_bef', { year: r.year }));
    } else if (r.kind === 'birth_aft') {
      parts.push(t('stats_living_meta_birth_aft', { year: r.year }));
    } else if (r.kind === 'birth_bet') {
      parts.push(t('stats_living_meta_birth_bet', { min: r.min, max: r.max }));
    } else if (r.kind === 'both_bet') {
      parts.push(
        t('stats_living_meta_both_bet', {
          bMin: r.bMin,
          bMax: r.bMax,
          dMin: r.dMin,
          dMax: r.dMax,
        })
      );
    }
  }
  if (entry.degree !== null && entry.degree > 0) {
    parts.push(t('stats_living_meta_degree', { degree: entry.degree }));
  }
  return parts.join(' · ');
}

function buildMetaMap(entries: LivingPersonEntry[]): Record<string, string> {
  const map: Record<string, string> = {};
  for (const e of entries) {
    const m = formatEntryMeta(e);
    if (m) map[e.personId] = m;
  }
  return map;
}

function openLivingYearDrilldown(year: number) {
  const { personIds, entries } = props.livingPopulation.getPersonsAtYear(year);
  emit('drilldown', {
    title: t('stats_living_drilldown_year', { year }),
    personIds,
    metaById: buildMetaMap(entries),
  });
}

function openLivingStatusDrilldown(status: 'verified' | 'assumed_alive' | 'estimated' | 'excluded', title: string) {
  const { personIds, entries } = props.livingPopulation.getStatusBucket(status);
  emit('drilldown', {
    title,
    personIds,
    metaById: buildMetaMap(entries),
  });
}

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

    <!-- Lebende Verwandtschaft im Zeitverlauf -->
    <section class="stat-card full-span">
      <div class="card-head">
        <div class="head-left">
          <h3>👥 {{ t('stats_living_title') }}</h3>
          <span v-if="livingPopulation.peak" class="sample-badge">
            {{ t('stats_living_peak_badge', { count: livingPopulation.peak.count, year: livingPopulation.peak.year }) }}
          </span>
        </div>

        <!-- Zeile 1 Controls: Granularität, Datenmodus, Stapelung -->
        <div class="living-controls">
          <div class="bin-toggle" :title="t('stats_living_step_label')">
            <button
              v-for="step in ([1, 5, 10, 25] as const)"
              :key="step"
              :class="{ active: livingStepSize === step }"
              @click="emit('update:livingStepSize', step)"
            >
              {{ step }} {{ t('stats_years_unit') }}
            </button>
          </div>

          <div class="bin-toggle" :title="t('stats_living_mode_tooltip')">
            <button
              :class="{ active: livingCountMode === 'strict' }"
              @click="emit('update:livingCountMode', 'strict')"
            >
              {{ t('stats_living_mode_strict') }}
            </button>
            <button
              :class="{ active: livingCountMode === 'estimated' }"
              @click="emit('update:livingCountMode', 'estimated')"
            >
              {{ t('stats_living_mode_estimated') }}
            </button>
          </div>

          <div class="bin-toggle">
            <button
              :class="{ active: livingStackMode === 'total' }"
              @click="emit('update:livingStackMode', 'total')"
            >
              {{ t('stats_living_stack_total') }}
            </button>
            <button
              :class="{ active: livingStackMode === 'sex' }"
              @click="emit('update:livingStackMode', 'sex')"
            >
              {{ t('col_sex') }}
            </button>
            <button
              :class="{ active: livingStackMode === 'age_group' }"
              @click="emit('update:livingStackMode', 'age_group')"
            >
              {{ t('stats_living_stack_age') }}
            </button>
            <button
              v-if="livingPopulation.hasBranches"
              :class="{ active: livingStackMode === 'branch' }"
              @click="emit('update:livingStackMode', 'branch')"
            >
              {{ t('col_branch') }}
            </button>
          </div>
        </div>
      </div>

      <!-- Zeile 2: Fokusperson & Verwandtschaftsgrad -->
      <div class="living-focus-bar">
        <div class="focus-picker-wrap">
          <span class="focus-lbl">{{ t('stats_living_focus_label') }}:</span>
          <div class="implex-picker">
            <input
              type="text"
              class="implex-input"
              v-model="focusPickerQuery"
              :placeholder="livingPopulation.focus?.name || t('stats_living_focus_placeholder')"
              @focus="focusPickerOpen = true"
              @blur="closeFocusPickerDelayed"
            />
            <button
              v-if="livingFocusPersonId"
              class="implex-reset-btn"
              :title="t('stats_living_focus_reset')"
              @click="resetFocusCandidate"
            >
              ↺
            </button>
            <div v-if="focusPickerOpen && filteredFocusCandidates.length > 0" class="implex-dropdown">
              <button
                v-for="cand in filteredFocusCandidates"
                :key="cand.id"
                class="implex-option"
                :class="{ selected: cand.id === livingFocusPersonId }"
                @mousedown.prevent="selectFocusCandidate(cand.id)"
              >
                <span class="cand-name">{{ cand.name }}</span>
                <span class="cand-dates">{{ cand.birthDate || '?' }} – {{ cand.deathDate || '?' }}</span>
              </button>
            </div>
          </div>
        </div>

        <div v-if="livingFocusPersonId" class="focus-degree-controls">
          <div class="bin-toggle">
            <button
              :class="{ active: livingMaxDegree === null }"
              @click="emit('update:livingMaxDegree', null)"
            >
              {{ t('stats_filter_all') }}
            </button>
            <button
              v-for="deg in [1, 2, 3, 4, 5]"
              :key="deg"
              :class="{ active: livingMaxDegree === deg }"
              @click="emit('update:livingMaxDegree', deg)"
            >
              {{ t('stats_living_degree_btn', { degree: deg }) }}
            </button>
          </div>

          <label v-if="livingMaxDegree !== null" class="spouses-check">
            <input
              type="checkbox"
              :checked="livingIncludeSpouses"
              @change="emit('update:livingIncludeSpouses', ($event.target as HTMLInputElement).checked)"
            />
            <span>{{ t('stats_living_include_spouses') }}</span>
          </label>
        </div>
      </div>

      <!-- Klickbare Mini-KPIs -->
      <div class="living-kpi-strip">
        <div
          v-if="livingPopulation.peak"
          class="living-kpi clickable"
          @click="openLivingYearDrilldown(livingPopulation.peak.year)"
        >
          <span class="lk-lbl">{{ t('stats_living_kpi_peak') }}</span>
          <strong class="lk-val">{{ livingPopulation.peak.count }}</strong>
          <span class="lk-sub">{{ t('stats_living_kpi_in_year', { year: livingPopulation.peak.year }) }}</span>
        </div>

        <div
          class="living-kpi clickable"
          @click="openLivingStatusDrilldown('verified', t('stats_living_kpi_verified'))"
        >
          <span class="lk-lbl">{{ t('stats_living_kpi_verified') }}</span>
          <strong class="lk-val">{{ livingPopulation.counts.verified }}</strong>
          <span class="lk-sub">
            {{ t('stats_living_kpi_assumed_alive', { count: livingPopulation.counts.assumedAlive }) }}
          </span>
        </div>

        <div
          v-if="livingCountMode === 'estimated' && livingPopulation.counts.estimated > 0"
          class="living-kpi clickable est"
          @click="openLivingStatusDrilldown('estimated', t('stats_living_kpi_estimated'))"
        >
          <span class="lk-lbl">{{ t('stats_living_kpi_estimated') }}</span>
          <strong class="lk-val">{{ livingPopulation.counts.estimated }}</strong>
          <span class="lk-sub">{{ t('stats_living_kpi_click_list') }}</span>
        </div>

        <div
          v-if="livingCountMode === 'strict' && livingPopulation.counts.excluded > 0"
          class="living-kpi clickable warn"
          @click="openLivingStatusDrilldown('excluded', t('stats_living_kpi_excluded'))"
        >
          <span class="lk-lbl">{{ t('stats_living_kpi_excluded') }}</span>
          <strong class="lk-val">{{ livingPopulation.counts.excluded }}</strong>
          <span class="lk-sub">{{ t('stats_living_kpi_excluded_hint') }}</span>
        </div>

        <div
          v-if="livingPopulation.focus && livingPopulation.focus.duringLifeAvg !== null"
          class="living-kpi clickable focus"
          @click="
            emit('drilldown', {
              title: t('stats_living_drilldown_focus', { name: livingPopulation.focus.name }),
              personIds: livingPopulation.focus.duringLifePersonIds,
            })
          "
        >
          <span class="lk-lbl">{{ t('stats_living_kpi_focus', { name: livingPopulation.focus.name }) }}</span>
          <strong class="lk-val">Ø {{ livingPopulation.focus.duringLifeAvg.toFixed(1) }}</strong>
          <span class="lk-sub">
            {{
              livingPopulation.focus.duringLifePeak
                ? t('stats_living_kpi_focus_sub', {
                    peak: livingPopulation.focus.duringLifePeak.count,
                    year: livingPopulation.focus.duringLifePeak.year,
                    total: livingPopulation.focus.duringLifePersonIds.length,
                  })
                : `${livingPopulation.focus.duringLifePersonIds.length} ${t('stats_persons_unit')}`
            }}
          </span>
        </div>
      </div>

      <D3LivingTimelineChart
        :points="livingPopulation.points"
        :series-meta="livingPopulation.seriesMeta"
        :series-labels="livingSeriesLabels"
        :stack-mode="livingPopulation.stackMode"
        :count-mode="livingPopulation.countMode"
        :peak="livingPopulation.peak"
        :focus="livingPopulation.focus"
        :empty-text="t('stats_no_data')"
        :total-label="t('stats_living_stack_total')"
        :click-hint="t('stats_living_click_hint')"
        @select-year="openLivingYearDrilldown"
      />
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

    <!-- Querverweis zur Saisonalitäts-Windrose (Geburts- & Sterbemonate) -->
    <div class="visual-banner full-span">
      <span>
        🧭 {{ t('stats_vis_polar_demo_banner', { births: demographics.birthMonthN, deaths: demographics.deathMonthN }) }}
      </span>
      <button class="vis-link-btn" @click="emit('open-visual', 'polar')">
        {{ t('stats_vis_open_polar_btn') }} →
      </button>
    </div>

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

/* Living Population Timeline */
.living-controls {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  flex-wrap: wrap;
}

.living-focus-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  flex-wrap: wrap;
  padding: 0.45rem 0.65rem;
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
}

.focus-picker-wrap {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  flex-wrap: wrap;
}

.focus-lbl {
  font-size: 0.76rem;
  font-weight: 600;
  color: #475569;
}

.implex-picker {
  position: relative;
  display: inline-flex;
  align-items: center;
  gap: 0.25rem;
}

.implex-input {
  width: 220px;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  padding: 0.26rem 0.55rem;
  font-size: 0.78rem;
  color: #0f172a;
  background: #ffffff;
}

.implex-reset-btn {
  border: 1px solid #cbd5e1;
  background: #ffffff;
  color: #475569;
  border-radius: 6px;
  padding: 0.22rem 0.45rem;
  font-size: 0.78rem;
  cursor: pointer;
}

.implex-reset-btn:hover {
  background: #f1f5f9;
}

.implex-dropdown {
  position: absolute;
  top: calc(100% + 4px);
  left: 0;
  width: 290px;
  max-height: 240px;
  overflow-y: auto;
  background: #ffffff;
  border: 1px solid #cbd5e1;
  border-radius: 8px;
  box-shadow: 0 8px 20px rgba(15, 23, 42, 0.16);
  z-index: 30;
  display: flex;
  flex-direction: column;
}

.implex-option {
  border: none;
  background: transparent;
  padding: 0.42rem 0.65rem;
  text-align: left;
  cursor: pointer;
  display: flex;
  flex-direction: column;
  gap: 0.1rem;
  border-bottom: 1px solid #f1f5f9;
}

.implex-option:hover,
.implex-option.selected {
  background: #eff6ff;
}

.cand-name {
  font-size: 0.79rem;
  font-weight: 600;
  color: #0f172a;
}

.cand-dates {
  font-size: 0.7rem;
  color: #64748b;
}

.focus-degree-controls {
  display: flex;
  align-items: center;
  gap: 0.65rem;
  flex-wrap: wrap;
}

.spouses-check {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  font-size: 0.76rem;
  font-weight: 600;
  color: #334155;
  cursor: pointer;
}

.living-kpi-strip {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(165px, 1fr));
  gap: 0.6rem;
}

.living-kpi {
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  padding: 0.55rem 0.75rem;
  display: flex;
  flex-direction: column;
  gap: 0.12rem;
}

.living-kpi.clickable {
  cursor: pointer;
  transition: border-color 0.15s, background 0.15s;
}

.living-kpi.clickable:hover {
  border-color: #2563eb;
  background: #ffffff;
}

.living-kpi.est {
  border-color: #bfdbfe;
  background: #eff6ff;
}

.living-kpi.warn {
  border-color: #fde68a;
  background: #fffbeb;
}

.living-kpi.focus {
  border-color: #fcd34d;
  background: #fffbeb;
}

.lk-lbl {
  font-size: 0.72rem;
  font-weight: 600;
  color: #64748b;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.lk-val {
  font-size: 1.12rem;
  color: #0f172a;
}

.lk-sub {
  font-size: 0.7rem;
  color: #64748b;
}
</style>
