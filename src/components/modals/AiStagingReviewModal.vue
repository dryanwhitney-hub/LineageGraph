<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { invoke } from '@tauri-apps/api/core';

interface GuestPatchImportResultDto {
  imported_count: number;
  duplicate_count: number;
  invalid_count: number;
  imported_ids: string[];
}

export interface AiStagingProposalDto {
  id: string;
  proposal_kind: 'extracted_records' | 'anomaly_fix' | 'duplicate_pair' | 'chronicle_draft' | string;
  client_profile_name: string;
  tier_used: string;
  provenance_flag: string;
  target_real_id: string | null;
  title: string;
  rationale: string;
  payload_json: string;
  status: string;
  created_at: string;
  reviewed_at: string | null;
  target_is_locked: boolean;
  current_snapshot_json: string | null;
}

const props = defineProps<{
  visible: boolean;
}>();

const emit = defineEmits<{
  close: [];
  'data-changed': [];
  'open-merge': [personAId: string, personBId: string, proposalId: string];
}>();

const { t } = useI18n();

const proposals = ref<AiStagingProposalDto[]>([]);
const provenanceFilter = ref<'all' | 'guest_ticket' | 'ai_draft'>('all');
const showImportPane = ref(false);
const pastePatchText = ref('');
const patchFileInputRef = ref<HTMLInputElement | null>(null);
const isLoading = ref(false);
const isBusy = ref(false);
const feedback = ref<{ type: 'success' | 'error'; text: string } | null>(null);

const filteredProposals = computed(() => {
  if (provenanceFilter.value === 'all') return proposals.value;
  return proposals.value.filter(p => p.provenance_flag === provenanceFilter.value);
});

const guestCount = computed(
  () => proposals.value.filter(p => p.provenance_flag === 'guest_ticket').length
);
const aiCount = computed(
  () => proposals.value.filter(p => p.provenance_flag !== 'guest_ticket').length
);

async function runGuestPatchImport(rawText: string) {
  const cleaned = rawText.trim();
  if (!cleaned) {
    feedback.value = { type: 'error', text: t('staging_import_empty_error') };
    return;
  }
  isBusy.value = true;
  feedback.value = null;
  try {
    const res = await invoke<GuestPatchImportResultDto>('import_guest_patch_input', {
      rawInput: cleaned,
    });
    feedback.value = {
      type: 'success',
      text: t('staging_import_summary', {
        imported: String(res.imported_count),
        duplicates: String(res.duplicate_count),
        invalid: String(res.invalid_count),
      }),
    };
    pastePatchText.value = '';
    provenanceFilter.value = 'guest_ticket';
    await loadProposals();
    emit('data-changed');
  } catch (err) {
    feedback.value = { type: 'error', text: String(err) };
  } finally {
    isBusy.value = false;
  }
}

async function onPatchFilesSelected(event: Event) {
  const input = event.target as HTMLInputElement;
  const files = input.files ? Array.from(input.files) : [];
  input.value = '';
  if (files.length === 0) return;
  const chunks: string[] = [];
  for (const file of files) {
    chunks.push(await file.text());
  }
  await runGuestPatchImport(chunks.join('\n\n'));
}

function safeJson(raw: string | null): Record<string, any> | null {
  if (!raw) return null;
  try {
    return JSON.parse(raw);
  } catch {
    return null;
  }
}

function kindLabel(kind: string): string {
  switch (kind) {
    case 'extracted_records':
      return t('staging_kind_extracted');
    case 'anomaly_fix':
      return t('staging_kind_fix');
    case 'duplicate_pair':
      return t('staging_kind_duplicate');
    case 'chronicle_draft':
      return t('staging_kind_chronicle');
    case 'guest_person_update':
      return t('staging_kind_guest_person');
    case 'guest_spouse_update':
      return t('staging_kind_guest_spouse');
    case 'guest_child_add':
      return t('staging_kind_guest_child');
    case 'guest_parents_add':
      return t('staging_kind_guest_parents');
    case 'guest_note':
      return t('staging_kind_guest_note');
    default:
      return kind;
  }
}

async function loadProposals() {
  isLoading.value = true;
  feedback.value = null;
  try {
    proposals.value = await invoke<AiStagingProposalDto[]>('list_ai_staging_proposals', {
      status: 'pending',
      limit: 100,
    });
  } catch (err) {
    feedback.value = { type: 'error', text: String(err) };
  } finally {
    isLoading.value = false;
  }
}

