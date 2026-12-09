<script setup lang="ts">
import { ref, computed, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import type { SupportedLocale } from '../../locales/registry';
import {
  generateStarterMainTex,
  sanitizeStarterMasterFileName,
  type LatexStarterEngine,
} from '../../utils/latexExport';

const props = defineProps<{
  show: boolean;
  bookTargetDir: string;
  mainTexExists: boolean;
  masterTexName?: string | null;
  detectedMasterFiles?: string[];
  defaultTitle: string;
  defaultSubtitle: string;
  locale: SupportedLocale;
  enableIndexGeneration: boolean;
  isBusy: boolean;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'pick-dir'): void;
  (
    e: 'initialize',
    mainTexContent: string,
    overwriteMain: boolean,
    title: string,
    subtitle: string,
    masterFileName: string
  ): void;
}>();

const { t } = useI18n();

const engine = ref<LatexStarterEngine>('pdflatex');
const documentClass = ref<'scrbook' | 'scrartcl' | 'article'>('scrbook');
const paperSize = ref<'a4paper' | 'a5paper' | 'letterpaper'>('a4paper');
const fontSize = ref<'10pt' | '11pt' | '12pt'>('11pt');
const marginMm = ref<number>(22);
const masterFileName = ref<string>('main.tex');
const title = ref<string>(props.defaultTitle);
const subtitle = ref<string>(props.defaultSubtitle);
const overwriteMain = ref<boolean>(false);
const copyOk = ref<boolean>(false);

watch(
  () => props.show,
  shown => {
    if (shown) {
      title.value = props.defaultTitle;
      subtitle.value = props.defaultSubtitle;
      masterFileName.value = 'main.tex';
      overwriteMain.value = false;
      copyOk.value = false;
    }
  }
);

const existingMasterFiles = computed<string[]>(() => {
  if (props.detectedMasterFiles && props.detectedMasterFiles.length > 0) {
    return props.detectedMasterFiles;
  }
  if (props.masterTexName) return [props.masterTexName];
  return props.mainTexExists ? ['main.tex'] : [];
});

const hasAnyExistingMaster = computed(() => existingMasterFiles.value.length > 0);

const isMasterFileNameValid = computed(() => {
  const raw = masterFileName.value.trim();
  if (!raw) return true; // leer fällt sauber auf main.tex zurück
  if (raw.includes('/') || raw.includes('\\') || raw.includes(':') || raw.includes('..') || raw.startsWith('.')) {
    return false;
  }
  const stem = raw.replace(/\.tex$/i, '').trim();
  return stem.length > 0;
});

const effectiveMasterFileName = computed(() =>
  isMasterFileNameValid.value ? sanitizeStarterMasterFileName(masterFileName.value) : 'main.tex'
);

const targetOverwritesDetectedMaster = computed(() => {
  const targetLower = effectiveMasterFileName.value.toLowerCase();
  return existingMasterFiles.value.some(f => f.toLowerCase() === targetLower);
});

const generatedMainTex = computed(() =>
  generateStarterMainTex({
    engine: engine.value,
    documentClass: documentClass.value,
    paperSize: paperSize.value,
    fontSize: fontSize.value,
    marginMm: Math.max(10, Math.min(50, Number(marginMm.value) || 22)),
    title: title.value,
    subtitle: subtitle.value,
    locale: props.locale,
    enableIndexGeneration: props.enableIndexGeneration,
    masterFileName: effectiveMasterFileName.value,
  })
);

const canInitialize = computed(() => {
  if (props.isBusy) return false;
  if (!isMasterFileNameValid.value) return false;
  if (hasAnyExistingMaster.value && !overwriteMain.value) return false;
  return true;
});

async function copyStarterCode() {
  try {
    await navigator.clipboard.writeText(generatedMainTex.value);
    copyOk.value = true;
    setTimeout(() => (copyOk.value = false), 1800);
  } catch {
    // ignore clipboard errors
  }
}

function handleInitClick() {
  if (!isMasterFileNameValid.value) return;
  emit(
    'initialize',
    generatedMainTex.value,
    overwriteMain.value,
    title.value,
    subtitle.value,
    effectiveMasterFileName.value
  );
}
</script>

