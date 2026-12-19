<script setup lang="ts">
import { ref, computed, onMounted, onBeforeUnmount } from 'vue';
import { useI18n } from 'vue-i18n';
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { save } from '@tauri-apps/plugin-dialog';

type McpProfileKind = 'cloud_safe' | 'local_only_ollama';
type McpAccessTier =
  | 'tier0_zero_pii'
  | 'tier1_anonymized_analytics'
  | 'tier2_pseudonymized_domain'
  | 'tier2b_historical_public'
  | 'tier3_full_local';

interface McpClientProfileDto {
  id: string;
  name: string;
  profile_kind: McpProfileKind;
  token_prefix: string;
  max_tier: McpAccessTier;
  allow_design_write: boolean;
  allow_research_task_notes: boolean;
  allow_staging_proposals: boolean;
  allow_local_media: boolean;
  is_active: boolean;
  created_at: string;
  last_used_at: string | null;
}

interface McpServerStatusDto {
  running: boolean;
  port: number;
  bound_port: number | null;
  endpoint_url: string | null;
  auto_start_on_launch: boolean;
  started_at: string | null;
  active_profile_count: number;
  profiles: McpClientProfileDto[];
}

interface McpProfileTokenCreatedDto {
  profile: McpClientProfileDto;
  plaintext_token: string;
  mcp_servers_snippet: string;
}

interface McpAuditEntryDto {
  id: number;
  timestamp: string;
  client_profile_id: string;
  client_profile_name: string;
  tool_name: string;
  tier_used: string;
  records_returned: number;
  redacted_living_count: number;
  redacted_resn_count: number;
  status: string;
  detail: string | null;
}

const { t } = useI18n();

const status = ref<McpServerStatusDto | null>(null);
const auditEntries = ref<McpAuditEntryDto[]>([]);
const portDraft = ref<number>(17840);
const autoStartDraft = ref<boolean>(false);
const isBusy = ref<boolean>(false);
const feedback = ref<{ type: 'success' | 'error'; text: string } | null>(null);
const createdToken = ref<McpProfileTokenCreatedDto | null>(null);
const copiedField = ref<'token' | 'snippet' | null>(null);
const confirmClearAudit = ref<boolean>(false);
const confirmDeleteProfileId = ref<string | null>(null);

// Formular für neues Client-Profil
const newProfileName = ref<string>('');
const newProfileKind = ref<McpProfileKind>('cloud_safe');
const newProfileTier = ref<McpAccessTier>('tier0_zero_pii');
const newProfileDesignWrite = ref<boolean>(true);
const newProfileResearchNotes = ref<boolean>(false);
const newProfileStaging = ref<boolean>(false);
const newProfileLocalMedia = ref<boolean>(false);
const tier2bOptInConfirmed = ref<boolean>(false);

const availableTiersForNewProfile = computed<McpAccessTier[]>(() => {
  if (newProfileKind.value === 'cloud_safe') {
    return [
      'tier0_zero_pii',
      'tier1_anonymized_analytics',
      'tier2_pseudonymized_domain',
      'tier2b_historical_public',
    ];
  }
  return [
    'tier0_zero_pii',
    'tier1_anonymized_analytics',
    'tier2_pseudonymized_domain',
    'tier2b_historical_public',
    'tier3_full_local',
  ];
});

const needsTier2bOptIn = computed(
  () =>
    newProfileKind.value === 'cloud_safe' &&
    newProfileTier.value === 'tier2b_historical_public'
);

const canEnableLocalMediaOnNew = computed(
  () =>
    newProfileKind.value === 'local_only_ollama' &&
    newProfileTier.value === 'tier3_full_local'
);

function onNewProfileKindChange() {
  if (
    newProfileKind.value === 'cloud_safe' &&
    !availableTiersForNewProfile.value.includes(newProfileTier.value)
  ) {
    newProfileTier.value = 'tier0_zero_pii';
  }
  if (!canEnableLocalMediaOnNew.value) {
    newProfileLocalMedia.value = false;
  }
  if (!needsTier2bOptIn.value) {
    tier2bOptInConfirmed.value = false;
  }
}

function tierLabel(tier: string): string {
  switch (tier) {
    case 'tier0_zero_pii':
      return t('mcp_tier_0');
    case 'tier1_anonymized_analytics':
      return t('mcp_tier_1');
    case 'tier2_pseudonymized_domain':
      return t('mcp_tier_2');
    case 'tier2b_historical_public':
      return t('mcp_tier_2b');
    case 'tier3_full_local':
      return t('mcp_tier_3');
    default:
      return tier;
  }
}

