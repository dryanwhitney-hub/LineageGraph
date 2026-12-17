<script setup lang="ts">
import { ref, computed } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { useI18n } from 'vue-i18n';
import DateInput from '../common/DateInput.vue';
import { formatDisplayDate } from '../../composables/useDateFormat';
import { sanitizeGedcomHtml } from '../../utils/sanitizeGedcomHtml';
import type {
  Person,
  PersonDetails,
  StructuredEventDto,
  AssociationDto,
  ExternalIdDto,
} from '../../composables/usePersons';

const props = defineProps<{
  mode: 'timeline' | 'notes_asso';
  person: Person;
  details: PersonDetails;
  isEditing: boolean;
  allPersons: Person[];
}>();

const emit = defineEmits<{
  'jump-to': [personId: string];
  'refresh-details': [];
}>();

const { t } = useI18n();

// --- Event / Fakt / NO hinzufügen ---
const isEventFormOpen = ref(false);
const evKind = ref<'event' | 'attribute' | 'non_event'>('event');
const evTag = ref('EVEN');
const evType = ref('');
const evValue = ref('');
const evDate = ref('');
const evPlace = ref('');
const evCause = ref('');
const evNotes = ref('');
const isSaving = ref(false);
const formError = ref('');

const EVENT_TAG_OPTIONS = [
  { tag: 'EVEN', kind: 'event' as const },
  { tag: 'BIRT', kind: 'event' as const },
  { tag: 'CHR', kind: 'event' as const },
  { tag: 'BAPM', kind: 'event' as const },
  { tag: 'CONF', kind: 'event' as const },
  { tag: 'GRAD', kind: 'event' as const },
  { tag: 'EMIG', kind: 'event' as const },
  { tag: 'IMMI', kind: 'event' as const },
  { tag: 'NATU', kind: 'event' as const },
  { tag: 'CENS', kind: 'event' as const },
  { tag: 'RETI', kind: 'event' as const },
  { tag: 'WILL', kind: 'event' as const },
  { tag: 'DEAT', kind: 'event' as const },
  { tag: 'BURI', kind: 'event' as const },
  { tag: 'CREM', kind: 'event' as const },
  { tag: 'OCCU', kind: 'attribute' as const },
  { tag: 'RESI', kind: 'attribute' as const },
  { tag: 'EDUC', kind: 'attribute' as const },
  { tag: 'RELI', kind: 'attribute' as const },
  { tag: 'TITL', kind: 'attribute' as const },
  { tag: 'NATI', kind: 'attribute' as const },
  { tag: 'IDNO', kind: 'attribute' as const },
  { tag: 'FACT', kind: 'attribute' as const },
  { tag: 'MARR', kind: 'non_event' as const },
  { tag: 'CHIL', kind: 'non_event' as const },
];

const timelineEvents = computed<StructuredEventDto[]>(() => {
  return (props.details.events || []).filter(e => e.event_kind !== 'non_event');
});

const nonEvents = computed<StructuredEventDto[]>(() => {
  return (props.details.events || []).filter(e => e.event_kind === 'non_event');
});

function getTagLabel(tag: string, kind: string): string {
  const key = kind === 'non_event' ? `ged_no_${tag.toLowerCase()}` : `ged_tag_${tag.toLowerCase()}`;
  const translated = t(key);
  if (translated && translated !== key) return translated;
  return kind === 'non_event' ? `NO ${tag}` : tag;
}

function getTagIcon(tag: string, kind: string): string {
  if (kind === 'non_event') return '⊘';
  switch (tag) {
    case 'BIRT': return '★';
    case 'CHR':
    case 'BAPM': return '💧';
    case 'CONF':
    case 'FCOM':
    case 'RELI': return '⛪';
    case 'MARR': return '⚭';
    case 'ENGA': return '💍';
    case 'DIV': return '⚮';
    case 'DEAT': return '†';
    case 'BURI':
    case 'CREM': return '🪦';
    case 'OCCU': return '💼';
    case 'RESI': return '🏠';
    case 'EDUC':
    case 'GRAD': return '🎓';
    case 'EMIG':
    case 'IMMI': return '🚢';
    case 'TITL': return '🎖️';
    case 'FACT': return '🏷️';
    default: return '📌';
  }
}

