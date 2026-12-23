<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import type { DesignStudioStore } from '../../composables/useDesignStudioStore';
import type {
  AiExportOptions,
  AiImportValidationReport,
  AiPrivacyMode,
  LgAiEnvelopeV1,
} from '../../domain/design/aiLayoutContract';

const props = defineProps<{
  open: boolean;
  initialTab?: 'export' | 'import';
  store: DesignStudioStore;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'imported'): void;
}>();

const { t } = useI18n();

const activeTab = ref<'export' | 'import'>('export');
const privacyMode = ref<AiPrivacyMode>('zero_pii');
const dimensionRoundingPx = ref<0 | 4 | 8>(4);
const includeWireframePng = ref(true);
const includeWireframeSvg = ref(true);
const includeCompanionPrompt = ref(true);
const treatSubtreesAsRigidBlocks = ref(true);

const hasEmbeddedSubtrees = computed(
  () => (props.store.sceneGraph.value?.subtreeFrames?.length ?? 0) > 0
);

const isBusy = ref(false);
const previewEnvelope = ref<LgAiEnvelopeV1 | null>(null);
const previewJsonText = ref('');
const showPreviewPanel = ref(false);
const piiSearchTerm = ref('');
const lastExportResult = ref<{
  jsonPath: string;
  pngPath?: string;
  svgPath?: string;
  promptPath?: string;
} | null>(null);
const tokenResetDone = ref<number | null>(null);

const selectedImportPath = ref('');
const importReport = ref<AiImportValidationReport | null>(null);

const currentExportOptions = computed<AiExportOptions>(() => ({
  privacyMode: privacyMode.value,
  dimensionRoundingPx: dimensionRoundingPx.value,
  includeWireframePng: includeWireframePng.value,
  includeWireframeSvg: includeWireframeSvg.value,
  includeCompanionPrompt: includeCompanionPrompt.value,
  rules: {
    treatSubtreesAsRigidBlocks:
      hasEmbeddedSubtrees.value && treatSubtreesAsRigidBlocks.value,
  },
}));

const piiSearchMatchCount = computed<number | null>(() => {
  const q = piiSearchTerm.value.trim().toLowerCase();
  if (!q || !previewJsonText.value) return null;
  const hay = previewJsonText.value.toLowerCase();
  let count = 0;
  let pos = 0;
  while ((pos = hay.indexOf(q, pos)) !== -1) {
    count++;
    pos += q.length;
  }
  return count;
});

watch(
  () => props.open,
  isOpen => {
    if (isOpen) {
      activeTab.value = props.initialTab || 'export';
      lastExportResult.value = null;
      tokenResetDone.value = null;
      importReport.value = null;
      selectedImportPath.value = '';
      if (showPreviewPanel.value) {
        refreshPreview();
      }
    }
  }
);

watch([privacyMode, dimensionRoundingPx, treatSubtreesAsRigidBlocks], () => {
  if (props.open && showPreviewPanel.value) {
    refreshPreview();
  }
});

async function refreshPreview() {
  isBusy.value = true;
  try {
    const env = await props.store.generateAiEnvelopePreview(currentExportOptions.value);
    previewEnvelope.value = env;
    previewJsonText.value = env ? JSON.stringify(env, null, 2) : '';
  } finally {
    isBusy.value = false;
  }
}

async function togglePreview() {
  showPreviewPanel.value = !showPreviewPanel.value;
  if (showPreviewPanel.value) {
    await refreshPreview();
  }
}

async function handleExport() {
  isBusy.value = true;
  try {
    const res = await props.store.exportAiLayoutFiles(currentExportOptions.value);
    if (res) {
      lastExportResult.value = res;
    }
  } finally {
    isBusy.value = false;
  }
}

async function handleResetTokens() {
  isBusy.value = true;
  try {
    const count = await props.store.resetAiTokensForActiveDoc();
    tokenResetDone.value = count;
    if (showPreviewPanel.value) {
      await refreshPreview();
    }
  } finally {
    isBusy.value = false;
  }
}

async function handleSelectImportFile() {
  isBusy.value = true;
  try {
    const res = await props.store.previewAiLayoutFile();
    if (res) {
      selectedImportPath.value = res.filePath;
      importReport.value = res.report;
    }
  } finally {
    isBusy.value = false;
  }
}

async function handleApplyImport() {
  if (!selectedImportPath.value || !importReport.value?.valid) return;
  isBusy.value = true;
  try {
    const rep = await props.store.applyAiLayoutFile(selectedImportPath.value);
    if (rep) {
      importReport.value = rep;
      emit('imported');
      emit('close');
    }
  } finally {
    isBusy.value = false;
  }
}
</script>

