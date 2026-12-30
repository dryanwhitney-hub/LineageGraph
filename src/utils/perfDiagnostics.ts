import { ref, computed } from 'vue';
import { invoke } from '@tauri-apps/api/core';

export interface PerfEventEntry {
  id: number;
  ts_utc: string;
  source: 'rust' | 'frontend' | 'ipc' | 'longtask' | string;
  operation: string;
  duration_ms: number;
  item_count?: number | null;
  phases_ms?: Record<string, number> | null;
  meta?: Record<string, string> | null;
}

export interface DiagnosticsStatusDto {
  enabled: boolean;
  show_hud: boolean;
  auto_log_to_file: boolean;
  paused: boolean;
  slow_threshold_ms: number;
  max_entries: number;
  config_path: string;
  log_path: string;
  db_journal_mode: string;
  is_network_path: boolean;
  event_count: number;
}

const status = ref<DiagnosticsStatusDto>({
  enabled: false,
  show_hud: false,
  auto_log_to_file: false,
  paused: false,
  slow_threshold_ms: 25,
  max_entries: 500,
  config_path: '',
  log_path: '',
  db_journal_mode: 'unknown',
  is_network_path: false,
  event_count: 0,
});

const events = ref<PerfEventEntry[]>([]);
let longTaskObserverStarted = false;

export const diagStatus = status;
export const diagEvents = events;
export const isDiagEnabled = computed(() => status.value.enabled);
export const isDiagRecording = computed(() => status.value.enabled && !status.value.paused);
export const shouldShowDiagHud = computed(() => status.value.enabled && status.value.show_hud);

export async function initPerfDiagnostics(): Promise<void> {
  try {
    const dto = await invoke<DiagnosticsStatusDto>('get_diagnostics_status');
    status.value = dto;
    if (dto.enabled) {
      startLongTaskObserver();
      await refreshPerfEvents();
    }
  } catch {
    // Im Browser-Preview ohne Tauri-Backend stillschweigend inaktiv bleiben
    status.value.enabled = false;
  }
}

function startLongTaskObserver(): void {
  if (longTaskObserverStarted || typeof PerformanceObserver === 'undefined') return;
  try {
    const supported = (PerformanceObserver as any).supportedEntryTypes as string[] | undefined;
    if (!supported || !supported.includes('longtask')) return;
    const observer = new PerformanceObserver(list => {
      if (!isDiagRecording.value) return;
      for (const entry of list.getEntries()) {
        if (entry.duration >= Math.max(50, status.value.slow_threshold_ms)) {
          recordFrontendPerf('ui.longtask', entry.duration, undefined, undefined, {
            entry_name: entry.name || 'self',
          });
        }
      }
    });
    observer.observe({ entryTypes: ['longtask'] });
    longTaskObserverStarted = true;
  } catch {
    // Ignorieren, falls WebView longtask nicht unterstützt
  }
}

export function recordFrontendPerf(
  operation: string,
  durationMs: number,
  itemCount?: number,
  phasesMs?: Record<string, number>,
  meta?: Record<string, string>,
  source: 'frontend' | 'ipc' | 'longtask' = 'frontend'
): void {
  if (!isDiagRecording.value) return;
  const rounded = Math.round(durationMs * 100) / 100;
  void invoke('record_frontend_perf_event', {
    source,
    operation,
    durationMs: rounded,
    itemCount: itemCount ?? null,
    phasesMs: phasesMs ?? null,
    meta: meta ?? null,
  }).catch(() => {});
}

export function measureSyncPerf<T>(
  operation: string,
  fn: () => T,
  itemCount?: number,
  meta?: Record<string, string>
): T {
  if (!isDiagRecording.value) {
    return fn();
  }
  const t0 = performance.now();
  const result = fn();
  const elapsed = performance.now() - t0;
  if (elapsed >= 1.0) {
    recordFrontendPerf(operation, elapsed, itemCount, undefined, meta, 'frontend');
  }
  return result;
}

export async function timedInvoke<T>(
  cmd: string,
  args?: Record<string, unknown>,
  meta?: Record<string, string>
): Promise<T> {
  if (!isDiagRecording.value) {
    return invoke<T>(cmd, args);
  }
  const t0 = performance.now();
  try {
    const res = await invoke<T>(cmd, args);
    const elapsed = performance.now() - t0;
    const itemCount = Array.isArray(res) ? res.length : undefined;
    recordFrontendPerf(`ipc.${cmd}`, elapsed, itemCount, undefined, meta, 'ipc');
    return res;
  } catch (err) {
    const elapsed = performance.now() - t0;
    recordFrontendPerf(
      `ipc.${cmd}`,
      elapsed,
      undefined,
      undefined,
      { ...(meta || {}), status: 'error' },
      'ipc'
    );
    throw err;
  }
}

export async function refreshPerfEvents(): Promise<void> {
  if (!status.value.enabled) return;
  try {
    const [dto, list] = await Promise.all([
      invoke<DiagnosticsStatusDto>('get_diagnostics_status'),
      invoke<PerfEventEntry[]>('get_diagnostics_events'),
    ]);
    status.value = dto;
    events.value = list;
  } catch {
    // ignore
  }
}

export async function toggleDiagPaused(): Promise<void> {
  if (!status.value.enabled) return;
  const next = !status.value.paused;
  try {
    await invoke('set_diagnostics_paused', { paused: next });
    status.value.paused = next;
  } catch {
    // ignore
  }
}

export async function clearDiagEvents(): Promise<void> {
  if (!status.value.enabled) return;
  try {
    await invoke('clear_diagnostics_events');
    events.value = [];
    status.value.event_count = 0;
  } catch {
    // ignore
  }
}

export function exportDiagnosticsReport(): void {
  const byOp = new Map<string, number[]>();
  for (const ev of events.value) {
    const arr = byOp.get(ev.operation) || [];
    arr.push(ev.duration_ms);
    byOp.set(ev.operation, arr);
  }

  const summary = Array.from(byOp.entries())
    .map(([operation, durations]) => {
      const sorted = [...durations].sort((a, b) => a - b);
      const sum = sorted.reduce((acc, v) => acc + v, 0);
      const p95Idx = Math.min(sorted.length - 1, Math.floor(sorted.length * 0.95));
      return {
        operation,
        count: sorted.length,
        avg_ms: Math.round((sum / sorted.length) * 100) / 100,
        p95_ms: sorted[p95Idx],
        max_ms: sorted[sorted.length - 1],
      };
    })
    .sort((a, b) => b.max_ms - a.max_ms);

  const report = {
    generated_at_utc: new Date().toISOString(),
    environment: {
      db_journal_mode: status.value.db_journal_mode,
      is_network_path: status.value.is_network_path,
      slow_threshold_ms: status.value.slow_threshold_ms,
      user_agent: navigator.userAgent,
      hardware_concurrency: navigator.hardwareConcurrency || null,
    },
    summary,
    events: events.value,
  };

  const blob = new Blob([JSON.stringify(report, null, 2)], { type: 'application/json' });
  const url = URL.createObjectURL(blob);
  const ts = new Date().toISOString().replace(/[:.]/g, '-').slice(0, 19);
  const a = document.createElement('a');
  a.href = url;
  a.download = `lineagegraph-perf-report-${ts}.json`;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