function formatTimestamp(iso: string): string {
  try {
    return new Date(iso).toLocaleString();
  } catch {
    return iso;
  }
}

function applyStatus(next: McpServerStatusDto) {
  status.value = next;
  portDraft.value = next.port;
  autoStartDraft.value = next.auto_start_on_launch;
}

async function loadStatus() {
  try {
    const next = await invoke<McpServerStatusDto>('get_mcp_server_status');
    applyStatus(next);
  } catch (err) {
    feedback.value = { type: 'error', text: String(err) };
  }
}

async function loadAuditLog() {
  try {
    auditEntries.value = await invoke<McpAuditEntryDto[]>('list_mcp_audit_log', {
      limit: 100,
    });
  } catch (err) {
    console.warn('Could not load MCP audit log', err);
  }
}

async function saveServerSettings() {
  isBusy.value = true;
  feedback.value = null;
  try {
    const next = await invoke<McpServerStatusDto>('update_mcp_server_settings', {
      port: Number(portDraft.value),
      autoStartOnLaunch: autoStartDraft.value,
    });
    applyStatus(next);
    feedback.value = { type: 'success', text: t('mcp_settings_saved') };
  } catch (err) {
    feedback.value = { type: 'error', text: String(err) };
  } finally {
    isBusy.value = false;
  }
}

async function startServer() {
  isBusy.value = true;
  feedback.value = null;
  try {
    const next = await invoke<McpServerStatusDto>('start_mcp_server');
    applyStatus(next);
    feedback.value = {
      type: 'success',
      text: t('mcp_server_started_msg', { port: next.bound_port ?? next.port }),
    };
  } catch (err) {
    feedback.value = { type: 'error', text: String(err) };
  } finally {
    isBusy.value = false;
  }
}

async function stopServer() {
  isBusy.value = true;
  feedback.value = null;
  try {
    const next = await invoke<McpServerStatusDto>('stop_mcp_server');
    applyStatus(next);
    feedback.value = { type: 'success', text: t('mcp_server_stopped_msg') };
  } catch (err) {
    feedback.value = { type: 'error', text: String(err) };
  } finally {
    isBusy.value = false;
  }
}

async function emergencyStop() {
  isBusy.value = true;
  feedback.value = null;
  try {
    const next = await invoke<McpServerStatusDto>('emergency_stop_mcp_server');
    applyStatus(next);
    feedback.value = { type: 'success', text: t('mcp_emergency_stopped_msg') };
  } catch (err) {
    feedback.value = { type: 'error', text: String(err) };
  } finally {
    isBusy.value = false;
  }
}

async function createProfile() {
  const name = newProfileName.value.trim();
  if (!name) {
    feedback.value = { type: 'error', text: t('mcp_profile_name_required') };
    return;
  }
  if (needsTier2bOptIn.value && !tier2bOptInConfirmed.value) {
    feedback.value = { type: 'error', text: t('mcp_tier2b_optin_required') };
    return;
  }
  isBusy.value = true;
  feedback.value = null;
  try {
    const created = await invoke<McpProfileTokenCreatedDto>(
      'create_mcp_client_profile',
      {
        input: {
          name,
          profile_kind: newProfileKind.value,
          max_tier: newProfileTier.value,
          allow_design_write: newProfileDesignWrite.value,
          allow_research_task_notes: newProfileResearchNotes.value,
          allow_staging_proposals: newProfileStaging.value,
          allow_local_media: canEnableLocalMediaOnNew.value && newProfileLocalMedia.value,
        },
      }
    );
    createdToken.value = created;
    newProfileName.value = '';
    tier2bOptInConfirmed.value = false;
    newProfileLocalMedia.value = false;
    await loadStatus();
  } catch (err) {
    feedback.value = { type: 'error', text: String(err) };
  } finally {
    isBusy.value = false;
  }
}

