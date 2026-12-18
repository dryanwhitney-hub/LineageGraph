<script setup lang="ts">
import { ref, computed, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { useDateFormat } from '../../composables/useDateFormat';
import { FALLBACK_LOCALE, formatDateByLocale, resolveLocale } from '../../locales/registry';
import {
  compileStandardOptionsToMasks,
  generateSampleLatexPreview,
  LATEX_VARIABLE_DEFINITIONS,
  type LatexEditorMode,
  type LatexTemplateConfig,
  type LatexTemplateEntry,
} from '../../utils/latexExport';

const props = defineProps<{
  show: boolean;
  template: LatexTemplateConfig;
  selectedTemplateId: string;
  savedTemplates: LatexTemplateEntry[];
  builtinTemplates: LatexTemplateConfig[];
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'select-template', id: string): void;
  (e: 'save-template', asNew: boolean, name: string): void;
  (e: 'delete-template'): void;
}>();

const { t, locale } = useI18n();
const { dateFormat } = useDateFormat();

type AlternateNameMode = 'off' | 'compact' | 'explicit';

const alternateNameMode = computed<AlternateNameMode>({
  get() {
    if (!props.template.standardOptions.showAlternateNames) return 'off';
    return props.template.standardOptions.explicitNameMode ? 'explicit' : 'compact';
  },
  set(mode: AlternateNameMode) {
    if (mode === 'off') {
      props.template.standardOptions.showAlternateNames = false;
      props.template.standardOptions.explicitNameMode = false;
    } else if (mode === 'compact') {
      props.template.standardOptions.showAlternateNames = true;
      props.template.standardOptions.explicitNameMode = false;
    } else {
      props.template.standardOptions.showAlternateNames = true;
      props.template.standardOptions.explicitNameMode = true;
    }
  },
});

const alternateNameModeHintKey = computed(() => {
  if (alternateNameMode.value === 'explicit') return 'export_latex_std_alt_names_hint_explicit';
  if (alternateNameMode.value === 'compact') return 'export_latex_std_alt_names_hint_compact';
  return 'export_latex_std_alt_names_hint_off';
});

const latexTemplateSaveName = ref<string>(props.template.name || '');
const modalPreviewMode = ref<'visual' | 'source'>('visual');
const showExpertOverwriteWarn = ref(false);
const activeFloatingBox = ref<
  'entry-vars' | 'entry-conds' | 'spouse-vars' | 'spouse-conds' | null
>(null);

const latexCodeMaskRef = ref<HTMLInputElement | null>(null);
const latexNameMaskRef = ref<HTMLInputElement | null>(null);
const latexEntryMaskRef = ref<HTMLTextAreaElement | null>(null);
const latexSpouseMaskRef = ref<HTMLTextAreaElement | null>(null);
const activeEntrySlot = ref<'code' | 'name' | 'entry'>('entry');

watch(
  [() => props.selectedTemplateId, () => props.show],
  ([_id, isShown]) => {
    if (isShown) {
      latexTemplateSaveName.value = props.template.name || '';
      showExpertOverwriteWarn.value = false;
      activeFloatingBox.value = null;
    }
  },
  { immediate: true }
);

function syncStandardMasksToTemplate() {
  props.template.standardOptions.showParentHint =
    props.template.standardOptions.parentHintMode !== 'none';
  const compiled = compileStandardOptionsToMasks(
    props.template.standardOptions,
    props.template.showGenerationBadge
  );
  props.template.codeMask = compiled.codeMask;
  props.template.nameMask = compiled.nameMask;
  props.template.entryMask = compiled.entryMask;
  props.template.spouseMask = compiled.spouseMask;
}

function hasManualMaskDivergence(): boolean {
  const compiled = compileStandardOptionsToMasks(
    props.template.standardOptions,
    props.template.showGenerationBadge
  );
  return (
    props.template.codeMask !== compiled.codeMask ||
    props.template.nameMask !== compiled.nameMask ||
    props.template.entryMask !== compiled.entryMask ||
    props.template.spouseMask !== compiled.spouseMask
  );
}

function switchEditorMode(mode: LatexEditorMode) {
  if (props.template.editorMode === mode) return;
  if (mode === 'standard') {
    if (hasManualMaskDivergence()) {
      showExpertOverwriteWarn.value = true;
      return;
    }
    props.template.editorMode = 'standard';
    syncStandardMasksToTemplate();
  } else {
    showExpertOverwriteWarn.value = false;
    props.template.editorMode = 'expert';
  }
}

function confirmSwitchToStandard() {
  showExpertOverwriteWarn.value = false;
  props.template.editorMode = 'standard';
  syncStandardMasksToTemplate();
}

watch(
  [() => props.template.standardOptions, () => props.template.showGenerationBadge],
  () => {
    if (props.template.editorMode === 'standard') {
      syncStandardMasksToTemplate();
    }
  },
  { deep: true }
);

const previewSheetStyle = computed(() => ({
  '--sheet-margin-mm': '22px',
  '--sheet-font-pt': '11pt',
  '--entry-indent-em': `${props.template.indentStepEm ?? 1.15}em`,
  '--entry-spacing-em': `${props.template.entrySpacingEm ?? 0.45}em`,
}));

function formatLayoutDate(isoStr: string): string {
  if (!isoStr) return '';
  try {
    const d = new Date(isoStr);
    return formatDateByLocale(d, locale.value, {
      year: 'numeric',
      month: '2-digit',
      day: '2-digit',
      hour: '2-digit',
      minute: '2-digit',
    });
  } catch {
    return isoStr;
  }
}

function toggleFloatingBox(boxId: 'entry-vars' | 'entry-conds' | 'spouse-vars' | 'spouse-conds') {
  activeFloatingBox.value = activeFloatingBox.value === boxId ? null : boxId;
}

function closeFloatingBox() {
  activeFloatingBox.value = null;
}

const sampleLatexPreview = computed(() => {
  try {
    return generateSampleLatexPreview(
      props.template,
      resolveLocale(locale.value) ?? FALLBACK_LOCALE,
      dateFormat.value
    );
  } catch (err) {
    console.warn('Could not render sample LaTeX preview:', err);
    return { texContent: '', previewHtml: '' };
  }
});

const entryVariablesByCategory = computed(() => {
  const identity = LATEX_VARIABLE_DEFINITIONS.filter(v => v.category === 'identity');
  const vital = LATEX_VARIABLE_DEFINITIONS.filter(v => v.category === 'vital');
  const family = LATEX_VARIABLE_DEFINITIONS.filter(v => v.category === 'family');
  const extra = LATEX_VARIABLE_DEFINITIONS.filter(v => v.category === 'extra');
  return { identity, vital, family, extra };
});