function formatRestrictionTooltip(resn?: string | null): string {
  if (!resn) return '';
  const tokens = resn
    .split(',')
    .map(s => s.trim().toUpperCase())
    .filter(Boolean);
  const lines: string[] = [];
  if (tokens.includes('LOCKED')) lines.push(`🔐 ${t('ged_resn_locked')}: ${t('ged_resn_locked_tooltip')}`);
  if (tokens.includes('CONFIDENTIAL')) lines.push(`🛡️ ${t('ged_resn_confidential')}: ${t('ged_resn_confidential_tooltip')}`);
  if (tokens.includes('PRIVACY')) lines.push(`🔒 ${t('ged_resn_privacy')}: ${t('ged_resn_privacy_tooltip')}`);
  return lines.join('\n') || resn;
}

function getRoleLabel(role?: string | null, phrase?: string | null): string {
  if (!role && phrase) return phrase;
  if (!role) return '—';
  if (role === 'OTHER' && phrase) return phrase;
  const key = `ged_role_${role.toLowerCase()}`;
  const translated = t(key);
  if (translated && translated !== key) return phrase ? `${translated} (${phrase})` : translated;
  return phrase ? `${role} (${phrase})` : role;
}

function onSelectEventPreset(val: string) {
  const [kind, tag] = val.split(':');
  evKind.value = (kind as 'event' | 'attribute' | 'non_event') || 'event';
  evTag.value = tag || 'EVEN';
}

async function saveNewEvent() {
  formError.value = '';
  isSaving.value = true;
  try {
    await invoke('upsert_person_event', {
      personId: props.person.id,
      event: {
        id: '',
        owner_id: props.person.id,
        owner_type: 'INDI',
        tag: evTag.value,
        event_kind: evKind.value,
        event_type: evType.value.trim() || null,
        value_text: evValue.value.trim() || null,
        date_str: evDate.value.trim() || null,
        sort_date: null,
        date_time: null,
        place: evPlace.value.trim() || null,
        place_lat: null,
        place_lng: null,
        cause: evCause.value.trim() || null,
        age: null,
        agency: null,
        restriction: null,
        notes: evNotes.value.trim() || null,
      },
    });
    isEventFormOpen.value = false;
    evType.value = '';
    evValue.value = '';
    evDate.value = '';
    evPlace.value = '';
    evCause.value = '';
    evNotes.value = '';
    emit('refresh-details');
  } catch (e) {
    formError.value = String(e);
  } finally {
    isSaving.value = false;
  }
}

async function removeEvent(eventId: string) {
  try {
    await invoke('delete_person_event', { eventId });
    emit('refresh-details');
  } catch (e) {
    formError.value = String(e);
  }
}

// --- Externe ID hinzufügen ---
const isExidFormOpen = ref(false);
const exidKind = ref('EXID');
const exidValue = ref('');
const exidTypeUri = ref('');

function buildExidHref(ext: ExternalIdDto): string | null {
  if (!ext.type_uri) return null;
  const u = ext.type_uri.trim();
  if (!u.startsWith('http://') && !u.startsWith('https://')) return null;
  if (u.endsWith('/') || u.endsWith('=')) return `${u}${encodeURIComponent(ext.value)}`;
  return u;
}

async function saveNewExid() {
  if (!exidValue.value.trim()) return;
  isSaving.value = true;
  formError.value = '';
  try {
    await invoke('upsert_person_external_id', {
      personId: props.person.id,
      externalId: {
        id: '',
        kind: exidKind.value,
        value: exidValue.value.trim(),
        type_uri: exidTypeUri.value.trim() || null,
      },
    });
    isExidFormOpen.value = false;
    exidValue.value = '';
    exidTypeUri.value = '';
    emit('refresh-details');
  } catch (e) {
    formError.value = String(e);
  } finally {
    isSaving.value = false;
  }
}

async function removeExid(externalId: string) {
  try {
    await invoke('delete_person_external_id', { externalId });
    emit('refresh-details');
  } catch (e) {
    formError.value = String(e);
  }
}