async function toggleProfileFlag(
  profile: McpClientProfileDto,
  field:
    | 'is_active'
    | 'allow_design_write'
    | 'allow_research_task_notes'
    | 'allow_staging_proposals'
    | 'allow_local_media'
) {
  isBusy.value = true;
  feedback.value = null;
  try {
    await invoke('update_mcp_client_profile', {
      input: {
        id: profile.id,
        name: profile.name,
        max_tier: profile.max_tier,
        allow_design_write:
          field === 'allow_design_write'
            ? !profile.allow_design_write
            : profile.allow_design_write,
        allow_research_task_notes:
          field === 'allow_research_task_notes'
            ? !profile.allow_research_task_notes
            : profile.allow_research_task_notes,
        allow_staging_proposals:
          field === 'allow_staging_proposals'
            ? !profile.allow_staging_proposals
            : profile.allow_staging_proposals,
        allow_local_media:
          field === 'allow_local_media'
            ? !profile.allow_local_media
            : profile.allow_local_media,
        is_active: field === 'is_active' ? !profile.is_active : profile.is_active,
      },
    });
    await loadStatus();
  } catch (err) {
    feedback.value = { type: 'error', text: String(err) };
  } finally {
    isBusy.value = false;
  }
}

async function rotateToken(profileId: string) {
  isBusy.value = true;
  feedback.value = null;
  try {
    createdToken.value = await invoke<McpProfileTokenCreatedDto>(
      'rotate_mcp_client_profile_token',
      { profileId }
    );
    await loadStatus();
  } catch (err) {
    feedback.value = { type: 'error', text: String(err) };
  } finally {
    isBusy.value = false;
  }
}

async function deleteProfile(profileId: string) {
  confirmDeleteProfileId.value = null;
  isBusy.value = true;
  feedback.value = null;
  try {
    const next = await invoke<McpServerStatusDto>('delete_mcp_client_profile', {
      profileId,
    });
    applyStatus(next);
  } catch (err) {
    feedback.value = { type: 'error', text: String(err) };
  } finally {
    isBusy.value = false;
  }
}

async function copyText(text: string, field: 'token' | 'snippet') {
  try {
    await navigator.clipboard.writeText(text);
    copiedField.value = field;
    setTimeout(() => {
      if (copiedField.value === field) copiedField.value = null;
    }, 2000);
  } catch (err) {
    feedback.value = { type: 'error', text: String(err) };
  }
}

async function exportAudit(format: 'json' | 'csv') {
  feedback.value = null;
  try {
    const content = await invoke<string>('export_mcp_audit_log', { format });
    const filePath = await save({
      defaultPath: `lineagegraph-mcp-audit.${format}`,
      filters: [{ name: format.toUpperCase(), extensions: [format] }],
    });
    if (!filePath) return;
    await invoke('save_design_file', { path: filePath, content });
    feedback.value = {
      type: 'success',
      text: t('mcp_audit_exported_msg', { format: format.toUpperCase() }),
    };
  } catch (err) {
    feedback.value = { type: 'error', text: String(err) };
  }
}

async function clearAudit() {
  confirmClearAudit.value = false;
  try {
    await invoke('clear_mcp_audit_log');
    auditEntries.value = [];
    feedback.value = { type: 'success', text: t('mcp_audit_cleared_msg') };
  } catch (err) {
    feedback.value = { type: 'error', text: String(err) };
  }
}

let unlistenStatus: UnlistenFn | null = null;

onMounted(async () => {
  await Promise.all([loadStatus(), loadAuditLog()]);
  try {
    unlistenStatus = await listen<McpServerStatusDto>('mcp://status-changed', (ev) => {
      applyStatus(ev.payload);
      void loadAuditLog();
    });
  } catch {}
});

onBeforeUnmount(() => {
  if (unlistenStatus) unlistenStatus();
});
</script>

