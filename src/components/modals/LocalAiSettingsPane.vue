<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { openUrl } from '@tauri-apps/plugin-opener';
import { useLocalAiSettings } from '../../composables/useLocalAiSettings';
import type { AiPrivacyMode } from '../../domain/design/aiLayoutContract';

const { t } = useI18n();
const localAi = useLocalAiSettings();

const confirmWingetInstall = ref(false);
const endpointDraft = ref(localAi.endpointUrl.value);

const installedIds = computed(() => {
  const set = new Set<string>();
  for (const m of localAi.engineStatus.value?.installedModels || []) {
    set.add(m.id);
    if (m.id.endsWith(':latest')) {
      set.add(m.id.slice(0, -7));
    }
  }
  return set;
});

function isModelInstalled(modelId: string): boolean {
  return installedIds.value.has(modelId);
}

async function applyEndpointAndCheck(url?: string) {
  const next = (url ?? endpointDraft.value).trim();
  endpointDraft.value = next;
  localAi.setEndpointUrl(next);
  await localAi.checkEngine();
}

function handlePrivacyChange(mode: AiPrivacyMode) {
  localAi.setLocalPrivacyMode(mode);
}

async function handleWingetInstall() {
  confirmWingetInstall.value = false;
  await localAi.runEngineAction('install_ollama_winget');
}

async function openOllamaDownloadPage() {
  try {
    await openUrl('https://ollama.com/download');
  } catch {}
}

onMounted(async () => {
  if (!localAi.hardwareReport.value) {
    await localAi.detectHardware();
  }
  await localAi.checkEngine();
});
</script>

