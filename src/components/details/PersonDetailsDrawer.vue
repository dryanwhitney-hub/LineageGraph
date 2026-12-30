<script setup lang="ts">
import { ref, computed, watch } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { useI18n } from 'vue-i18n';
import ShortestPathModal from '../modals/ShortestPathModal.vue';
import DateInput from '../common/DateInput.vue';
import PersonGedcom7Tabs from './PersonGedcom7Tabs.vue';
import { formatDisplayDate } from '../../composables/useDateFormat';
import { sanitizeGedcomHtml } from '../../utils/sanitizeGedcomHtml';
import type { ResearchTaskDto } from '../../types/research';
import {
  isValidGedcomXref,
  type Person,
  type PersonDetails,
  type ColumnConfig,
  type EditableSpouseData,
  type RootAncestorConfig,
} from '../../composables/usePersons';
import { useLineageBranches } from '../../composables/useLineageBranches';
import BranchColorPicker from '../common/BranchColorPicker.vue';
import {
  formatBranchRefLabel,
  type LineageBranch,
} from '../../domain/lineage/branchHierarchy';

const props = defineProps<{
  currentView: 'table' | 'tree' | 'design' | 'export' | 'research' | 'stats';
  isDetailsOpen: boolean;
  selectedPerson: Person | null;
  personDetails: PersonDetails | null;
  activeDetailColumns: ColumnConfig[];
  isEditing: boolean;
  editedPersons: Map<string, Person>;
  saveErrorAlert: string;
  isLoading: boolean;
  hasInvalidEditedPerson: boolean;
  parentEditError: string;
  selectedFatherId: string;
  selectedMotherId: string;
  malePersons: Person[];
  femalePersons: Person[];
  allPersons?: Person[];
  editedSpouses?: Map<string, EditableSpouseData>;
  marriageEditError?: string;
  relationActionError?: string;
  shortestPathSearchQuery: string;
  shortestPathSearchResults: Person[];
  shortestPathIncludeSpouses: boolean;
  getColLabel: (col: ColumnConfig) => string;
  getCode: (person: Person) => string | null;
  getPartnerCodes?: (personId: string) => string[];
  getGen: (person: Person) => number | null;
  getPersonAttr: (person: Person, key: string) => any;
  setPersonAttr: (person: Person, key: string, value: string) => void;
  getRelCode: (personId: string | null) => string | null;
  activeProbandId?: string | null;
  rootAncestors?: RootAncestorConfig[];
  activeResearchGaps?: ResearchTaskDto[];
  selectedResearchTaskId?: string | null;
}>();

const emit = defineEmits<{
  'update:isDetailsOpen': [val: boolean];
  'update:selectedFatherId': [val: string];
  'update:selectedMotherId': [val: string];
  'update:shortestPathSearchQuery': [val: string];
  'update:shortestPathIncludeSpouses': [val: boolean];
  'update-spouse': [payload: { familyId: string; field: 'marriage_date' | 'marriage_place' | 'marriage_type' | 'divorce_date' | 'is_divorced' | 'is_unmarried' | 'is_separated' | 'separation_date'; value: any }];
  'save-marriage': [familyId: string];
  'link-spouses': [payload: { partnerId: string; isUnmarried: boolean }];
  'unlink-family': [familyId: string];
  'add-child-link': [childId: string];
  'remove-child-link': [childId: string];
  'save-changes': [];
  'save-parents': [];
  'jump-to': [personId: string];
  'start-shortest-path': [targetPersonId: string];
  'delete-person': [personId: string];
  'merge-person': [personId: string];
  'select-proband': [personId: string];
  'open-fan-chart': [personId: string];
  'update-root-metadata': [payload: { personId: string; name: string; shortCode?: string; color?: string; notes?: string }];
  'refresh-details': [];
}>();

const { t, locale } = useI18n();
const activeIdField = ref<string | null>(null);

// --- GEDCOM 7.0 Tabs, Schreibschutz (RESN = LOCKED) & Mehrfachnamen ---
const activeDrawerTab = ref<'overview' | 'timeline' | 'notes_asso'>('overview');
const unlockedPersonIds = ref<Set<string>>(new Set());

function isSpouseUnmarried(sp: { family_id: string; is_unmarried?: boolean }): boolean {
  const ed = props.editedSpouses?.get(sp.family_id);
  if (effectiveIsEditing.value && ed) return Boolean(ed.is_unmarried);
  return Boolean(sp.is_unmarried);
}

function getSpouseSymbol(sp: {
  family_id: string;
  is_unmarried?: boolean;
  is_divorced?: boolean;
  divorce_date?: string | null;
}): string {
  const ed = props.editedSpouses?.get(sp.family_id);
  const unmarried = effectiveIsEditing.value && ed ? Boolean(ed.is_unmarried) : Boolean(sp.is_unmarried);
  if (unmarried) return '⚯';
  const divorced =
    effectiveIsEditing.value && ed
      ? Boolean(ed.is_divorced || ed.divorce_date.trim())
      : Boolean(sp.is_divorced || sp.divorce_date);
  return divorced ? '⚮' : '⚭';
}

function getSpouseSwitchConflictHint(sp: { family_id: string }): string | null {
  const ed = props.editedSpouses?.get(sp.family_id);
  if (!ed) return null;
  if (ed.is_unmarried) {
    const hasMarriageData = Boolean(
      ed.marriage_date.trim() ||
        ed.marriage_place.trim() ||
        ed.marriage_type.trim() ||
        ed.divorce_date.trim() ||
        ed.is_divorced
    );
    if (hasMarriageData) return t('unmarried_switch_clears_marriage_hint');
  } else {
    const hasSeparationData = Boolean(ed.is_separated || ed.separation_date.trim());
    if (hasSeparationData) return t('marriage_switch_clears_separation_hint');
  }
  return null;
}

watch(
  () => props.isEditing,
  editing => {
    if (!editing) {
      unlockedPersonIds.value = new Set();
    }
  }
);

watch(
  () => props.selectedPerson?.id,
  () => {
    activeDrawerTab.value = 'overview';
  }
);

const restrictionTokens = computed<string[]>(() => {
  const raw = props.personDetails?.restriction ?? props.selectedPerson?.restriction ?? '';
  return raw
    .split(',')
    .map(s => s.trim().toUpperCase())
    .filter(Boolean);
});

const isPersonLocked = computed(() => restrictionTokens.value.includes('LOCKED'));

const effectiveIsEditing = computed(() => {
  if (!props.isEditing || !props.selectedPerson) return false;
  if (!isPersonLocked.value) return true;
  return unlockedPersonIds.value.has(props.selectedPerson.id);
});

function unlockCurrentPerson() {
  if (!props.selectedPerson) return;
  const next = new Set(unlockedPersonIds.value);
  next.add(props.selectedPerson.id);
  unlockedPersonIds.value = next;
}

async function toggleRestrictionFlag(flag: 'LOCKED' | 'CONFIDENTIAL' | 'PRIVACY') {
  if (!props.selectedPerson) return;
  const set = new Set(restrictionTokens.value);
  if (set.has(flag)) {
    set.delete(flag);
  } else {
    set.add(flag);
  }
  const nextVal = Array.from(set).join(', ') || null;
  try {
    await invoke('update_person_restriction', {
      personId: props.selectedPerson.id,
      restriction: nextVal,
    });
    if (flag === 'LOCKED' && set.has('LOCKED')) {
      const nextUnlocked = new Set(unlockedPersonIds.value);
      nextUnlocked.add(props.selectedPerson.id);
      unlockedPersonIds.value = nextUnlocked;
    }
    emit('refresh-details');
  } catch (e) {
    console.error('Fehler beim Aktualisieren von RESN:', e);
  }
}

const alternativeNames = computed(() => {
  const list = props.personDetails?.names || [];
  return list.filter(n => !n.is_primary || Boolean(n.nickname));
});

const overviewNonEvents = computed(() => {
  return (props.personDetails?.events || []).filter(e => e.event_kind === 'non_event');
});

const timelineCount = computed(() => {
  return (props.personDetails?.events || []).filter(e => e.event_kind !== 'non_event').length;
});

const notesAssoCount = computed(() => {
  return (props.personDetails?.associations?.length || 0) + (props.personDetails?.notes?.length || 0);
});

function getNameTypeLabel(nameType?: string | null, phrase?: string | null): string {
  if (!nameType) return '';
  if (nameType === 'OTHER' && phrase) return phrase;
  const key = `ged_name_type_${nameType.toLowerCase()}`;
  const tr = t(key);
  return tr && tr !== key ? tr : nameType;
}

function getParentPedigreeLabel(parentId: string): string | null {
  const link = (props.personDetails?.parent_links || []).find(l => l.parent_id === parentId);
  if (!link || !link.pedigree || link.pedigree === 'BIRTH') return null;
  if (link.pedigree === 'OTHER' && link.pedigree_phrase) return link.pedigree_phrase;
  const key = `ged_pedi_${link.pedigree.toLowerCase()}`;
  const tr = t(key);
  return tr && tr !== key ? tr : link.pedigree;
}

function getNonEventLabel(tag: string): string {
  const key = `ged_no_${tag.toLowerCase()}`;
  const tr = t(key);
  return tr && tr !== key ? tr : `NO ${tag}`;
}

function getNameTypeTooltip(nameType?: string | null): string {
  if (!nameType) return '';
  const key = `ged_name_type_${nameType.toLowerCase()}_tooltip`;
  const tr = t(key);
  return tr && tr !== key ? tr : '';
}

function getAltNameChipTooltip(nm: {
  name_type?: string | null;
  type_phrase?: string | null;
  nickname?: string | null;
  is_primary?: boolean;
}): string {
  const parts: string[] = [];
  if (nm.name_type) {
    const label = getNameTypeLabel(nm.name_type, nm.type_phrase);
    const tip = getNameTypeTooltip(nm.name_type);
    parts.push(tip ? `${label}: ${tip}` : label);
  } else if (nm.nickname && nm.is_primary) {
    parts.push(t('ged7_nickname_placeholder'));
  }
  return parts.join('\n');
}

const isAltNameFormOpen = ref(false);
const altNameGiven = ref('');
const altNameSurname = ref('');
const altNameNick = ref('');
const altNameType = ref('MAIDEN');
const altNameTypePhrase = ref('');

async function saveAltName() {
  if (!props.selectedPerson) return;
  if (!altNameGiven.value.trim() && !altNameSurname.value.trim() && !altNameNick.value.trim()) return;
  try {
    await invoke('upsert_person_name', {
      personId: props.selectedPerson.id,
      name: {
        id: '',
        is_primary: false,
        full_value: `${altNameGiven.value.trim()} /${altNameSurname.value.trim()}/`.trim(),
        name_type: altNameType.value,
        type_phrase: altNameType.value === 'OTHER' ? altNameTypePhrase.value.trim() || null : null,
        given_name: altNameGiven.value.trim() || null,
        surname: altNameSurname.value.trim() || null,
        prefix: null,
        nickname: altNameNick.value.trim() || null,
        surname_prefix: null,
        suffix: null,
        lang: null,
      },
    });
    isAltNameFormOpen.value = false;
    altNameGiven.value = '';
    altNameSurname.value = '';
    altNameNick.value = '';
    altNameTypePhrase.value = '';
    emit('refresh-details');
  } catch (e) {
    console.error('Fehler beim Speichern des Namens:', e);
  }
}

async function deleteAltName(nameId: string) {
  try {
    await invoke('delete_person_name', { nameId });
    emit('refresh-details');
  } catch (e) {
    console.error('Fehler beim Löschen des Namens:', e);
  }
}

// --- Zentrale Stämme & Substämme ---
const {
  allLineageBranches,
  upsertLineageBranch,
  deleteLineageBranch,
  useResolvedBranchIndex,
} = useLineageBranches();

const activeRootConfig = computed(() => {
  if (!props.activeProbandId || !props.rootAncestors) return null;
  return props.rootAncestors.find(r => r.person_id === props.activeProbandId) || null;
});

const activeBranchIndex = useResolvedBranchIndex(() => ({
  rootPersonId: props.activeProbandId || null,
  lineagePolicy: 'patrilinear',
  persons: props.allPersons || [],
  startCode: activeRootConfig.value?.starting_code || '1',
  locale: locale.value,
}));

const isPersonInActiveRoot = computed(() => {
  if (!props.selectedPerson || !props.activeProbandId || !activeBranchIndex.value) return false;
  if (props.selectedPerson.id === props.activeProbandId) return false;
  return activeBranchIndex.value.resolvedMeta.has(props.selectedPerson.id);
});

const definedBranchOnPerson = computed(() => {
  if (!props.selectedPerson || !isPersonInActiveRoot.value || !activeBranchIndex.value) return null;
  return activeBranchIndex.value.branchByAnchorId.get(props.selectedPerson.id) || null;
});

const inheritedBranchOnPerson = computed(() => {
  if (!props.selectedPerson || !isPersonInActiveRoot.value || definedBranchOnPerson.value || !activeBranchIndex.value) {
    return null;
  }
  return activeBranchIndex.value.personToBranchMap.get(props.selectedPerson.id) || null;
});

const canDefineBranchOnPerson = computed(() => {
  if (!props.selectedPerson || !isPersonInActiveRoot.value || definedBranchOnPerson.value || !activeBranchIndex.value) {
    return false;
  }
  return activeBranchIndex.value.candidateAnchorIds.has(props.selectedPerson.id);
});