<template>
  <div class="mcp-pane">
    <div class="mcp-banner safe">
      <strong>🔌 {{ t('mcp_banner_title') }}</strong>
      <span>{{ t('mcp_banner_desc') }}</span>
    </div>

    <div v-if="feedback" class="mcp-banner" :class="feedback.type === 'error' ? 'err' : 'ok'">
      <span>{{ feedback.type === 'error' ? '⚠️' : '✅' }} {{ feedback.text }}</span>
    </div>

    <!-- 1. Server-Steuerung & manuelle Aktivierung -->
    <div class="settings-section mcp-card">
      <div class="card-head">
        <h3>
          <span class="status-dot" :class="{ active: status?.running }"></span>
          {{ t('mcp_server_title') }}
        </h3>
        <div class="head-actions">
          <button
            v-if="status?.running"
            type="button"
            class="mcp-btn danger"
            :disabled="isBusy"
            @click="emergencyStop"
          >
            ⛔ {{ t('mcp_btn_emergency_stop') }}
          </button>
          <button
            v-if="status?.running"
            type="button"
            class="mcp-btn secondary"
            :disabled="isBusy"
            @click="stopServer"
          >
            {{ t('mcp_btn_stop') }}
          </button>
          <button
            v-else
            type="button"
            class="mcp-btn primary"
            :disabled="isBusy || (status?.active_profile_count ?? 0) === 0"
            @click="startServer"
          >
            ▶ {{ t('mcp_btn_start') }}
          </button>
        </div>
      </div>

      <p class="mcp-muted">
        <template v-if="status?.running">
          {{ t('mcp_status_running', { url: status.endpoint_url }) }}
        </template>
        <template v-else>
          {{ t('mcp_status_stopped') }}
        </template>
      </p>

      <p v-if="!status?.running && (status?.active_profile_count ?? 0) === 0" class="mcp-warn-inline">
        ℹ️ {{ t('mcp_need_profile_hint') }}
      </p>

      <div class="mcp-settings-row">
        <label class="mcp-field">
          <span>{{ t('mcp_port_label') }}</span>
          <input
            v-model.number="portDraft"
            type="number"
            min="1024"
            max="65535"
            class="mcp-input port-input"
            :disabled="isBusy || status?.running"
          />
        </label>

        <label class="mcp-checkbox">
          <input v-model="autoStartDraft" type="checkbox" :disabled="isBusy" />
          <span>{{ t('mcp_autostart_label') }}</span>
        </label>

        <button
          type="button"
          class="mcp-btn secondary"
          :disabled="isBusy"
          @click="saveServerSettings"
        >
          {{ t('mcp_btn_save') }}
        </button>
      </div>
    </div>

    <!-- Einmal-Token-Anzeige -->
    <div v-if="createdToken" class="settings-section mcp-card token-box">
      <div class="card-head">
        <h3>🔑 {{ t('mcp_token_once_title', { name: createdToken.profile.name }) }}</h3>
        <button type="button" class="mcp-btn ghost" @click="createdToken = null">✕</button>
      </div>
      <p class="mcp-warn-inline">⚠️ {{ t('mcp_token_once_warn') }}</p>

      <div class="token-row">
        <code class="token-code">{{ createdToken.plaintext_token }}</code>
        <button
          type="button"
          class="mcp-btn secondary"
          @click="copyText(createdToken.plaintext_token, 'token')"
        >
          {{ copiedField === 'token' ? `✓ ${t('mcp_copied')}` : t('mcp_copy_token') }}
        </button>
      </div>

      <label class="mcp-field snippet-field">
        <span>{{ t('mcp_snippet_label') }}</span>
        <textarea
          class="mcp-textarea"
          readonly
          :value="createdToken.mcp_servers_snippet"
          rows="8"
        ></textarea>
      </label>
      <button
        type="button"
        class="mcp-btn primary"
        @click="copyText(createdToken.mcp_servers_snippet, 'snippet')"
      >
        {{ copiedField === 'snippet' ? `✓ ${t('mcp_copied')}` : t('mcp_copy_snippet') }}
      </button>
    </div>

    <!-- 2. Client-Profile -->
    <div class="settings-section mcp-card">
      <div class="card-head">
        <h3>🛡️ {{ t('mcp_profiles_title') }}</h3>
        <span class="mcp-muted small">{{ t('mcp_profiles_storage_note') }}</span>
      </div>

      <div v-if="status?.profiles.length" class="profile-list">
        <div v-for="p in status.profiles" :key="p.id" class="profile-item" :class="{ inactive: !p.is_active }">
          <div class="profile-main">
            <div class="profile-title-row">
              <strong>{{ p.name }}</strong>
              <span class="badge" :class="p.profile_kind === 'cloud_safe' ? 'cloud' : 'local'">
                {{ p.profile_kind === 'cloud_safe' ? t('mcp_kind_cloud') : t('mcp_kind_local') }}
              </span>
              <span class="badge tier">{{ tierLabel(p.max_tier) }}</span>
              <span v-if="!p.is_active" class="badge off">{{ t('mcp_profile_inactive') }}</span>
            </div>
            <div class="profile-meta">
              <code>{{ p.token_prefix }}…</code>
              <span>·</span>
              <label class="inline-check">
                <input
                  type="checkbox"
                  :checked="p.allow_design_write"
                  :disabled="isBusy"
                  @change="toggleProfileFlag(p, 'allow_design_write')"
                />
                {{ t('mcp_cap_design_write') }}
              </label>
              <span>·</span>
              <label class="inline-check">
                <input
                  type="checkbox"
                  :checked="p.allow_research_task_notes"
                  :disabled="isBusy"
                  @change="toggleProfileFlag(p, 'allow_research_task_notes')"
                />
                {{ t('mcp_cap_research_notes') }}
              </label>
              <span>·</span>
              <label class="inline-check">
                <input
                  type="checkbox"
                  :checked="p.allow_staging_proposals"
                  :disabled="isBusy"
                  @change="toggleProfileFlag(p, 'allow_staging_proposals')"
                />
                {{ t('mcp_cap_staging') }}
              </label>
              <template v-if="p.profile_kind === 'local_only_ollama' && p.max_tier === 'tier3_full_local'">
                <span>·</span>
                <label class="inline-check">
                  <input
                    type="checkbox"
                    :checked="p.allow_local_media"
                    :disabled="isBusy"
                    @change="toggleProfileFlag(p, 'allow_local_media')"
                  />
                  {{ t('mcp_cap_local_media') }}
                </label>
              </template>
              <span>·</span>
              <label class="inline-check">
                <input
                  type="checkbox"
                  :checked="p.is_active"
                  :disabled="isBusy"
                  @change="toggleProfileFlag(p, 'is_active')"
                />
                {{ t('mcp_profile_active') }}
              </label>
            </div>
          </div>

          <div class="profile-actions">
            <button
              type="button"
              class="mcp-btn ghost"
              :disabled="isBusy"
              @click="rotateToken(p.id)"
            >
              🔄 {{ t('mcp_btn_rotate') }}
            </button>
            <template v-if="confirmDeleteProfileId === p.id">
              <button
                type="button"
                class="mcp-btn danger"
                :disabled="isBusy"
                @click="deleteProfile(p.id)"
              >
                {{ t('mcp_btn_confirm_delete') }}
              </button>
              <button
                type="button"
                class="mcp-btn ghost"
                @click="confirmDeleteProfileId = null"
              >
                {{ t('cancel') }}
              </button>
            </template>
            <button
              v-else
              type="button"
              class="mcp-btn danger-ghost"
              :disabled="isBusy"
              @click="confirmDeleteProfileId = p.id"
            >
              🗑️
            </button>
          </div>
        </div>
      </div>
      <p v-else class="mcp-muted">{{ t('mcp_profiles_empty') }}</p>

      <form class="create-profile-form" @submit.prevent="createProfile">
        <h4>{{ t('mcp_profile_create_title') }}</h4>
        <div class="form-grid">
          <input
            v-model="newProfileName"
            type="text"
            class="mcp-input"
            :placeholder="t('mcp_profile_name_placeholder')"
            :disabled="isBusy"
          />
          <select
            v-model="newProfileKind"
            class="mcp-select"
            :disabled="isBusy"
            @change="onNewProfileKindChange"
          >
            <option value="cloud_safe">{{ t('mcp_kind_cloud') }}</option>
            <option value="local_only_ollama">{{ t('mcp_kind_local') }}</option>
          </select>
          <select v-model="newProfileTier" class="mcp-select" :disabled="isBusy" @change="onNewProfileKindChange">
            <option v-for="tier in availableTiersForNewProfile" :key="tier" :value="tier">
              {{ tierLabel(tier) }}
            </option>
          </select>
        </div>
        <label v-if="needsTier2bOptIn" class="mcp-banner err" style="cursor: pointer;">
          <span style="display:flex;align-items:center;gap:6px;">
            <input v-model="tier2bOptInConfirmed" type="checkbox" :disabled="isBusy" />
            <span>{{ t('mcp_tier2b_optin_label') }}</span>
          </span>
        </label>
        <div class="form-footer">
          <div class="head-actions">
            <label class="mcp-checkbox">
              <input v-model="newProfileDesignWrite" type="checkbox" :disabled="isBusy" />
              <span>{{ t('mcp_cap_design_write') }}</span>
            </label>
            <label class="mcp-checkbox">
              <input v-model="newProfileResearchNotes" type="checkbox" :disabled="isBusy" />
              <span>{{ t('mcp_cap_research_notes') }}</span>
            </label>
            <label class="mcp-checkbox">
              <input v-model="newProfileStaging" type="checkbox" :disabled="isBusy" />
              <span>{{ t('mcp_cap_staging') }}</span>
            </label>
            <label v-if="canEnableLocalMediaOnNew" class="mcp-checkbox">
              <input v-model="newProfileLocalMedia" type="checkbox" :disabled="isBusy" />
              <span>{{ t('mcp_cap_local_media') }}</span>
            </label>
          </div>
          <button
            type="submit"
            class="mcp-btn primary"
            :disabled="isBusy || !newProfileName.trim() || (needsTier2bOptIn && !tier2bOptInConfirmed)"
          >
            + {{ t('mcp_btn_create_profile') }}
          </button>
        </div>
      </form>
    </div>

    <!-- 3. Audit-Log -->
    <div class="settings-section mcp-card">
      <div class="card-head">
        <h3>📋 {{ t('mcp_audit_title') }}</h3>
        <div class="head-actions">
          <button type="button" class="mcp-btn ghost" @click="loadAuditLog">
            🔄 {{ t('mcp_btn_refresh') }}
          </button>
          <button type="button" class="mcp-btn secondary" @click="exportAudit('json')">
            JSON
          </button>
          <button type="button" class="mcp-btn secondary" @click="exportAudit('csv')">
            CSV
          </button>
          <template v-if="confirmClearAudit">
            <button type="button" class="mcp-btn danger" @click="clearAudit">
              {{ t('mcp_btn_confirm_clear') }}
            </button>
            <button type="button" class="mcp-btn ghost" @click="confirmClearAudit = false">
              {{ t('cancel') }}
            </button>
          </template>
          <button
            v-else
            type="button"
            class="mcp-btn danger-ghost"
            :disabled="auditEntries.length === 0"
            @click="confirmClearAudit = true"
          >
            {{ t('mcp_btn_clear_audit') }}
          </button>
        </div>
      </div>

      <div v-if="auditEntries.length" class="audit-table-wrap">
        <table class="audit-table">
          <thead>
            <tr>
              <th>{{ t('mcp_audit_col_time') }}</th>
              <th>{{ t('mcp_audit_col_client') }}</th>
              <th>{{ t('mcp_audit_col_tool') }}</th>
              <th>{{ t('mcp_audit_col_tier') }}</th>
              <th>{{ t('mcp_audit_col_counts') }}</th>
              <th>{{ t('mcp_audit_col_status') }}</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="e in auditEntries" :key="e.id">
              <td>{{ formatTimestamp(e.timestamp) }}</td>
              <td>{{ e.client_profile_name }}</td>
              <td><code>{{ e.tool_name }}</code></td>
              <td>{{ tierLabel(e.tier_used) }}</td>
              <td>{{ e.records_returned }} / {{ e.redacted_living_count + e.redacted_resn_count }}</td>
              <td>
                <span class="badge" :class="e.status === 'ok' ? 'ok' : 'err'">
                  {{ e.status }}
                </span>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
      <p v-else class="mcp-muted">{{ t('mcp_audit_empty') }}</p>
    </div>
  </div>