<template>
  <Teleport to="body">
    <div v-if="open" class="ai-modal-backdrop" @click.self="emit('close')">
      <div class="ai-modal-dialog" role="dialog" aria-modal="true">
        <header class="ai-modal-header">
          <div class="ai-header-title">
            <span class="ai-icon">🤖</span>
            <div>
              <h3>{{ t('design_ai_modal_title') }}</h3>
              <p class="ai-subtitle">{{ t('design_ai_modal_subtitle') }}</p>
            </div>
          </div>
          <button
            type="button"
            class="ai-close-btn"
            :aria-label="t('close')"
            @click="emit('close')"
          >
            ✕
          </button>
        </header>

        <nav class="ai-tabs" role="tablist">
          <button
            type="button"
            role="tab"
            class="ai-tab"
            :class="{ active: activeTab === 'export' }"
            @click="activeTab = 'export'"
          >
            📤 {{ t('design_ai_tab_export') }}
          </button>
          <button
            type="button"
            role="tab"
            class="ai-tab"
            :class="{ active: activeTab === 'import' }"
            @click="activeTab = 'import'"
          >
            📥 {{ t('design_ai_tab_import') }}
          </button>
        </nav>

        <!-- TAB 1: EXPORT -->
        <div v-if="activeTab === 'export'" class="ai-modal-body">
          <div class="ai-field-group">
            <label class="ai-group-label">{{ t('design_ai_privacy_label') }}</label>
            <div class="ai-radio-grid">
              <label
                class="ai-radio-card"
                :class="{ selected: privacyMode === 'zero_pii' }"
              >
                <input v-model="privacyMode" type="radio" value="zero_pii" />
                <div>
                  <strong>🛡️ {{ t('design_ai_privacy_zero_title') }}</strong>
                  <span>{{ t('design_ai_privacy_zero_desc') }}</span>
                </div>
              </label>

              <label
                class="ai-radio-card warn-card"
                :class="{ selected: privacyMode === 'local_full' }"
              >
                <input v-model="privacyMode" type="radio" value="local_full" />
                <div>
                  <strong>💻 {{ t('design_ai_privacy_local_title') }}</strong>
                  <span>{{ t('design_ai_privacy_local_desc') }}</span>
                </div>
              </label>
            </div>

            <div v-if="privacyMode === 'local_full'" class="ai-banner danger">
              ⚠️ {{ t('design_ai_privacy_local_warning') }}
            </div>
          </div>

          <div class="ai-row-two">
            <div class="ai-field-group">
              <label class="ai-group-label">{{ t('design_ai_rounding_label') }}</label>
              <select v-model.number="dimensionRoundingPx" class="ai-select">
                <option :value="0">{{ t('design_ai_rounding_exact') }}</option>
                <option :value="4">{{ t('design_ai_rounding_4px') }}</option>
                <option :value="8">{{ t('design_ai_rounding_8px') }}</option>
              </select>
            </div>

            <div class="ai-field-group">
              <label class="ai-group-label">{{ t('design_ai_companions_label') }}</label>
              <label class="ai-check">
                <input v-model="includeWireframePng" type="checkbox" />
                <span>{{ t('design_ai_include_png') }}</span>
              </label>
              <label class="ai-check">
                <input v-model="includeWireframeSvg" type="checkbox" />
                <span>{{ t('design_ai_include_svg') }}</span>
              </label>
              <label class="ai-check">
                <input v-model="includeCompanionPrompt" type="checkbox" />
                <span>{{ t('design_ai_include_prompt') }}</span>
              </label>
            </div>
          </div>

          <div v-if="hasEmbeddedSubtrees" class="ai-field-group">
            <label class="ai-check" :title="t('design_ai_rigid_subtrees_tt')">
              <input v-model="treatSubtreesAsRigidBlocks" type="checkbox" />
              <span>🧱 {{ t('design_ai_rigid_subtrees_label') }}</span>
            </label>
          </div>

          <div class="ai-preview-bar">
            <button
              type="button"
              class="ai-btn secondary"
              :disabled="isBusy"
              @click="togglePreview"
            >
              👁️ {{ showPreviewPanel ? t('design_ai_hide_preview') : t('design_ai_show_preview') }}
            </button>
            <button
              type="button"
              class="ai-btn ghost"
              :disabled="isBusy"
              :title="t('design_ai_reset_tokens_tt')"
              @click="handleResetTokens"
            >
              🔄 {{ t('design_ai_reset_tokens') }}
            </button>
          </div>

          <div v-if="tokenResetDone !== null" class="ai-banner info">
            ✓ {{ t('design_ai_reset_tokens_done', { count: tokenResetDone }) }}
          </div>

          <div v-if="showPreviewPanel" class="ai-preview-box">
            <div class="ai-preview-head">
              <input
                v-model="piiSearchTerm"
                type="text"
                class="ai-search-input"
                :placeholder="t('design_ai_pii_search_placeholder')"
              />
              <span
                v-if="piiSearchMatchCount !== null"
                class="ai-search-badge"
                :class="piiSearchMatchCount === 0 ? 'ok' : 'warn'"
              >
                {{
                  piiSearchMatchCount === 0
                    ? t('design_ai_pii_search_zero')
                    : t('design_ai_pii_search_hits', { count: piiSearchMatchCount })
                }}
              </span>
            </div>
            <pre class="ai-json-pre">{{ previewJsonText || '…' }}</pre>
          </div>

          <div v-if="lastExportResult" class="ai-banner success">
            <strong>✓ {{ t('design_ai_export_success') }}</strong>
            <ul class="ai-path-list">
              <li><code>{{ lastExportResult.jsonPath }}</code></li>
              <li v-if="lastExportResult.pngPath"><code>{{ lastExportResult.pngPath }}</code></li>
              <li v-if="lastExportResult.svgPath"><code>{{ lastExportResult.svgPath }}</code></li>
              <li v-if="lastExportResult.promptPath"><code>{{ lastExportResult.promptPath }}</code></li>
            </ul>
          </div>
        </div>

        <!-- TAB 2: IMPORT -->
        <div v-else class="ai-modal-body">
          <p class="ai-hint">{{ t('design_ai_import_hint') }}</p>

          <div class="ai-import-picker">
            <button
              type="button"
              class="ai-btn secondary"
              :disabled="isBusy"
              @click="handleSelectImportFile"
            >
              📂 {{ t('design_ai_choose_file') }}
            </button>
            <span v-if="selectedImportPath" class="ai-file-chip">{{ selectedImportPath }}</span>
          </div>

          <div v-if="importReport" class="ai-report-card">
            <div class="ai-report-head">
              <span
                class="ai-pill"
                :class="importReport.valid ? 'ok' : 'err'"
              >
                {{ importReport.valid ? `✓ ${t('design_ai_report_valid')}` : `✕ ${t('design_ai_report_invalid')}` }}
              </span>
              <span class="ai-pill neutral">
                {{
                  importReport.privacyMode === 'zero_pii'
                    ? t('design_ai_privacy_zero_title')
                    : t('design_ai_privacy_local_title')
                }}
              </span>
              <span v-if="importReport.hasBackgroundImage" class="ai-pill info">
                🖼️ {{ t('design_ai_report_bg_detected') }}
              </span>
              <span v-if="(importReport.skippedRigidSubtreeItems ?? 0) > 0" class="ai-pill info">
                🧱 {{ t('design_ai_report_rigid_protected', { count: importReport.skippedRigidSubtreeItems }) }}
              </span>
            </div>

            <div class="ai-metrics-grid">
              <div class="ai-metric">
                <span class="m-label">{{ t('design_ai_metric_shapes') }}</span>
                <strong>{{ importReport.outerShapesCount }}</strong>
              </div>
              <div class="ai-metric">
                <span class="m-label">{{ t('design_ai_metric_groups') }}</span>
                <strong>{{ importReport.appliedGroups }}</strong>
              </div>
              <div class="ai-metric">
                <span class="m-label">{{ t('design_ai_metric_nodes') }}</span>
                <strong>{{ importReport.appliedNodes }}</strong>
              </div>
              <div class="ai-metric">
                <span class="m-label">{{ t('design_ai_metric_edges') }}</span>
                <strong>{{ importReport.appliedEdges }}</strong>
              </div>
              <div class="ai-metric">
                <span class="m-label">{{ t('design_ai_metric_pinned') }}</span>
                <strong>{{ importReport.skippedPinnedCount }}</strong>
              </div>
              <div class="ai-metric" :class="importReport.overlapCount === 0 ? 'good' : 'bad'">
                <span class="m-label">{{ t('design_ai_metric_overlaps') }}</span>
                <strong>{{ importReport.overlapCount }}</strong>
              </div>
              <div class="ai-metric" :class="importReport.outOfBoundsCount === 0 ? 'good' : 'bad'">
                <span class="m-label">{{ t('design_ai_metric_oob') }}</span>
                <strong>{{ importReport.outOfBoundsCount }}</strong>
              </div>
              <div class="ai-metric">
                <span class="m-label">{{ t('design_ai_metric_crossings') }}</span>
                <strong>{{ importReport.estimatedEdgeCrossings }}</strong>
              </div>
            </div>

            <div v-if="importReport.errors.length > 0" class="ai-banner danger">
              <ul>
                <li v-for="(err, idx) in importReport.errors" :key="idx">{{ err }}</li>
              </ul>
            </div>

            <div v-if="importReport.warnings.length > 0" class="ai-banner warn">
              <ul>
                <li v-for="(w, idx) in importReport.warnings" :key="idx">{{ w }}</li>
              </ul>
            </div>

            <p v-if="importReport.valid" class="ai-undo-note">
              ↩️ {{ t('design_ai_undo_note') }}
            </p>
          </div>
        </div>

        <footer class="ai-modal-footer">
          <button type="button" class="ai-btn ghost" @click="emit('close')">
            {{ t('close') }}
          </button>
          <button
            v-if="activeTab === 'export'"
            type="button"
            class="ai-btn primary"
            :disabled="isBusy"
            @click="handleExport"
          >
            {{ isBusy ? '⏳ …' : `📤 ${t('design_ai_export_btn')}` }}
          </button>
          <button
            v-else
            type="button"
            class="ai-btn primary"
            :disabled="isBusy || !importReport?.valid || !selectedImportPath"
            @click="handleApplyImport"
          >
            {{ isBusy ? '⏳ …' : `✨ ${t('design_ai_apply_btn')}` }}
          </button>
        </footer>
      </div>
    </div>
  </Teleport>