// Freie Ansicht (activeProbandId === null): Nur-Lese-Anzeige ohne Fallback auf rootAncestors[0]
const freeViewBranchesForPerson = computed<Array<{ branch: LineageBranch; rootLabel: string; code: string }>>(() => {
  if (props.activeProbandId || !props.selectedPerson) return [];
  const pid = props.selectedPerson.id;
  const rootsMap = new Map((props.rootAncestors || []).map(r => [r.person_id, r]));
  return allLineageBranches.value
    .filter(b => b.anchor_person_id === pid)
    .map(branch => {
      const root = rootsMap.get(branch.root_person_id);
      const rootLabel = root
        ? `[${root.starting_code}] ${root.surname || 'N.N.'}, ${root.given_name || 'N.N.'}`
        : branch.root_person_id;
      const code = props.selectedPerson?.proband_data?.[branch.root_person_id]?.henry_code || '';
      return { branch, rootLabel, code };
    });
});

const freeViewCandidateRoots = computed(() => {
  if (props.activeProbandId || !props.selectedPerson || !props.rootAncestors) return [];
  const pdata = props.selectedPerson.proband_data || {};
  return props.rootAncestors.filter(
    r => r.person_id !== props.selectedPerson?.id && Boolean(pdata[r.person_id])
  );
});

const isBranchFormOpen = ref(false);
const branchFormName = ref('');
const branchFormShortCode = ref('');
const branchFormColor = ref('');
const branchFormNotes = ref('');
const isBranchSaving = ref(false);
const branchSaveError = ref('');
const confirmDeleteBranch = ref(false);

const isSelectedRootSelf = computed(() => {
  if (!props.selectedPerson || !props.activeProbandId || !activeRootConfig.value) return false;
  return props.selectedPerson.id === props.activeProbandId;
});

const isRootFormOpen = ref(false);
const rootFormName = ref('');
const rootFormShortCode = ref('');
const rootFormColor = ref('');
const rootFormNotes = ref('');

watch(
  [() => props.selectedPerson?.id, () => props.activeProbandId],
  () => {
    isBranchFormOpen.value = false;
    isRootFormOpen.value = false;
    confirmDeleteBranch.value = false;
    branchSaveError.value = '';
  }
);

function openRootMetadataForm() {
  if (!activeRootConfig.value) return;
  rootFormName.value = activeRootConfig.value.name || '';
  rootFormShortCode.value = activeRootConfig.value.short_code || '';
  rootFormColor.value = activeRootConfig.value.color || '';
  rootFormNotes.value = activeRootConfig.value.notes || '';
  isRootFormOpen.value = true;
}

function cancelRootMetadataForm() {
  isRootFormOpen.value = false;
}

function saveRootMetadataForm() {
  if (!activeRootConfig.value) return;
  emit('update-root-metadata', {
    personId: activeRootConfig.value.person_id,
    name: rootFormName.value.trim(),
    shortCode: rootFormShortCode.value.trim(),
    color: rootFormColor.value.trim(),
    notes: rootFormNotes.value.trim(),
  });
  isRootFormOpen.value = false;
}

function openBranchForm() {
  branchSaveError.value = '';
  confirmDeleteBranch.value = false;
  if (definedBranchOnPerson.value) {
    branchFormName.value = definedBranchOnPerson.value.name || '';
    branchFormShortCode.value = definedBranchOnPerson.value.short_code || '';
    branchFormColor.value = definedBranchOnPerson.value.color || '';
    branchFormNotes.value = definedBranchOnPerson.value.notes || '';
  } else {
    branchFormName.value = '';
    branchFormShortCode.value = '';
    branchFormColor.value = '';
    branchFormNotes.value = '';
  }
  isBranchFormOpen.value = true;
}

function cancelBranchForm() {
  isBranchFormOpen.value = false;
  branchSaveError.value = '';
}

async function saveBranchForm() {
  if (!props.selectedPerson || !props.activeProbandId) return;
  try {
    isBranchSaving.value = true;
    branchSaveError.value = '';
    await upsertLineageBranch({
      id: definedBranchOnPerson.value?.id || null,
      root_person_id: props.activeProbandId,
      anchor_person_id: props.selectedPerson.id,
      name: branchFormName.value.trim(),
      short_code: branchFormShortCode.value.trim(),
      color: branchFormColor.value.trim(),
      notes: branchFormNotes.value.trim(),
    });
    isBranchFormOpen.value = false;
  } catch (e) {
    branchSaveError.value = String(e);
  } finally {
    isBranchSaving.value = false;
  }
}

async function executeDeleteBranch() {
  if (!definedBranchOnPerson.value) return;
  try {
    isBranchSaving.value = true;
    branchSaveError.value = '';
    await deleteLineageBranch(definedBranchOnPerson.value.id);
    confirmDeleteBranch.value = false;
    isBranchFormOpen.value = false;
  } catch (e) {
    branchSaveError.value = String(e);
  } finally {
    isBranchSaving.value = false;
  }
}

// Forschungsassistent Lücken-Tracking & Highlights
const localSelectedTaskId = ref<string | null>(props.selectedResearchTaskId || null);
watch(
  () => props.selectedResearchTaskId,
  val => {
    localSelectedTaskId.value = val || null;
  }
);

function onGapPillClick(gap: ResearchTaskDto) {
  localSelectedTaskId.value = localSelectedTaskId.value === gap.id ? null : gap.id;
}

const focusedTask = computed(() => {
  if (!props.activeResearchGaps || props.activeResearchGaps.length === 0) return null;
  if (localSelectedTaskId.value) {
    const found = props.activeResearchGaps.find(g => g.id === localSelectedTaskId.value);
    if (found) return found;
  }
  return props.activeResearchGaps[0] || null;
});

function getGapTypeName(type: string) {
  switch (type) {
    case 'MISSING_PARENTS':
      return t('research.typeMissingParents', 'Eltern');
    case 'MISSING_DEATH':
      return t('research.typeMissingDeath', 'Tod');
    case 'MISSING_PLACE':
      return t('research.typeMissingPlace', 'Orte');
    case 'CHILD_GAP':
      return t('research.typeChildGap', 'Kinderlücke');
    default:
      return type;
  }
}

function isFieldMissingGap(colKey: string): boolean {
  if (!props.activeResearchGaps || props.activeResearchGaps.length === 0 || !props.selectedPerson) return false;
  if (colKey === 'death_date') {
    return props.activeResearchGaps.some(g => g.gap_type === 'MISSING_DEATH');
  }
  if (colKey === 'death_place') {
    const val = props.getPersonAttr(props.selectedPerson, 'death_place');
    if (!val || String(val).trim() === '') {
      return props.activeResearchGaps.some(g => g.gap_type === 'MISSING_DEATH' || g.gap_type === 'MISSING_PLACE');
    }
  }
  if (colKey === 'birth_place') {
    const val = props.getPersonAttr(props.selectedPerson, 'birth_place');
    if (!val || String(val).trim() === '') {
      return props.activeResearchGaps.some(g => g.gap_type === 'MISSING_PLACE');
    }
  }
  return false;
}

function isFieldFocusedGap(colKey: string): boolean {
  if (!focusedTask.value) return false;
  if (colKey === 'death_date' || colKey === 'death_place') {
    return focusedTask.value.gap_type === 'MISSING_DEATH';
  }
  if (colKey === 'birth_place') {
    return focusedTask.value.gap_type === 'MISSING_PLACE';
  }
  return false;
}

function getFieldGapBadge(colKey: string): string | null {
  if (colKey === 'death_date') {
    if (props.activeResearchGaps?.some(g => g.gap_type === 'MISSING_DEATH')) {
      return t('research.gapMissingDeathBadge', 'Lücke: Sterbedatum fehlt (> 110 J.)');
    }
  }
  if (colKey === 'death_place') {
    const val = props.selectedPerson ? props.getPersonAttr(props.selectedPerson, 'death_place') : null;
    if ((!val || String(val).trim() === '') && props.activeResearchGaps?.some(g => g.gap_type === 'MISSING_PLACE' || g.gap_type === 'MISSING_DEATH')) {
      return t('research.gapMissingDeathPlaceBadge', 'Lücke: Sterbeort fehlt');
    }
  }
  if (colKey === 'birth_place') {
    const val = props.selectedPerson ? props.getPersonAttr(props.selectedPerson, 'birth_place') : null;
    if ((!val || String(val).trim() === '') && props.activeResearchGaps?.some(g => g.gap_type === 'MISSING_PLACE')) {
      return t('research.gapMissingBirthPlaceBadge', 'Lücke: Geburtsort fehlt');
    }
  }
  return null;
}

const hasMissingParentsGap = computed(() => {
  return props.activeResearchGaps?.some(g => g.gap_type === 'MISSING_PARENTS') ?? false;
});

const isParentGapFocused = computed(() => {
  return focusedTask.value?.gap_type === 'MISSING_PARENTS';
});

const isFatherMissing = computed(() => {
  if (!hasMissingParentsGap.value) return false;
  if (props.isEditing) return !props.selectedFatherId;
  const parents = props.personDetails?.parents || [];
  return !parents.some(p => {
    const found = (props.allPersons || props.malePersons).find(m => m.id === p.id);
    return found ? found.sex === 'M' : props.malePersons.some(m => m.id === p.id);
  });
});

const isMotherMissing = computed(() => {
  if (!hasMissingParentsGap.value) return false;
  if (props.isEditing) return !props.selectedMotherId;
  const parents = props.personDetails?.parents || [];
  return !parents.some(p => {
    const found = (props.allPersons || props.femalePersons).find(f => f.id === p.id);
    return found ? found.sex === 'F' : props.femalePersons.some(f => f.id === p.id);
  });
});

const childGapTask = computed(() => {
  return props.activeResearchGaps?.find(g => g.gap_type === 'CHILD_GAP');
});

const fatherSearchQuery = ref<string>('');
const motherSearchQuery = ref<string>('');
const partnerSearchQuery = ref<string>('');
const childSearchQuery = ref<string>('');

const openPicker = ref<'father' | 'mother' | 'partner' | 'child' | null>(null);
const newPartnerIsUnmarried = ref<boolean>(false);

function togglePicker(which: 'father' | 'mother' | 'partner' | 'child') {
  openPicker.value = openPicker.value === which ? null : which;
}

function formatPersonLabel(p: Person | undefined, fallbackId?: string): string {
  if (!p) return fallbackId || '';
  const s = p.surname || 'N.N.';
  const g = p.given_name || 'N.N.';
  const b = p.birth_date ? ` *${formatDisplayDate(p.birth_date)}` : '';
  return `${s}, ${g} (${p.id})${b}`;
}

const selectedFatherLabel = computed(() => {
  if (!props.selectedFatherId) return t('no_parent');
  const found = (props.allPersons || props.malePersons).find(p => p.id === props.selectedFatherId);
  return formatPersonLabel(found, props.selectedFatherId);
});

const selectedMotherLabel = computed(() => {
  if (!props.selectedMotherId) return t('no_parent');
  const found = (props.allPersons || props.femalePersons).find(p => p.id === props.selectedMotherId);
  return formatPersonLabel(found, props.selectedMotherId);
});

const filteredFatherList = computed<Person[]>(() => {
  const q = fatherSearchQuery.value.toLowerCase().trim();
  let list = props.malePersons;
  if (q) {
    list = list.filter(
      p =>
        p.id.toLowerCase().includes(q) ||
        (p.surname || '').toLowerCase().includes(q) ||
        (p.given_name || '').toLowerCase().includes(q)
    );
  }
  return list.slice(0, 60);
});

const filteredMotherList = computed<Person[]>(() => {
  const q = motherSearchQuery.value.toLowerCase().trim();
  let list = props.femalePersons;
  if (q) {
    list = list.filter(
      p =>
        p.id.toLowerCase().includes(q) ||
        (p.surname || '').toLowerCase().includes(q) ||
        (p.given_name || '').toLowerCase().includes(q)
    );
  }
  return list.slice(0, 60);
});

const availablePartnerCandidates = computed<Person[]>(() => {
  if (!props.allPersons || !props.selectedPerson) return [];
  const currentSpouseIds = new Set(
    (props.personDetails?.spouses || []).map(s => s.partner_id).filter(Boolean)
  );
  const q = partnerSearchQuery.value.toLowerCase().trim();
  let list = props.allPersons.filter(
    p => p.id !== props.selectedPerson!.id && !currentSpouseIds.has(p.id)
  );
  if (q) {
    list = list.filter(
      p =>
        p.id.toLowerCase().includes(q) ||
        (p.surname || '').toLowerCase().includes(q) ||
        (p.given_name || '').toLowerCase().includes(q)
    );
  }
  return list.slice(0, 60);
});

const allPersonsMap = computed<Map<string, Person>>(() => {
  const map = new Map<string, Person>();
  for (const p of props.allPersons || []) {
    map.set(p.id, p);
  }
  return map;
});