async function accept(proposal: AiStagingProposalDto) {
  isBusy.value = true;
  feedback.value = null;
  try {
    await invoke('accept_ai_staging_proposal', { proposalId: proposal.id });
    feedback.value = { type: 'success', text: t('staging_accepted_msg') };
    await loadProposals();
    emit('data-changed');
  } catch (err) {
    feedback.value = { type: 'error', text: String(err) };
  } finally {
    isBusy.value = false;
  }
}

async function reject(proposal: AiStagingProposalDto) {
  isBusy.value = true;
  feedback.value = null;
  try {
    await invoke('reject_ai_staging_proposal', { proposalId: proposal.id });
    feedback.value = { type: 'success', text: t('staging_rejected_msg') };
    await loadProposals();
  } catch (err) {
    feedback.value = { type: 'error', text: String(err) };
  } finally {
    isBusy.value = false;
  }
}

function openDuplicateInMerge(proposal: AiStagingProposalDto) {
  const payload = safeJson(proposal.payload_json);
  const a = payload?.person_a_id;
  const b = payload?.person_b_id;
  if (typeof a === 'string' && typeof b === 'string') {
    emit('open-merge', a, b, proposal.id);
  }
}

watch(
  () => props.visible,
  (vis) => {
    if (vis) {
      void loadProposals();
    }
  }
);
</script>

