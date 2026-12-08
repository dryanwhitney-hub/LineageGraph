<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import D3BarChart from '../charts/D3BarChart.vue';
import D3GroupedBarChart from '../charts/D3GroupedBarChart.vue';
import D3LineChart from '../charts/D3LineChart.vue';
import type { Person } from '../../../composables/usePersons';
import type {
  BranchComparisonRow,
  GroupedSeriesBucket,
  ImplexCandidate,
  ImplexGenerationRow,
  ImplexSummary,
  LineSeries,
  StatBucket,
} from '../../../composables/useStatistics';

const props = defineProps<{
  qualityStructure: {
    total: number;
    coreCompletenessPct: number;
    completenessBuckets: StatBucket[];
    datePrecision: {
      birth: StatBucket[];
      death: StatBucket[];
    };
    sourceCoverageBuckets: StatBucket[];
    generationBuckets: StatBucket[];
    maxGeneration: number;
    personsByCentury: StatBucket[];
    earliest: { year: number; person: Person } | null;
    latest: { year: number; person: Person } | null;
    implexRootId: string | null;
    implexDefaultProbandId: string | null;
    implexProbandName: string | null;
    implexRows: ImplexGenerationRow[];
    implexSummary: ImplexSummary;
    implexSeries: LineSeries[];
    implexCandidates: ImplexCandidate[];
    branchComparison: BranchComparisonRow[];
    brickWalls: {
      mode: 'generations' | 'centuries';
      probandName: string | null;
      bothMissingTotalIds: string[];
      oneMissingTotalIds: string[];
      series: GroupedSeriesBucket[];
    };
  };
  implexPersonId: string | null;
  datePrecisionField: 'birth' | 'death';
}>();

const emit = defineEmits<{
  (e: 'update:implexPersonId', id: string | null): void;
  (e: 'update:datePrecisionField', field: 'birth' | 'death'): void;
  (e: 'drilldown', payload: { title: string; personIds: string[] }): void;
}>();

const { t } = useI18n();

const showAllImplex = ref(false);
const pickerOpen = ref(false);
const pickerQuery = ref('');

watch(
  () => props.qualityStructure.implexRootId,
  () => {
    showAllImplex.value = false;
  }
);

const localizedCompleteness = computed(() => {
  const map: Record<string, string> = {
    birth_date: t('col_birth'),
    birth_place: t('col_birth_place'),
    death_date: t('col_death'),
    death_place: t('col_death_place'),
    sex: t('col_sex'),
    parents: t('stats_field_parents'),
  };
  return props.qualityStructure.completenessBuckets.map((b) => ({
    ...b,
    label: map[b.key] ?? b.label,
  }));
});

const localizedDatePrecision = computed(() => {
  const map: Record<string, string> = {
    exact: t('stats_prec_exact'),
    month_year: t('stats_prec_month_year'),
    year_only: t('stats_prec_year_only'),
    approx: t('stats_prec_approx'),
    excluded: t('stats_prec_excluded'),
    empty: t('stats_prec_empty'),
  };
  const list =
    props.datePrecisionField === 'birth'
      ? props.qualityStructure.datePrecision.birth
      : props.qualityStructure.datePrecision.death;
  return list.map((b) => ({
    ...b,
    label: map[b.key] ?? b.label,
  }));
});

const localizedSourceCoverage = computed(() => {
  const map: Record<string, string> = {
    SOUR: t('stats_src_sour'),
    NOTE: t('stats_src_note'),
    CHR: t('stats_src_chr'),
    BURI: t('stats_src_buri'),
    OCCU: t('stats_src_occu'),
    RELI: t('stats_src_reli'),
  };
  return props.qualityStructure.sourceCoverageBuckets.map((b) => ({
    ...b,
    label: map[b.key] ?? b.label,
  }));
});

const localizedImplexSeries = computed<LineSeries[]>(() =>
  props.qualityStructure.implexSeries.map((s) => ({
    ...s,
    label: s.key === 'loss' ? t('stats_implex_loss') : t('stats_implex_completeness'),
  }))
);

const visibleImplexRows = computed(() => {
  const rows = props.qualityStructure.implexRows;
  if (showAllImplex.value || rows.length <= 10) return rows;
  return rows.slice(0, 10);
});