function getOtherParents(childId: string): Person[] {
  const child = allPersonsMap.value.get(childId);
  const currentId = props.selectedPerson?.id;
  if (!child || !currentId) return [];

  const candidateIds = new Set<string>();
  for (const pid of child.parent_ids || []) {
    if (pid && pid !== currentId) candidateIds.add(pid);
  }
  if (child.father_id && child.father_id !== currentId) candidateIds.add(child.father_id);
  if (child.mother_id && child.mother_id !== currentId) candidateIds.add(child.mother_id);

  const result: Person[] = [];
  for (const pid of candidateIds) {
    const parent = allPersonsMap.value.get(pid);
    if (parent) result.push(parent);
  }
  return result;
}

function getParentRoleLabel(parent: Person): string {
  if (parent.sex === 'M') return t('father');
  if (parent.sex === 'F') return t('mother');
  return t('other_parent');
}

const availableChildCandidates = computed<Person[]>(() => {
  if (!props.allPersons || !props.selectedPerson) return [];
  const currentChildIds = new Set(
    (props.personDetails?.children || []).map(c => c.id)
  );
  const currentParentIds = new Set(
    (props.personDetails?.parents || []).map(p => p.id)
  );
  const q = childSearchQuery.value.toLowerCase().trim();
  let list = props.allPersons.filter(
    p =>
      p.id !== props.selectedPerson!.id &&
      !currentChildIds.has(p.id) &&
      !currentParentIds.has(p.id)
  );
  if (q) {
    list = list.filter(
      p =>
        p.id.toLowerCase().includes(q) ||
        (p.surname || '').toLowerCase().includes(q) ||
        (p.given_name || '').toLowerCase().includes(q)
    );
  }
  return list.slice(0, 60);
});

function selectFather(id: string) {
  emit('update:selectedFatherId', id);
  openPicker.value = null;
  fatherSearchQuery.value = '';
}

function selectMother(id: string) {
  emit('update:selectedMotherId', id);
  openPicker.value = null;
  motherSearchQuery.value = '';
}

function handleLinkSpouseById(partnerId: string) {
  if (partnerId) {
    emit('link-spouses', { partnerId, isUnmarried: newPartnerIsUnmarried.value });
    openPicker.value = null;
    partnerSearchQuery.value = '';
    newPartnerIsUnmarried.value = false;
  }
}

function handleUnlinkSpouse(familyId: string) {
  if (window.confirm(t('confirm_unlink_spouse'))) {
    emit('unlink-family', familyId);
  }
}

function handleAddChildById(childId: string) {
  if (childId) {
    emit('add-child-link', childId);
    openPicker.value = null;
    childSearchQuery.value = '';
  }
}

function handleRemoveChild(childId: string) {
  if (window.confirm(t('confirm_unlink_child'))) {
    emit('remove-child-link', childId);
  }
}
</script>