<template>
  <div v-if="visible" class="staging-backdrop" @click.self="emit('close')">
    <div class="staging-modal" role="dialog" aria-modal="true" :aria-label="t('staging_modal_title')">
      <header class="staging-header">
        <div>
          <h2>📥 {{ t('staging_modal_title') }}</h2>
          <p class="staging-subtitle">{{ t('staging_modal_subtitle') }}</p>
        </div>
        <div class="stg-header-actions">
          <button
            type="button"
            class="stg-btn primary"
            @click="showImportPane = !showImportPane"
          >
            {{ showImportPane ? '✕ ' : '📥 ' }}{{ t('staging_import_toggle_btn') }}
          </button>
          <button type="button" class="stg-btn ghost" @click="emit('close')">✕</button>
        </div>
      </header>

      <!-- Guest Patch Import Drawer -->
      <div v-if="showImportPane" class="stg-import-pane">
        <div class="stg-import-head">
          <strong>🎫 {{ t('staging_import_title') }}</strong>
          <input
            ref="patchFileInputRef"
            type="file"
            multiple
            accept=".lgpatch,.json,.txt"
            style="display:none"
            @change="onPatchFilesSelected"
          />
          <button
            type="button"
            class="stg-btn ghost"
            :disabled="isBusy"
            @click="patchFileInputRef?.click()"
          >
            📂 {{ t('staging_import_pick_files_btn') }}
          </button>
        </div>
        <textarea
          v-model="pastePatchText"
          rows="4"
          class="stg-import-textarea"
          :placeholder="t('staging_import_paste_placeholder')"
        ></textarea>
        <div class="stg-import-actions">
          <button
            type="button"
            class="stg-btn primary"
            :disabled="isBusy || !pastePatchText.trim()"
            @click="runGuestPatchImport(pastePatchText)"
          >
            {{ t('staging_import_submit_btn') }}
          </button>
        </div>
      </div>

      <!-- Provenance Filter Pills -->
      <div class="stg-filter-bar">
        <button
          type="button"
          class="stg-pill"
          :class="{ active: provenanceFilter === 'all' }"
          @click="provenanceFilter = 'all'"
        >
          {{ t('staging_filter_all') }} ({{ proposals.length }})
        </button>
        <button
          type="button"
          class="stg-pill"
          :class="{ active: provenanceFilter === 'guest_ticket' }"
          @click="provenanceFilter = 'guest_ticket'"
        >
          🎫 {{ t('staging_filter_guest') }} ({{ guestCount }})
        </button>
        <button
          type="button"
          class="stg-pill"
          :class="{ active: provenanceFilter === 'ai_draft' }"
          @click="provenanceFilter = 'ai_draft'"
        >
          🤖 {{ t('staging_filter_ai') }} ({{ aiCount }})
        </button>
      </div>

      <div v-if="feedback" class="stg-banner" :class="feedback.type === 'error' ? 'err' : 'ok'">
        {{ feedback.type === 'error' ? '⚠️' : '✅' }} {{ feedback.text }}
      </div>

      <div class="staging-body">
        <p v-if="isLoading" class="stg-muted">⏳ …</p>
        <p v-else-if="filteredProposals.length === 0" class="stg-muted">{{ t('staging_empty') }}</p>

        <article v-for="p in filteredProposals" :key="p.id" class="proposal-card">
          <div class="proposal-head">
            <div class="proposal-badges">
              <span v-if="p.provenance_flag === 'guest_ticket'" class="badge guest">
                🎫 {{ t('staging_guest_ticket_badge') }}
              </span>
              <span v-else class="badge draft">🤖 {{ t('staging_ai_draft_badge') }}</span>
              <span class="badge kind">{{ kindLabel(p.proposal_kind) }}</span>
              <span v-if="p.target_is_locked" class="badge locked">🔒 RESN: LOCKED</span>
            </div>
            <span class="stg-muted small">{{ p.client_profile_name }} · {{ p.tier_used }}</span>
          </div>

          <h3>{{ p.title }}</h3>
          <p v-if="p.rationale" class="proposal-rationale">{{ p.rationale }}</p>

          <!-- Feld-Diff für anomaly_fix -->
          <div v-if="p.proposal_kind === 'anomaly_fix'" class="diff-box">
            <div class="diff-row">
              <span class="diff-label">{{ t('staging_diff_field') }}:</span>
              <code>{{ safeJson(p.payload_json)?.field }}</code>
            </div>
            <div class="diff-row">
              <span class="diff-label">{{ t('staging_diff_current') }}:</span>
              <span class="diff-old">{{ safeJson(p.current_snapshot_json)?.current_value || '—' }}</span>
            </div>
            <div class="diff-row">
              <span class="diff-label">{{ t('staging_diff_proposed') }}:</span>
              <span class="diff-new">{{ safeJson(p.payload_json)?.proposed_value || '—' }}</span>
            </div>
          </div>

          <!-- Extrahierte Datensätze -->
          <div v-else-if="p.proposal_kind === 'extracted_records'" class="extract-list">
            <div
              v-for="(rec, idx) in (safeJson(p.payload_json)?.records || [])"
              :key="idx"
              class="extract-item"
            >
              <strong>{{ rec.given_name || '?' }} {{ rec.surname || '?' }}</strong>
              <span v-if="rec.birth_date">· * {{ rec.birth_date }}</span>
              <span v-if="rec.birth_place">({{ rec.birth_place }})</span>
              <span v-if="rec.death_date">· † {{ rec.death_date }}</span>
            </div>
          </div>

          <!-- Chronik-Entwurf -->
          <pre v-else-if="p.proposal_kind === 'chronicle_draft'" class="chronicle-pre">{{ safeJson(p.payload_json)?.content }}</pre>

          <!-- Gäste-Tickets: Feld-Diff / Neue Entität -->
          <div
            v-else-if="p.provenance_flag === 'guest_ticket'"
            class="diff-box"
          >
            <template v-if="Object.keys(safeJson(p.payload_json)?.changes || {}).length > 0">
              <div
                v-for="(ch, fieldKey) in (safeJson(p.payload_json)?.changes || {})"
                :key="String(fieldKey)"
                class="diff-row"
              >
                <span class="diff-label">{{ fieldKey }}:</span>
                <span class="diff-old">{{ safeJson(p.current_snapshot_json)?.[String(fieldKey)] || ch.old || '—' }}</span>
                <span>→</span>
                <span class="diff-new">{{ ch.next || '—' }}</span>
              </div>
            </template>
            <template v-if="safeJson(p.payload_json)?.newEntity">
              <div
                v-for="(val, fieldKey) in (safeJson(p.payload_json)?.newEntity || {})"
                :key="'ne-' + String(fieldKey)"
                class="diff-row"
              >
                <span class="diff-label">{{ fieldKey }}:</span>
                <span class="diff-new">{{ val }}</span>
              </div>
            </template>
            <div v-if="safeJson(p.payload_json)?.senderContact" class="stg-muted small">
              {{ safeJson(p.payload_json)?.senderContact }}
            </div>
          </div>

          <p v-if="p.target_is_locked" class="locked-warn">
            🔒 {{ t('staging_locked_warning') }}
          </p>

          <footer class="proposal-actions">
            <button
              v-if="p.proposal_kind === 'duplicate_pair'"
              type="button"
              class="stg-btn primary"
              :disabled="isBusy"
              @click="openDuplicateInMerge(p)"
            >
              {{ t('staging_btn_open_merge') }}
            </button>
            <button
              v-else
              type="button"
              class="stg-btn primary"
              :disabled="isBusy || p.target_is_locked"
              @click="accept(p)"
            >
              {{ t('staging_btn_accept') }}
            </button>
            <button
              type="button"
              class="stg-btn danger-ghost"
              :disabled="isBusy"
              @click="reject(p)"
            >
              {{ t('staging_btn_reject') }}
            </button>
          </footer>
        </article>
      </div>
    </div>
  </div>