</template>

<style scoped>
.mcp-pane {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.mcp-banner {
  display: flex;
  flex-direction: column;
  gap: 3px;
  padding: 10px 12px;
  border-radius: 8px;
  font-size: 12px;
  border: 1px solid #cbd5e1;
  background: #f8fafc;
}

.mcp-banner.safe {
  border-color: #bfdbfe;
  background: #eff6ff;
  color: #1e3a8a;
}

.mcp-banner.ok {
  border-color: #bbf7d0;
  background: #f0fdf4;
  color: #166534;
}

.mcp-banner.err {
  border-color: #fecaca;
  background: #fef2f2;
  color: #991b1b;
}

.mcp-card {
  border: 1px solid #e2e8f0;
  border-radius: 10px;
  padding: 14px;
  background: #ffffff;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.token-box {
  border-color: #f59e0b;
  background: #fffbeb;
}

.card-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  flex-wrap: wrap;
}

.card-head h3 {
  margin: 0;
  font-size: 14px;
  display: flex;
  align-items: center;
  gap: 8px;
}

.head-actions {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
}

.status-dot {
  width: 9px;
  height: 9px;
  border-radius: 50%;
  background: #94a3b8;
  display: inline-block;
}

.status-dot.active {
  background: #16a34a;
  box-shadow: 0 0 0 3px rgba(22, 163, 74, 0.2);
}