<template>
  <aside
    v-if="currentView !== 'export'"
    class="details-pane"
    :class="{
      'is-open': isDetailsOpen && !!selectedPerson,
      'has-person': !!selectedPerson,
      'is-tree-mode': currentView === 'tree' || currentView === 'design',
      'is-design-mode': currentView === 'design',
    }"
    @click="openPicker = null"
  >
    <button
      v-if="selectedPerson"
      class="details-toggle-btn"
      @click.stop="emit('update:isDetailsOpen', !isDetailsOpen)"
      :data-tooltip="isDetailsOpen ? t('details_collapse_tooltip') : t('details_expand_tooltip')"
    >
      <span class="icon">{{ isDetailsOpen ? '▶' : '◀' }}</span>
      <span class="toggle-text" v-if="!isDetailsOpen">{{ t('details_title') }}</span>
    </button>

    <div class="details-inner" v-if="isDetailsOpen && selectedPerson">
      <div class="details-header">
        <div class="details-header-titles">
          <span class="details-kicker">{{ t('details_title') }}</span>
          <h2 class="details-person-name">
            {{ selectedPerson.surname || 'N.N.' }}, {{ selectedPerson.given_name || 'N.N.' }}
          </h2>
          <div class="details-badges">
            <span class="meta-badge" v-if="getCode(selectedPerson)">
              {{ t('col_henry') }}: {{ getCode(selectedPerson) }}
            </span>
            <span
              class="meta-badge partner-code-meta-badge"
              v-else-if="getPartnerCodes && getPartnerCodes(selectedPerson.id).length > 0"
            >
              {{ t('col_henry') }}: {{ getPartnerCodes(selectedPerson.id).join(', ') }}
            </span>
            <span class="meta-badge" v-if="getGen(selectedPerson) !== null">
              {{ t('col_gen') }} {{ getGen(selectedPerson) }}
            </span>
            <span class="meta-badge id-badge">{{ selectedPerson.id }}</span>
            <span
              v-if="restrictionTokens.includes('LOCKED')"
              class="meta-badge resn-locked-badge"
              :data-tooltip="t('ged_resn_locked_tooltip')"
            >
              🔐 {{ t('ged_resn_locked') }}
            </span>
            <span
              v-if="restrictionTokens.includes('CONFIDENTIAL')"
              class="meta-badge resn-conf-badge"
              :data-tooltip="t('ged_resn_confidential_tooltip')"
            >
              🛡️ {{ t('ged_resn_confidential') }}
            </span>
            <span
              v-if="restrictionTokens.includes('PRIVACY')"
              class="meta-badge resn-priv-badge"
              :data-tooltip="t('ged_resn_privacy_tooltip')"
            >
              🔒 {{ t('ged_resn_privacy') }}
            </span>
          </div>
          <div v-if="alternativeNames.length > 0" class="alt-names-header-chips">
            <span
              v-for="nm in alternativeNames"
              :key="nm.id"
              class="alt-name-chip"
              :data-tooltip="getAltNameChipTooltip(nm)"
            >
              <strong v-if="nm.name_type">{{ getNameTypeLabel(nm.name_type, nm.type_phrase) }}:</strong>
              {{ (nm.full_value || `${nm.given_name || ''} ${nm.surname || ''}`).replace(/\//g, '').trim() }}
              <em v-if="nm.nickname"> „{{ nm.nickname }}“</em>
              <button
                v-if="effectiveIsEditing && !nm.is_primary"
                type="button"
                class="alt-name-del"
                @click.stop="deleteAltName(nm.id)"
              >
                ✕
              </button>
            </span>
          </div>
        </div>
        <div class="details-header-actions">
          <button
            type="button"
            class="btn-drawer-fanchart"
            :data-tooltip="t('fanchart_open_for_person_tooltip')"
            @click="emit('open-fan-chart', selectedPerson.id)"
          >
            🪭 {{ t('fanchart_drawer_btn') }}
          </button>
          <button
            type="button"
            class="btn-drawer-close"
            :data-tooltip="t('details_collapse_tooltip')"
            @click="emit('update:isDetailsOpen', false)"
          >
            ✕
          </button>
        </div>
      </div>

      <!-- Schreibschutz-Banner bei GEDCOM RESN = LOCKED -->
      <div
        v-if="isEditing && isPersonLocked && !effectiveIsEditing"
        class="drawer-locked-banner"
        :data-tooltip="t('ged_resn_locked_tooltip')"
      >
        <span>🔐 {{ t('ged7_locked_banner') }}</span>
        <button
          type="button"
          class="btn-unlock-person"
          :data-tooltip="t('ged7_unlock_btn_tooltip')"
          @click="unlockCurrentPerson"
        >
          🔓 {{ t('ged7_unlock_btn') }}
        </button>
      </div>

      <!-- Drawer-Tab-Leiste (Übersicht | Lebenslauf | Assoz. & Notizen) -->
      <div class="drawer-tabs-bar">
        <button
          type="button"
          class="drawer-tab-btn"
          :class="{ active: activeDrawerTab === 'overview' }"
          @click="activeDrawerTab = 'overview'"
        >
          {{ t('drawer_tab_overview') }}
        </button>
        <button
          type="button"
          class="drawer-tab-btn"
          :class="{ active: activeDrawerTab === 'timeline' }"
          @click="activeDrawerTab = 'timeline'"
        >
          {{ t('drawer_tab_timeline') }}
          <span v-if="timelineCount > 0" class="drawer-tab-count">{{ timelineCount }}</span>
        </button>
        <button
          type="button"
          class="drawer-tab-btn"
          :class="{ active: activeDrawerTab === 'notes_asso' }"
          @click="activeDrawerTab = 'notes_asso'"
        >
          {{ t('drawer_tab_notes_asso') }}
          <span v-if="notesAssoCount > 0" class="drawer-tab-count">{{ notesAssoCount }}</span>
        </button>
      </div>

      <!-- Schnellaktionen für ausgewählte Person: Zusammenführen & Löschen (nur im Bearbeitungsmodus & entsperrt) -->
      <div v-if="effectiveIsEditing" class="drawer-person-actions">
        <button
          type="button"
          class="drawer-action-btn btn-action-merge"
          @click="emit('merge-person', selectedPerson.id)"
          :data-tooltip="t('merge_person_tooltip', 'Diese Person mit einem anderen Eintrag zusammenführen')"
        >
          🔀 {{ t('merge_btn', 'Zusammenführen...') }}
        </button>
        <button
          type="button"
          class="drawer-action-btn btn-action-delete"
          @click="emit('delete-person', selectedPerson.id)"
          :data-tooltip="t('delete_person_tooltip', 'Diese Person aus der Datenbank entfernen')"
        >
          🗑️ {{ t('delete_person_btn', 'Löschen') }}
        </button>
      </div>

      <!-- Forschungsassistent Lücken-Banner mit Schnellfokus & Ratschlag -->
      <div v-if="activeResearchGaps && activeResearchGaps.length > 0" class="drawer-research-banner">
        <div class="banner-title-row">
          <span class="banner-icon">🔬</span>
          <strong class="banner-title">{{ t('research.drawerBannerTitle', 'Genealogische Lücken') }} ({{ activeResearchGaps.length }}):</strong>
        </div>
        <div class="banner-tags-row">
          <span
            v-for="gap in activeResearchGaps"
            :key="gap.id"
            class="banner-gap-pill"
            :class="{
              'is-active-pill': gap.id === localSelectedTaskId,
              ['type-' + gap.gap_type.toLowerCase()]: true
            }"
            @click="onGapPillClick(gap)"
            :title="gap.description"
          >
            {{ getGapTypeName(gap.gap_type) }}
          </span>
        </div>
        <div v-if="focusedTask" class="banner-advice-snippet">
          <strong>💡 {{ focusedTask.title }}:</strong> {{ focusedTask.advice }}
        </div>
      </div>

      <div class="details-scroll-area">
        <div v-if="saveErrorAlert || parentEditError || marriageEditError || relationActionError" class="parent-error-alert">
          ⚠️ {{ saveErrorAlert || parentEditError || marriageEditError || relationActionError }}
        </div>

        <!-- TAB 2 & TAB 3: GEDCOM 7.0 Timeline / Assoziationen & HTML-Notizen -->
        <PersonGedcom7Tabs
          v-if="activeDrawerTab !== 'overview' && personDetails"
          :mode="activeDrawerTab === 'timeline' ? 'timeline' : 'notes_asso'"
          :person="selectedPerson"
          :details="personDetails"
          :is-editing="effectiveIsEditing"
          :all-persons="allPersons || []"
          @jump-to="pid => emit('jump-to', pid)"
          @refresh-details="emit('refresh-details')"
        />

        <!-- TAB 1: ÜBERSICHT & BEZIEHUNGEN -->
        <template v-else>

        <!-- Kontextblock: Hauptstamm (E1) wenn der aktive Stammahn selbst selektiert ist -->
        <div
          v-if="isSelectedRootSelf && activeRootConfig"
          class="branch-context-card"
          :style="activeRootConfig.color ? { borderLeftColor: activeRootConfig.color } : { borderLeftColor: '#1d4ed8' }"
        >
          <div class="branch-context-header">
            <span class="branch-context-title">🌿 {{ t('lineage_branch_section_title') }}</span>
            <span class="branch-level-badge">E1 · {{ t('lineage_branch_level_main') }}</span>
          </div>

          <div v-if="!isRootFormOpen" class="branch-defined-body">
            <div class="branch-defined-name-row">
              <span
                v-if="activeRootConfig.color"
                class="branch-color-dot"
                :style="{ backgroundColor: activeRootConfig.color }"
              ></span>
              <strong>
                {{
                  activeRootConfig.name?.trim()
                    ? formatBranchRefLabel(activeRootConfig.starting_code, activeRootConfig.name, locale, 'name_with_progenitor')
                    : `${t('lineage_branch_level_main')} [${activeRootConfig.starting_code}]`
                }}
              </strong>
              <span v-if="activeRootConfig.short_code?.trim()" class="branch-short-code-pill">
                {{ activeRootConfig.short_code }}
              </span>
            </div>
            <div v-if="activeRootConfig.notes?.trim()" class="branch-notes-snippet">
              {{ activeRootConfig.notes }}
            </div>
            <div class="branch-actions-row">
              <button type="button" class="btn-branch-action" @click="openRootMetadataForm">
                ✏️ {{ t('lineage_branch_edit_btn') }}
              </button>
            </div>
          </div>

          <div v-else class="branch-inline-form">
            <label class="branch-form-label">{{ t('lineage_branch_name_label') }}</label>
            <input
              v-model="rootFormName"
              type="text"
              class="branch-form-input"
              :placeholder="t('lineage_branch_main_name_placeholder')"
            />
            <div class="branch-form-row-2col">
              <div>
                <label class="branch-form-label">{{ t('lineage_branch_short_code_label') }}</label>
                <input
                  v-model="rootFormShortCode"
                  type="text"
                  maxlength="16"
                  class="branch-form-input"
                  placeholder="z. B. HAUPT"
                />
              </div>
              <div>
                <label class="branch-form-label">{{ t('lineage_branch_color_label') }}</label>
                <BranchColorPicker v-model="rootFormColor" size="md" />
              </div>
            </div>
            <label class="branch-form-label">{{ t('lineage_branch_notes_label') }}</label>
            <textarea
              v-model="rootFormNotes"
              rows="2"
              class="branch-form-textarea"
              :placeholder="t('lineage_branch_notes_placeholder')"
            ></textarea>
            <div class="branch-actions-row">
              <button type="button" class="btn-branch-save" @click="saveRootMetadataForm">
                💾 {{ t('save_btn') }}
              </button>
              <button type="button" class="btn-branch-action" @click="cancelRootMetadataForm">
                {{ t('settings_confirm_cancel') }}
              </button>
            </div>
          </div>
        </div>

        <!-- Kontextblock: Stamm & Substamm (aktiver Stammahn, E2+) -->
        <div
          v-else-if="activeProbandId && (definedBranchOnPerson || inheritedBranchOnPerson || canDefineBranchOnPerson)"
          class="branch-context-card"
          :style="definedBranchOnPerson?.color ? { borderLeftColor: definedBranchOnPerson.color } : {}"
        >
          <div class="branch-context-header">
            <span class="branch-context-title">🌿 {{ t('lineage_branch_section_title') }}</span>
            <span
              v-if="definedBranchOnPerson"
              class="branch-level-badge"
            >
              E{{ definedBranchOnPerson.headingLevel }} ·
              {{ definedBranchOnPerson.depth === 0 ? t('lineage_branch_level_main') : t('lineage_branch_level_sub') }}
            </span>
          </div>

          <div v-if="definedBranchOnPerson && !isBranchFormOpen" class="branch-defined-body">
            <div class="branch-defined-name-row">
              <span
                v-if="definedBranchOnPerson.color"
                class="branch-color-dot"
                :style="{ backgroundColor: definedBranchOnPerson.color }"
              ></span>
              <strong>
                {{ formatBranchRefLabel(definedBranchOnPerson.henryCode, definedBranchOnPerson.name, locale, 'name_with_progenitor') }}
              </strong>
              <span v-if="definedBranchOnPerson.short_code" class="branch-short-code-pill">
                {{ definedBranchOnPerson.short_code }}
              </span>
            </div>
            <div class="branch-meta-line">
              {{ t('lineage_branch_descendants_count', { total: definedBranchOnPerson.totalDescendantCount, direct: definedBranchOnPerson.directEntryCount }) }}
            </div>
            <div v-if="definedBranchOnPerson.notes" class="branch-notes-snippet">
              {{ definedBranchOnPerson.notes }}
            </div>
            <div class="branch-actions-row">
              <button type="button" class="btn-branch-action" @click="openBranchForm">
                ✏️ {{ t('lineage_branch_edit_btn') }}
              </button>
              <template v-if="!confirmDeleteBranch">
                <button type="button" class="btn-branch-action btn-branch-danger" @click="confirmDeleteBranch = true">
                  🗑️ {{ t('lineage_branch_delete_btn') }}
                </button>
              </template>
              <template v-else>
                <span class="branch-confirm-label">{{ t('lineage_branch_confirm_delete') }}</span>
                <button type="button" class="btn-branch-action btn-branch-danger" :disabled="isBranchSaving" @click="executeDeleteBranch">
                  {{ t('settings_confirm_yes') }}
                </button>
                <button type="button" class="btn-branch-action" @click="confirmDeleteBranch = false">
                  {{ t('settings_confirm_cancel') }}
                </button>
              </template>
            </div>
          </div>

          <div v-else-if="!isBranchFormOpen" class="branch-inherited-or-candidate">
            <div v-if="inheritedBranchOnPerson" class="branch-inherited-row">
              <span class="branch-inherited-label">{{ t('lineage_branch_belongs_to') }}:</span>
              <button
                type="button"
                class="branch-inherited-pill"
                :style="inheritedBranchOnPerson.color ? { borderColor: inheritedBranchOnPerson.color } : {}"
                @click="emit('jump-to', inheritedBranchOnPerson.anchor_person_id)"
              >
                <span
                  v-if="inheritedBranchOnPerson.color"
                  class="branch-color-dot"
                  :style="{ backgroundColor: inheritedBranchOnPerson.color }"
                ></span>
                {{ formatBranchRefLabel(inheritedBranchOnPerson.henryCode, inheritedBranchOnPerson.name, locale, 'name_with_progenitor') }}
              </button>
            </div>
            <button
              v-if="canDefineBranchOnPerson"
              type="button"
              class="btn-branch-define"
              @click="openBranchForm"
            >
              ➕ {{ inheritedBranchOnPerson ? t('lineage_branch_split_sub_btn') : t('lineage_branch_define_btn') }}
            </button>
          </div>

          <div v-if="isBranchFormOpen" class="branch-inline-form">
            <label class="branch-form-label">{{ t('lineage_branch_name_label') }}</label>
            <input
              v-model="branchFormName"
              type="text"
              class="branch-form-input"
              :placeholder="t('lineage_branch_name_placeholder')"
            />
            <div class="branch-form-row-2col">
              <div>
                <label class="branch-form-label">{{ t('lineage_branch_short_code_label') }}</label>
                <input
                  v-model="branchFormShortCode"
                  type="text"
                  maxlength="16"
                  class="branch-form-input"
                  placeholder="z. B. DÜL"
                />
              </div>
              <div>
                <label class="branch-form-label">{{ t('lineage_branch_color_label') }}</label>
                <BranchColorPicker v-model="branchFormColor" size="md" />
              </div>
            </div>
            <label class="branch-form-label">{{ t('lineage_branch_notes_label') }}</label>
            <textarea
              v-model="branchFormNotes"
              rows="2"
              class="branch-form-textarea"
              :placeholder="t('lineage_branch_notes_placeholder')"
            ></textarea>
            <div v-if="branchSaveError" class="branch-form-error">⚠️ {{ branchSaveError }}</div>
            <div class="branch-actions-row">
              <button type="button" class="btn-branch-save" :disabled="isBranchSaving" @click="saveBranchForm">
                💾 {{ t('save_btn') }}
              </button>
              <button type="button" class="btn-branch-action" @click="cancelBranchForm">
                {{ t('settings_confirm_cancel') }}
              </button>
            </div>
          </div>
        </div>

        <!-- Freie Ansicht (activeProbandId === null): Nur-Lese-Übersicht + expliziter Kontextwechsel -->
        <div
          v-else-if="!activeProbandId && (freeViewBranchesForPerson.length > 0 || freeViewCandidateRoots.length > 0)"
          class="branch-context-card branch-context-readonly"
        >
          <div class="branch-context-header">
            <span class="branch-context-title">🌿 {{ t('lineage_branch_section_title') }}</span>
            <span class="branch-level-badge">{{ t('lineage_branch_free_view_badge') }}</span>
          </div>
          <div v-if="freeViewBranchesForPerson.length > 0" class="branch-free-list">
            <div
              v-for="item in freeViewBranchesForPerson"
              :key="item.branch.id"
              class="branch-free-item"
            >
              <span
                v-if="item.branch.color"
                class="branch-color-dot"
                :style="{ backgroundColor: item.branch.color }"
              ></span>
              <span>
                <strong>{{ item.rootLabel }}</strong>:
                {{ formatBranchRefLabel(item.code, item.branch.name, locale, 'name_with_progenitor') }}
              </span>
            </div>
          </div>
          <div v-if="freeViewCandidateRoots.length > 0" class="branch-free-switch">
            <span class="branch-meta-line">{{ t('lineage_branch_free_view_hint') }}</span>
            <div class="branch-actions-row">
              <button
                v-for="root in freeViewCandidateRoots"
                :key="root.person_id"
                type="button"
                class="btn-branch-action"
                @click="emit('select-proband', root.person_id)"
              >
                🌳 [{{ root.starting_code }}] {{ root.surname || 'N.N.' }}, {{ root.given_name || '' }}
              </button>
            </div>
          </div>
        </div>

        <div class="detail-section">
          <h3>{{ t('section_life') }}</h3>
          <table class="detail-table">
            <tbody>
              <tr
                v-for="col in activeDetailColumns"
                :key="'det-' + col.key"
                :class="{
                  'row-highlight-gap': isFieldMissingGap(col.key),
                  'row-focused-gap': isFieldFocusedGap(col.key)
                }"
              >
                <td class="attr-label-cell">
                  {{ getColLabel(col) }}
                  <span v-if="col.key === 'id'" style="color: #dc2626;"> *</span>
                </td>
                <td class="attr-val-cell">
                  <template v-if="!effectiveIsEditing || !col.editable">
                    <span v-if="col.key === 'henry_code'">
                      <strong v-if="getCode(selectedPerson)">{{ getCode(selectedPerson) }}</strong>
                      <strong
                        v-else-if="getPartnerCodes && getPartnerCodes(selectedPerson.id).length > 0"
                        class="partner-code-inline"
                      >
                        {{ getPartnerCodes(selectedPerson.id).join(', ') }}
                      </strong>
                      <strong v-else>-</strong>
                    </span>
                    <span v-else-if="col.key === 'generation'">
                      {{ getGen(selectedPerson) ?? '-' }}
                    </span>
                    <span v-else-if="col.key === 'id'">
                      <code class="xref-code">{{ selectedPerson.id }}</code>
                    </span>
                    <span v-else-if="col.key === 'sex'">
                      {{
                        selectedPerson.sex === 'M'
                          ? t('details_sex_m')
                          : selectedPerson.sex === 'F'
                            ? t('details_sex_f')
                            : selectedPerson.sex === 'X'
                              ? t('details_sex_x')
                              : t('details_sex_u')
                      }}
                    </span>
                    <span v-else-if="col.isDate || col.key.includes('date') || col.key === 'chan'">
                      {{ formatDisplayDate(getPersonAttr(selectedPerson, col.key)) || '-' }}
                    </span>
                    <span v-else>{{ getPersonAttr(selectedPerson, col.key) || '-' }}</span>
                    <span v-if="getFieldGapBadge(col.key)" class="gap-field-badge">
                      {{ getFieldGapBadge(col.key) }}
                    </span>
                  </template>
                  <template v-else-if="editedPersons.get(selectedPerson.id)">
                    <select
                      v-if="col.key === 'sex'"
                      :value="editedPersons.get(selectedPerson.id)!.sex || 'U'"
                      @change="
                        setPersonAttr(
                          editedPersons.get(selectedPerson.id)!,
                          'sex',
                          ($event.target as HTMLSelectElement).value
                        )
                      "
                      class="w-100"
                    >
                      <option value="M">{{ t('details_sex_m') }}</option>
                      <option value="F">{{ t('details_sex_f') }}</option>
                      <option value="X">{{ t('details_sex_x') }}</option>
                      <option value="U">{{ t('details_sex_u') }}</option>
                    </select>
                    <div v-else-if="col.key === 'id'" class="xref-input-wrapper">
                      <input
                        :value="getPersonAttr(editedPersons.get(selectedPerson.id)!, col.key) ?? ''"
                        @input="
                          setPersonAttr(
                            editedPersons.get(selectedPerson.id)!,
                            col.key,
                            ($event.target as HTMLInputElement).value
                          )
                        "
                        @focus="activeIdField = 'detail-' + selectedPerson.id"
                        @blur="activeIdField = null"
                        :class="{
                          'input-warning': !isValidGedcomXref(editedPersons.get(selectedPerson.id)?.id),
                        }"
                        :placeholder="t('field_required')"
                        class="w-100"
                      />
                      <div
                        v-if="activeIdField === 'detail-' + selectedPerson.id"
                        class="xref-tooltip"
                        @mousedown.prevent
                      >
                        <div class="xref-tooltip-header">
                          <span>📌 {{ t('xref_tooltip_title') }}</span>
                          <span
                            :class="
                              isValidGedcomXref(editedPersons.get(selectedPerson.id)?.id)
                                ? 'xref-badge-valid'
                                : 'xref-badge-invalid'
                            "
                          >
                            {{
                              isValidGedcomXref(editedPersons.get(selectedPerson.id)?.id)
                                ? '✓ ' + t('xref_valid')
                                : '⚠️ ' + t('xref_invalid')
                            }}
                          </span>
                        </div>
                        <div class="xref-tooltip-body">
                          {{ t('xref_tooltip_desc') }}
                        </div>
                      </div>
                    </div>
                    <DateInput
                      v-else-if="col.isDate || col.key.includes('date')"
                      :modelValue="getPersonAttr(editedPersons.get(selectedPerson.id)!, col.key) ?? ''"
                      @update:modelValue="setPersonAttr(editedPersons.get(selectedPerson.id)!, col.key, $event)"
                      class="w-100"
                    />
                    <input
                      v-else
                      :value="getPersonAttr(editedPersons.get(selectedPerson.id)!, col.key) ?? ''"
                      @input="
                        setPersonAttr(
                          editedPersons.get(selectedPerson.id)!,
                          col.key,
                          ($event.target as HTMLInputElement).value
                        )
                      "
                      class="w-100"
                    />
                  </template>
                </td>
              </tr>
            </tbody>
          </table>

          <!-- Weitere Namen (Alternativnamen direkt im Stammdaten-/Namensbereich) -->
          <div v-if="alternativeNames.length > 0 || effectiveIsEditing" class="alt-names-section-box">
            <div class="alt-names-section-header">
              <span class="alt-names-section-title">🏷️ {{ t('ged7_alt_names_section') }}</span>
              <button
                v-if="effectiveIsEditing"
                type="button"
                class="btn-alt-name-toggle"
                @click="isAltNameFormOpen = !isAltNameFormOpen"
              >
                {{ isAltNameFormOpen ? '✕' : '+ ' + t('ged7_add_alt_name_btn') }}
              </button>
            </div>
            <div v-if="alternativeNames.length > 0" class="alt-names-section-list">
              <span
                v-for="nm in alternativeNames"
                :key="'sec-' + nm.id"
                class="alt-name-chip"
                :data-tooltip="getAltNameChipTooltip(nm)"
              >
                <strong v-if="nm.name_type">{{ getNameTypeLabel(nm.name_type, nm.type_phrase) }}:</strong>
                <strong v-else-if="nm.nickname && nm.is_primary">{{ t('ged7_nickname_placeholder') }}:</strong>
                <template v-if="!nm.is_primary">
                  {{ (nm.full_value || `${nm.given_name || ''} ${nm.surname || ''}`).replace(/\//g, '').trim() }}
                </template>
                <em v-if="nm.nickname"> „{{ nm.nickname }}“</em>
                <button
                  v-if="effectiveIsEditing && !nm.is_primary"
                  type="button"
                  class="alt-name-del"
                  :data-tooltip="t('delete_btn')"
                  @click.stop="deleteAltName(nm.id)"
                >
                  ✕
                </button>
              </span>
            </div>
            <div v-if="effectiveIsEditing && isAltNameFormOpen" class="alt-name-inline-form">
              <select v-model="altNameType" class="w-100" :data-tooltip="getNameTypeTooltip(altNameType)">
                <option value="MAIDEN">{{ getNameTypeLabel('MAIDEN') }}</option>
                <option value="MARRIED">{{ getNameTypeLabel('MARRIED') }}</option>
                <option value="BIRTH">{{ getNameTypeLabel('BIRTH') }}</option>
                <option value="AKA">{{ getNameTypeLabel('AKA') }}</option>
                <option value="PROFESSIONAL">{{ getNameTypeLabel('PROFESSIONAL') }}</option>
                <option value="IMMIGRANT">{{ getNameTypeLabel('IMMIGRANT') }}</option>
                <option value="OTHER">{{ getNameTypeLabel('OTHER') }}</option>
              </select>
              <div v-if="getNameTypeTooltip(altNameType)" class="alt-name-type-hint">
                ℹ️ {{ getNameTypeTooltip(altNameType) }}
              </div>
              <input
                v-if="altNameType === 'OTHER'"
                v-model="altNameTypePhrase"
                :placeholder="t('ged7_name_type_phrase_placeholder')"
                class="w-100"
              />
              <input v-model="altNameGiven" :placeholder="t('col_given')" class="w-100" />
              <input v-model="altNameSurname" :placeholder="t('col_surname')" class="w-100" />
              <input v-model="altNameNick" :placeholder="t('ged7_nickname_placeholder')" class="w-100" />
              <button type="button" class="btn-alt-name-save" @click="saveAltName">💾 {{ t('save_btn') }}</button>
            </div>
          </div>

          <!-- Negativ-Fakten (NO) kompakt in Übersicht -->
          <div v-if="overviewNonEvents.length > 0" class="overview-no-row">
            <span v-for="ne in overviewNonEvents" :key="ne.id" class="overview-no-chip">
              ⊘ {{ getNonEventLabel(ne.tag) }}
            </span>
          </div>

          <!-- Edit-Modus: Datenschutz & Schreibschutz (RESN) -->
          <div v-if="effectiveIsEditing" class="resn-edit-box">
            <div class="resn-edit-title">🔐 {{ t('ged7_resn_section_title') }}</div>
            <div class="resn-checks-row">
              <label class="checkbox-label" :data-tooltip="t('ged_resn_locked_tooltip')">
                <input
                  type="checkbox"
                  :checked="restrictionTokens.includes('LOCKED')"
                  @change="toggleRestrictionFlag('LOCKED')"
                />
                <span>🔐 {{ t('ged_resn_locked') }}</span>
              </label>
              <label class="checkbox-label" :data-tooltip="t('ged_resn_confidential_tooltip')">
                <input
                  type="checkbox"
                  :checked="restrictionTokens.includes('CONFIDENTIAL')"
                  @change="toggleRestrictionFlag('CONFIDENTIAL')"
                />
                <span>🛡️ {{ t('ged_resn_confidential') }}</span>
              </label>
              <label class="checkbox-label" :data-tooltip="t('ged_resn_privacy_tooltip')">
                <input
                  type="checkbox"
                  :checked="restrictionTokens.includes('PRIVACY')"
                  @change="toggleRestrictionFlag('PRIVACY')"
                />
                <span>🔒 {{ t('ged_resn_privacy') }}</span>
              </label>
            </div>
          </div>
        </div>

        <div class="detail-section" v-if="personDetails && personDetails.notes.length > 0">
          <h3>{{ t('section_notes') }}</h3>
          <div v-if="(personDetails.note_mime || '').toLowerCase() === 'text/html'" class="notes-html-list">
            <div
              v-for="(note, idx) in personDetails.notes"
              :key="idx"
              class="note-html-card"
              v-html="sanitizeGedcomHtml(note)"
            ></div>
          </div>
          <ul v-else class="notes-list">
            <li v-for="(note, idx) in personDetails.notes" :key="idx">{{ note }}</li>
          </ul>
        </div>

        <div class="detail-section" v-if="personDetails">
          <h3>{{ t('section_relations') }}</h3>

          <h4>{{ t('parents') }}</h4>

          <!-- Edit-Modus: Eltern über suchbares Auswahlfeld zuweisen -->
          <div v-if="effectiveIsEditing" class="edit-parents-box" @click.stop>
            <!-- Vater -->
            <div
              class="picker-field"
              :class="{
                'picker-field-gap': isFatherMissing,
                'picker-field-focused': isParentGapFocused && isFatherMissing
              }"
            >
              <label>
                {{ t('father') }}:
                <span v-if="isFatherMissing" class="gap-field-badge">⚠️ {{ t('research.missingFatherBadge', 'Lücke: Vater fehlt') }}</span>
              </label>
              <div class="searchable-picker">
                <button
                  type="button"
                  class="picker-trigger-btn"
                  @click.stop="togglePicker('father')"
                >
                  <span class="picker-trigger-text">{{ selectedFatherLabel }}</span>
                  <span class="picker-chevron">▾</span>
                </button>
                <div v-if="openPicker === 'father'" class="picker-dropdown" @click.stop>
                  <input
                    v-model="fatherSearchQuery"
                    type="text"
                    class="picker-search-input"
                    :placeholder="t('details_search_person_placeholder')"
                  />
                  <div class="picker-options-list">
                    <div
                      class="picker-option"
                      :class="{ active: !selectedFatherId }"
                      @click="selectFather('')"
                    >
                      <em>{{ t('no_parent') }}</em>
                    </div>
                    <div
                      v-for="p in filteredFatherList"
                      :key="'f-' + p.id"
                      class="picker-option"
                      :class="{ active: selectedFatherId === p.id }"
                      @click="selectFather(p.id)"
                    >
                      {{ p.surname || 'N.N.' }}, {{ p.given_name || 'N.N.' }}
                      <span class="picker-opt-meta">({{ p.id }})</span>
                    </div>
                  </div>
                </div>
              </div>
            </div>

            <!-- Mutter -->
            <div
              class="picker-field"
              :class="{
                'picker-field-gap': isMotherMissing,
                'picker-field-focused': isParentGapFocused && isMotherMissing
              }"
            >
              <label>
                {{ t('mother') }}:
                <span v-if="isMotherMissing" class="gap-field-badge">⚠️ {{ t('research.missingMotherBadge', 'Lücke: Mutter fehlt') }}</span>
              </label>
              <div class="searchable-picker">
                <button
                  type="button"
                  class="picker-trigger-btn"
                  @click.stop="togglePicker('mother')"
                >
                  <span class="picker-trigger-text">{{ selectedMotherLabel }}</span>
                  <span class="picker-chevron">▾</span>
                </button>
                <div v-if="openPicker === 'mother'" class="picker-dropdown" @click.stop>
                  <input
                    v-model="motherSearchQuery"
                    type="text"
                    class="picker-search-input"
                    :placeholder="t('details_search_person_placeholder')"
                  />
                  <div class="picker-options-list">
                    <div
                      class="picker-option"
                      :class="{ active: !selectedMotherId }"
                      @click="selectMother('')"
                    >
                      <em>{{ t('no_parent') }}</em>
                    </div>
                    <div
                      v-for="p in filteredMotherList"
                      :key="'m-' + p.id"
                      class="picker-option"
                      :class="{ active: selectedMotherId === p.id }"
                      @click="selectMother(p.id)"
                    >
                      {{ p.surname || 'N.N.' }}, {{ p.given_name || 'N.N.' }}
                      <span class="picker-opt-meta">({{ p.id }})</span>
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </div>

          <!-- Lese-Modus: Eltern auflisten & fehlende Elternteile sichtbar als Lücke hervorheben -->
          <div v-else>
            <ul class="relation-cards" v-if="personDetails.parents.length > 0">
              <li
                v-for="p in personDetails.parents"
                :key="p.id"
                class="rel-card clickable-rel"
                @click="emit('jump-to', p.id)"
                :title="t('jump_to_spouse_tooltip')"
              >
                <div class="rel-card-top">
                  <span class="rel-name">
                    {{ p.surname || 'N.N.' }}, {{ p.given_name || 'N.N.' }}
                    <span v-if="getParentPedigreeLabel(p.id)" class="pedi-badge">
                      {{ getParentPedigreeLabel(p.id) }}
                    </span>
                  </span>
                  <span class="badge clickable-henry" v-if="getRelCode(p.id)">
                    {{ getRelCode(p.id) }} ↪
                  </span>
                  <span class="badge clickable-henry" v-else>↪</span>
                </div>
                <div class="marriage-info">
                  * {{ formatDisplayDate(p.birth_date) || '?' }}<span v-if="p.death_date"> · † {{ formatDisplayDate(p.death_date) }}</span>
                </div>
              </li>
            </ul>

            <!-- Fehlende Elternteile sichtbar hervorheben! -->
            <div v-if="hasMissingParentsGap" class="missing-parents-gap-box">
              <div
                v-if="isFatherMissing"
                class="gap-missing-parent-slot"
                :class="{ 'is-focused-gap': isParentGapFocused }"
              >
                <div class="gap-missing-header">
                  <span class="gap-missing-icon">⚠️</span>
                  <strong class="gap-missing-title">{{ t('research.missingFather', 'Vater nicht dokumentiert') }}</strong>
                  <span class="gap-field-badge">{{ t('research.missingGapBadge', 'Lücke: Elternlinie') }}</span>
                </div>
                <p class="gap-missing-hint">{{ t('research.missingFatherHint', 'Ahnenlinie endet hier. Keine Daten zum Vater hinterlegt.') }}</p>
              </div>

              <div
                v-if="isMotherMissing"
                class="gap-missing-parent-slot"
                :class="{ 'is-focused-gap': isParentGapFocused }"
              >
                <div class="gap-missing-header">
                  <span class="gap-missing-icon">⚠️</span>
                  <strong class="gap-missing-title">{{ t('research.missingMother', 'Mutter nicht dokumentiert') }}</strong>
                  <span class="gap-field-badge">{{ t('research.missingGapBadge', 'Lücke: Elternlinie') }}</span>
                </div>
                <p class="gap-missing-hint">{{ t('research.missingMotherHint', 'Ahnenlinie endet hier. Keine Daten zur Mutter hinterlegt.') }}</p>
              </div>
            </div>

            <p v-else-if="personDetails.parents.length === 0" class="sub-empty">-</p>
          </div>

          <h4>{{ t('spouses') }}</h4>
          <ul class="relation-cards" v-if="personDetails.spouses.length > 0">
            <li v-for="sp in personDetails.spouses" :key="sp.family_id" class="rel-card">
              <div
                class="rel-card-top"
                :class="{ 'clickable-rel': !!sp.partner_id }"
                @click="sp.partner_id && emit('jump-to', sp.partner_id)"
              >
                <span class="rel-name">{{ getSpouseSymbol(sp) }} {{ sp.partner_name || '-' }}</span>
                <span
                  v-if="sp.partner_id"
                  class="badge clickable-henry"
                  :data-tooltip="t('jump_to_spouse_tooltip')"
                >
                  {{ getRelCode(sp.partner_id) || sp.partner_henry || (getPartnerCodes ? getPartnerCodes(sp.partner_id)[0] : '') || '' }} ↪
                </span>
              </div>
              <div class="marriage-info">
                * {{ sp.partner_birth || '?' }}<span v-if="sp.partner_death"> · † {{ sp.partner_death }}</span>
              </div>

              <!-- Edit-Modus: Partnerschafts-/Eheeintrag bearbeiten (wird zentral über den Footer-Speichern-Button gespeichert) -->
              <div v-if="effectiveIsEditing" class="edit-spouse-box">
                <label class="checkbox-label unmarried-toggle" :data-tooltip="t('unmarried_partnership_tooltip')">
                  <input
                    type="checkbox"
                    :checked="isSpouseUnmarried(sp)"
                    @change="emit('update-spouse', { familyId: sp.family_id, field: 'is_unmarried', value: ($event.target as HTMLInputElement).checked })"
                  />
                  <span>⚯ {{ t('unmarried_partnership_checkbox') }}</span>
                </label>

                <div v-if="getSpouseSwitchConflictHint(sp)" class="spouse-switch-hint">
                  ⚠️ {{ getSpouseSwitchConflictHint(sp) }}
                </div>

                <template v-if="isSpouseUnmarried(sp)">
                  <div class="picker-field">
                    <label>⚯ {{ t('separation_date') }}:</label>
                    <DateInput
                      class="w-100"
                      :placeholder="formatDisplayDate('01 JUN 1995')"
                      :modelValue="editedSpouses?.get(sp.family_id)?.separation_date ?? sp.separation_date ?? ''"
                      @update:modelValue="emit('update-spouse', { familyId: sp.family_id, field: 'separation_date', value: $event })"
                    />
                  </div>
                  <div class="spouse-edit-footer">
                    <label class="checkbox-label">
                      <input
                        type="checkbox"
                        :checked="editedSpouses?.get(sp.family_id)?.is_separated ?? Boolean(sp.is_separated)"
                        @change="emit('update-spouse', { familyId: sp.family_id, field: 'is_separated', value: ($event.target as HTMLInputElement).checked })"
                      />
                      <span>{{ t('is_separated') }}</span>
                    </label>
                    <button
                      type="button"
                      class="btn-unlink-spouse"
                      @click="handleUnlinkSpouse(sp.family_id)"
                      :disabled="isLoading"
                    >
                      🗑️ {{ t('unlink_spouse_btn') }}
                    </button>
                  </div>
                </template>

                <template v-else>
                  <div class="picker-field">
                    <label>⚭ {{ t('wedding_date') }}:</label>
                    <DateInput
                      class="w-100"
                      :placeholder="formatDisplayDate('12 MAY 1950')"
                      :modelValue="editedSpouses?.get(sp.family_id)?.marriage_date ?? sp.marriage_date ?? ''"
                      @update:modelValue="emit('update-spouse', { familyId: sp.family_id, field: 'marriage_date', value: $event })"
                    />
                  </div>
                  <div class="picker-field">
                    <label>📍 {{ t('ged7_marriage_place') }}:</label>
                    <input
                      class="w-100"
                      :value="editedSpouses?.get(sp.family_id)?.marriage_place ?? sp.marriage_place ?? ''"
                      @input="emit('update-spouse', { familyId: sp.family_id, field: 'marriage_place', value: ($event.target as HTMLInputElement).value })"
                    />
                  </div>
                  <div class="picker-field">
                    <label>🏷️ {{ t('ged7_marriage_type') }}:</label>
                    <input
                      class="w-100"
                      :placeholder="t('ged7_marriage_type_placeholder')"
                      :value="editedSpouses?.get(sp.family_id)?.marriage_type ?? sp.marriage_type ?? ''"
                      @input="emit('update-spouse', { familyId: sp.family_id, field: 'marriage_type', value: ($event.target as HTMLInputElement).value })"
                    />
                  </div>
                  <div class="picker-field">
                    <label>⚮ {{ t('divorce_date') }}:</label>
                    <DateInput
                      class="w-100"
                      :placeholder="formatDisplayDate('01 JUN 1970')"
                      :modelValue="editedSpouses?.get(sp.family_id)?.divorce_date ?? sp.divorce_date ?? ''"
                      @update:modelValue="emit('update-spouse', { familyId: sp.family_id, field: 'divorce_date', value: $event })"
                    />
                  </div>
                  <div class="spouse-edit-footer">
                    <label class="checkbox-label">
                      <input
                        type="checkbox"
                        :checked="editedSpouses?.get(sp.family_id)?.is_divorced ?? sp.is_divorced"
                        @change="emit('update-spouse', { familyId: sp.family_id, field: 'is_divorced', value: ($event.target as HTMLInputElement).checked })"
                      />
                      <span>{{ t('is_divorced') }}</span>
                    </label>
                    <button
                      type="button"
                      class="btn-unlink-spouse"
                      @click="handleUnlinkSpouse(sp.family_id)"
                      :disabled="isLoading"
                    >
                      🗑️ {{ t('unlink_spouse_btn') }}
                    </button>
                  </div>
                </template>
              </div>

              <!-- Lese-Modus: Partnerschafts-/Ehedaten anzeigen -->
              <div v-else class="marriage-info">
                <template v-if="sp.is_unmarried">
                  ⚯ {{ t('unmarried_partnership_label') }}
                  <span v-if="sp.is_separated || sp.separation_date">
                    · {{ t('is_separated') }}: {{ formatDisplayDate(sp.separation_date) || '✓' }}
                  </span>
                </template>
                <template v-else>
                  ⚭ {{ t('wedding_date') }}: {{ formatDisplayDate(sp.marriage_date) || '-' }}
                  <span v-if="sp.marriage_place"> · 📍 {{ sp.marriage_place }}</span>
                  <span v-if="sp.marriage_type" class="pedi-badge">{{ sp.marriage_type }}</span>
                  <span v-if="sp.is_divorced || sp.divorce_date">
                    · ⚮ {{ t('divorce_date') }}: {{ formatDisplayDate(sp.divorce_date) || '✓' }}
                  </span>
                </template>
              </div>
            </li>
          </ul>
          <p v-else class="sub-empty">-</p>

          <!-- Edit-Modus: Bestehende Person als Partner hinzufügen (Suchbar) -->
          <div v-if="effectiveIsEditing" class="add-relation-box" @click.stop>
            <div class="searchable-picker">
              <button
                type="button"
                class="picker-trigger-btn add-trigger"
                @click.stop="togglePicker('partner')"
              >
                <span>{{ t('link_spouse_btn') }}</span>
                <span class="picker-chevron">▾</span>
              </button>
              <div v-if="openPicker === 'partner'" class="picker-dropdown" @click.stop>
                <div class="partner-mode-toggle" role="group" :aria-label="t('link_spouse_btn')">
                  <button
                    type="button"
                    class="partner-mode-btn"
                    :class="{ active: !newPartnerIsUnmarried }"
                    @click.stop="newPartnerIsUnmarried = false"
                  >
                    ⚭ {{ t('partner_mode_marriage') }}
                  </button>
                  <button
                    type="button"
                    class="partner-mode-btn"
                    :class="{ active: newPartnerIsUnmarried }"
                    @click.stop="newPartnerIsUnmarried = true"
                  >
                    ⚯ {{ t('partner_mode_unmarried') }}
                  </button>
                </div>
                <input
                  v-model="partnerSearchQuery"
                  type="text"
                  class="picker-search-input"
                  :placeholder="t('details_search_person_placeholder')"
                />
                <div class="picker-options-list">
                  <div
                    v-for="p in availablePartnerCandidates"
                    :key="'sp-cand-' + p.id"
                    class="picker-option"
                    @click="handleLinkSpouseById(p.id)"
                  >
                    ➕ {{ p.surname || 'N.N.' }}, {{ p.given_name || 'N.N.' }}
                    <span class="picker-opt-meta">({{ p.id }})</span>
                  </div>
                </div>
              </div>
            </div>
          </div>

          <h4>{{ t('children') }} ({{ personDetails.children.length }})</h4>

          <!-- Auffällige Kinderlücke hervorheben -->
          <div
            v-if="childGapTask"
            class="gap-missing-callout"
            :class="{ 'is-focused-gap': focusedTask?.gap_type === 'CHILD_GAP' }"
          >
            <div class="gap-callout-header">
              <span class="gap-callout-icon">👶</span>
              <strong>{{ t('research.childGapDetected', 'Auffällige Kinderlücke') }}:</strong>
              <span class="gap-field-badge">{{ t('research.typeChildGap', 'Kinderlücke') }}</span>
            </div>
            <p class="gap-callout-desc">{{ childGapTask.description }}</p>
          </div>

          <ul class="relation-cards" v-if="personDetails.children.length > 0">
            <li
              v-for="c in personDetails.children"
              :key="c.id"
              class="rel-card clickable-rel"
              @click="emit('jump-to', c.id)"
            >
              <div class="rel-card-top">
                <span class="rel-name">{{ c.surname || 'N.N.' }}, {{ c.given_name || 'N.N.' }}</span>
                <div class="rel-card-actions">
                  <span class="badge clickable-henry" v-if="getRelCode(c.id)">
                    {{ getRelCode(c.id) }} ↪
                  </span>
                  <span class="badge clickable-henry" v-else>↪</span>
                  <button
                    v-if="effectiveIsEditing"
                    type="button"
                    class="btn-unlink-child"
                    :data-tooltip="t('unlink_child_btn')"
                    @click.stop="handleRemoveChild(c.id)"
                    :disabled="isLoading"
                  >
                    ✕
                  </button>
                </div>
              </div>
              <div class="marriage-info">
                * {{ formatDisplayDate(c.birth_date) || '?' }}<span v-if="c.death_date"> · † {{ formatDisplayDate(c.death_date) }}</span>
              </div>
              <div class="child-other-parents">
                <template v-if="getOtherParents(c.id).length > 0">
                  <button
                    v-for="op in getOtherParents(c.id)"
                    :key="'op-' + c.id + '-' + op.id"
                    type="button"
                    class="btn-other-parent-link"
                    :data-tooltip="t('table_jump_to_person_tooltip')"
                    @click.stop="emit('jump-to', op.id)"
                  >
                    {{ getParentRoleLabel(op) }}: {{ op.surname || 'N.N.' }}, {{ op.given_name || 'N.N.' }} ↪
                  </button>
                </template>
                <span v-else class="other-parent-unknown">
                  {{ t('other_parent') }}: ?
                </span>
              </div>
            </li>
          </ul>
          <p v-else class="sub-empty">-</p>

          <!-- Edit-Modus: Bestehendes Kind zuweisen (Suchbar) -->
          <div v-if="effectiveIsEditing" class="add-relation-box" @click.stop>
            <div class="searchable-picker">
              <button
                type="button"
                class="picker-trigger-btn add-trigger"
                @click.stop="togglePicker('child')"
              >
                <span>{{ t('add_child_btn') }}</span>
                <span class="picker-chevron">▾</span>
              </button>
              <div v-if="openPicker === 'child'" class="picker-dropdown" @click.stop>
                <input
                  v-model="childSearchQuery"
                  type="text"
                  class="picker-search-input"
                  :placeholder="t('details_search_person_placeholder')"
                />
                <div class="picker-options-list">
                  <div
                    v-for="p in availableChildCandidates"
                    :key="'ch-cand-' + p.id"
                    class="picker-option"
                    @click="handleAddChildById(p.id)"
                  >
                    ➕ {{ p.surname || 'N.N.' }}, {{ p.given_name || 'N.N.' }}
                    <span class="picker-opt-meta">({{ p.id }})</span>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>
        </template>
      </div>

      <!-- Zentraler Speichern-Footer im Bearbeitungsmodus (1 Button statt 3 Einzel-Buttons) -->
      <div v-if="effectiveIsEditing" class="drawer-save-footer">
        <button
          type="button"
          class="btn-save-all"
          @click="emit('save-changes')"
          :disabled="isLoading || hasInvalidEditedPerson"
        >
          {{ t('details_save_all_btn') }}
        </button>
      </div>

      <!-- Fester Bereich ganz unten: Kürzester Pfad -->
      <ShortestPathModal
        mode="footer"
        :search-query="shortestPathSearchQuery"
        :include-spouses="shortestPathIncludeSpouses"
        :search-results="shortestPathSearchResults"
        :get-code="getCode"
        @update:search-query="emit('update:shortestPathSearchQuery', $event)"
        @update:include-spouses="emit('update:shortestPathIncludeSpouses', $event)"
        @start-path="emit('start-shortest-path', $event)"
      />
    </div>
  </aside>
</template>

<style scoped>
.details-pane {
  position: relative;
  height: 100%;
  width: 0;
  flex-shrink: 0;
  background: #ffffff;
  border-left: 1px solid transparent;
  transition: width 0.24s cubic-bezier(0.4, 0, 0.2, 1);
  z-index: 40;
}

.details-pane.is-open {
  width: 390px;
  border-left-color: #e2e8f0;
  box-shadow: -4px 0 16px rgba(15, 23, 42, 0.05);
}

.details-pane.is-tree-mode {
  position: absolute;
  top: 0;
  right: 0;
  height: 100%;
  width: 390px;
  border-left: 1px solid #e2e8f0;
  box-shadow: -6px 0 24px rgba(15, 23, 42, 0.12);
  transform: translateX(100%);
  transition: transform 0.26s cubic-bezier(0.4, 0, 0.2, 1);
}

.details-pane.is-tree-mode.is-open {
  transform: translateX(0);
}

.details-pane.is-design-mode {
  z-index: 70;
}

.details-pane.is-tree-mode .details-toggle-btn {
  top: 50%;
  bottom: auto;
  transform: translateY(-50%);
}

.details-inner {
  width: 390px;
  height: 100%;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  background: #ffffff;
}

.details-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 0.75rem;
  padding: 0.85rem 1.1rem;
  background: #f8fafc;
  border-bottom: 1px solid #e2e8f0;
  flex-shrink: 0;
}