</template>

<style scoped>
.staging-backdrop {
  position: fixed;
  inset: 0;
  background: rgba(15, 23, 42, 0.55);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1200;
  padding: 20px;
}

.staging-modal {
  background: #ffffff;
  color: #0f172a;
  width: min(760px, 100%);
  max-height: 85vh;
  border-radius: 12px;
  display: flex;
  flex-direction: column;
  box-shadow: 0 24px 64px rgba(15, 23, 42, 0.35);
  overflow: hidden;
}

.staging-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  padding: 16px 20px;
  border-bottom: 1px solid #e2e8f0;
}

.staging-header h2 {
  margin: 0;
  font-size: 16px;
}

.staging-subtitle {
  margin: 4px 0 0;
  font-size: 12px;
  color: #475569;
}

.staging-body {
  padding: 16px 20px;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.stg-banner {
  margin: 12px 20px 0;
  padding: 8px 12px;
  border-radius: 8px;
  font-size: 12px;
}

.stg-banner.ok {
  background: #f0fdf4;
  border: 1px solid #bbf7d0;
  color: #166534;
}

.stg-banner.err {
  background: #fef2f2;
  border: 1px solid #fecaca;
  color: #991b1b;
}

.proposal-card {
  border: 1px solid #cbd5e1;
  border-radius: 10px;
  padding: 12px 14px;
  background: #f8fafc;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.proposal-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.proposal-badges {
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
}

.proposal-card h3 {
  margin: 0;
  font-size: 13.5px;
}

.proposal-rationale {
  margin: 0;
  font-size: 12px;
  color: #334155;
}

.diff-box {
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  padding: 8px 10px;
  display: flex;
  flex-direction: column;
  gap: 4px;
  font-size: 12px;
}

.diff-row {
  display: flex;
  gap: 8px;
}

.diff-label {
  font-weight: 600;
  min-width: 90px;
  color: #475569;
}

.diff-old {
  color: #991b1b;
  text-decoration: line-through;
}

.diff-new {
  color: #166534;
  font-weight: 600;
}

.extract-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
  font-size: 12px;
}

.extract-item {
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  padding: 6px 8px;
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
}

.chronicle-pre {
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  padding: 8px;
  max-height: 160px;
  overflow: auto;
  font-size: 11.5px;
  margin: 0;
  white-space: pre-wrap;
}

.locked-warn {
  margin: 0;
  font-size: 11.5px;
  color: #991b1b;
  font-weight: 600;
}

.proposal-actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}

.badge {
  font-size: 10.5px;
  font-weight: 700;
  padding: 2px 7px;
  border-radius: 999px;
}

.badge.draft {
  background: #fef3c7;
  color: #92400e;
}

.badge.kind {
  background: #e0f2fe;
  color: #0369a1;
}

.badge.locked {
  background: #fee2e2;
  color: #991b1b;
}

.stg-muted {
  margin: 0;
  font-size: 12px;
  color: #64748b;
}

.stg-muted.small {
  font-size: 11px;
}

.stg-btn {
  padding: 6px 12px;
  border-radius: 6px;
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
  border: 1px solid transparent;
}

.stg-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.stg-btn.primary {
  background: #2563eb;
  color: #ffffff;
}

.stg-btn.ghost {
  background: transparent;
  color: #334155;
  border-color: #e2e8f0;
}

.stg-btn.danger-ghost {
  background: transparent;
  color: #b91c1c;
  border-color: #fecaca;
}

.stg-header-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.stg-import-pane {
  padding: 12px 20px;
  background: #f0f9ff;
  border-bottom: 1px solid #bae6fd;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.stg-import-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  font-size: 12.5px;
}

.stg-import-textarea {
  width: 100%;
  box-sizing: border-box;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  padding: 8px 10px;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 11.5px;
}

.stg-import-actions {
  display: flex;
  justify-content: flex-end;
}

.stg-filter-bar {
  display: flex;
  gap: 6px;
  padding: 10px 20px 0;
  flex-wrap: wrap;
}

.stg-pill {
  border: 1px solid #cbd5e1;
  background: #ffffff;
  color: #475569;
  border-radius: 999px;
  padding: 4px 10px;
  font-size: 11.5px;
  font-weight: 600;
  cursor: pointer;
}

.stg-pill.active {
  background: #eff6ff;
  color: #1d4ed8;
  border-color: #93c5fd;
}

.badge.guest {
  background: #dcfce7;
  color: #166534;
}
</style>