.mcp-muted {
  margin: 0;
  font-size: 12px;
  color: #475569;
}

.mcp-muted.small {
  font-size: 11px;
}

.mcp-warn-inline {
  margin: 0;
  font-size: 11.5px;
  color: #b45309;
  font-weight: 500;
}

.mcp-settings-row {
  display: flex;
  align-items: flex-end;
  gap: 14px;
  flex-wrap: wrap;
}

.mcp-field {
  display: flex;
  flex-direction: column;
  gap: 4px;
  font-size: 11.5px;
  font-weight: 600;
  color: #334155;
}

.mcp-input,
.mcp-select,
.mcp-textarea {
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  padding: 6px 8px;
  font-size: 12px;
  background: #ffffff;
  color: #0f172a;
}

.port-input {
  width: 100px;
}

.mcp-textarea {
  font-family: monospace;
  font-size: 11.5px;
  width: 100%;
  box-sizing: border-box;
}

.mcp-checkbox {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  color: #334155;
  cursor: pointer;
}

.token-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.token-code {
  flex: 1;
  padding: 6px 8px;
  background: #ffffff;
  border: 1px solid #fcd34d;
  border-radius: 6px;
  font-size: 11.5px;
  word-break: break-all;
}

.profile-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.profile-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 10px;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  background: #f8fafc;
}