</template>

<style scoped>
.ai-modal-backdrop {
  position: fixed;
  inset: 0;
  background: rgba(15, 23, 42, 0.55);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1200;
  padding: 20px;
}

.ai-modal-dialog {
  width: min(760px, 96vw);
  max-height: 90vh;
  background: #ffffff;
  border-radius: 12px;
  box-shadow: 0 24px 60px rgba(15, 23, 42, 0.28);
  display: flex;
  flex-direction: column;
  overflow: hidden;
  color: #0f172a;
}

.ai-modal-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 14px 18px;
  border-bottom: 1px solid #e2e8f0;
  background: #f8fafc;
}

.ai-header-title {
  display: flex;
  align-items: center;
  gap: 10px;
}

.ai-icon {
  font-size: 22px;
}

.ai-header-title h3 {
  margin: 0;
  font-size: 15px;
  font-weight: 700;
}

.ai-subtitle {
  margin: 2px 0 0;
  font-size: 12px;
  color: #475569;
}

.ai-close-btn {
  background: transparent;
  border: none;
  font-size: 16px;
  cursor: pointer;
  color: #64748b;
  padding: 4px 8px;
  border-radius: 6px;
}

.ai-close-btn:hover {
  background: #e2e8f0;
  color: #0f172a;
}

.ai-tabs {
  display: flex;
  border-bottom: 1px solid #e2e8f0;
  background: #f8fafc;
  padding: 0 18px;
  gap: 8px;
}