const spouseVariablesCategorized = [
  {
    category: 'marriage',
    titleKey: 'export_latex_sec_marriage',
    vars: [
      { token: '{verbindung_symbol}', descDe: 'Verbindungssymbol (⚭ bei Ehe / ⚯ nicht-ehelich)', descEn: 'Partnership symbol (⚭ married / ⚯ unmarried)' },
      { token: '{hochzeit}', descDe: 'Heiratsangabe komplett (⚭ Datum & Ort)', descEn: 'Complete marriage record (⚭ date & place)' },
      { token: '{hochzeitsdatum}', descDe: 'Exaktes Heiratsdatum', descEn: 'Exact marriage date' },
      { token: '{hochzeitsort}', descDe: 'Heiratsort', descEn: 'Marriage place' },
      { token: '{ehe_nummer}', descDe: 'Ehenummer (1., 2., ... bei Mehrfachehe)', descEn: 'Marriage number (1., 2., ...)' },
    ],
  },
  {
    category: 'partner',
    titleKey: 'export_latex_sec_partner',
    vars: [
      { token: '{partner_name}', descDe: 'Vollständiger Name des Partners', descEn: 'Full name of spouse' },
      { token: '{partner_name_formatiert}', descDe: 'Formatierter Partnername inkl. Ruf-/Hof-/Ehenamen & Vor-Ehe', descEn: 'Formatted spouse name incl. call/farm/married names & prior marriage' },
      { token: '{partner_namenszusatz}', descDe: 'Geklammerter Namenszusatz des Partners (z. B. verw./gesch./Ehename)', descEn: 'Parenthesized spouse name annotation (e.g. wid./div./married name)' },
      { token: '{partner_lebensdaten}', descDe: 'Lebensdaten des Partners (*, †)', descEn: 'Vital dates of spouse (*, †)' },
      { token: '{partner_beruf}', descDe: 'Beruf des Partners', descEn: 'Occupation of spouse' },
      { token: '{partner_nichtehelich}', descDe: 'Flag: Nicht-eheliche Verbindung (1 oder leer)', descEn: 'Flag: Unmarried partnership (1 or empty)' },
      { token: '{partner_verweis}', descDe: 'Querverweis auf Hauptstamm (falls vorhanden)', descEn: 'Cross-reference to main lineage (if present)' },
    ],
  },
  {
    category: 'divorce',
    titleKey: 'export_latex_sec_divorce',
    vars: [
      { token: '{scheidung}', descDe: 'Eheliche Scheidung (⚮ Datum)', descEn: 'Marital divorce notice (⚮ date)' },
      { token: '{scheidungsdatum}', descDe: 'Scheidungsdatum (nur Ehe)', descEn: 'Divorce date (marriage only)' },
      { token: '{scheidungsort}', descDe: 'Scheidungsort', descEn: 'Divorce place' },
      { token: '{trennung}', descDe: 'Trennung bei nicht-ehelicher Verbindung (getr. …)', descEn: 'Separation notice for unmarried partnership (sep. …)' },
      { token: '{trennungsdatum}', descDe: 'Trennungsdatum (bei nicht-ehelicher Verbindung)', descEn: 'Separation date (unmarried partnership only)' },
    ],
  },
];

const entryConditionsCategorized = [
  {
    titleKey: 'export_latex_sec_cond_status',
    conds: [
      { label: "{if sohn_tochter == 'Sohn'}", code: "{if sohn_tochter == 'Sohn'} (Sohn){elseif sohn_tochter == 'Tochter'} (Tochter){endif}", descDe: 'Unterscheidung Sohn / Tochter mit elseif', descEn: 'Distinction Son / Daughter with elseif' },
      { label: '{if generation_badge}', code: '{if generation_badge}\\textsf{\\footnotesize {generation_badge}} {endif}', descDe: 'Generations-Badge nur ausgeben, wenn Option aktiv', descEn: 'Render generation badge only when enabled' },
      { label: '{if stamm_verweis}', code: '{if stamm_verweis}\\newline\\emph{\\footnotesize{stamm_verweis}}{endif}', descDe: 'Automatischer Stamm-Fortführungsverweis', descEn: 'Automatic branch continuation reference' },
      { label: '{if implex}', code: '{if implex} \\emph{\\footnotesize{implex}}{endif}', descDe: 'Ahnenschwund / Implex-Verweis mit Seitenzahl', descEn: 'Pedigree collapse / implex reference with page number' },
      { label: '{if eltern_hinweis}', code: '{if eltern_hinweis}({eltern_hinweis}){if lebensdaten}, {endif}{endif}', descDe: 'Eltern-Hinweis bei Mehrfachehe oder unverheirateten Eltern', descEn: 'Parent hint for multiple marriages or unmarried parents' },
      { label: '{if eltern_unverheiratet}', code: '{if eltern_unverheiratet} (unverheiratet){endif}', descDe: 'Hinweis nur wenn Eltern unverheiratet waren', descEn: 'Notice only if parents were unmarried' },
    ],
  },
  {
    titleKey: 'export_latex_sec_cond_details',
    conds: [
      { label: '{, ?beruf}', code: '{, ?beruf}', descDe: 'Kurzschreibweise: Komma + Beruf nur wenn vorhanden', descEn: 'Shorthand: comma + occupation only if present' },
      { label: '{ (wh. ?wohnort)}', code: '{ (wh. ?wohnort)}', descDe: 'Kurzschreibweise: Wohnort in Klammern nur wenn vorhanden', descEn: 'Shorthand: residence in parentheses only if present' },
      { label: '{ [?religion]}', code: '{ [?religion]}', descDe: 'Kurzschreibweise: Konfession nur wenn vorhanden', descEn: 'Shorthand: religion only if present' },
      { label: '{if kinder_anzahl > 0}', code: '{if kinder_anzahl > 0} ({kinder_anzahl} Kinder){endif}', descDe: 'Kinderanzahl nur bei Nachkommen ausgeben', descEn: 'Show children count only if > 0' },
      { label: '{if notizen}', code: '{if notizen}\\newline\\footnotesize{Anm.: {notizen}}{endif}', descDe: 'Notizen als abgesetzte Anmerkung ausgeben', descEn: 'Output notes as separate annotation' },
    ],
  },
  {
    titleKey: 'export_latex_sec_cond_generic',
    conds: [
      { label: '{if ...} ... {endif}', code: '{if beruf} ({beruf}){endif}', descDe: 'Einfache Wenn-Bedingung', descEn: 'Simple if-condition' },
      { label: '{if ...} {elseif ...} {else} {endif}', code: '{if beruf}{beruf}{elseif wohnort}wh. {wohnort}{else}—{endif}', descDe: 'Verschachtelbare Wenn-Dann-Sonst-Kette', descEn: 'Nestable if-elseif-else chain' },
    ],
  },
];