<template>
  <Teleport to="body">
    <div v-if="show" class="modal-overlay starter-overlay" @click.self="emit('close')">
    <div class="modal-content starter-modal-window">
      <div class="starter-header">
        <div class="starter-title-wrap">
          <h3 class="starter-title">📘 {{ t('export_latex_starter_modal_title') }}</h3>
          <span class="starter-subtitle">{{ t('export_latex_starter_modal_hint') }}</span>
        </div>
        <button type="button" class="btn-modal-close" @click="emit('close')">✕</button>
      </div>

      <div class="starter-body">
        <!-- Linke Spalte: Buchsatz-Parameter -->
        <div class="starter-left">
          <div class="starter-section">
            <label class="mini-lbl">{{ t('export_latex_target_dir_lbl') }}</label>
            <div class="dir-row">
              <input
                type="text"
                :value="bookTargetDir"
                readonly
                class="starter-input readonly"
                :placeholder="t('export_latex_target_dir_ph')"
              />
              <button type="button" class="btn-pick" @click="emit('pick-dir')">
                📂 {{ t('export_latex_pick_dir_btn') }}
              </button>
            </div>
          </div>

          <div class="starter-section">
            <div class="field-col">
              <label class="mini-lbl">{{ t('export_latex_starter_filename_lbl') }}</label>
              <input
                type="text"
                v-model="masterFileName"
                class="starter-input"
                :class="{ invalid: !isMasterFileNameValid }"
                :placeholder="t('export_latex_starter_filename_ph')"
              />
              <span v-if="!isMasterFileNameValid" class="starter-field-err">
                {{ t('export_latex_starter_filename_invalid') }}
              </span>
            </div>
            <div class="field-col">
              <label class="mini-lbl">{{ t('export_latex_starter_title_lbl') }}</label>
              <input type="text" v-model="title" class="starter-input" :placeholder="t('export_latex_doc_title_ph')" />
            </div>
            <div class="field-col">
              <label class="mini-lbl">{{ t('export_latex_starter_subtitle_lbl') }}</label>
              <input type="text" v-model="subtitle" class="starter-input" :placeholder="t('export_latex_doc_subtitle_ph')" />
            </div>
          </div>

          <div class="starter-section">
            <div class="grid-2">
              <div class="field-col">
                <label class="mini-lbl">{{ t('export_latex_starter_engine_lbl') }}</label>
                <select v-model="engine" class="starter-select">
                  <option value="pdflatex">pdfLaTeX (Standard)</option>
                  <option value="lualatex">LuaLaTeX (fontspec)</option>
                </select>
              </div>
              <div class="field-col">
                <label class="mini-lbl">{{ t('export_latex_class_lbl') }}</label>
                <select v-model="documentClass" class="starter-select">
                  <option value="scrbook">scrbook (KOMA Buch)</option>
                  <option value="scrartcl">scrartcl (KOMA Artikel)</option>
                  <option value="article">article (Standard)</option>
                </select>
              </div>
            </div>

            <div class="grid-3">
              <div class="field-col">
                <label class="mini-lbl">{{ t('export_latex_format_lbl') }}</label>
                <select v-model="paperSize" class="starter-select">
                  <option value="a4paper">A4</option>
                  <option value="a5paper">A5</option>
                  <option value="letterpaper">US-Letter</option>
                </select>
              </div>
              <div class="field-col">
                <label class="mini-lbl">{{ t('export_latex_font_lbl') }}</label>
                <select v-model="fontSize" class="starter-select">
                  <option value="10pt">10 pt</option>
                  <option value="11pt">11 pt</option>
                  <option value="12pt">12 pt</option>
                </select>
              </div>
              <div class="field-col">
                <label class="mini-lbl">{{ t('export_latex_margin_lbl') }}</label>
                <input type="number" v-model.number="marginMm" min="10" max="50" class="starter-input" />
              </div>
            </div>
          </div>

          <div v-if="hasAnyExistingMaster" class="starter-warn-box">
            <p class="warn-txt">
              🛡️ {{ t('export_latex_starter_exists_warn', { files: existingMasterFiles.join(', ') }) }}
            </p>
            <label class="warn-check-lbl">
              <input type="checkbox" v-model="overwriteMain" />
              <span>
                {{
                  targetOverwritesDetectedMaster
                    ? t('export_latex_starter_overwrite_chk', { file: effectiveMasterFileName })
                    : t('export_latex_starter_create_extra_chk', {
                        file: effectiveMasterFileName,
                        existing: existingMasterFiles.join(', '),
                      })
                }}
              </span>
            </label>
          </div>
        </div>

        <!-- Rechte Spalte: Live-Vorschau Master-Datei -->
        <div class="starter-right">
          <div class="preview-bar">
            <span class="preview-fname">📄 {{ effectiveMasterFileName }}</span>
            <button type="button" class="btn-copy" @click="copyStarterCode">
              {{ copyOk ? '✓ ' + t('export_latex_copied') : '📋 ' + t('export_latex_copy_code') }}
            </button>
          </div>
          <div class="preview-code-wrap">
            <pre class="starter-code-pre"><code>{{ generatedMainTex }}</code></pre>
          </div>
        </div>
      </div>

      <div class="starter-footer">
        <button type="button" class="btn-cancel" @click="emit('close')">
          {{ t('export_latex_floating_close') }}
        </button>
        <button
          type="button"
          class="btn-primary"
          :disabled="!canInitialize"
          @click="handleInitClick"
        >
          {{ isBusy ? '⏳ ...' : '📘 ' + t('export_latex_starter_create_btn') }}
        </button>
      </div>
    </div>
  </div>
  </Teleport>