.drawer-person-actions {
  display: flex;
  gap: 8px;
  padding: 8px 1.1rem;
  background: #ffffff;
  border-bottom: 1px solid #f1f5f9;
  flex-shrink: 0;
}

.drawer-locked-banner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 8px 1.1rem;
  background: #fffbeb;
  border-bottom: 1px solid #fde68a;
  color: #92400e;
  font-size: 0.78rem;
  font-weight: 600;
  flex-shrink: 0;
}

.btn-unlock-person {
  background: #f59e0b;
  color: #ffffff;
  border: none;
  border-radius: 5px;
  padding: 4px 9px;
  font-size: 0.75rem;
  font-weight: 600;
  cursor: pointer;
  white-space: nowrap;
}

.btn-unlock-person:hover {
  background: #d97706;
}

.drawer-tabs-bar {
  display: flex;
  gap: 4px;
  padding: 6px 1.1rem;
  background: #f8fafc;
  border-bottom: 1px solid #e2e8f0;
  flex-shrink: 0;
}

.drawer-tab-btn {
  flex: 1;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 4px;
  padding: 5px 6px;
  border: 1px solid transparent;
  border-radius: 6px;
  background: transparent;
  color: #475569;
  font-size: 0.76rem;
  font-weight: 600;
  cursor: pointer;
}