.profile-item.inactive {
  opacity: 0.65;
}

.profile-main {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
}

.profile-title-row {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
  font-size: 13px;
}

.profile-meta {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
  font-size: 11.5px;
  color: #475569;
}

.inline-check {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  cursor: pointer;
}

.profile-actions {
  display: flex;
  align-items: center;
  gap: 6px;
}

.create-profile-form {
  border-top: 1px solid #e2e8f0;
  padding-top: 10px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.create-profile-form h4 {
  margin: 0;
  font-size: 12.5px;
  color: #334155;
}

.form-grid {
  display: grid;
  grid-template-columns: 1.4fr 1fr 1fr;
  gap: 8px;
}

.form-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  flex-wrap: wrap;
}

.badge {
  font-size: 10.5px;
  font-weight: 700;
  padding: 2px 7px;
  border-radius: 999px;
}

.badge.cloud {
  background: #e0f2fe;
  color: #0369a1;
}

.badge.local {
  background: #f3e8ff;
  color: #6b21a8;
}

.badge.tier {
  background: #e2e8f0;
  color: #334155;
}

.badge.off {
  background: #fee2e2;
  color: #991b1b;
}

.badge.ok {
  background: #dcfce7;
  color: #166534;
}

.badge.err {
  background: #fee2e2;
  color: #991b1b;
}

.audit-table-wrap {
  max-height: 240px;
  overflow: auto;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
}

.audit-table {
  width: 100%;
  border-collapse: collapse;
  font-size: 11.5px;
}

.audit-table th,
.audit-table td {
  padding: 6px 8px;
  border-bottom: 1px solid #e2e8f0;
  text-align: left;
  white-space: nowrap;
}

.audit-table th {
  position: sticky;
  top: 0;
  background: #f1f5f9;
  font-weight: 600;
}

.mcp-btn {
  padding: 6px 11px;
  border-radius: 6px;
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
  border: 1px solid transparent;
  white-space: nowrap;
}

.mcp-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.mcp-btn.primary {
  background: #2563eb;
  color: #ffffff;
}

.mcp-btn.primary:hover:not(:disabled) {
  background: #1d4ed8;
}

.mcp-btn.secondary {
  background: #ffffff;
  color: #0f172a;
  border-color: #cbd5e1;
}

.mcp-btn.secondary:hover:not(:disabled) {
  background: #f1f5f9;
}

.mcp-btn.ghost {
  background: transparent;
  color: #334155;
  border-color: #e2e8f0;
}

.mcp-btn.ghost:hover:not(:disabled) {
  background: #f1f5f9;
}

.mcp-btn.danger {
  background: #dc2626;
  color: #ffffff;
}

.mcp-btn.danger:hover:not(:disabled) {
  background: #b91c1c;
}

.mcp-btn.danger-ghost {
  background: transparent;
  color: #b91c1c;
  border-color: #fecaca;
}

.mcp-btn.danger-ghost:hover:not(:disabled) {
  background: #fef2f2;
}
</style>
