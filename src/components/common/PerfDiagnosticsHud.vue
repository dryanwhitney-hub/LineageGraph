<script setup lang="ts">
import { ref, computed, watch, onUnmounted } from 'vue';
import {
  diagStatus,
  diagEvents,
  refreshPerfEvents,
  toggleDiagPaused,
  clearDiagEvents,
  exportDiagnosticsReport,
} from '../../utils/perfDiagnostics';

const isExpanded = ref(false);
const sortBy = ref<'recent' | 'slowest'>('recent');
const filterSource = ref<'all' | 'rust' | 'ipc' | 'frontend' | 'longtask'>('all');

let refreshTimer: number | null = null;

watch(isExpanded, open => {
  if (open) {
    refreshPerfEvents();
    if (!refreshTimer) {
      refreshTimer = window.setInterval(() => {
        if (!diagStatus.value.paused) {
          refreshPerfEvents();
        }
      }, 1500);
    }
  } else if (refreshTimer) {
    clearInterval(refreshTimer);
    refreshTimer = null;
  }
});

onUnmounted(() => {
  if (refreshTimer) {
    clearInterval(refreshTimer);
    refreshTimer = null;
  }
});

const slowCount = computed(
  () =>
    diagEvents.value.filter(e => e.duration_ms >= diagStatus.value.slow_threshold_ms).length
);

const visibleEvents = computed(() => {
  let list = diagEvents.value;
  if (filterSource.value !== 'all') {
    list = list.filter(e => e.source === filterSource.value);
  }
  const copy = [...list];
  if (sortBy.value === 'slowest') {
    copy.sort((a, b) => b.duration_ms - a.duration_ms);
  } else {
    copy.reverse();
  }
  return copy.slice(0, 120);
});

function durationClass(ms: number): string {
  if (ms >= Math.max(50, diagStatus.value.slow_threshold_ms * 2)) return 'dur-red';
  if (ms >= diagStatus.value.slow_threshold_ms) return 'dur-amber';
  return 'dur-green';
}

function formatPhases(phases?: Record<string, number> | null): string {
  if (!phases) return '';
  return Object.entries(phases)
    .map(([k, v]) => `${k}: ${v}ms`)
    .join(' · ');
}
</script>

<template>
  <div class="perf-hud-root">
    <!-- Eingeklappte Diagnose-Pill -->
    <button
      v-if="!isExpanded"
      type="button"
      class="perf-hud-pill"
      :class="{ 'is-paused': diagStatus.paused, 'has-slow': slowCount > 0 }"
      @click="isExpanded = true"
      title="Performance-Diagnose öffnen (aktiviert über diagnostics_config.json)"
    >
      <span>⚡ Perf</span>
      <span v-if="diagStatus.paused" class="pill-badge paused">PAUSE</span>
      <span v-else-if="slowCount > 0" class="pill-badge slow">{{ slowCount }} slow</span>
      <span v-else class="pill-badge ok">{{ diagEvents.length }}</span>
    </button>

    <!-- Aufgeklapptes Diagnose-Panel -->
    <div v-else class="perf-hud-panel">
      <div class="perf-hud-header">
        <div class="perf-hud-title">
          <strong>⚡ Performance-Diagnose</strong>
          <span class="meta-chip" :class="{ warn: diagStatus.is_network_path }">
            DB: {{ diagStatus.db_journal_mode.toUpperCase() }}
            <template v-if="diagStatus.is_network_path"> (Netzwerk)</template>
          </span>
          <span v-if="diagStatus.auto_log_to_file" class="meta-chip">JSONL aktiv</span>
        </div>
        <div class="perf-hud-actions">
          <button type="button" class="hud-btn" @click="toggleDiagPaused">
            {{ diagStatus.paused ? '▶ Fortsetzen' : '⏸ Pause' }}
          </button>
          <button type="button" class="hud-btn" @click="refreshPerfEvents">↻</button>
          <button type="button" class="hud-btn" @click="clearDiagEvents">🗑 Leeren</button>
          <button type="button" class="hud-btn primary" @click="exportDiagnosticsReport">
            ⬇ JSON
          </button>
          <button type="button" class="hud-btn close" @click="isExpanded = false">✕</button>
        </div>
      </div>

      <div class="perf-hud-toolbar">
        <label>
          Quelle:
          <select v-model="filterSource">
            <option value="all">Alle ({{ diagEvents.length }})</option>
            <option value="rust">Rust Backend</option>
            <option value="ipc">Tauri IPC</option>
            <option value="frontend">Frontend</option>
            <option value="longtask">UI Long-Tasks</option>
          </select>
        </label>
        <label>
          Sortierung:
          <select v-model="sortBy">
            <option value="recent">Neueste zuerst</option>
            <option value="slowest">Langsamste zuerst</option>
          </select>
        </label>
        <span class="threshold-hint">Schwelle: ≥ {{ diagStatus.slow_threshold_ms }} ms</span>
      </div>

      <div class="perf-hud-table-wrap">
        <table class="perf-hud-table">
          <thead>
            <tr>
              <th>Quelle</th>
              <th>Operation</th>
              <th>N</th>
              <th>Dauer</th>
              <th>Phasen / Details</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="ev in visibleEvents" :key="ev.id">
              <td>
                <span class="src-tag" :class="'src-' + ev.source">{{ ev.source }}</span>
              </td>
              <td class="op-col">{{ ev.operation }}</td>
              <td class="num-col">{{ ev.item_count ?? '–' }}</td>
              <td class="num-col" :class="durationClass(ev.duration_ms)">
                {{ ev.duration_ms.toFixed(1) }} ms
              </td>
              <td class="detail-col">
                <span v-if="ev.phases_ms">{{ formatPhases(ev.phases_ms) }}</span>
                <span v-if="ev.meta" class="meta-inline">
                  {{
                    Object.entries(ev.meta)
                      .map(([k, v]) => `${k}=${v}`)
                      .join(', ')
                  }}
                </span>
              </td>
            </tr>
            <tr v-if="visibleEvents.length === 0">
              <td colspan="5" class="empty-row">Noch keine Ereignisse erfasst.</td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </div>