// --- Assoziation hinzufügen ---
const isAssoFormOpen = ref(false);
const assoTargetId = ref('');
const assoSearch = ref('');
const assoRole = ref('GODP');
const assoRolePhrase = ref('');
const assoNotes = ref('');

const assoCandidates = computed(() => {
  const q = assoSearch.value.trim().toLowerCase();
  let list = props.allPersons.filter(p => p.id !== props.person.id);
  if (q) {
    list = list.filter(
      p =>
        p.id.toLowerCase().includes(q) ||
        (p.surname || '').toLowerCase().includes(q) ||
        (p.given_name || '').toLowerCase().includes(q)
    );
  }
  return list.slice(0, 30);
});

async function saveNewAssociation() {
  if (!assoTargetId.value && !assoRolePhrase.value.trim()) return;
  isSaving.value = true;
  formError.value = '';
  try {
    await invoke('upsert_person_association', {
      personId: props.person.id,
      association: {
        id: '',
        event_id: null,
        event_tag: null,
        target_person_id: assoTargetId.value || null,
        target_person_name: null,
        target_phrase: assoTargetId.value ? null : assoSearch.value.trim() || null,
        role: assoRole.value,
        role_phrase: assoRolePhrase.value.trim() || null,
        notes: assoNotes.value.trim() || null,
      } as AssociationDto,
    });
    isAssoFormOpen.value = false;
    assoTargetId.value = '';
    assoSearch.value = '';
    assoRolePhrase.value = '';
    assoNotes.value = '';
    emit('refresh-details');
  } catch (e) {
    formError.value = String(e);
  } finally {
    isSaving.value = false;
  }
}

async function removeAssociation(associationId: string) {
  try {
    await invoke('delete_person_association', { associationId });
    emit('refresh-details');
  } catch (e) {
    formError.value = String(e);
  }
}

// --- Notiz-HTML Rendering ---
const isHtmlNote = computed(() => {
  return (props.details.note_mime || '').toLowerCase() === 'text/html';
});

const renderedNotesHtml = computed(() => {
  return (props.details.notes || []).map(n => sanitizeGedcomHtml(n));
});
</script>