<template>
  <div class="local-ai-pane">
    <div class="local-ai-banner loopback">
      <strong>🔒 {{ t('local_ai_loopback_title') }}</strong>
      <span>{{ t('local_ai_loopback_desc') }}</span>
    </div>

    <!-- 1. Hardware-Erkennung -->
    <div class="settings-section local-card">
      <div class="card-head">
        <h3>🖥️ {{ t('local_ai_hw_title') }}</h3>
        <button
          type="button"
          class="lai-btn secondary"
          :disabled="localAi.isDetectingHardware.value"
          @click="localAi.detectHardware()"
        >
          {{ localAi.isDetectingHardware.value ? '⏳ …' : `🔄 ${t('local_ai_hw_refresh')}` }}
        </button>
      </div>

      <div v-if="localAi.hardwareReport.value" class="hw-grid">
        <div class="hw-item">
          <span class="hw-label">{{ t('local_ai_hw_gpu') }}</span>
          <strong>{{ localAi.hardwareReport.value.gpuName }}</strong>
          <small>
            {{ localAi.hardwareReport.value.gpuVramGb.toFixed(1) }} GB VRAM
            ({{ localAi.hardwareReport.value.gpuDetectionMethod }})
          </small>
        </div>
        <div class="hw-item">
          <span class="hw-label">{{ t('local_ai_hw_ram') }}</span>
          <strong>{{ localAi.hardwareReport.value.totalRamGb.toFixed(1) }} GB</strong>
          <small>
            {{ localAi.hardwareReport.value.availableRamGb.toFixed(1) }} GB {{ t('local_ai_hw_free') }} ·
            {{ localAi.hardwareReport.value.cpuCores }} CPU
          </small>
        </div>
        <div class="hw-item">
          <span class="hw-label">{{ t('local_ai_hw_disk') }}</span>
          <strong>{{ localAi.hardwareReport.value.freeDiskGb.toFixed(1) }} GB</strong>
          <small class="path-truncate" :title="localAi.hardwareReport.value.modelStorageHint">
            {{ localAi.hardwareReport.value.modelStorageHint }}
          </small>
        </div>
      </div>

      <div v-if="localAi.hardwareReport.value?.diskWarning" class="local-ai-banner warn">
        ⚠️ {{ localAi.hardwareReport.value.diskWarning }}
      </div>
      <div
        v-if="localAi.hardwareReport.value && !localAi.hardwareReport.value.canRunLocalSmoothly"
        class="local-ai-banner info"
      >
        ℹ️ {{ t('local_ai_hw_cpu_hint') }}
      </div>
    </div>

    <!-- 2. Ollama (lokal) & Verbindung -->
    <div class="settings-section local-card">
      <div class="card-head">
        <h3>⚙️ {{ t('local_ai_engine_title') }}</h3>
        <span
          class="status-pill"
          :class="localAi.engineStatus.value?.reachable ? 'ok' : 'off'"
        >
          {{
            localAi.engineStatus.value?.reachable
              ? `● ${t('local_ai_engine_online')}`
              : `○ ${t('local_ai_engine_offline')}`
          }}
        </span>
      </div>

      <div class="endpoint-row">
        <input
          v-model="endpointDraft"
          type="text"
          class="lai-input"
          placeholder="http://127.0.0.1:11434"
          @keydown.enter="applyEndpointAndCheck()"
        />
        <button
          type="button"
          class="lai-btn ghost"
          :title="t('local_ai_reset_endpoint_tt')"
          :disabled="localAi.isCheckingEngine.value"
          @click="applyEndpointAndCheck('http://127.0.0.1:11434')"
        >
          {{ t('local_ai_default_port_btn') }}
        </button>
        <button
          type="button"
          class="lai-btn primary"
          :disabled="localAi.isCheckingEngine.value"
          @click="applyEndpointAndCheck()"
        >
          {{ localAi.isCheckingEngine.value ? '⏳ …' : t('local_ai_check_btn') }}
        </button>
      </div>

      <!-- Geführtes Ollama-Setup, wenn nicht erreichbar -->
      <div v-if="localAi.engineStatus.value && !localAi.engineStatus.value.reachable" class="setup-box">
        <p class="setup-hint">{{ t('local_ai_setup_hint') }}</p>
        <div class="setup-actions">
          <button
            v-if="localAi.engineStatus.value.ollamaCliInstalled"
            type="button"
            class="lai-btn primary"
            :disabled="localAi.isEngineActionBusy.value"
            @click="localAi.runEngineAction('start_ollama')"
          >
            ▶️ {{ t('local_ai_start_ollama_btn') }}
          </button>
          <button
            v-else-if="!confirmWingetInstall"
            type="button"
            class="lai-btn secondary"
            :disabled="localAi.isEngineActionBusy.value"
            @click="confirmWingetInstall = true"
          >
            ⬇️ {{ t('local_ai_install_winget_btn') }}
          </button>
          <div v-else class="confirm-inline">
            <span>{{ t('local_ai_install_winget_confirm') }}</span>
            <button
              type="button"
              class="lai-btn primary"
              :disabled="localAi.isEngineActionBusy.value"
              @click="handleWingetInstall"
            >
              ✓ {{ t('local_ai_confirm_yes') }}
            </button>
            <button type="button" class="lai-btn ghost" @click="confirmWingetInstall = false">
              ✕
            </button>
          </div>

          <button type="button" class="lai-btn ghost" @click="openOllamaDownloadPage">
            🌐 {{ t('local_ai_open_download_btn') }}
          </button>
        </div>
      </div>

      <!-- Aktives Modell & Datenschutz-Modus -->
      <div v-if="localAi.engineStatus.value?.reachable" class="active-model-row">
        <label class="lai-field">
          <span>{{ t('local_ai_active_model_label') }}</span>
          <div class="model-select-wrap">
            <select
              class="lai-select"
              :value="localAi.effectiveModelId.value"
              @change="e => localAi.setSelectedModelId((e.target as HTMLSelectElement).value)"
            >
              <option v-if="localAi.engineStatus.value.installedModels.length === 0" value="">
                {{ t('local_ai_no_models_installed') }}
              </option>
              <option
                v-for="m in localAi.engineStatus.value.installedModels"
                :key="m.id"
                :value="m.id"
              >
                {{ m.id }}{{ m.sizeGb ? ` (${m.sizeGb.toFixed(1)} GB)` : '' }}
              </option>
            </select>
            <button
              v-if="localAi.engineStatus.value.reachable && localAi.effectiveModelId.value"
              type="button"
              class="lai-btn danger-ghost"
              :disabled="localAi.isEngineActionBusy.value"
              :title="t('local_ai_delete_model_btn')"
              @click="localAi.deleteModel(localAi.effectiveModelId.value)"
            >
              🗑️
            </button>
          </div>
        </label>

        <label class="lai-field">
          <span>{{ t('design_ai_privacy_label') }}</span>
          <select
            class="lai-select"
            :value="localAi.localPrivacyMode.value"
            @change="e => handlePrivacyChange((e.target as HTMLSelectElement).value as AiPrivacyMode)"
          >
            <option value="zero_pii">{{ t('design_ai_privacy_zero_title') }}</option>
            <option value="local_full">{{ t('design_ai_privacy_local_title') }}</option>
          </select>
        </label>
      </div>

      <div v-if="localAi.localAiFeedback.value" class="local-ai-banner ok">
        ✓ {{ localAi.localAiFeedback.value }}
      </div>
      <div v-if="localAi.localAiError.value" class="local-ai-banner err">
        ⚠️ {{ localAi.localAiError.value }}
      </div>
    </div>

    <!-- 3. Kuratierter Europa- & US-Modellkatalog -->
    <div class="settings-section local-card">
      <div class="card-head">
        <h3>🌍 {{ t('local_ai_catalog_title') }}</h3>
        <span class="region-note">{{ t('local_ai_catalog_region_note') }}</span>
      </div>

      <div v-if="localAi.isPullingModel.value && localAi.pullProgress.value" class="pull-progress-card">
        <div class="pull-head">
          <strong>⬇️ {{ localAi.pullProgress.value.modelId }}</strong>
          <span>{{ localAi.pullProgress.value.percent }}% · {{ localAi.pullProgress.value.status }}</span>
        </div>
        <div class="progress-track">
          <div
            class="progress-fill"
            :style="{ width: `${localAi.pullProgress.value.percent}%` }"
          ></div>
        </div>
        <button type="button" class="lai-btn danger-ghost" @click="localAi.cancelPull()">
          ✕ {{ t('local_ai_cancel_pull_btn') }}
        </button>
      </div>

      <div v-if="localAi.hardwareReport.value" class="catalog-list">
        <div
          v-for="m in localAi.hardwareReport.value.curatedModels"
          :key="m.id"
          class="catalog-item"
          :class="{ recommended: m.recommended }"
        >
          <div class="catalog-main">
            <div class="catalog-title-row">
              <strong>{{ m.displayName }}</strong>
              <span class="badge region">{{ m.region }}</span>
              <span v-if="m.supportsVision" class="badge vision">👁️ Vision</span>
              <span v-if="m.recommended" class="badge rec">⭐ {{ t('local_ai_recommended_badge') }}</span>
            </div>
            <p class="catalog-desc">{{ m.description }}</p>
            <div class="catalog-meta">
              <span>{{ m.provider }}</span>
              <span>· {{ m.sizeGb.toFixed(1) }} GB</span>
              <span>· ≥ {{ m.minVramGb }} GB VRAM</span>
              <span :class="m.fitsVram ? 'fit-ok' : 'fit-warn'">
                · {{ m.fitsVram ? `✓ ${t('local_ai_fits_hw')}` : `⚠ ${t('local_ai_tight_hw')}` }}
              </span>
            </div>
          </div>

          <div class="catalog-actions">
            <button
              v-if="isModelInstalled(m.id)"
              type="button"
              class="lai-btn"
              :class="localAi.effectiveModelId.value === m.id ? 'primary' : 'secondary'"
              @click="localAi.setSelectedModelId(m.id)"
            >
              {{
                localAi.effectiveModelId.value === m.id
                  ? `✓ ${t('local_ai_selected_btn')}`
                  : t('local_ai_use_model_btn')
              }}
            </button>
            <button
              v-else
              type="button"
              class="lai-btn primary"
              :disabled="
                localAi.isPullingModel.value ||
                !localAi.engineStatus.value?.reachable ||
                !m.fitsDisk
              "
              :title="
                !localAi.engineStatus.value?.reachable
                  ? t('local_ai_pull_requires_ollama')
                  : !m.fitsDisk
                    ? t('local_ai_disk_too_low')
                    : ''
              "
              @click="localAi.pullModel(m.id)"
            >
              ⬇️ {{ t('local_ai_pull_btn') }}
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.local-ai-pane {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.local-ai-banner {
  padding: 10px 12px;
  border-radius: 8px;
  font-size: 12px;
  line-height: 1.4;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.local-ai-banner.loopback {
  background: #ecfdf5;
  border: 1px solid #6ee7b7;
  color: #065f46;
}

.local-ai-banner.ok {
  background: #ecfdf5;
  border: 1px solid #6ee7b7;
  color: #065f46;
}

.local-ai-banner.warn {
  background: #fffbeb;
  border: 1px solid #fcd34d;
  color: #92400e;
}

.local-ai-banner.err {
  background: #fef2f2;
  border: 1px solid #fca5a5;
  color: #991b1b;
}

.local-ai-banner.info {
  background: #eff6ff;
  border: 1px solid #93c5fd;
  color: #1e40af;
}

.local-card {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.card-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  flex-wrap: wrap;
}

.card-head h3 {
  margin: 0;
  font-size: 14px;
}

.hw-grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 8px;
}

.hw-item {
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  padding: 9px 10px;
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.hw-label {
  font-size: 11px;
  color: #64748b;
  font-weight: 600;
}

.hw-item strong {
  font-size: 13px;
  color: #0f172a;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.hw-item small {
  font-size: 11px;
  color: #475569;
}

.path-truncate {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.status-pill {
  font-size: 11.5px;
  font-weight: 700;
  padding: 3px 10px;
  border-radius: 999px;
}

.status-pill.ok {
  background: #dcfce7;
  color: #166534;
}

.status-pill.off {
  background: #f1f5f9;
  color: #64748b;
}

.preset-row {
  display: flex;
  gap: 6px;
}

.endpoint-row {
  display: flex;
  gap: 8px;
}

.lai-input,
.lai-select {
  flex: 1;
  padding: 7px 10px;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  font-size: 12.5px;
  background: #ffffff;
  color: #0f172a;
}

.setup-box {
  background: #f8fafc;
  border: 1px dashed #cbd5e1;
  border-radius: 8px;
  padding: 10px 12px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.setup-hint {
  margin: 0;
  font-size: 12px;
  color: #475569;
}

.setup-actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  align-items: center;
}

.confirm-inline {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  background: #fffbeb;
  border: 1px solid #fcd34d;
  padding: 4px 8px;
  border-radius: 6px;
}

.active-model-row {
  display: grid;
  grid-template-columns: 1.4fr 1fr;
  gap: 10px;
}

.lai-field {
  display: flex;
  flex-direction: column;
  gap: 4px;
  font-size: 12px;
  font-weight: 600;
  color: #334155;
}

.model-select-wrap {
  display: flex;
  gap: 6px;
}

.region-note {
  font-size: 11px;
  color: #475569;
  font-weight: 600;
}

.pull-progress-card {
  background: #eff6ff;
  border: 1px solid #93c5fd;
  border-radius: 8px;
  padding: 10px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.pull-head {
  display: flex;
  justify-content: space-between;
  font-size: 12px;
}

.progress-track {
  height: 7px;
  background: #dbeafe;
  border-radius: 999px;
  overflow: hidden;
}

.progress-fill {
  height: 100%;
  background: #2563eb;
  transition: width 0.2s ease;
}

.catalog-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.catalog-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 10px 12px;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  background: #ffffff;
}

.catalog-item.recommended {
  border-color: #2563eb;
  background: #f8fbff;
}

.catalog-main {
  flex: 1;
  min-width: 0;
}

.catalog-title-row {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
  font-size: 13px;
}

.catalog-desc {
  margin: 3px 0;
  font-size: 11.5px;
  color: #475569;
}

.catalog-meta {
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
  font-size: 11px;
  color: #64748b;
}

.fit-ok {
  color: #15803d;
  font-weight: 600;
}

.fit-warn {
  color: #b45309;
  font-weight: 600;
}

.badge {
  font-size: 10.5px;
  font-weight: 700;
  padding: 2px 7px;
  border-radius: 999px;
}

.badge.region {
  background: #e0e7ff;
  color: #3730a3;
}

.badge.vision {
  background: #f3e8ff;
  color: #6b21a8;
}

.badge.rec {
  background: #fef3c7;
  color: #92400e;
}

.lai-btn {
  padding: 6px 12px;
  border-radius: 6px;
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
  border: 1px solid transparent;
  white-space: nowrap;
}

.lai-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.lai-btn.primary {
  background: #2563eb;
  color: #ffffff;
}

.lai-btn.primary:hover:not(:disabled) {
  background: #1d4ed8;
}

.lai-btn.secondary {
  background: #ffffff;
  color: #0f172a;
  border-color: #cbd5e1;
}

.lai-btn.secondary:hover:not(:disabled) {
  background: #f1f5f9;
}

.lai-btn.ghost {
  background: transparent;
  color: #334155;
  border-color: #e2e8f0;
}

.lai-btn.ghost:hover:not(:disabled) {
  background: #f1f5f9;
}

.lai-btn.danger-ghost {
  background: transparent;
  color: #b91c1c;
  border-color: #fecaca;
}

.lai-btn.danger-ghost:hover:not(:disabled) {
  background: #fef2f2;
}
</style>