.drawer-tab-btn.active {
  background: #ffffff;
  border-color: #cbd5e1;
  color: #0f172a;
  box-shadow: 0 1px 2px rgba(15, 23, 42, 0.06);
}

.drawer-tab-count {
  background: #e2e8f0;
  color: #334155;
  padding: 0 5px;
  border-radius: 999px;
  font-size: 0.68rem;
}

.resn-locked-badge {
  background: #fef3c7 !important;
  color: #92400e !important;
  border-color: #fde68a !important;
}

.resn-conf-badge {
  background: #fee2e2 !important;
  color: #991b1b !important;
  border-color: #fecaca !important;
}

.resn-priv-badge {
  background: #f3e8ff !important;
  color: #6b21a8 !important;
  border-color: #e9d5ff !important;
}

.alt-names-header-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  margin-top: 6px;
}

.alt-name-chip {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 2px 7px;
  border-radius: 999px;
  background: #e2e8f0;
  color: #334155;
  font-size: 0.72rem;
}

.alt-name-del {
  background: none;
  border: none;
  color: #64748b;
  cursor: pointer;
  padding: 0 2px;
  font-size: 0.7rem;
}

.pedi-badge {
  display: inline-block;
  margin-left: 5px;
  padding: 1px 6px;
  border-radius: 999px;
  background: #e0f2fe;
  color: #0369a1;
  font-size: 0.68rem;
  font-weight: 600;
}