<template>
  <div class="ged7-tab-content">
    <div v-if="formError" class="ged7-error">⚠️ {{ formError }}</div>

    <!-- TAB 2: LEBENSLAUF, FAKTEN & EXTERNE IDS -->
    <template v-if="mode === 'timeline'">
      <div class="ged7-section-header">
        <h3>📅 {{ t('drawer_tab_timeline') }} ({{ timelineEvents.length }})</h3>
        <button
          v-if="isEditing"
          type="button"
          class="btn-ged7-add"
          @click="isEventFormOpen = !isEventFormOpen"
        >
          {{ isEventFormOpen ? '✕' : '+ ' + t('ged7_add_event_btn') }}
        </button>
      </div>

      <!-- Inline-Formular: Neues Ereignis / Attribut / NO -->
      <div v-if="isEditing && isEventFormOpen" class="ged7-inline-form">
        <label class="ged7-field-label">{{ t('ged7_event_tag_label') }}</label>
        <select
          class="ged7-input"
          :value="`${evKind}:${evTag}`"
          @change="onSelectEventPreset(($event.target as HTMLSelectElement).value)"
        >
          <option
            v-for="opt in EVENT_TAG_OPTIONS"
            :key="opt.kind + ':' + opt.tag"
            :value="`${opt.kind}:${opt.tag}`"
          >
            {{ getTagIcon(opt.tag, opt.kind) }} {{ getTagLabel(opt.tag, opt.kind) }} ({{ opt.tag }})
          </option>
        </select>

        <template v-if="evKind !== 'non_event'">
          <label class="ged7-field-label">{{ t('ged7_event_type_label') }}</label>
          <input v-model="evType" class="ged7-input" :placeholder="t('ged7_event_type_placeholder')" />

          <label class="ged7-field-label">{{ t('ged7_event_value_label') }}</label>
          <input v-model="evValue" class="ged7-input" :placeholder="t('ged7_event_value_placeholder')" />
        </template>

        <div class="ged7-grid-2">
          <div>
            <label class="ged7-field-label">{{ t('ged7_date_label') }}</label>
            <DateInput v-model="evDate" class="w-100" />
          </div>
          <div>
            <label class="ged7-field-label">{{ t('ged7_place_label') }}</label>
            <input v-model="evPlace" class="ged7-input" />
          </div>
        </div>

        <template v-if="evKind === 'event'">
          <label class="ged7-field-label">{{ t('ged7_cause_label') }}</label>
          <input v-model="evCause" class="ged7-input" />
        </template>

        <label class="ged7-field-label">{{ t('section_notes') }}</label>
        <textarea v-model="evNotes" rows="2" class="ged7-input"></textarea>

        <div class="ged7-form-actions">
          <button type="button" class="btn-ged7-save" :disabled="isSaving" @click="saveNewEvent">
            💾 {{ t('save_btn') }}
          </button>
          <button type="button" class="btn-ged7-cancel" @click="isEventFormOpen = false">
            {{ t('gedcom_import_btn_cancel') }}
          </button>
        </div>
      </div>

      <!-- Chronologische Timeline -->
      <div v-if="timelineEvents.length > 0" class="ged7-timeline">
        <div v-for="ev in timelineEvents" :key="ev.id" class="ged7-timeline-card">
          <div class="ged7-card-top">
            <div class="ged7-card-title-group">
              <span class="ged7-icon">{{ getTagIcon(ev.tag, ev.event_kind) }}</span>
              <strong>{{ getTagLabel(ev.tag, ev.event_kind) }}</strong>
              <span v-if="ev.event_type" class="ged7-type-badge">{{ ev.event_type }}</span>
              <span v-if="ev.owner_type === 'FAM'" class="ged7-fam-badge">FAM</span>
              <span
                v-if="ev.restriction"
                class="ged7-resn-mini"
                :data-tooltip="formatRestrictionTooltip(ev.restriction)"
              >
                🔒 {{ ev.restriction }}
              </span>
            </div>
            <button
              v-if="isEditing"
              type="button"
              class="btn-ged7-del"
              @click="removeEvent(ev.id)"
              :data-tooltip="t('delete_person_btn')"
            >
              ✕
            </button>
          </div>
          <div v-if="ev.value_text" class="ged7-card-value">{{ ev.value_text }}</div>
          <div class="ged7-card-meta">
            <span v-if="ev.date_str">📅 {{ formatDisplayDate(ev.date_str) }}<template v-if="ev.date_time"> {{ ev.date_time }}</template></span>
            <span v-if="ev.place">📍 {{ ev.place }}</span>
            <a
              v-if="ev.place_lat != null && ev.place_lng != null"
              :href="`https://www.openstreetmap.org/?mlat=${ev.place_lat}&mlon=${ev.place_lng}#map=13/${ev.place_lat}/${ev.place_lng}`"
              target="_blank"
              rel="noopener noreferrer"
              class="ged7-map-link"
              :data-tooltip="`${ev.place_lat.toFixed(4)}, ${ev.place_lng.toFixed(4)}`"
            >
              🗺️ Karte ↗
            </a>
          </div>
          <div v-if="ev.cause || ev.age || ev.agency" class="ged7-card-submeta">
            <span v-if="ev.cause">{{ t('ged7_cause_label') }}: {{ ev.cause }}</span>
            <span v-if="ev.age">Alter: {{ ev.age }}</span>
            <span v-if="ev.agency">{{ ev.agency }}</span>
          </div>
          <div v-if="ev.notes" class="ged7-card-note">{{ ev.notes }}</div>
        </div>
      </div>
      <p v-else class="ged7-empty">{{ t('ged7_no_events') }}</p>

      <!-- Negativ-Fakten (NO) -->
      <div v-if="nonEvents.length > 0" class="ged7-subblock">
        <h4>⊘ {{ t('ged7_non_events_title') }}</h4>
        <div class="ged7-chip-list">
          <span v-for="ne in nonEvents" :key="ne.id" class="ged7-no-chip">
            ⊘ {{ getTagLabel(ne.tag, 'non_event') }}
            <template v-if="ne.date_str"> ({{ formatDisplayDate(ne.date_str) }})</template>
            <button v-if="isEditing" type="button" class="ged7-chip-del" @click="removeEvent(ne.id)">✕</button>
          </span>
        </div>
      </div>

      <!-- Externe IDs (EXID / REFN) -->
      <div class="ged7-subblock">
        <div class="ged7-section-header">
          <h4>🔗 {{ t('ged7_exid_title') }} ({{ (details.external_ids || []).length }})</h4>
          <button
            v-if="isEditing"
            type="button"
            class="btn-ged7-add"
            @click="isExidFormOpen = !isExidFormOpen"
          >
            {{ isExidFormOpen ? '✕' : '+' }}
          </button>
        </div>

        <div v-if="isEditing && isExidFormOpen" class="ged7-inline-form">
          <div class="ged7-grid-2">
            <select v-model="exidKind" class="ged7-input">
              <option value="EXID">EXID</option>
              <option value="REFN">REFN</option>
            </select>
            <input v-model="exidValue" class="ged7-input" placeholder="ID / Wert (z. B. Q42)" />
          </div>
          <input v-model="exidTypeUri" class="ged7-input" placeholder="TYPE / URI (z. B. https://www.wikidata.org/entity/)" />
          <div class="ged7-form-actions">
            <button type="button" class="btn-ged7-save" :disabled="isSaving" @click="saveNewExid">💾 {{ t('save_btn') }}</button>
          </div>
        </div>

        <div v-if="(details.external_ids || []).length > 0" class="ged7-exid-list">
          <div v-for="ext in details.external_ids" :key="ext.id" class="ged7-exid-row">
            <span class="ged7-type-badge">{{ ext.kind }}</span>
            <a
              v-if="buildExidHref(ext)"
              :href="buildExidHref(ext)!"
              target="_blank"
              rel="noopener noreferrer"
              class="ged7-exid-link"
            >
              {{ ext.value }} ↗
            </a>
            <code v-else class="ged7-exid-code">{{ ext.value }}</code>
            <span v-if="ext.type_uri && !buildExidHref(ext)" class="ged7-exid-type">({{ ext.type_uri }})</span>
            <button v-if="isEditing" type="button" class="btn-ged7-del" @click="removeExid(ext.id)">✕</button>
          </div>
        </div>
        <p v-else class="ged7-empty">—</p>
      </div>
    </template>

    <!-- TAB 3: ASSOZIATIONEN & NOTIZEN -->
    <template v-else-if="mode === 'notes_asso'">
      <div class="ged7-section-header">
        <h3>🤝 {{ t('ged7_asso_title') }} ({{ (details.associations || []).length }})</h3>
        <button
          v-if="isEditing"
          type="button"
          class="btn-ged7-add"
          @click="isAssoFormOpen = !isAssoFormOpen"
        >
          {{ isAssoFormOpen ? '✕' : '+ ' + t('ged7_add_asso_btn') }}
        </button>
      </div>

      <div v-if="isEditing && isAssoFormOpen" class="ged7-inline-form">
        <label class="ged7-field-label">{{ t('ged7_asso_role_label') }}</label>
        <select v-model="assoRole" class="ged7-input">
          <option value="GODP">{{ getRoleLabel('GODP') }}</option>
          <option value="WITN">{{ getRoleLabel('WITN') }}</option>
          <option value="CLERGY">{{ getRoleLabel('CLERGY') }}</option>
          <option value="OFFICIATOR">{{ getRoleLabel('OFFICIATOR') }}</option>
          <option value="FRIEND">{{ getRoleLabel('FRIEND') }}</option>
          <option value="NGHBR">{{ getRoleLabel('NGHBR') }}</option>
          <option value="OTHER">{{ getRoleLabel('OTHER') }}</option>
        </select>
        <input v-if="assoRole === 'OTHER'" v-model="assoRolePhrase" class="ged7-input" :placeholder="t('ged7_asso_phrase_placeholder')" />

        <label class="ged7-field-label">{{ t('ged7_asso_target_label') }}</label>
        <input v-model="assoSearch" class="ged7-input" :placeholder="t('details_search_person_placeholder')" />
        <select v-model="assoTargetId" class="ged7-input" size="4">
          <option value="">— {{ t('ged7_asso_unlinked_option') }} —</option>
          <option v-for="cand in assoCandidates" :key="cand.id" :value="cand.id">
            {{ cand.surname || 'N.N.' }}, {{ cand.given_name || 'N.N.' }} ({{ cand.id }})
          </option>
        </select>
        <input v-model="assoNotes" class="ged7-input" :placeholder="t('section_notes')" />
        <div class="ged7-form-actions">
          <button type="button" class="btn-ged7-save" :disabled="isSaving" @click="saveNewAssociation">
            💾 {{ t('save_btn') }}
          </button>
        </div>
      </div>

      <div v-if="(details.associations || []).length > 0" class="ged7-asso-list">
        <div v-for="a in details.associations" :key="a.id" class="ged7-asso-card">
          <div class="ged7-card-top">
            <div class="ged7-card-title-group">
              <span class="ged7-role-badge">{{ getRoleLabel(a.role, a.role_phrase) }}</span>
              <button
                v-if="a.target_person_id"
                type="button"
                class="ged7-person-jump"
                @click="emit('jump-to', a.target_person_id)"
              >
                {{ a.target_person_name || a.target_person_id }} ↪
              </button>
              <span v-else>{{ a.target_phrase || '—' }}</span>
            </div>
            <button v-if="isEditing" type="button" class="btn-ged7-del" @click="removeAssociation(a.id)">✕</button>
          </div>
          <div v-if="a.event_tag" class="ged7-card-submeta">
            {{ t('ged7_asso_event_context') }}: {{ getTagLabel(a.event_tag, 'event') }}
          </div>
          <div v-if="a.notes" class="ged7-card-note">{{ a.notes }}</div>
        </div>
      </div>
      <p v-else class="ged7-empty">{{ t('ged7_no_associations') }}</p>

      <!-- Notizen (inkl. bereinigtem GEDCOM-7.0 text/html Rendering) -->
      <div class="ged7-subblock">
        <div class="ged7-section-header">
          <h3>📝 {{ t('section_notes') }}</h3>
          <div class="ged7-note-badges">
            <span v-if="details.note_mime" class="ged7-type-badge">{{ details.note_mime }}</span>
            <span v-if="details.note_lang" class="ged7-fam-badge">{{ details.note_lang }}</span>
          </div>
        </div>

        <div v-if="details.notes && details.notes.length > 0" class="ged7-notes-box">
          <template v-if="isHtmlNote">
            <div
              v-for="(html, idx) in renderedNotesHtml"
              :key="idx"
              class="ged7-note-item ged7-html-note"
              v-html="html"
            ></div>
          </template>
          <template v-else>
            <div v-for="(note, idx) in details.notes" :key="idx" class="ged7-note-item ged7-plain-note">
              {{ note }}
            </div>
          </template>
        </div>
        <p v-else class="ged7-empty">—</p>
      </div>
    </template>
  </div>