.ai-tab {
  border: none;
  background: transparent;
  padding: 10px 14px;
  font-size: 13px;
  font-weight: 600;
  color: #64748b;
  cursor: pointer;
  border-bottom: 2px solid transparent;
}

.ai-tab.active {
  color: #2563eb;
  border-bottom-color: #2563eb;
}

.ai-modal-body {
  padding: 16px 18px;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.ai-field-group {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.ai-group-label {
  font-size: 12px;
  font-weight: 700;
  color: #334155;
}

.ai-radio-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 10px;
}

.ai-radio-card {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  padding: 10px 12px;
  border: 1.5px solid #cbd5e1;
  border-radius: 8px;
  cursor: pointer;
  background: #ffffff;
}

.ai-radio-card.selected {
  border-color: #2563eb;
  background: #eff6ff;
}

.ai-radio-card.warn-card.selected {
  border-color: #d97706;
  background: #fffbeb;
}

.ai-radio-card strong {
  display: block;
  font-size: 12.5px;
  margin-bottom: 2px;
}

.ai-radio-card span {
  display: block;
  font-size: 11.5px;
  color: #475569;
  line-height: 1.35;
}

.ai-row-two {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
}

.ai-select {
  padding: 7px 10px;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  font-size: 12.5px;
  background: #ffffff;
}

.ai-check {
  display: flex;
  align-items: center;
  gap: 7px;
  font-size: 12.5px;
  color: #1e293b;
  cursor: pointer;
}

.ai-preview-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.ai-preview-box {
  border: 1px solid #cbd5e1;
  border-radius: 8px;
  overflow: hidden;
  background: #0f172a;
}

.ai-preview-head {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 10px;
  background: #1e293b;
  border-bottom: 1px solid #334155;
}

.ai-search-input {
  flex: 1;
  padding: 5px 9px;
  border-radius: 6px;
  border: 1px solid #475569;
  background: #0f172a;
  color: #f8fafc;
  font-size: 12px;
}

.ai-search-badge {
  font-size: 11.5px;
  font-weight: 700;
  padding: 3px 8px;
  border-radius: 999px;
}

.ai-search-badge.ok {
  background: #065f46;
  color: #d1fae5;
}

.ai-search-badge.warn {
  background: #991b1b;
  color: #fee2e2;
}

.ai-json-pre {
  margin: 0;
  padding: 10px 12px;
  max-height: 220px;
  overflow: auto;
  font-size: 11px;
  line-height: 1.4;
  color: #e2e8f0;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
}

.ai-banner {
  padding: 9px 12px;
  border-radius: 8px;
  font-size: 12px;
  line-height: 1.45;
}

.ai-banner ul {
  margin: 4px 0 0;
  padding-left: 18px;
}

.ai-banner.danger {
  background: #fef2f2;
  border: 1px solid #fca5a5;
  color: #991b1b;
}

.ai-banner.warn {
  background: #fffbeb;
  border: 1px solid #fcd34d;
  color: #92400e;
}

.ai-banner.success {
  background: #ecfdf5;
  border: 1px solid #6ee7b7;
  color: #065f46;
}

.ai-banner.info {
  background: #eff6ff;
  border: 1px solid #93c5fd;
  color: #1e40af;
}

.ai-path-list {
  margin: 4px 0 0;
  padding-left: 18px;
  word-break: break-all;
}

.ai-hint {
  margin: 0;
  font-size: 12.5px;
  color: #475569;
  line-height: 1.45;
}

.ai-import-picker {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
}

.ai-file-chip {
  font-size: 11.5px;
  color: #334155;
  background: #f1f5f9;
  border: 1px solid #cbd5e1;
  padding: 4px 8px;
  border-radius: 6px;
  word-break: break-all;
}

.ai-report-card {
  border: 1px solid #cbd5e1;
  border-radius: 10px;
  padding: 12px;
  background: #f8fafc;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.ai-report-head {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.ai-pill {
  font-size: 11.5px;
  font-weight: 700;
  padding: 3px 9px;
  border-radius: 999px;
}

.ai-pill.ok {
  background: #dcfce7;
  color: #166534;
}

.ai-pill.err {
  background: #fee2e2;
  color: #991b1b;
}

.ai-pill.info {
  background: #dbeafe;
  color: #1e40af;
}

.ai-pill.neutral {
  background: #e2e8f0;
  color: #334155;
}

.ai-metrics-grid {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 8px;
}

.ai-metric {
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  padding: 8px;
  text-align: center;
}

.ai-metric .m-label {
  display: block;
  font-size: 11px;
  color: #64748b;
  margin-bottom: 2px;
}

.ai-metric strong {
  font-size: 15px;
  color: #0f172a;
}

.ai-metric.good strong {
  color: #15803d;
}

.ai-metric.bad {
  border-color: #fca5a5;
  background: #fef2f2;
}

.ai-metric.bad strong {
  color: #b91c1c;
}

.ai-undo-note {
  margin: 0;
  font-size: 12px;
  color: #475569;
}

.ai-modal-footer {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  padding: 12px 18px;
  border-top: 1px solid #e2e8f0;
  background: #f8fafc;
}

.ai-btn {
  padding: 7px 14px;
  border-radius: 7px;
  font-size: 12.5px;
  font-weight: 600;
  cursor: pointer;
  border: 1px solid transparent;
}

.ai-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.ai-btn.primary {
  background: #2563eb;
  color: #ffffff;
}

.ai-btn.primary:hover:not(:disabled) {
  background: #1d4ed8;
}

.ai-btn.secondary {
  background: #ffffff;
  color: #0f172a;
  border-color: #cbd5e1;
}

.ai-btn.secondary:hover:not(:disabled) {
  background: #f1f5f9;
}

.ai-btn.ghost {
  background: transparent;
  color: #475569;
}

.ai-btn.ghost:hover:not(:disabled) {
  background: #e2e8f0;
}
</style>