const spouseConditionsCategorized = [
  {
    titleKey: 'export_latex_sec_marriage',
    conds: [
      { label: '{, ?hochzeit}', code: '{, ?hochzeit}', descDe: 'Kurzschreibweise: Hochzeit nur wenn vorhanden', descEn: 'Shorthand: marriage only if present' },
      { label: '{if hochzeitsort}', code: '{if hochzeitsort} in {hochzeitsort}{endif}', descDe: 'Heiratsort nur ausgeben, wenn vorhanden', descEn: 'Show marriage place only if present' },
    ],
  },
  {
    titleKey: 'export_latex_sec_partner',
    conds: [
      { label: '{ ?partner_lebensdaten}', code: '{ ?partner_lebensdaten}', descDe: 'Lebensdaten des Partners nur wenn vorhanden', descEn: 'Vital dates of spouse if present' },
      { label: '{, ?partner_beruf}', code: '{, ?partner_beruf}', descDe: 'Beruf des Partners nur wenn vorhanden', descEn: 'Occupation of spouse if present' },
      { label: '{if partner_nichtehelich}', code: '{if partner_nichtehelich} (nichtehelich){endif}', descDe: 'Hinweis nur bei nicht-ehelicher Verbindung', descEn: 'Render only for unmarried partnerships' },
      { label: '{ ?partner_verweis}', code: '{ ?partner_verweis}', descDe: 'Stamm-Querverweis auf Partner', descEn: 'Lineage cross-reference for spouse' },
    ],
  },
  {
    titleKey: 'export_latex_sec_divorce',
    conds: [
      { label: '{, ?scheidung}', code: '{, ?scheidung}', descDe: 'Eheliche Scheidungsangabe nur wenn vorhanden', descEn: 'Marital divorce details if present' },
      { label: '{, ?trennung}', code: '{, ?trennung}', descDe: 'Trennungsangabe bei nicht-ehelicher Verbindung nur wenn vorhanden', descEn: 'Separation details for unmarried partnership if present' },
    ],
  },
];

function getActiveEntryTarget(): {
  el: HTMLInputElement | HTMLTextAreaElement | null;
  getValue: () => string;
  setValue: (v: string) => void;
} {
  if (activeEntrySlot.value === 'code') {
    return {
      el: latexCodeMaskRef.value,
      getValue: () => props.template.codeMask,
      setValue: (v: string) => {
        props.template.codeMask = v;
      },
    };
  }
  if (activeEntrySlot.value === 'name') {
    return {
      el: latexNameMaskRef.value,
      getValue: () => props.template.nameMask,
      setValue: (v: string) => {
        props.template.nameMask = v;
      },
    };
  }
  return {
    el: latexEntryMaskRef.value,
    getValue: () => props.template.entryMask,
    setValue: (v: string) => {
      props.template.entryMask = v;
    },
  };
}

function insertTokenIntoEntryMask(token: string) {
  const { el, getValue, setValue } = getActiveEntryTarget();
  const current = getValue();
  if (!el) {
    setValue(current + token);
    return;
  }
  const start = el.selectionStart ?? current.length;
  const end = el.selectionEnd ?? start;
  setValue(current.slice(0, start) + token + current.slice(end));
  setTimeout(() => {
    el.focus();
    el.setSelectionRange(start + token.length, start + token.length);
  }, 0);
}

function wrapEntryMaskSelection(prefix: string, suffix: string, fallbackInner = 'Text') {
  const { el, getValue, setValue } = getActiveEntryTarget();
  const current = getValue();
  if (!el) {
    setValue(`${current}${prefix}${fallbackInner}${suffix}`);
    return;
  }
  const start = el.selectionStart ?? current.length;
  const end = el.selectionEnd ?? start;
  const selected = current.slice(start, end) || fallbackInner;
  const replacement = `${prefix}${selected}${suffix}`;
  setValue(current.slice(0, start) + replacement + current.slice(end));
  setTimeout(() => {
    el.focus();
    el.setSelectionRange(start + prefix.length, start + prefix.length + selected.length);
  }, 0);
}