</template>

<style scoped>
.ged7-tab-content {
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.ged7-error {
  padding: 6px 10px;
  border-radius: 6px;
  background: #fef2f2;
  border: 1px solid #fecaca;
  color: #991b1b;
  font-size: 0.78rem;
}
.ged7-section-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}
.ged7-section-header h3,
.ged7-subblock h4 {
  margin: 0;
  font-size: 0.88rem;
  color: #1e293b;
}
.btn-ged7-add {
  background: #eff6ff;
  border: 1px solid #bfdbfe;
  color: #1d4ed8;
  border-radius: 5px;
  padding: 3px 8px;
  font-size: 0.75rem;
  font-weight: 600;
  cursor: pointer;
}
.btn-ged7-add:hover {
  background: #dbeafe;
}
.ged7-inline-form {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 10px;
  background: #f8fafc;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
}
.ged7-field-label {
  font-size: 0.74rem;
  font-weight: 600;
  color: #475569;
}
.ged7-input {
  width: 100%;
  padding: 5px 8px;
  border: 1px solid #cbd5e1;
  border-radius: 4px;
  font-size: 0.8rem;
  box-sizing: border-box;
  background: #ffffff;
}
.ged7-grid-2 {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 6px;
}
.ged7-form-actions {
  display: flex;
  gap: 6px;
  margin-top: 4px;
}
.btn-ged7-save {
  background: #2563eb;
  color: #ffffff;
  border: none;
  border-radius: 4px;
  padding: 5px 10px;
  font-size: 0.78rem;
  font-weight: 600;
  cursor: pointer;
}
.btn-ged7-cancel {
  background: #e2e8f0;
  color: #334155;
  border: none;
  border-radius: 4px;
  padding: 5px 10px;
  font-size: 0.78rem;
  cursor: pointer;
}
.ged7-timeline,
.ged7-asso-list,
.ged7-exid-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.ged7-timeline-card,
.ged7-asso-card {
  padding: 8px 10px;
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-left: 3px solid #3b82f6;
  border-radius: 6px;
  font-size: 0.8rem;
}
.ged7-card-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
}
.ged7-card-title-group {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 5px;
}
.ged7-type-badge {
  background: #e0f2fe;
  color: #0369a1;
  padding: 1px 6px;
  border-radius: 999px;
  font-size: 0.7rem;
  font-weight: 600;
}
.ged7-role-badge {
  background: #f3e8ff;
  color: #6b21a8;
  padding: 1px 7px;
  border-radius: 999px;
  font-size: 0.72rem;
  font-weight: 600;
}
.ged7-fam-badge {
  background: #f1f5f9;
  color: #475569;
  padding: 1px 5px;
  border-radius: 4px;
  font-size: 0.68rem;
  font-weight: 600;
}
.ged7-resn-mini {
  background: #fef3c7;
  color: #92400e;
  padding: 1px 5px;
  border-radius: 4px;
  font-size: 0.68rem;
}
.ged7-card-value {
  margin-top: 4px;
  color: #0f172a;
  font-weight: 500;
}
.ged7-card-meta,
.ged7-card-submeta {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 4px;
  font-size: 0.75rem;
  color: #475569;
}
.ged7-map-link,
.ged7-exid-link {
  color: #2563eb;
  text-decoration: none;
  font-weight: 600;
}
.ged7-map-link:hover,
.ged7-exid-link:hover {
  text-decoration: underline;
}
.ged7-card-note {
  margin-top: 4px;
  font-size: 0.75rem;
  color: #334155;
  white-space: pre-wrap;
}
.btn-ged7-del {
  background: transparent;
  border: none;
  color: #94a3b8;
  cursor: pointer;
  font-size: 0.78rem;
  padding: 0 4px;
}
.btn-ged7-del:hover {
  color: #dc2626;
}
.ged7-subblock {
  padding-top: 8px;
  border-top: 1px solid #e2e8f0;
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.ged7-chip-list {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}
.ged7-no-chip {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 2px 8px;
  border-radius: 999px;
  background: #f1f5f9;
  border: 1px solid #cbd5e1;
  color: #334155;
  font-size: 0.75rem;
  font-weight: 600;
}
.ged7-chip-del {
  background: none;
  border: none;
  color: #64748b;
  cursor: pointer;
  padding: 0 2px;
  font-size: 0.72rem;
}
.ged7-exid-row {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 0.78rem;
}
.ged7-exid-code {
  background: #f1f5f9;
  padding: 1px 5px;
  border-radius: 4px;
  font-size: 0.75rem;
}
.ged7-exid-type {
  color: #64748b;
  font-size: 0.72rem;
}
.ged7-person-jump {
  background: none;
  border: none;
  padding: 0;
  color: #1d4ed8;
  font-weight: 600;
  font-size: 0.8rem;
  cursor: pointer;
}
.ged7-person-jump:hover {
  text-decoration: underline;
}
.ged7-note-badges {
  display: flex;
  gap: 4px;
}
.ged7-notes-box {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.ged7-note-item {
  padding: 8px 10px;
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  font-size: 0.82rem;
  line-height: 1.45;
  color: #1e293b;
}
.ged7-plain-note {
  white-space: pre-wrap;
}
.ged7-html-note :deep(p) {
  margin: 0 0 6px 0;
}
.ged7-html-note :deep(p:last-child) {
  margin-bottom: 0;
}
.ged7-empty {
  margin: 0;
  font-size: 0.8rem;
  color: #94a3b8;
}
</style>