.overview-no-row {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 8px;
}

.overview-no-chip {
  padding: 2px 8px;
  border-radius: 999px;
  background: #f1f5f9;
  border: 1px solid #cbd5e1;
  color: #334155;
  font-size: 0.74rem;
  font-weight: 600;
}

.resn-edit-box {
  margin-top: 10px;
  padding: 8px 10px;
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.resn-edit-title {
  font-size: 0.76rem;
  font-weight: 700;
  color: #334155;
}

.resn-checks-row {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
  font-size: 0.76rem;
}

.alt-names-section-box {
  margin-top: 8px;
  padding: 8px 10px;
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.alt-names-section-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.alt-names-section-title {
  font-size: 0.76rem;
  font-weight: 700;
  color: #334155;
}

.alt-names-section-list {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
}

.alt-name-add-row {
  margin-top: 4px;
}

.btn-alt-name-toggle {
  background: #eff6ff;
  border: 1px solid #bfdbfe;
  color: #1d4ed8;
  border-radius: 4px;
  padding: 3px 8px;
  font-size: 0.74rem;
  font-weight: 600;
  cursor: pointer;
}

.alt-name-inline-form {
  display: flex;
  flex-direction: column;
  gap: 5px;
  margin-top: 4px;
}

.alt-name-type-hint {
  font-size: 0.71rem;
  line-height: 1.3;
  color: #475569;
  background: #f1f5f9;
  border-radius: 4px;
  padding: 3px 6px;
}

.btn-alt-name-save {
  background: #2563eb;
  color: #fff;
  border: none;
  border-radius: 4px;
  padding: 4px 10px;
  font-size: 0.75rem;
  font-weight: 600;
  cursor: pointer;
  align-self: flex-start;
}

.notes-html-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.note-html-card {
  padding: 8px 10px;
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  font-size: 0.82rem;
  line-height: 1.45;
}

.note-html-card :deep(p) {
  margin: 0 0 6px 0;
}

.note-html-card :deep(p:last-child) {
  margin-bottom: 0;
}

.drawer-action-btn {
  flex: 1;
  padding: 5px 8px;
  font-size: 0.78rem;
  font-weight: 600;
  border-radius: 6px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 4px;
  transition: all 0.15s ease;
}

.btn-action-merge {
  color: #0369a1;
  background: #f0f9ff;
  border: 1px solid #bae6fd;
}
.btn-action-merge:hover {
  background: #e0f2fe;
}

.btn-action-delete {
  color: #b91c1c;
  background: #fff1f2;
  border: 1px solid #fecaca;
}
.btn-action-delete:hover {
  background: #fee2e2;
}

.details-kicker {
  display: block;
  font-size: 0.68rem;
  font-weight: 800;
  text-transform: uppercase;
  letter-spacing: 0.06em;
  color: #64748b;
  margin-bottom: 0.15rem;
}

.details-person-name {
  margin: 0;
  font-size: 1.05rem;
  font-weight: 800;
  color: #0f172a;
  line-height: 1.25;
}

.details-badges {
  display: flex;
  flex-wrap: wrap;
  gap: 0.35rem;
  margin-top: 0.4rem;
}

.meta-badge {
  display: inline-flex;
  align-items: center;
  padding: 0.14rem 0.5rem;
  font-size: 0.72rem;
  font-weight: 700;
  border-radius: 999px;
  background: #eff6ff;
  color: #1d4ed8;
  border: 1px solid #bfdbfe;
}

.meta-badge.id-badge {
  background: #f1f5f9;
  color: #475569;
  border-color: #cbd5e1;
  font-family: monospace;
}

.meta-badge.partner-code-meta-badge {
  background: #fff7ed;
  color: #9a3412;
  border-color: #fed7aa;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
}

.partner-code-inline {
  color: #9a3412;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
}

.details-header-actions {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}
.btn-drawer-fanchart {
  background: #eff6ff;
  color: #1d4ed8;
  border: 1px solid #bfdbfe;
  border-radius: 6px;
  padding: 4px 8px;
  font-size: 0.72rem;
  font-weight: 600;
  cursor: pointer;
  white-space: nowrap;
  transition: background 0.15s ease, border-color 0.15s ease;
}
.btn-drawer-fanchart:hover {
  background: #dbeafe;
  border-color: #93c5fd;
}
.btn-drawer-close {
  background: transparent;
  color: #64748b;
  border: 1px solid transparent;
  border-radius: 6px;
  width: 28px;
  height: 28px;
  padding: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 0.85rem;
  cursor: pointer;
  flex-shrink: 0;
}

.btn-drawer-close:hover {
  background: #e2e8f0;
  color: #0f172a;
}

.details-scroll-area {
  padding: 1rem 1.1rem;
  overflow-y: auto;
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  gap: 1.15rem;
}

.details-toggle-btn {
  position: absolute;
  left: -34px;
  bottom: 24px;
  width: 34px;
  background: #ffffff;
  border: 1px solid #cbd5e1;
  border-right: none;
  border-radius: 10px 0 0 10px;
  box-shadow: -3px 0 10px rgba(15, 23, 42, 0.08);
  cursor: pointer;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  color: #334155;
  z-index: 45;
  padding: 12px 4px;
  transition: all 0.15s ease;
}

.details-toggle-btn:hover {
  background: #f8fafc;
  color: #2563eb;
}

.details-toggle-btn .icon {
  font-size: 0.78rem;
}

.details-toggle-btn .toggle-text {
  writing-mode: vertical-rl;
  text-orientation: mixed;
  font-size: 0.75rem;
  font-weight: 700;
  letter-spacing: 0.08em;
  color: #475569;
  margin-top: 6px;
}

.detail-section h3 {
  font-size: 0.78rem;
  font-weight: 800;
  text-transform: uppercase;
  letter-spacing: 0.05em;
  color: #475569;
  border-bottom: 1px solid #e2e8f0;
  padding-bottom: 0.35rem;
  margin: 0 0 0.65rem 0;
}

.detail-section h4 {
  font-size: 0.8rem;
  font-weight: 700;
  margin: 0.75rem 0 0.35rem 0;
  color: #334155;
}

.detail-table {
  width: 100%;
  border-collapse: collapse;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  overflow: hidden;
}

.detail-table td {
  padding: 0.38rem 0.6rem;
  border-bottom: 1px solid #f1f5f9;
  font-size: 0.82rem;
  vertical-align: middle;
}

.attr-label-cell {
  width: 38%;
  font-weight: 600;
  color: #475569;
  background: #f8fafc;
}

.attr-val-cell {
  color: #0f172a;
}

.xref-code {
  font-size: 0.76rem;
  background: #f1f5f9;
  padding: 1px 5px;
  border-radius: 4px;
  color: #334155;
}

.w-100 {
  width: 100%;
  padding: 0.34rem 0.5rem;
  border: 1px solid #cbd5e1;
  border-radius: 5px;
  font-size: 0.8rem;
  color: #0f172a;
  background: #ffffff;
  box-sizing: border-box;
}

.w-100:focus {
  outline: none;
  border-color: #2563eb;
  box-shadow: 0 0 0 2px rgba(37, 99, 235, 0.15);
}

.notes-list {
  margin: 0;
  padding-left: 1.1rem;
  font-size: 0.82rem;
  color: #334155;
  line-height: 1.45;
}

/* Relation Cards */
.relation-cards {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 0.45rem;
}

.rel-card {
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 7px;
  padding: 0.5rem 0.65rem;
  transition: border-color 0.15s, background-color 0.15s;
}

.rel-card.clickable-rel,
.rel-card-top.clickable-rel {
  cursor: pointer;
}

.rel-card.clickable-rel:hover {
  background: #eff6ff;
  border-color: #bfdbfe;
}

.rel-card-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
}

.rel-card-actions {
  display: flex;
  align-items: center;
  gap: 0.35rem;
}

.rel-name {
  font-size: 0.83rem;
  font-weight: 700;
  color: #0f172a;
}

.badge {
  background: #e2e8f0;
  color: #334155;
  padding: 2px 6px;
  border-radius: 4px;
  font-size: 0.72rem;
  font-weight: 700;
}

.clickable-henry {
  background: #dbeafe;
  color: #1d4ed8;
  cursor: pointer;
  transition: all 0.15s;
}

.clickable-henry:hover {
  background: #2563eb;
  color: #ffffff;
}

.marriage-info {
  font-size: 0.75rem;
  color: #64748b;
  margin-top: 2px;
}

.sub-empty {
  margin: 0.2rem 0 0.5rem 0;
  font-size: 0.8rem;
  color: #94a3b8;
}

/* Searchable Pickers in Edit Mode */
.edit-parents-box {
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  padding: 0.65rem;
  border-radius: 7px;
  display: flex;
  flex-direction: column;
  gap: 0.55rem;
}

.picker-field {
  display: flex;
  flex-direction: column;
  gap: 0.22rem;
}

.picker-field label {
  font-size: 0.75rem;
  font-weight: 700;
  color: #475569;
}

.searchable-picker {
  position: relative;
}

.picker-trigger-btn {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  padding: 0.38rem 0.6rem;
  background: #ffffff;
  color: #0f172a;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  font-size: 0.8rem;
  font-weight: 600;
  cursor: pointer;
  text-align: left;
}

.picker-trigger-btn:hover {
  border-color: #94a3b8;
}

.picker-trigger-btn.add-trigger {
  background: #eff6ff;
  color: #1d4ed8;
  border: 1px dashed #93c5fd;
}

.picker-trigger-text {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.picker-chevron {
  color: #64748b;
  font-size: 0.75rem;
}

.picker-dropdown {
  position: absolute;
  top: calc(100% + 4px);
  left: 0;
  right: 0;
  z-index: 150;
  background: #ffffff;
  border: 1px solid #cbd5e1;
  border-radius: 7px;
  box-shadow: 0 10px 24px rgba(15, 23, 42, 0.16);
  padding: 0.45rem;
  display: flex;
  flex-direction: column;
  gap: 0.35rem;
}

.picker-search-input {
  width: 100%;
  padding: 0.34rem 0.5rem;
  border: 1px solid #3b82f6;
  border-radius: 5px;
  font-size: 0.78rem;
  box-sizing: border-box;
}

.picker-search-input:focus {
  outline: none;
}

.picker-options-list {
  max-height: 180px;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
}

.picker-option {
  padding: 0.35rem 0.5rem;
  font-size: 0.78rem;
  color: #1e293b;
  border-radius: 4px;
  cursor: pointer;
}

.picker-option:hover {
  background: #eff6ff;
}

.picker-option.active {
  background: #2563eb;
  color: #ffffff;
}

.picker-opt-meta {
  font-size: 0.72rem;
  color: #64748b;
  margin-left: 4px;
}

.picker-option.active .picker-opt-meta {
  color: #dbeafe;
}

.edit-spouse-box {
  background: #ffffff;
  border: 1px solid #e2e8f0;
  padding: 0.55rem;
  border-radius: 6px;
  margin-top: 0.45rem;
  display: flex;
  flex-direction: column;
  gap: 0.45rem;
}

.spouse-edit-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  margin-top: 0.15rem;
}

.checkbox-label {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  font-size: 0.78rem;
  color: #334155;
  cursor: pointer;
}

.unmarried-toggle {
  font-weight: 600;
  padding-bottom: 0.2rem;
  border-bottom: 1px dashed #e2e8f0;
}

.spouse-switch-hint {
  font-size: 0.72rem;
  line-height: 1.35;
  color: #92400e;
  background: #fffbeb;
  border: 1px solid #fde68a;
  border-radius: 5px;
  padding: 0.35rem 0.45rem;
}

.partner-mode-toggle {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 0.25rem;
  padding: 0.3rem 0.35rem;
  background: #f8fafc;
  border-bottom: 1px solid #e2e8f0;
}

.partner-mode-btn {
  border: 1px solid #cbd5e1;
  background: #ffffff;
  color: #475569;
  border-radius: 5px;
  padding: 0.24rem 0.4rem;
  font-size: 0.74rem;
  font-weight: 600;
  cursor: pointer;
  transition: background-color 0.15s, color 0.15s, border-color 0.15s;
}

.partner-mode-btn.active {
  background: #e0f2fe;
  color: #0369a1;
  border-color: #7dd3fc;
}

.btn-unlink-spouse {
  background: #fee2e2;
  color: #b91c1c;
  border: 1px solid #fecaca;
  border-radius: 5px;
  padding: 0.25rem 0.55rem;
  font-size: 0.74rem;
  font-weight: 700;
  cursor: pointer;
}

.btn-unlink-spouse:hover:not(:disabled) {
  background: #fecaca;
}

.btn-unlink-child {
  background: #fee2e2;
  border: 1px solid #fecaca;
  border-radius: 4px;
  cursor: pointer;
  color: #b91c1c;
  font-size: 0.7rem;
  font-weight: 700;
  padding: 1px 5px;
}

.btn-unlink-child:hover:not(:disabled) {
  background: #fecaca;
}

.child-other-parents {
  display: flex;
  flex-wrap: wrap;
  gap: 0.25rem;
  margin-top: 0.28rem;
}

.btn-other-parent-link {
  background: #f1f5f9;
  color: #334155;
  border: 1px solid #cbd5e1;
  border-radius: 4px;
  padding: 0.12rem 0.42rem;
  font-size: 0.72rem;
  font-weight: 500;
  cursor: pointer;
  text-align: left;
  transition: background-color 0.12s ease, border-color 0.12s ease, color 0.12s ease;
}

.btn-other-parent-link:hover {
  background: #e0f2fe;
  border-color: #7dd3fc;
  color: #0369a1;
}

.other-parent-unknown {
  font-size: 0.72rem;
  color: #94a3b8;
  font-style: italic;
}

.add-relation-box {
  margin-top: 0.45rem;
}

.parent-error-alert {
  background: #fef2f2;
  color: #b91c1c;
  border: 1px solid #fecaca;
  padding: 0.5rem 0.65rem;
  border-radius: 6px;
  font-size: 0.8rem;
  font-weight: 600;
}

/* Sticky Save All Footer */
.drawer-save-footer {
  padding: 0.65rem 1.1rem;
  background: #f8fafc;
  border-top: 1px solid #e2e8f0;
  flex-shrink: 0;
}

.btn-save-all {
  width: 100%;
  padding: 0.55rem 0.9rem;
  background: #10b981;
  color: #ffffff;
  border: 1px solid #059669;
  border-radius: 7px;
  font-size: 0.84rem;
  font-weight: 700;
  cursor: pointer;
  box-shadow: 0 1px 3px rgba(16, 185, 129, 0.25);
  transition: background 0.15s;
}

.btn-save-all:hover:not(:disabled) {
  background: #059669;
}

.btn-save-all:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.input-warning {
  border: 2px solid #f59e0b !important;
  background-color: #fffbeb !important;
}

.xref-input-wrapper {
  position: relative;
  display: block;
  width: 100%;
}

.xref-tooltip {
  position: absolute;
  top: 100%;
  left: 0;
  z-index: 1000;
  min-width: 260px;
  max-width: 320px;
  margin-top: 4px;
  padding: 8px 10px;
  background: #0f172a;
  color: #f8fafc;
  border-radius: 6px;
  font-size: 0.75rem;
  line-height: 1.4;
  box-shadow: 0 6px 16px rgba(15, 23, 42, 0.25);
}

.xref-tooltip-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 8px;
  margin-bottom: 4px;
  padding-bottom: 4px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.15);
  font-weight: 600;
}