function insertTokenIntoSpouseMask(token: string) {
  const el = latexSpouseMaskRef.value;
  if (!el) {
    props.template.spouseMask += token;
    return;
  }
  const start = el.selectionStart ?? props.template.spouseMask.length;
  const end = el.selectionEnd ?? start;
  const current = props.template.spouseMask;
  props.template.spouseMask = current.slice(0, start) + token + current.slice(end);
  setTimeout(() => {
    el.focus();
    el.setSelectionRange(start + token.length, start + token.length);
  }, 0);
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="show"
      class="modal-overlay latex-config-overlay"
      @click.self="emit('close')"
    >
    <div class="modal-content latex-config-modal-window">
      <!-- Fenster-Kopfzeile -->
      <div class="latex-config-modal-header">
        <div class="modal-title-wrap">
          <h3 class="modal-title">🎨 {{ t('export_latex_template_title') }}</h3>
          <span class="modal-subtitle">{{ t('export_latex_config_window_hint') }}</span>
        </div>
        <button
          type="button"
          class="btn-modal-close"
          @click="emit('close')"
          :title="t('export_latex_floating_close')"
        >
          ✕
        </button>
      </div>

      <!-- Fenster-Inhalt (Konfiguration links, Live-Preview rechts) -->
      <div class="latex-config-modal-body">
        <div class="config-modal-left-col">
          <!-- Bereich 1: Vorlagen-Management -->
          <div class="config-modal-section">
            <h4 class="config-sec-title">💾 {{ t('export_latex_template_select') }}</h4>
            <div class="template-mgmt-row">
              <div class="mgmt-select-col">
                <select
                  class="export-dropdown"
                  :value="selectedTemplateId"
                  @change="emit('select-template', ($event.target as HTMLSelectElement).value)"
                >
                  <optgroup :label="t('export_latex_standard_templates')">
                    <option v-for="bt in builtinTemplates" :key="bt.id" :value="bt.id">
                      📌 {{ bt.name }}
                    </option>
                  </optgroup>
                  <optgroup v-if="savedTemplates.length > 0" :label="t('export_latex_saved_templates')">
                    <option v-for="st in savedTemplates" :key="st.id" :value="st.id">
                      💾 {{ st.name }} ({{ formatLayoutDate(st.created_at) }})
                    </option>
                  </optgroup>
                </select>
              </div>

              <div class="mgmt-input-col">
                <input
                  type="text"
                  v-model="latexTemplateSaveName"
                  :placeholder="t('export_latex_template_name_placeholder')"
                  class="export-input"
                />
              </div>

              <div class="mgmt-btns-col">
                <button
                  type="button"
                  class="btn-tpl-action primary"
                  @click="emit('save-template', false, latexTemplateSaveName)"
                >
                  💾 {{ t('export_latex_template_save_btn') }}
                </button>
                <button
                  type="button"
                  class="btn-tpl-action"
                  @click="emit('save-template', true, latexTemplateSaveName)"
                >
                  ➕ {{ t('export_latex_new_btn') }}
                </button>
                <button
                  v-if="!builtinTemplates.some(b => b.id === selectedTemplateId)"
                  type="button"
                  class="btn-tpl-action danger"
                  @click="emit('delete-template')"
                >
                  🗑️
                </button>
              </div>
            </div>
          </div>

          <!-- Bereich 2: Genealogie-Satzmaße & Buch-Elemente -->
          <div class="config-modal-section">
            <h4 class="config-sec-title">📐 {{ t('export_latex_genealogy_spacing_title') }}</h4>
            <div class="doc-layout-grid-modal">
              <div class="layout-params-row two-cols">
                <div class="param-col">
                  <label class="mini-lbl">{{ t('export_latex_indent_step_lbl') }}</label>
                  <input
                    type="number"
                    step="0.05"
                    v-model.number="template.indentStepEm"
                    min="0.2"
                    max="5"
                    class="export-input compact"
                  />
                </div>
                <div class="param-col">
                  <label class="mini-lbl">{{ t('export_latex_spacing_lbl') }}</label>
                  <input
                    type="number"
                    step="0.05"
                    v-model.number="template.entrySpacingEm"
                    min="0"
                    max="3"
                    class="export-input compact"
                  />
                </div>
              </div>

              <div class="book-options-checks">
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.showGenerationBadge" />
                  <span>{{ t('export_latex_opt_gen_badge') }}</span>
                </label>
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.enableIndexGeneration" />
                  <span>{{ t('export_latex_opt_index_gen') }}</span>
                </label>
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.enableBranchOverviewTable" />
                  <span>{{ t('export_latex_opt_branch_table') }}</span>
                </label>
                <div class="param-col mt-xs">
                  <label class="mini-lbl">{{ t('export_latex_branch_heading_style_lbl') }}</label>
                  <select v-model="template.branchHeadingStyle" class="export-dropdown compact">
                    <option value="name_with_progenitor">{{ t('export_latex_branch_heading_with_progenitor') }}</option>
                    <option value="name_only">{{ t('export_latex_branch_heading_only') }}</option>
                  </select>
                </div>
                <div class="param-col mt-xs">
                  <label class="mini-lbl">{{ t('export_latex_intro_break_style_lbl') }}</label>
                  <select v-model="template.introBreakStyle" class="export-dropdown compact">
                    <option value="page_break">{{ t('export_latex_intro_break_page') }}</option>
                    <option value="flow">{{ t('export_latex_intro_break_flow') }}</option>
                  </select>
                </div>
              </div>
            </div>
          </div>

          <!-- Modus-Umschalter: Standard vs. Experten-AST -->
          <div class="editor-mode-bar">
            <button
              type="button"
              class="editor-mode-btn"
              :class="{ active: template.editorMode === 'standard' }"
              @click="switchEditorMode('standard')"
            >
              ✨ {{ t('export_latex_mode_standard') }}
            </button>
            <button
              type="button"
              class="editor-mode-btn"
              :class="{ active: template.editorMode === 'expert' }"
              @click="switchEditorMode('expert')"
            >
              🛠️ {{ t('export_latex_mode_expert') }}
            </button>
          </div>

          <!-- Hinweis beim Rückwechsel Expert -> Standard -->
          <div v-if="showExpertOverwriteWarn" class="expert-warn-box">
            <p class="expert-warn-text">{{ t('export_latex_expert_overwrite_warn') }}</p>
            <div class="expert-warn-actions">
              <button type="button" class="btn-tpl-action primary" @click="confirmSwitchToStandard">
                {{ t('export_latex_expert_overwrite_confirm') }}
              </button>
              <button type="button" class="btn-tpl-action" @click="showExpertOverwriteWarn = false">
                {{ t('export_latex_expert_overwrite_cancel') }}
              </button>
            </div>
          </div>

          <!-- STANDARD-MODUS: Feld-Toggles & Darstellung -->
          <template v-if="template.editorMode === 'standard'">
            <div class="config-modal-section">
              <h4 class="config-sec-title">🏷️ {{ t('export_latex_std_identity_title') }}</h4>
              <div class="layout-params-row two-cols">
                <div class="param-col">
                  <label class="mini-lbl">{{ t('export_latex_std_code_style_lbl') }}</label>
                  <select v-model="template.standardOptions.codeStyle" class="export-dropdown compact">
                    <option value="brackets">{{ t('export_latex_std_code_brackets') }}</option>
                    <option value="dot">{{ t('export_latex_std_code_dot') }}</option>
                    <option value="none">{{ t('export_latex_std_code_none') }}</option>
                  </select>
                </div>
                <div class="param-col">
                  <label class="mini-lbl">{{ t('export_latex_std_name_style_lbl') }}</label>
                  <select v-model="template.standardOptions.nameStyle" class="export-dropdown compact">
                    <option value="surname_first">{{ t('export_latex_std_name_surname_first') }}</option>
                    <option value="given_first">{{ t('export_latex_std_name_given_first') }}</option>
                    <option value="surname_smallcaps">{{ t('export_latex_std_name_smallcaps') }}</option>
                  </select>
                </div>
              </div>
              <div class="param-col mt-xs">
                <label class="mini-lbl">{{ t('export_latex_std_alt_names_mode_lbl') }}</label>
                <select v-model="alternateNameMode" class="export-dropdown compact">
                  <option value="off">{{ t('export_latex_std_alt_names_off') }}</option>
                  <option value="compact">{{ t('export_latex_std_alt_names_compact') }}</option>
                  <option value="explicit">{{ t('export_latex_std_alt_names_explicit') }}</option>
                </select>
                <span class="alt-name-mode-hint">{{ t(alternateNameModeHintKey) }}</span>
              </div>
            </div>

            <div class="config-modal-section">
              <h4 class="config-sec-title">👤 {{ t('export_latex_std_person_fields_title') }}</h4>
              <div class="param-col mb-xs">
                <label class="mini-lbl">{{ t('export_latex_std_parent_hint_mode_lbl') }}</label>
                <select v-model="template.standardOptions.parentHintMode" class="export-dropdown compact">
                  <option value="none">{{ t('export_latex_std_parent_hint_none') }}</option>
                  <option value="disambiguate">{{ t('export_latex_std_parent_hint_disambiguate') }}</option>
                  <option value="all">{{ t('export_latex_std_parent_hint_all') }}</option>
                </select>
                <span class="alt-name-mode-hint">{{ t('export_latex_std_parent_hint_note') }}</span>
              </div>
              <div class="std-toggles-grid">
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.standardOptions.showLifeDates" />
                  <span>{{ t('export_latex_std_fld_lifedates') }}</span>
                </label>
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.standardOptions.showBaptism" />
                  <span>{{ t('export_latex_std_fld_baptism') }}</span>
                </label>
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.standardOptions.showBurial" />
                  <span>{{ t('export_latex_std_fld_burial') }}</span>
                </label>
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.standardOptions.showOccupation" />
                  <span>{{ t('export_latex_std_fld_occupation') }}</span>
                </label>
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.standardOptions.showResidence" />
                  <span>{{ t('export_latex_std_fld_residence') }}</span>
                </label>
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.standardOptions.showReligion" />
                  <span>{{ t('export_latex_std_fld_religion') }}</span>
                </label>
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.standardOptions.showChildrenCount" />
                  <span>{{ t('export_latex_std_fld_children_count') }}</span>
                </label>
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.standardOptions.showNotes" />
                  <span>{{ t('export_latex_std_fld_notes') }}</span>
                </label>
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.standardOptions.showXref" />
                  <span>{{ t('export_latex_std_fld_xref') }}</span>
                </label>
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.standardOptions.showImplex" />
                  <span>{{ t('export_latex_std_fld_implex') }}</span>
                </label>
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.standardOptions.showBranchContinuation" />
                  <span>{{ t('export_latex_std_fld_branch_ref') }}</span>
                </label>
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.standardOptions.showBranchShortCode" />
                  <span>{{ t('export_latex_std_fld_branch_short_code') }}</span>
                </label>
              </div>
            </div>

            <div class="config-modal-section">
              <div class="mask-section-header">
                <h4 class="config-sec-title">⚭ / ⚯ {{ t('export_latex_std_spouse_fields_title') }}</h4>
                <span class="mask-hint">{{ t('export_latex_std_spouse_fields_hint') }}</span>
              </div>
              <div class="std-toggles-grid">
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.standardOptions.showSpouseLifeDates" />
                  <span>{{ t('export_latex_std_fld_sp_lifedates') }}</span>
                </label>
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.standardOptions.showSpouseOccupation" />
                  <span>{{ t('export_latex_std_fld_sp_occupation') }}</span>
                </label>
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.standardOptions.showMarriageDetails" />
                  <span>{{ t('export_latex_std_fld_sp_marriage') }}</span>
                </label>
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.standardOptions.showDivorceDetails" />
                  <span>{{ t('export_latex_std_fld_sp_divorce') }}</span>
                </label>
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.standardOptions.showSeparationDetails" />
                  <span>{{ t('export_latex_std_fld_sp_separation') }}</span>
                </label>
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.standardOptions.showSpouseCrossRef" />
                  <span>{{ t('export_latex_std_fld_sp_ref') }}</span>
                </label>
                <label class="export-checkbox-label compact">
                  <input type="checkbox" v-model="template.standardOptions.useDivorceLeadingSymbol" />
                  <span>{{ t('export_latex_std_fld_sp_divorce_leading_sym') }}</span>
                </label>
              </div>
            </div>
          </template>

          <!-- EXPERTEN-MODUS: Bestehender AST-Masken-Editor -->
          <template v-else>
            <!-- Personeneintrag-Maske -->
            <div class="config-modal-section mask-editor-block relative-anchor">
              <div class="mask-section-header">
                <h4 class="config-sec-title">👤 {{ t('export_latex_entry_mask_label') }}</h4>
                <span class="mask-hint">{{ t('export_latex_entry_mask_hint') }}</span>
              </div>

              <div class="latex-format-toolbar">
                <button type="button" class="fmt-btn" @click="wrapEntryMaskSelection('\\textbf{', '}', 'Fett')" :title="t('export_latex_fmt_bold')"><strong>B</strong></button>
                <button type="button" class="fmt-btn" @click="wrapEntryMaskSelection('\\textit{', '}', 'Kursiv')" :title="t('export_latex_fmt_italic')"><em>I</em></button>
                <button type="button" class="fmt-btn" @click="wrapEntryMaskSelection('\\textsc{', '}', 'Kapitälchen')" :title="t('export_latex_fmt_smallcaps')">ᴀʙᴄ</button>
                <button type="button" class="fmt-btn" @click="wrapEntryMaskSelection('\\underline{', '}', 'Unterstrichen')" :title="t('export_latex_fmt_underline')"><u>U</u></button>
                <button type="button" class="fmt-btn" @click="insertTokenIntoEntryMask('\\newline ')" :title="t('export_latex_fmt_newline')">↵</button>
                <button type="button" class="fmt-btn" @click="insertTokenIntoEntryMask('\\quad ')" :title="t('export_latex_fmt_quad')">⇥</button>

                <div class="toolbar-divider"></div>

                <button type="button" class="fmt-btn symbol-btn" @click="insertTokenIntoEntryMask('* ')" :title="t('export_latex_sym_birth')">*</button>
                <button type="button" class="fmt-btn symbol-btn" @click="insertTokenIntoEntryMask('≈ ')" :title="t('export_latex_sym_baptism')">≈</button>
                <button type="button" class="fmt-btn symbol-btn" @click="insertTokenIntoEntryMask('⚭ ')" :title="t('export_latex_sym_marriage')">⚭</button>
                <button type="button" class="fmt-btn symbol-btn" @click="insertTokenIntoEntryMask('⚮ ')" :title="t('export_latex_sym_divorce')">⚮</button>
                <button type="button" class="fmt-btn symbol-btn" @click="insertTokenIntoEntryMask('⚯ ')" :title="t('export_latex_sym_partner')">⚯</button>
                <button type="button" class="fmt-btn symbol-btn" @click="insertTokenIntoEntryMask('† ')" :title="t('export_latex_sym_death')">†</button>

                <div class="floating-triggers-group">
                  <button
                    type="button"
                    class="trigger-floating-btn"
                    :class="{ active: activeFloatingBox === 'entry-vars' }"
                    @click="toggleFloatingBox('entry-vars')"
                  >
                    <span>➕ {{ t('export_latex_btn_add_variable') }}</span>
                    <span class="trigger-caret">{{ activeFloatingBox === 'entry-vars' ? '▲' : '▼' }}</span>
                  </button>
                  <button
                    type="button"
                    class="trigger-floating-btn"
                    :class="{ active: activeFloatingBox === 'entry-conds' }"
                    @click="toggleFloatingBox('entry-conds')"
                  >
                    <span>⚡ {{ t('export_latex_btn_add_condition') }}</span>
                    <span class="trigger-caret">{{ activeFloatingBox === 'entry-conds' ? '▲' : '▼' }}</span>
                  </button>
                </div>
              </div>

              <!-- Floating Box: Variablen -->
              <div v-if="activeFloatingBox === 'entry-vars'" class="floating-box-popover">
                <div class="floating-box-header">
                  <span class="floating-box-title">➕ {{ t('export_latex_btn_add_variable') }}</span>
                  <button type="button" class="floating-box-close" @click="closeFloatingBox">✕</button>
                </div>
                <div class="floating-box-content">
                  <div class="floating-section">
                    <div class="floating-sec-header"><span class="sec-dot cat-identity"></span><span>{{ t('export_latex_sec_identity') }}</span></div>
                    <div class="variable-chips-wrap">
                      <button
                        v-for="v in entryVariablesByCategory.identity"
                        :key="v.token"
                        type="button"
                        class="var-chip cat-identity"
                        :title="(locale === 'en' ? v.labelEn : v.labelDe) + ' — ' + v.example"
                        @click="insertTokenIntoEntryMask(v.token)"
                      >{{ v.token }}</button>
                    </div>
                  </div>
                  <div class="floating-section">
                    <div class="floating-sec-header"><span class="sec-dot cat-vital"></span><span>{{ t('export_latex_sec_vital') }}</span></div>
                    <div class="variable-chips-wrap">
                      <button
                        v-for="v in entryVariablesByCategory.vital"
                        :key="v.token"
                        type="button"
                        class="var-chip cat-vital"
                        :title="(locale === 'en' ? v.labelEn : v.labelDe) + ' — ' + v.example"
                        @click="insertTokenIntoEntryMask(v.token)"
                      >{{ v.token }}</button>
                    </div>
                  </div>
                  <div class="floating-section">
                    <div class="floating-sec-header"><span class="sec-dot cat-family"></span><span>{{ t('export_latex_sec_family') }}</span></div>
                    <div class="variable-chips-wrap">
                      <button
                        v-for="v in entryVariablesByCategory.family"
                        :key="v.token"
                        type="button"
                        class="var-chip cat-family"
                        :title="(locale === 'en' ? v.labelEn : v.labelDe) + ' — ' + v.example"
                        @click="insertTokenIntoEntryMask(v.token)"
                      >{{ v.token }}</button>
                    </div>
                  </div>
                  <div class="floating-section">
                    <div class="floating-sec-header"><span class="sec-dot cat-extra"></span><span>{{ t('export_latex_sec_extra') }}</span></div>
                    <div class="variable-chips-wrap">
                      <button
                        v-for="v in entryVariablesByCategory.extra"
                        :key="v.token"
                        type="button"
                        class="var-chip cat-extra"
                        :title="(locale === 'en' ? v.labelEn : v.labelDe) + ' — ' + v.example"
                        @click="insertTokenIntoEntryMask(v.token)"
                      >{{ v.token }}</button>
                    </div>
                  </div>
                </div>
              </div>

              <!-- Floating Box: Bedingungen -->
              <div v-if="activeFloatingBox === 'entry-conds'" class="floating-box-popover">
                <div class="floating-box-header">
                  <span class="floating-box-title">⚡ {{ t('export_latex_btn_add_condition') }}</span>
                  <button type="button" class="floating-box-close" @click="closeFloatingBox">✕</button>
                </div>
                <div class="floating-box-content">
                  <div v-for="sec in entryConditionsCategorized" :key="sec.titleKey" class="floating-section">
                    <div class="floating-sec-header"><span>{{ t(sec.titleKey) }}</span></div>
                    <div class="variable-chips-wrap">
                      <button
                        v-for="c in sec.conds"
                        :key="c.label"
                        type="button"
                        class="cond-chip"
                        :title="(locale === 'en' ? c.descEn : c.descDe) + ' — Code: ' + c.code"
                        @click="insertTokenIntoEntryMask(c.code)"
                      >{{ c.label }}</button>
                    </div>
                  </div>
                </div>
              </div>

              <div class="slots-row">
                <div class="slot-field-group slot-code" :class="{ active: activeEntrySlot === 'code' }">
                  <label class="mini-lbl">{{ t('export_latex_slot_code_lbl') }} (<code>#3</code>)</label>
                  <input
                    ref="latexCodeMaskRef"
                    type="text"
                    v-model="template.codeMask"
                    @focus="activeEntrySlot = 'code'"
                    class="export-input mono-input"
                  />
                </div>
                <div class="slot-field-group slot-name" :class="{ active: activeEntrySlot === 'name' }">
                  <label class="mini-lbl">{{ t('export_latex_slot_name_lbl') }} (<code>#4</code>)</label>
                  <input
                    ref="latexNameMaskRef"
                    type="text"
                    v-model="template.nameMask"
                    @focus="activeEntrySlot = 'name'"
                    class="export-input mono-input"
                  />
                </div>
              </div>

              <div class="slot-field-group slot-details" :class="{ active: activeEntrySlot === 'entry' }">
                <label class="mini-lbl">{{ t('export_latex_slot_details_lbl') }} (<code>#5</code>)</label>
                <textarea
                  ref="latexEntryMaskRef"
                  v-model="template.entryMask"
                  @focus="activeEntrySlot = 'entry'"
                  rows="4"
                  class="export-textarea mono-textarea modal-mask-textarea"
                ></textarea>
              </div>
            </div>

            <!-- Partner- & Ehepartner-Maske -->
            <div class="config-modal-section mask-editor-block relative-anchor">
              <div class="mask-section-header">
                <h4 class="config-sec-title">⚭ / ⚯ {{ t('export_latex_spouse_mask_label') }}</h4>
                <span class="mask-hint">{{ t('export_latex_spouse_mask_hint') }}</span>
              </div>

              <div class="latex-format-toolbar">
                <button type="button" class="fmt-btn symbol-btn" @click="insertTokenIntoSpouseMask('⚭ ')" :title="t('export_latex_sym_marriage')">⚭</button>
                <button type="button" class="fmt-btn symbol-btn" @click="insertTokenIntoSpouseMask('⚮ ')" :title="t('export_latex_sym_divorce')">⚮</button>
                <button type="button" class="fmt-btn symbol-btn" @click="insertTokenIntoSpouseMask('⚯ ')" :title="t('export_latex_sym_partner')">⚯</button>
                <button type="button" class="fmt-btn symbol-btn" @click="insertTokenIntoSpouseMask('* ')" :title="t('export_latex_sym_birth')">*</button>
                <button type="button" class="fmt-btn symbol-btn" @click="insertTokenIntoSpouseMask('† ')" :title="t('export_latex_sym_death')">†</button>

                <div class="floating-triggers-group">
                  <button
                    type="button"
                    class="trigger-floating-btn"
                    :class="{ active: activeFloatingBox === 'spouse-vars' }"
                    @click="toggleFloatingBox('spouse-vars')"
                  >
                    <span>➕ {{ t('export_latex_btn_add_variable') }}</span>
                    <span class="trigger-caret">{{ activeFloatingBox === 'spouse-vars' ? '▲' : '▼' }}</span>
                  </button>
                  <button
                    type="button"
                    class="trigger-floating-btn"
                    :class="{ active: activeFloatingBox === 'spouse-conds' }"
                    @click="toggleFloatingBox('spouse-conds')"
                  >
                    <span>⚡ {{ t('export_latex_btn_add_condition') }}</span>
                    <span class="trigger-caret">{{ activeFloatingBox === 'spouse-conds' ? '▲' : '▼' }}</span>
                  </button>
                </div>
              </div>

              <div v-if="activeFloatingBox === 'spouse-vars'" class="floating-box-popover">
                <div class="floating-box-header">
                  <span class="floating-box-title">➕ {{ t('export_latex_btn_add_variable') }}</span>
                  <button type="button" class="floating-box-close" @click="closeFloatingBox">✕</button>
                </div>
                <div class="floating-box-content">
                  <div v-for="sec in spouseVariablesCategorized" :key="sec.category" class="floating-section">
                    <div class="floating-sec-header"><span class="sec-dot cat-family"></span><span>{{ t(sec.titleKey) }}</span></div>
                    <div class="variable-chips-wrap">
                      <button
                        v-for="sv in sec.vars"
                        :key="sv.token"
                        type="button"
                        class="var-chip cat-family"
                        :title="locale === 'en' ? sv.descEn : sv.descDe"
                        @click="insertTokenIntoSpouseMask(sv.token)"
                      >{{ sv.token }}</button>
                    </div>
                  </div>
                </div>
              </div>

              <div v-if="activeFloatingBox === 'spouse-conds'" class="floating-box-popover">
                <div class="floating-box-header">
                  <span class="floating-box-title">⚡ {{ t('export_latex_btn_add_condition') }}</span>
                  <button type="button" class="floating-box-close" @click="closeFloatingBox">✕</button>
                </div>
                <div class="floating-box-content">
                  <div v-for="sec in spouseConditionsCategorized" :key="sec.titleKey" class="floating-section">
                    <div class="floating-sec-header"><span>{{ t(sec.titleKey) }}</span></div>
                    <div class="variable-chips-wrap">
                      <button
                        v-for="c in sec.conds"
                        :key="c.label"
                        type="button"
                        class="cond-chip"
                        :title="(locale === 'en' ? c.descEn : c.descDe) + ' — Code: ' + c.code"
                        @click="insertTokenIntoSpouseMask(c.code)"
                      >{{ c.label }}</button>
                    </div>
                  </div>
                </div>
              </div>

              <textarea
                ref="latexSpouseMaskRef"
                v-model="template.spouseMask"
                rows="3"
                class="export-textarea mono-textarea modal-mask-textarea"
              ></textarea>
            </div>
          </template>
        </div>

        <!-- Rechte Spalte: Direkte Live-Preview mit Beispieldaten -->
        <div class="config-modal-right-col">
          <div class="modal-preview-header">
            <div class="modal-preview-title">
              <span>👁️ {{ t('export_latex_modal_preview_title') }}</span>
              <span class="modal-preview-meta">({{ t('export_latex_modal_preview_sample_badge') }})</span>
            </div>
            <div class="viewport-btn-group compact">
              <button
                type="button"
                class="btn-viewport"
                :class="{ active: modalPreviewMode === 'visual' }"
                @click="modalPreviewMode = 'visual'"
              >
                🖨️ {{ t('export_latex_view_visual') }}
              </button>
              <button
                type="button"
                class="btn-viewport"
                :class="{ active: modalPreviewMode === 'source' }"
                @click="modalPreviewMode = 'source'"
              >
                📝 {{ t('export_latex_view_source') }}
              </button>
            </div>
          </div>

          <div class="modal-preview-container">
            <div
              v-if="modalPreviewMode === 'visual'"
              class="latex-visual-scroll latex-modal-visual-scroll"
              :style="previewSheetStyle"
              v-html="sampleLatexPreview.previewHtml"
            ></div>
            <div v-else class="latex-source-scroll latex-modal-source-scroll">
              <pre class="latex-source-pre"><code>{{ sampleLatexPreview.texContent }}</code></pre>
            </div>
          </div>
        </div>
      </div>

      <!-- Fußzeile -->
      <div class="latex-config-modal-footer">
        <div class="modal-footer-hint">
          <span class="sync-dot"></span>
          <span>{{ t('export_latex_config_live_synced') }}</span>
        </div>
        <button type="button" class="btn-modal-apply" @click="emit('close')">
          ✓ {{ t('export_latex_btn_apply_close') }}
        </button>
      </div>
    </div>
  </div>
  </Teleport>
</template>

<style scoped>
.latex-config-overlay {
  position: fixed;
  top: 0;
  left: 0;
  width: 100vw;
  height: 100vh;
  background: rgba(15, 23, 42, 0.65);
  backdrop-filter: blur(4px);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 2000;
}

.latex-config-modal-window {
  width: 1320px;
  max-width: 96vw;
  height: 90vh;
  max-height: 90vh;
  background: #ffffff;
  border-radius: 12px;
  box-shadow: 0 20px 45px rgba(15, 23, 42, 0.3), 0 4px 12px rgba(15, 23, 42, 0.15);
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.latex-config-modal-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 14px 20px;
  background: #f8fafc;
  border-bottom: 1px solid #e2e8f0;
}

.modal-title-wrap {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.modal-title {
  margin: 0;
  font-size: 1.05rem;
  font-weight: 700;
  color: #0f172a;
}

.modal-subtitle {
  font-size: 0.78rem;
  color: #64748b;
}

.btn-modal-close {
  background: none;
  border: none;
  font-size: 1.2rem;
  color: #94a3b8;
  cursor: pointer;
  padding: 4px 8px;
  border-radius: 6px;
}

.btn-modal-close:hover {
  background: #e2e8f0;
  color: #0f172a;
}

.latex-config-modal-body {
  flex: 1;
  min-height: 0;
  display: flex;
  overflow: hidden;
}

.config-modal-left-col {
  flex: 1.15;
  min-width: 0;
  overflow-y: auto;
  padding: 16px 20px;
  display: flex;
  flex-direction: column;
  gap: 14px;
  background: #ffffff;
}

.config-modal-right-col {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  border-left: 1px solid #cbd5e1;
  background: #f1f5f9;
}

.config-modal-section {
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  padding: 12px 14px;
  display: flex;
  flex-direction: column;
  gap: 10px;
  flex-shrink: 0;
}

.config-sec-title {
  margin: 0;
  font-size: 0.86rem;
  font-weight: 700;
  color: #1e293b;
}

.template-mgmt-row {
  display: flex;
  gap: 8px;
  align-items: center;
}

.mgmt-select-col {
  flex: 1.2;
}

.mgmt-input-col {
  flex: 1;
}

.mgmt-btns-col {
  display: flex;
  gap: 6px;
}

.export-dropdown,
.export-input {
  width: 100%;
  padding: 6px 10px;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  background: #ffffff;
  color: #1e293b;
  font-size: 0.82rem;
  box-sizing: border-box;
  outline: none;
}

.export-dropdown.compact,
.export-input.compact {
  padding: 4px 8px;
  font-size: 0.78rem;
}

.btn-tpl-action {
  padding: 6px 10px;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  background: #f8fafc;
  color: #334155;
  font-size: 0.78rem;
  font-weight: 600;
  cursor: pointer;
  white-space: nowrap;
}

.btn-tpl-action:hover {
  background: #e2e8f0;
}

.btn-tpl-action.primary {
  background: #2563eb;
  color: #ffffff;
  border-color: #1d4ed8;
}

.btn-tpl-action.primary:hover {
  background: #1d4ed8;
}

.btn-tpl-action.danger {
  color: #dc2626;
  border-color: #fca5a5;
  background: #fef2f2;
}

.layout-params-row {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 12px;
}

.layout-params-row.two-cols {
  grid-template-columns: repeat(2, 1fr);
}

.param-col {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.mini-lbl {
  font-size: 0.72rem;
  font-weight: 600;
  color: #64748b;
}

.book-options-checks {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin-top: 8px;
  padding-top: 8px;
  border-top: 1px dashed #e2e8f0;
}

.std-toggles-grid {
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  gap: 7px 14px;
}

.export-checkbox-label.compact {
  display: flex;
  align-items: center;
  gap: 7px;
  font-size: 0.78rem;
  color: #334155;
  cursor: pointer;
}

.editor-mode-bar {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 6px;
  background: #f1f5f9;
  padding: 4px;
  border-radius: 8px;
  border: 1px solid #e2e8f0;
  flex-shrink: 0;
}

.editor-mode-btn {
  border: none;
  background: transparent;
  padding: 7px 10px;
  border-radius: 6px;
  font-size: 0.8rem;
  font-weight: 700;
  color: #475569;
  cursor: pointer;
}

.editor-mode-btn.active {
  background: #ffffff;
  color: #0f172a;
  box-shadow: 0 1px 3px rgba(15, 23, 42, 0.1);
}

.expert-warn-box {
  background: #fffbeb;
  border: 1px solid #fcd34d;
  border-radius: 8px;
  padding: 10px 12px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.expert-warn-text {
  margin: 0;
  font-size: 0.78rem;
  color: #92400e;
  line-height: 1.4;
}

.expert-warn-actions {
  display: flex;
  gap: 8px;
}

.relative-anchor {
  position: relative;
}

.mask-section-header {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  gap: 8px;
}

.mask-hint {
  font-size: 0.74rem;
  color: #64748b;
}

.latex-format-toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px;
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  padding: 4px 6px;
}

.fmt-btn {
  padding: 3px 7px;
  background: #ffffff;
  border: 1px solid #cbd5e1;
  border-radius: 4px;
  font-size: 0.78rem;
  color: #334155;
  cursor: pointer;
}

.fmt-btn:hover {
  background: #e2e8f0;
}

.toolbar-divider {
  width: 1px;
  height: 18px;
  background: #cbd5e1;
  margin: 0 4px;
}

.symbol-btn {
  font-family: 'Latin Modern Roman', 'Times New Roman', serif;
  font-weight: 700;
}

.floating-triggers-group {
  display: flex;
  gap: 4px;
  margin-left: auto;
}

.trigger-floating-btn {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 3px 8px;
  background: #eff6ff;
  border: 1px solid #bfdbfe;
  border-radius: 4px;
  font-size: 0.74rem;
  font-weight: 600;
  color: #1d4ed8;
  cursor: pointer;
}

.trigger-floating-btn.active {
  background: #2563eb;
  color: #ffffff;
  border-color: #1d4ed8;
}

.trigger-caret {
  font-size: 0.6rem;
}

.floating-box-popover {
  position: absolute;
  top: 64px;
  left: 6px;
  right: 6px;
  z-index: 80;
  background: #ffffff;
  border: 1.5px solid #cbd5e1;
  border-radius: 8px;
  box-shadow: 0 12px 28px rgba(15, 23, 42, 0.18);
  display: flex;
  flex-direction: column;
  max-height: 290px;
}

.floating-box-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 12px;
  background: #f8fafc;
  border-bottom: 1px solid #e2e8f0;
}

.floating-box-title {
  font-size: 0.78rem;
  font-weight: 700;
  color: #0f172a;
}

.floating-box-close {
  background: none;
  border: none;
  cursor: pointer;
  color: #64748b;
}

.floating-box-content {
  overflow-y: auto;
  padding: 10px 12px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.floating-sec-header {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 0.73rem;
  font-weight: 700;
  color: #475569;
  margin-bottom: 5px;
}

.sec-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
}

.sec-dot.cat-identity { background: #3b82f6; }
.sec-dot.cat-vital { background: #10b981; }
.sec-dot.cat-family { background: #f59e0b; }
.sec-dot.cat-extra { background: #8b5cf6; }

.variable-chips-wrap {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
}

.var-chip,
.cond-chip {
  padding: 3px 7px;
  border-radius: 5px;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 0.72rem;
  border: 1px solid #cbd5e1;
  background: #f8fafc;
  color: #1e293b;
  cursor: pointer;
}

.var-chip:hover,
.cond-chip:hover {
  background: #eff6ff;
  border-color: #93c5fd;
}

.slots-row {
  display: grid;
  grid-template-columns: 1fr 1.4fr;
  gap: 10px;
}

.slot-field-group {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 6px;
  border-radius: 6px;
  border: 1px solid #e2e8f0;
  background: #f8fafc;
}

.slot-field-group.active {
  border-color: #3b82f6;
  background: #eff6ff;
}

.mono-input,
.mono-textarea {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 0.78rem;
}

.export-textarea {
  width: 100%;
  padding: 6px 8px;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  box-sizing: border-box;
  resize: vertical;
  background: #ffffff;
  color: #0f172a;
}

.modal-preview-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 14px;
  background: #ffffff;
  border-bottom: 1px solid #e2e8f0;
}

.modal-preview-title {
  display: flex;
  align-items: baseline;
  gap: 6px;
  font-size: 0.84rem;
  font-weight: 700;
  color: #0f172a;
}

.modal-preview-meta {
  font-size: 0.72rem;
  font-weight: 500;
  color: #64748b;
}

.viewport-btn-group {
  display: flex;
  gap: 4px;
  background: #f1f5f9;
  padding: 3px;
  border-radius: 6px;
}

.btn-viewport {
  padding: 4px 10px;
  border: none;
  background: transparent;
  color: #475569;
  font-size: 0.75rem;
  font-weight: 600;
  border-radius: 4px;
  cursor: pointer;
}

.btn-viewport.active {
  background: #ffffff;
  color: #0f172a;
  box-shadow: 0 1px 3px rgba(15, 23, 42, 0.1);
}

.modal-preview-container {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.latex-modal-visual-scroll {
  flex: 1;
  overflow-y: auto;
  padding: var(--sheet-margin-mm, 22px);
  font-size: var(--sheet-font-pt, 11pt);
  font-family: 'Georgia', 'Times New Roman', serif;
  color: #1e293b;
  background: #ffffff;
}

.latex-modal-visual-scroll :deep(.preview-entry) {
  margin-left: calc(var(--entry-indent, 0) * var(--entry-indent-em, 1.15em));
  margin-top: var(--entry-spacing-em, 0.45em);
  line-height: 1.45;
}

.latex-modal-visual-scroll :deep(.preview-code),
.latex-modal-visual-scroll :deep(.preview-name) {
  font-weight: 700;
  color: #0f172a;
  margin-right: 5px;
}

.latex-modal-visual-scroll :deep(.preview-spouse-row) {
  margin-left: 1.4em;
  margin-top: 2px;
  font-size: 0.94em;
  color: #334155;
}

.latex-modal-visual-scroll :deep(.preview-marriage-sym) {
  font-weight: 700;
  margin-right: 4px;
}

.latex-modal-visual-scroll :deep(.preview-small) {
  font-size: 0.85em;
  color: #475569;
}

.latex-modal-visual-scroll :deep(.preview-sc),
.latex-modal-visual-scroll :deep(.preview-smallcaps) {
  font-variant: small-caps;
  font-weight: 400;
}

.latex-modal-visual-scroll :deep(.preview-spfx),
.latex-modal-visual-scroll :deep(.preview-alt-name) {
  font-weight: 400;
}

.alt-name-mode-hint {
  display: block;
  margin-top: 4px;
  font-size: 0.74rem;
  line-height: 1.4;
  color: #64748b;
}

.latex-modal-visual-scroll :deep(.preview-sf) {
  font-family: ui-sans-serif, system-ui, -apple-system, sans-serif;
}

.latex-modal-visual-scroll :deep(.preview-md) {
  font-weight: 400;
}

.latex-modal-source-scroll {
  flex: 1;
  overflow: auto;
  padding: 16px;
  background: #0f172a;
}

.latex-source-pre {
  margin: 0;
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 0.8rem;
  line-height: 1.5;
  color: #e2e8f0;
  white-space: pre-wrap;
  word-break: break-word;
}

.latex-config-modal-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 20px;
  background: #f8fafc;
  border-top: 1px solid #e2e8f0;
}

.modal-footer-hint {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 0.78rem;
  color: #475569;
}

.sync-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: #10b981;
  display: inline-block;
}

.btn-modal-apply {
  padding: 8px 18px;
  background: #2563eb;
  border: 1px solid #1d4ed8;
  border-radius: 6px;
  color: #ffffff;
  font-size: 0.84rem;
  font-weight: 600;
  cursor: pointer;
}

.btn-modal-apply:hover {
  background: #1d4ed8;
}
</style>