</template>

<style scoped>
.perf-hud-root {
  position: fixed;
  right: 14px;
  bottom: 14px;
  z-index: 9999;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 12px;
}

.perf-hud-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 5px 10px;
  border-radius: 999px;
  border: 1px solid #334155;
  background: rgba(15, 23, 42, 0.92);
  color: #f8fafc;
  cursor: pointer;
  box-shadow: 0 4px 14px rgba(0, 0, 0, 0.3);
}
.perf-hud-pill.has-slow {
  border-color: #f59e0b;
}
.perf-hud-pill.is-paused {
  opacity: 0.72;
}
.pill-badge {
  padding: 1px 6px;
  border-radius: 999px;
  font-size: 10px;
  font-weight: 700;
}
.pill-badge.slow {
  background: #f59e0b;
  color: #0f172a;
}
.pill-badge.ok {
  background: #1e293b;
  color: #94a3b8;
}
.pill-badge.paused {
  background: #475569;
  color: #e2e8f0;
}

.perf-hud-panel {
  width: min(820px, calc(100vw - 28px));
  max-height: 440px;
  display: flex;
  flex-direction: column;
  background: rgba(15, 23, 42, 0.96);
  color: #e2e8f0;
  border: 1px solid #334155;
  border-radius: 8px;
  box-shadow: 0 12px 30px rgba(0, 0, 0, 0.45);
  overflow: hidden;
}

.perf-hud-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 8px;
  padding: 8px 10px;
  background: #1e293b;
  border-bottom: 1px solid #334155;
}
.perf-hud-title {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}
.meta-chip {
  font-size: 10px;
  padding: 2px 6px;
  border-radius: 4px;
  background: #334155;
  color: #cbd5e1;
}
.meta-chip.warn {
  background: #78350f;
  color: #fde68a;
}
.perf-hud-actions {
  display: flex;
  align-items: center;
  gap: 4px;
}
.hud-btn {
  padding: 3px 7px;
  border-radius: 4px;
  border: 1px solid #475569;
  background: #0f172a;
  color: #e2e8f0;
  cursor: pointer;
  font-size: 11px;
}
.hud-btn:hover {
  background: #334155;
}
.hud-btn.primary {
  background: #2563eb;
  border-color: #3b82f6;
  color: white;
}
.hud-btn.close {
  background: #7f1d1d;
  border-color: #991b1b;
}

.perf-hud-toolbar {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 6px 10px;
  border-bottom: 1px solid #334155;
  background: #0f172a;
  font-size: 11px;
}
.perf-hud-toolbar select {
  background: #1e293b;
  color: #e2e8f0;
  border: 1px solid #475569;
  border-radius: 4px;
  padding: 2px 6px;
  font-size: 11px;
}
.threshold-hint {
  margin-left: auto;
  color: #94a3b8;
}

.perf-hud-table-wrap {
  overflow-y: auto;
  flex: 1;
}
.perf-hud-table {
  width: 100%;
  border-collapse: collapse;
}
.perf-hud-table th,
.perf-hud-table td {
  padding: 4px 8px;
  border-bottom: 1px solid #1e293b;
  text-align: left;
  vertical-align: top;
}
.perf-hud-table th {
  position: sticky;
  top: 0;
  background: #1e293b;
  color: #94a3b8;
  font-size: 10px;
  text-transform: uppercase;
}
.op-col {
  font-weight: 600;
  color: #f8fafc;
}
.num-col {
  text-align: right;
  white-space: nowrap;
}
.dur-green {
  color: #4ade80;
}
.dur-amber {
  color: #fbbf24;
  font-weight: 700;
}
.dur-red {
  color: #f87171;
  font-weight: 700;
}
.detail-col {
  color: #94a3b8;
  font-size: 11px;
}
.meta-inline {
  margin-left: 6px;
  color: #64748b;
}
.src-tag {
  display: inline-block;
  padding: 1px 5px;
  border-radius: 3px;
  font-size: 10px;
  text-transform: uppercase;
}
.src-rust {
  background: #7c2d12;
  color: #fdba74;
}
.src-ipc {
  background: #1e3a8a;
  color: #93c5fd;
}
.src-frontend {
  background: #064e3b;
  color: #6ee7b7;
}
.src-longtask {
  background: #7f1d1d;
  color: #fca5a5;
}
.empty-row {
  text-align: center;
  color: #64748b;
  padding: 16px !important;
}
</style>