.xref-tooltip-body {
  font-size: 0.72rem;
  color: #cbd5e1;
}

.xref-badge-valid {
  color: #34d399;
  font-weight: bold;
}

.xref-badge-invalid {
  color: #fbbf24;
  font-weight: bold;
}

/* Forschungsassistent Gap Highlights */
.drawer-research-banner {
  background: #f0fdf4;
  border-bottom: 1px solid #bbf7d0;
  padding: 10px 16px;
  flex-shrink: 0;
}
.banner-title-row {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 0.8rem;
  color: #166534;
  margin-bottom: 6px;
}
.banner-icon {
  font-size: 0.95rem;
}
.banner-tags-row {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}
.banner-gap-pill {
  font-size: 0.72rem;
  font-weight: 600;
  padding: 2px 8px;
  border-radius: 12px;
  cursor: pointer;
  background: #ffffff;
  border: 1px solid #cbd5e1;
  color: #334155;
  transition: all 0.15s ease;
}
.banner-gap-pill:hover {
  border-color: #3b82f6;
  color: #2563eb;
}
.banner-gap-pill.is-active-pill {
  background: #2563eb !important;
  color: #ffffff !important;
  border-color: #2563eb !important;
}
.banner-gap-pill.type-missing_parents {
  background: #fee2e2;
  color: #991b1b;
  border-color: #fca5a5;
}
.banner-gap-pill.type-missing_death {
  background: #fef3c7;
  color: #92400e;
  border-color: #fde68a;
}
.banner-gap-pill.type-missing_place {
  background: #e0f2fe;
  color: #0369a1;
  border-color: #bae6fd;
}
.banner-gap-pill.type-child_gap {
  background: #f3e8ff;
  color: #6b21a8;
  border-color: #d8b4fe;
}
.banner-advice-snippet {
  margin-top: 8px;
  font-size: 0.75rem;
  color: #166534;
  line-height: 1.35;
  background: #ffffff;
  padding: 6px 10px;
  border-radius: 4px;
  border: 1px solid #dcfce7;
}

/* Table Gap Highlights */
.detail-table tr.row-highlight-gap {
  background-color: #fffbeb !important;
  border-left: 3px solid #f59e0b;
}
.detail-table tr.row-focused-gap {
  background-color: #fef3c7 !important;
  border-left: 4px solid #d97706;
}
.gap-field-badge {
  display: inline-block;
  margin-left: 8px;
  font-size: 0.7rem;
  font-weight: 600;
  color: #92400e;
  background: #fef3c7;
  border: 1px solid #fde68a;
  border-radius: 4px;
  padding: 1px 6px;
  vertical-align: middle;
}
.gap-field-badge.edit-badge {
  margin-top: 4px;
  margin-left: 0;
}

/* Parents Gap Highlights */
.picker-field.picker-field-gap {
  background: #fffbeb;
  padding: 6px 8px;
  border-radius: 6px;
  border: 1px dashed #f59e0b;
}
.picker-field.picker-field-focused {
  background: #fef3c7;
  border: 2px solid #d97706;
}
.missing-parents-gap-box {
  margin-top: 8px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.gap-missing-parent-slot {
  border: 2px dashed #f59e0b;
  background: #fffbeb;
  border-radius: 6px;
  padding: 8px 12px;
  transition: all 0.2s ease;
}
.gap-missing-parent-slot.is-focused-gap {
  border: 2px solid #d97706;
  background: #fef3c7;
  box-shadow: 0 0 8px rgba(217, 119, 6, 0.2);
}
.gap-missing-header {
  display: flex;
  align-items: center;
  gap: 6px;
  color: #92400e;
  font-size: 0.82rem;
}
.gap-missing-title {
  color: #92400e;
}
.gap-missing-hint {
  font-size: 0.74rem;
  color: #b45309;
  margin: 3px 0 0 0;
}

/* Children Gap Highlight */
.gap-missing-callout {
  border: 1px solid #fde68a;
  background: #fffbeb;
  border-radius: 6px;
  padding: 8px 12px;
  margin-bottom: 10px;
}
.gap-missing-callout.is-focused-gap {
  border: 2px solid #d97706;
  background: #fef3c7;
}
.gap-callout-header {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 0.8rem;
  color: #92400e;
}
.gap-callout-desc {
  font-size: 0.76rem;
  color: #b45309;
  margin: 4px 0 0 0;
}

/* Lineage Branch Context Block */
.branch-context-card {
  border: 1px solid #cbd5e1;
  border-left: 4px solid #0f766e;
  border-radius: 6px;
  background: #f8fafc;
  padding: 9px 11px;
  margin-bottom: 12px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.branch-context-readonly {
  border-left-color: #64748b;
  background: #f1f5f9;
}
.branch-context-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}
.branch-context-title {
  font-size: 0.8rem;
  font-weight: 700;
  color: #0f172a;
}
.branch-level-badge {
  font-size: 0.7rem;
  font-weight: 600;
  background: #e2e8f0;
  color: #334155;
  padding: 2px 6px;
  border-radius: 999px;
}
.branch-defined-body,
.branch-inherited-or-candidate,
.branch-inline-form,
.branch-free-list,
.branch-free-switch {
  display: flex;
  flex-direction: column;
  gap: 5px;
}
.branch-defined-name-row {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px;
  font-size: 0.85rem;
  color: #0f172a;
}
.branch-color-dot {
  width: 9px;
  height: 9px;
  border-radius: 50%;
  display: inline-block;
  flex-shrink: 0;
}
.branch-short-code-pill {
  font-size: 0.68rem;
  font-weight: 700;
  background: #e0f2fe;
  color: #0369a1;
  padding: 1px 6px;
  border-radius: 4px;
}
.branch-meta-line {
  font-size: 0.74rem;
  color: #475569;
}
.branch-notes-snippet {
  font-size: 0.76rem;
  color: #334155;
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 4px;
  padding: 4px 7px;
  white-space: pre-wrap;
}
.branch-inherited-row {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px;
  font-size: 0.78rem;
}
.branch-inherited-label {
  color: #475569;
}
.branch-inherited-pill {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  background: #ffffff;
  border: 1px solid #94a3b8;
  border-radius: 999px;
  padding: 2px 9px;
  font-size: 0.76rem;
  font-weight: 600;
  color: #0f172a;
  cursor: pointer;
}
.branch-inherited-pill:hover {
  background: #e2e8f0;
}
.branch-actions-row {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 2px;
}
.btn-branch-define,
.btn-branch-action,
.btn-branch-save {
  border-radius: 4px;
  font-size: 0.74rem;
  font-weight: 600;
  padding: 4px 8px;
  cursor: pointer;
}
.btn-branch-define {
  align-self: flex-start;
  background: #ecfdf5;
  color: #065f46;
  border: 1px solid #a7f3d0;
}
.btn-branch-define:hover {
  background: #d1fae5;
}
.btn-branch-action {
  background: #ffffff;
  color: #334155;
  border: 1px solid #cbd5e1;
}
.btn-branch-action:hover {
  background: #f1f5f9;
}
.btn-branch-danger {
  color: #b91c1c;
  border-color: #fecaca;
}
.btn-branch-danger:hover {
  background: #fef2f2;
}
.btn-branch-save {
  background: #0f766e;
  color: #ffffff;
  border: 1px solid #0f766e;
}
.btn-branch-save:disabled {
  opacity: 0.6;
  cursor: default;
}
.branch-confirm-label {
  font-size: 0.74rem;
  color: #b91c1c;
  font-weight: 600;
}
.branch-form-label {
  font-size: 0.72rem;
  font-weight: 600;
  color: #334155;
}
.branch-form-input,
.branch-form-textarea {
  width: 100%;
  font-size: 0.78rem;
  padding: 4px 7px;
  border: 1px solid #cbd5e1;
  border-radius: 4px;
  background: #ffffff;
  font-family: inherit;
}
.branch-form-row-2col {
  display: grid;
  grid-template-columns: 1fr 1.3fr;
  gap: 8px;
  align-items: start;
}
.branch-form-error {
  font-size: 0.74rem;
  color: #b91c1c;
}
.branch-free-item {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 0.76rem;
  color: #1e293b;
}
</style>