const filteredCandidates = computed(() => {
  const q = pickerQuery.value.trim().toLowerCase();
  const list = props.qualityStructure.implexCandidates;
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

function selectImplexCandidate(id: string) {
  emit('update:implexPersonId', id);
  pickerOpen.value = false;
  pickerQuery.value = '';
}

function resetImplexCandidate() {
  emit('update:implexPersonId', null);
  pickerOpen.value = false;
  pickerQuery.value = '';
}

function closePickerDelayed() {
  setTimeout(() => {
    pickerOpen.value = false;
  }, 160);
}

function formatBigIntStr(raw: string): string {
  try {
    return BigInt(raw).toLocaleString();
  } catch {
    return raw;
  }
}

function formatPct(val: number): string {
  if (val > 0 && val < 0.01) return '< 0.01%';
  if (val > 0 && val < 0.1) return `${val.toFixed(2)}%`;
  return `${val.toFixed(1)}%`;
}

const maxBranchTotalCount = computed(() => {
  const list = props.qualityStructure.branchComparison || [];
  return Math.max(1, ...list.map(r => r.totalCount));
});

function formatPerson(p: Person): string {
  return [p.given_name, p.surname].filter(Boolean).join(' ').trim() || p.id;
}
</script>

<template>
  <div class="tab-grid">
    <!-- Mini-KPIs -->
    <div class="mini-kpi-row full-span">
      <div class="mini-kpi">
        <span class="mini-kpi-label">{{ t('stats_max_generation') }}</span>
        <strong class="mini-kpi-val">{{ qualityStructure.maxGeneration || '—' }}</strong>
        <span class="mini-kpi-sub">{{ qualityStructure.implexProbandName || t('stats_no_proband') }}</span>
      </div>
      <div
        v-if="qualityStructure.earliest"
        class="mini-kpi clickable"
        @click="emit('drilldown', { title: t('stats_earliest_entry'), personIds: [qualityStructure.earliest.person.id] })"
      >
        <span class="mini-kpi-label">{{ t('stats_earliest_entry') }}</span>
        <strong class="mini-kpi-val">{{ qualityStructure.earliest.year }}</strong>
        <span class="mini-kpi-sub">{{ formatPerson(qualityStructure.earliest.person) }}</span>
      </div>
      <div
        v-if="qualityStructure.latest"
        class="mini-kpi clickable"
        @click="emit('drilldown', { title: t('stats_latest_entry'), personIds: [qualityStructure.latest.person.id] })"
      >
        <span class="mini-kpi-label">{{ t('stats_latest_entry') }}</span>
        <strong class="mini-kpi-val">{{ qualityStructure.latest.year }}</strong>
        <span class="mini-kpi-sub">{{ formatPerson(qualityStructure.latest.person) }}</span>
      </div>
      <div
        class="mini-kpi clickable"
        @click="emit('drilldown', { title: t('stats_brick_walls_title'), personIds: [...qualityStructure.brickWalls.bothMissingTotalIds, ...qualityStructure.brickWalls.oneMissingTotalIds] })"
      >
        <span class="mini-kpi-label">{{ t('stats_brick_walls_kpi') }}</span>
        <strong class="mini-kpi-val">{{ qualityStructure.brickWalls.bothMissingTotalIds.length }}</strong>
        <span class="mini-kpi-sub">
          + {{ qualityStructure.brickWalls.oneMissingTotalIds.length }} {{ t('stats_brick_walls_partial_short') }}
        </span>
      </div>
    </div>

    <!-- Stamm-Vergleich (wenn Stammahn mit definierten Stämmen aktiv) -->
    <section
      v-if="qualityStructure.branchComparison && qualityStructure.branchComparison.length > 0"
      class="stat-card full-span"
    >
      <div class="card-head">
        <h3>🌿 {{ t('stats_branch_comparison_title') }}</h3>
        <span class="sample-badge">{{ qualityStructure.branchComparison.length }}</span>
      </div>
      <div class="implex-table-wrap">
        <table class="compact-table branch-compare-table">
          <thead>
            <tr>
              <th>{{ t('col_branch') }}</th>
              <th>{{ t('stats_branch_direct_col') }}</th>
              <th>{{ t('stats_branch_total_col') }}</th>
              <th>{{ t('stats_branch_share_col') }}</th>
              <th>{{ t('stats_kpi_completeness') }}</th>
              <th>{{ t('stats_kpi_lifespan') }}</th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="row in qualityStructure.branchComparison"
              :key="row.id"
              :class="{ 'clickable-row': row.totalPersonIds.length > 0 }"
              @click="
                row.totalPersonIds.length > 0 &&
                  emit('drilldown', {
                    title: `${row.name} [${row.henryCode}]`,
                    personIds: row.totalPersonIds,
                  })
              "
            >
              <td>
                <div class="branch-cell-wrap" :style="{ paddingLeft: `${row.depth * 14}px` }">
                  <span
                    class="branch-compare-dot"
                    :style="{ backgroundColor: row.color || '#64748b' }"
                  ></span>
                  <span v-if="row.shortCode" class="branch-compare-short">{{ row.shortCode }}</span>
                  <strong>{{ row.name }}</strong>
                  <span class="branch-compare-code">[{{ row.henryCode }}]</span>
                </div>
              </td>
              <td class="num-cell">{{ row.directCount }}</td>
              <td class="num-cell"><strong>{{ row.totalCount }}</strong></td>
              <td class="branch-bar-cell">
                <div class="branch-bar-track">
                  <div
                    class="branch-bar-fill"
                    :style="{
                      width: `${Math.round((row.totalCount / maxBranchTotalCount) * 100)}%`,
                      backgroundColor: row.color || '#2563eb',
                    }"
                  ></div>
                </div>
              </td>
              <td class="num-cell">{{ row.coreCompletenessPct.toFixed(0) }}%</td>
              <td class="num-cell">
                <template v-if="row.avgLifespan !== null">
                  {{ row.avgLifespan.toFixed(1) }} {{ t('stats_years_unit') }}
                  <span class="cross-gen-hint">(n={{ row.ageSampleSize }})</span>
                </template>
                <span v-else>—</span>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </section>

    <!-- Vollständigkeit der Lebensdaten -->
    <section class="stat-card">
      <div class="card-head">
        <h3>{{ t('stats_data_completeness') }}</h3>
        <span class="sample-badge">{{ t('stats_click_missing_hint') }}</span>
      </div>
      <D3BarChart
        :data="localizedCompleteness"
        orientation="horizontal"
        color="#059669"
        value-suffix="%"
        :max-value="100"
        :empty-text="t('stats_no_data')"
        @select="b => emit('drilldown', { title: `${t('stats_missing_field')}: ${b.label}`, personIds: b.personIds })"
      />
    </section>

    <!-- Datumspräzision -->
    <section class="stat-card">
      <div class="card-head">
        <h3>{{ t('stats_date_precision') }}</h3>
        <div class="seg-toggle">
          <button
            :class="{ active: datePrecisionField === 'birth' }"
            @click="emit('update:datePrecisionField', 'birth')"
          >
            {{ t('stats_birth_short') }}
          </button>
          <button
            :class="{ active: datePrecisionField === 'death' }"
            @click="emit('update:datePrecisionField', 'death')"
          >
            {{ t('stats_death_short') }}
          </button>
        </div>
      </div>
      <D3BarChart
        :data="qualityStructure.total > 0 ? localizedDatePrecision : []"
        orientation="horizontal"
        color="#0284c7"
        value-suffix="%"
        :max-value="100"
        :empty-text="t('stats_no_data')"
        @select="b => emit('drilldown', { title: `${t('stats_date_precision')}: ${b.label}`, personIds: b.personIds })"
      />
    </section>

    <!-- Quellen- & Ereignisabdeckung -->
    <section class="stat-card">
      <div class="card-head">
        <h3>{{ t('stats_source_coverage') }}</h3>
        <span class="sample-badge">{{ t('stats_click_present_hint') }}</span>
      </div>
      <D3BarChart
        :data="qualityStructure.total > 0 ? localizedSourceCoverage : []"
        orientation="horizontal"
        color="#6366f1"
        value-suffix="%"
        :max-value="100"
        :empty-text="t('stats_no_data')"
        @select="b => emit('drilldown', { title: `${t('stats_source_coverage')}: ${b.label}`, personIds: b.personIds })"
      />
    </section>

    <!-- Tote Punkte / Spitzenahnen (Brick Walls) -->
    <section class="stat-card">
      <div class="card-head">
        <h3>{{ t('stats_brick_walls_title') }}</h3>
        <span class="sample-badge">
          {{
            qualityStructure.brickWalls.mode === 'generations' && qualityStructure.brickWalls.probandName
              ? qualityStructure.brickWalls.probandName
              : t('stats_filter_all_tree')
          }}
        </span>
      </div>
      <D3GroupedBarChart
        :data="qualityStructure.brickWalls.series"
        :colors="{ both: '#ef4444', one: '#f59e0b' }"
        :series-labels="{ both: t('stats_brick_both_missing'), one: t('stats_brick_one_missing') }"
        :empty-text="t('stats_no_data')"
        @select="p => emit('drilldown', { title: `${t('stats_brick_walls_title')}: ${p.label}`, personIds: p.personIds })"
      />
    </section>

    <!-- Personen pro Jahrhundert -->
    <section class="stat-card">
      <div class="card-head">
        <h3>{{ t('stats_persons_by_century') }}</h3>
      </div>
      <D3BarChart
        :data="qualityStructure.personsByCentury"
        color="#2563eb"
        :empty-text="t('stats_no_data')"
        @select="b => emit('drilldown', { title: `${t('stats_persons_by_century')}: ${b.label}`, personIds: b.personIds })"
      />
    </section>

    <!-- Generationstiefe -->
    <section class="stat-card">
      <div class="card-head">
        <h3>{{ t('stats_generation_depth') }}</h3>
      </div>
      <D3BarChart
        :data="qualityStructure.generationBuckets"
        color="#8b5cf6"
        :empty-text="t('stats_no_data')"
        @select="b => emit('drilldown', { title: b.label, personIds: b.personIds })"
      />
    </section>

    <!-- Ahnenverlust (Implex) über alle Generationen -->
    <section class="stat-card full-span">
      <div class="card-head">
        <div class="head-left">
          <h3>{{ t('stats_implex_title') }}</h3>
          <span v-if="qualityStructure.implexProbandName" class="sample-badge">
            {{ qualityStructure.implexProbandName }}
            <template v-if="qualityStructure.implexRows.length > 0">
              · {{ qualityStructure.implexRows.length }} {{ t('stats_generations_unit') }}
            </template>
          </span>
        </div>

        <!-- Such-/Auswahlbox für Ausgangsperson -->
        <div class="implex-picker">
          <div class="picker-input-wrap">
            <input
              v-model="pickerQuery"
              type="text"
              class="picker-input"
              :placeholder="qualityStructure.implexProbandName || t('stats_implex_select_person')"
              @focus="pickerOpen = true"
              @blur="closePickerDelayed"
            />
            <button
              v-if="implexPersonId && implexPersonId !== qualityStructure.implexDefaultProbandId"
              class="picker-reset-btn"
              :title="t('stats_implex_reset_proband')"
              @click="resetImplexCandidate"
            >
              ↺
            </button>
          </div>
          <ul v-if="pickerOpen && filteredCandidates.length > 0" class="picker-dropdown">
            <li
              v-for="cand in filteredCandidates"
              :key="cand.id"
              :class="{ active: cand.id === qualityStructure.implexRootId }"
              @mousedown.prevent="selectImplexCandidate(cand.id)"
            >
              <span class="cand-name">{{ cand.name }}</span>
              <span class="cand-dates">{{ cand.birthDate || '?' }} – {{ cand.deathDate || '?' }}</span>
            </li>
          </ul>
        </div>
      </div>

      <div v-if="qualityStructure.implexRows.length === 0" class="empty-inline">
        {{ t('stats_implex_empty') }}
      </div>
      <template v-else>
        <!-- Verlaufsdiagramm über alle Generationen -->
        <D3LineChart
          :series="localizedImplexSeries"
          :palette="['#dc2626', '#059669']"
          value-suffix="%"
          :max-value="100"
          :height="210"
          :empty-text="t('stats_no_data')"
          @select="p => emit('drilldown', { title: `${t('stats_implex_title')}: ${p.label}`, personIds: p.personIds })"
        />

        <!-- Generationen-Tabelle -->
        <div class="implex-table-wrap">
          <table class="compact-table">
            <thead>
              <tr>
                <th>{{ t('col_gen') }}</th>
                <th>{{ t('stats_implex_theoretical') }}</th>
                <th>{{ t('stats_implex_occupied') }}</th>
                <th>{{ t('stats_implex_completeness') }}</th>
                <th>{{ t('stats_implex_unique') }}</th>
                <th>{{ t('stats_implex_loss') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr
                v-for="row in visibleImplexRows"
                :key="row.generation"
                :class="{ 'clickable-row': row.uniquePersonIds.length > 0 }"
                @click="
                  row.uniquePersonIds.length > 0 &&
                    emit('drilldown', {
                      title: `${t('stats_implex_title')} (Gen. ${row.generation})`,
                      personIds: row.duplicatePersonIds.length > 0 ? row.duplicatePersonIds : row.uniquePersonIds,
                    })
                "
              >
                <td><strong>{{ row.generation }}</strong></td>
                <td class="num-cell">{{ formatBigIntStr(row.theoreticalExact) }}</td>
                <td class="num-cell">{{ row.occupiedSlots.toLocaleString() }}</td>
                <td class="num-cell">{{ formatPct(row.completenessPercent) }}</td>
                <td class="num-cell">{{ row.uniqueCount.toLocaleString() }}</td>
                <td>
                  <strong>{{ row.lossPercent.toFixed(1) }}%</strong>
                  <span v-if="row.duplicateCount > 0" class="dup-badge">(+{{ row.duplicateCount }})</span>
                </td>
              </tr>
            </tbody>
            <tfoot>
              <tr
                class="summary-row"
                :class="{ 'clickable-row': qualityStructure.implexSummary.globalDuplicatePersonIds.length > 0 }"
                @click="
                  qualityStructure.implexSummary.globalDuplicatePersonIds.length > 0 &&
                    emit('drilldown', {
                      title: `${t('stats_implex_title')} — ${t('stats_implex_total')}`,
                      personIds: qualityStructure.implexSummary.globalDuplicatePersonIds,
                    })
                "
              >
                <td>{{ t('stats_implex_total') }} (1–{{ qualityStructure.implexSummary.maxGeneration }})</td>
                <td class="num-cell">{{ formatBigIntStr(qualityStructure.implexSummary.totalTheoreticalExact) }}</td>
                <td class="num-cell">{{ qualityStructure.implexSummary.totalOccupiedSlots.toLocaleString() }}</td>
                <td class="num-cell">{{ formatPct(qualityStructure.implexSummary.totalCompletenessPercent) }}</td>
                <td class="num-cell">
                  {{ qualityStructure.implexSummary.globalUniqueCount.toLocaleString() }}
                  <span
                    v-if="qualityStructure.implexSummary.crossGenDuplicates > 0"
                    class="cross-gen-hint"
                    :title="t('stats_implex_cross_gen_tooltip')"
                  >
                    ({{ qualityStructure.implexSummary.crossGenDuplicates }} {{ t('stats_implex_cross_gen_short') }})
                  </span>
                </td>
                <td>
                  <strong>{{ qualityStructure.implexSummary.totalLossPercent.toFixed(1) }}%</strong>
                  <span v-if="qualityStructure.implexSummary.totalDuplicateSlots > 0" class="dup-badge">
                    (+{{ qualityStructure.implexSummary.totalDuplicateSlots }})
                  </span>
                </td>
              </tr>
            </tfoot>
          </table>
        </div>

        <div v-if="qualityStructure.implexRows.length > 10" class="implex-expand-bar">
          <button class="expand-btn" @click="showAllImplex = !showAllImplex">
            {{
              showAllImplex
                ? t('stats_implex_collapse')
                : t('stats_implex_show_all', { count: qualityStructure.implexRows.length })
            }}
          </button>
        </div>
      </template>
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
  grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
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
  padding: 0.2rem 0.55rem;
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

.implex-picker {
  position: relative;
  min-width: 220px;
}

.picker-input-wrap {
  display: flex;
  align-items: center;
  gap: 0.25rem;
}

.picker-input {
  width: 220px;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  padding: 0.28rem 0.5rem;
  font-size: 0.78rem;
  background: #ffffff;
  color: #0f172a;
}

.picker-reset-btn {
  border: 1px solid #cbd5e1;
  background: #f8fafc;
  color: #475569;
  border-radius: 6px;
  padding: 0.25rem 0.45rem;
  font-size: 0.78rem;
  cursor: pointer;
}

.picker-reset-btn:hover {
  background: #e2e8f0;
  color: #0f172a;
}

.picker-dropdown {
  position: absolute;
  top: calc(100% + 4px);
  right: 0;
  width: 290px;
  max-height: 240px;
  overflow-y: auto;
  background: #ffffff;
  border: 1px solid #cbd5e1;
  border-radius: 8px;
  box-shadow: 0 10px 25px rgba(15, 23, 42, 0.14);
  list-style: none;
  margin: 0;
  padding: 0.25rem;
  z-index: 30;
}

.picker-dropdown li {
  display: flex;
  flex-direction: column;
  gap: 0.08rem;
  padding: 0.4rem 0.55rem;
  border-radius: 5px;
  cursor: pointer;
}

.picker-dropdown li:hover,
.picker-dropdown li.active {
  background: #eff6ff;
}

.cand-name {
  font-size: 0.78rem;
  font-weight: 600;
  color: #0f172a;
}

.cand-dates {
  font-size: 0.7rem;
  color: #64748b;
}

.implex-table-wrap {
  overflow-x: auto;
}

.compact-table {
  width: 100%;
  border-collapse: collapse;
  font-size: 0.82rem;
}

.compact-table th,
.compact-table td {
  padding: 0.42rem 0.55rem;
  border-bottom: 1px solid #f1f5f9;
  text-align: left;
}

.compact-table th {
  color: #64748b;
  font-weight: 600;
  font-size: 0.75rem;
}

.num-cell {
  font-variant-numeric: tabular-nums;
}

.clickable-row {
  cursor: pointer;
}

.clickable-row:hover {
  background: #f8fafc;
}

.summary-row td {
  border-top: 2px solid #cbd5e1;
  border-bottom: none;
  background: #f8fafc;
  font-weight: 600;
}

.cross-gen-hint {
  font-size: 0.72rem;
  color: #64748b;
  font-weight: 500;
  margin-left: 0.2rem;
}

.dup-badge {
  color: #dc2626;
  font-size: 0.75rem;
  margin-left: 0.25rem;
}

.implex-expand-bar {
  display: flex;
  justify-content: center;
  padding-top: 0.25rem;
}

.expand-btn {
  border: 1px solid #cbd5e1;
  background: #f8fafc;
  color: #334155;
  border-radius: 7px;
  padding: 0.36rem 0.9rem;
  font-size: 0.78rem;
  font-weight: 600;
  cursor: pointer;
  transition: background 0.15s, border-color 0.15s;
}

.expand-btn:hover {
  background: #e2e8f0;
  border-color: #94a3b8;
}

.empty-inline {
  color: #94a3b8;
  font-size: 0.84rem;
  padding: 0.75rem 0;
}

.branch-cell-wrap {
  display: flex;
  align-items: center;
  gap: 6px;
}

.branch-compare-dot {
  width: 9px;
  height: 9px;
  border-radius: 50%;
  flex-shrink: 0;
  display: inline-block;
}

.branch-compare-short {
  font-size: 0.7rem;
  font-weight: 700;
  background: #e0f2fe;
  color: #0369a1;
  padding: 1px 5px;
  border-radius: 4px;
}

.branch-compare-code {
  font-size: 0.75rem;
  color: #64748b;
}

.branch-bar-cell {
  width: 140px;
}

.branch-bar-track {
  width: 100%;
  height: 8px;
  border-radius: 999px;
  background: #f1f5f9;
  overflow: hidden;
}

.branch-bar-fill {
  height: 100%;
  border-radius: 999px;
  min-width: 3px;
}
</style>