</template>

<style scoped>
.starter-overlay {
  position: fixed;
  inset: 0;
  background: rgba(15, 23, 42, 0.65);
  backdrop-filter: blur(4px);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 2100;
}

.starter-modal-window {
  width: 1020px;
  max-width: 94vw;
  max-height: 88vh;
  background: #ffffff;
  border-radius: 12px;
  box-shadow: 0 20px 45px rgba(15, 23, 42, 0.3);
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.starter-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 14px 18px;
  background: #f8fafc;
  border-bottom: 1px solid #e2e8f0;
}

.starter-title-wrap {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.starter-title {
  margin: 0;
  font-size: 1rem;
  font-weight: 700;
  color: #0f172a;
}

.starter-subtitle {
  font-size: 0.76rem;
  color: #64748b;
}

.btn-modal-close {
  background: none;
  border: none;
  font-size: 1.15rem;
  color: #64748b;
  cursor: pointer;
  padding: 4px 8px;
  border-radius: 6px;
}

.btn-modal-close:hover {
  background: #e2e8f0;
  color: #0f172a;
}

.starter-body {
  display: grid;
  grid-template-columns: 410px 1fr;
  flex: 1;
  min-height: 0;
  overflow: hidden;
}

.starter-left {
  padding: 16px;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 12px;
  border-right: 1px solid #e2e8f0;
}

.starter-section {
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  padding: 10px 12px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.dir-row {
  display: flex;
  gap: 6px;
}

.field-col {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.grid-2 {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
}

.grid-3 {
  display: grid;
  grid-template-columns: 1fr 1fr 80px;
  gap: 8px;
}

.mini-lbl {
  font-size: 0.72rem;
  font-weight: 600;
  color: #475569;
}

.starter-input,
.starter-select {
  width: 100%;
  padding: 6px 8px;
  border: 1px solid #cbd5e1;
  border-radius: 5px;
  font-size: 0.8rem;
  background: #ffffff;
  color: #0f172a;
  box-sizing: border-box;
}

.starter-input.readonly {
  background: #f1f5f9;
  color: #475569;
}

.starter-input.invalid {
  border-color: #dc2626;
  background: #fef2f2;
}

.starter-field-err {
  font-size: 0.7rem;
  color: #b91c1c;
}

.btn-pick,
.btn-copy,
.btn-cancel {
  padding: 6px 10px;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  background: #ffffff;
  color: #334155;
  font-size: 0.78rem;
  font-weight: 600;
  cursor: pointer;
  white-space: nowrap;
}

.btn-pick:hover,
.btn-copy:hover,
.btn-cancel:hover {
  background: #f1f5f9;
}

.starter-warn-box {
  background: #fffbeb;
  border: 1px solid #fcd34d;
  border-radius: 8px;
  padding: 10px 12px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.warn-txt {
  margin: 0;
  font-size: 0.76rem;
  color: #92400e;
  line-height: 1.4;
}

.warn-check-lbl {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 0.76rem;
  font-weight: 600;
  color: #78350f;
  cursor: pointer;
}

.starter-right {
  display: flex;
  flex-direction: column;
  min-height: 0;
  background: #0f172a;
}

.preview-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 14px;
  background: #1e293b;
  border-bottom: 1px solid #334155;
}

.preview-fname {
  font-size: 0.78rem;
  font-weight: 700;
  color: #e2e8f0;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
}

.preview-code-wrap {
  flex: 1;
  overflow: auto;
  padding: 14px;
}

.starter-code-pre {
  margin: 0;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 0.76rem;
  line-height: 1.5;
  color: #e2e8f0;
  white-space: pre-wrap;
  word-break: break-word;
}

.starter-footer {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 10px;
  padding: 12px 18px;
  background: #f8fafc;
  border-top: 1px solid #e2e8f0;
}

.btn-primary {
  padding: 8px 16px;
  border: 1px solid #1d4ed8;
  border-radius: 6px;
  background: #2563eb;
  color: #ffffff;
  font-size: 0.82rem;
  font-weight: 600;
  cursor: pointer;
}

.btn-primary:hover:not(:disabled) {
  background: #1d4ed8;
}

.btn-primary:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}
</style>
