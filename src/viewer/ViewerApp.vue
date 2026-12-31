<script setup lang="ts">
import { ref, shallowRef, computed, watch, onMounted, onBeforeUnmount, nextTick, toRaw } from 'vue';
import * as d3 from 'd3';
import type { ExportTreeNode, ExportSpouseNode } from '../utils/exportTreeBuilder';
import { ICON_LIGHT_FAVICON_DATA_URL } from '../assets/faviconIconLight';
import {
  type LgviewCachePolicy,
  type LgviewEnvelope,
  type LgviewPayload,
  parseLgviewEnvelope,
  decryptLgviewEnvelope,
  decryptLgviewWithKey,
  normalizeCachePolicy,
  isLgviewExpired,
  resolveEffectiveCachePolicy,
  resolveEffectiveExpiresAt,
} from './shared/lgviewFormat';
import { localizeViewerDate, formatIsoDateForLocale } from './shared/dateFormat';
import { findRelationship, resolveIdentity, type RelationshipResult } from './shared/relationshipFinder';
import { VIEWER_LOCALES, viewerT, type ViewerLocale } from './shared/viewerI18n';
import {
  listStoredTrees,
  saveStoredTree,
  updateStoredTreeMeta,
  deleteStoredTree,
  purgeExpiredStoredTrees,
  clearCachedHostedTreeFromSwCache,
  getSavedMyStart,
  setSavedMyStart,
  consumePendingSharedFile,
  saveKioskTicket,
  listKioskTickets,
  deleteKioskTicket,
  clearKioskTickets,
  type StoredTreeRecord,
} from './storage';
import {
  computeTicketSnapshotHash,
  encodePatchBlock,
  generateTicketId,
  serializePatchBundle,
  sha256Hex,
  type UpdateTicket,
} from './shared/patchFormat';
import {
  clearDeepLinkUrlHash,
  readDeepLinkHenryCode,
  startQrCameraScan,
} from './qrScanner';
import {
  evaluateQrScanOutcome,
  type QrScanOutcome,
} from './shared/qrWorkflow';
import {
  computeViewerStatistics,
  type LgviewStatistics,
} from './shared/viewerStatistics';
import ViewerStatsPanel from './components/ViewerStatsPanel.vue';

const props = defineProps<{
  previewPayload?: LgviewPayload | null;
  isEmbeddedPreview?: boolean;
  compactMode?: boolean;
}>();

// --- Responsive Container Width ---
const rootRef = ref<HTMLDivElement | null>(null);
const containerWidth = ref<number>(typeof window !== 'undefined' ? window.innerWidth : 1200);
const isCompactViewport = computed<boolean>(() =>
  props.isEmbeddedPreview
    ? Boolean(props.compactMode)
    : containerWidth.value <= 900
);
let resizeObserver: ResizeObserver | null = null;

// --- Language ---
const currentLang = ref<ViewerLocale>('de');
const t = (key: string, params?: Record<string, string>) =>
  viewerT(currentLang.value, key, params);

// --- Stored trees & Unlock state ---
const storedTrees = shallowRef<StoredTreeRecord[]>([]);
const pendingEnvelope = shallowRef<LgviewEnvelope | null>(null);
const passwordInput = ref<string>('');
const rememberDevice = ref<boolean>(true);
const unlockError = ref<string>('');
const isDecrypting = ref<boolean>(false);
const isDragOver = ref<boolean>(false);
const fileInputRef = ref<HTMLInputElement | null>(null);
const expiredBanner = ref<{
  treeLabel: string;
  eventModeLabel?: string;
  expiresAtIso: string;
  isHosted: boolean;
} | null>(null);
const isHostedEnvelope = ref<boolean>(false);
const isReloadingHosted = ref<boolean>(false);
let expiryCheckTimer: number | null = null;

function formatExpiryDateTime(iso: string | undefined, lang: ViewerLocale): string {
  if (!iso) return '';
  const ms = Date.parse(iso);
  if (!Number.isFinite(ms)) return iso;
  const locMap: Record<ViewerLocale, string> = {
    de: 'de-DE',
    en: 'en-US',
    fr: 'fr-FR',
    pt: 'pt-PT',
  };
  try {
    return new Intl.DateTimeFormat(locMap[lang] || 'de-DE', {
      dateStyle: 'medium',
      timeStyle: 'short',
    }).format(new Date(ms));
  } catch {
    return iso.slice(0, 16).replace('T', ' ');
  }
}

function stopExpiryTimer() {
  if (expiryCheckTimer !== null) {
    window.clearInterval(expiryCheckTimer);
    expiryCheckTimer = null;
  }
}

const pendingCachePolicy = computed<LgviewCachePolicy>(() =>
  normalizeCachePolicy(pendingEnvelope.value?.cachePolicy)
);

const activeCachePolicy = computed<LgviewCachePolicy>(() =>
  resolveEffectiveCachePolicy(activePayload.value?.meta, null)
);

const activeExpiresAtIso = computed<string | undefined>(() =>
  activePayload.value?.meta.expiresAtIso
);
const deferredInstallPrompt = ref<any>(null);
const isPwaInstalled = ref<boolean>(false);

function detectStandaloneInstalled(): boolean {
  if (typeof window === 'undefined') return false;
  return (
    window.matchMedia?.('(display-mode: standalone)').matches ||
    Boolean((window.navigator as any)?.standalone)
  );
}

const onBeforeInstallPrompt = (e: Event) => {
  e.preventDefault();
  deferredInstallPrompt.value = e;
};

const onAppInstalled = () => {
  isPwaInstalled.value = true;
  deferredInstallPrompt.value = null;
};

async function triggerPwaInstall() {
  const promptEvt = deferredInstallPrompt.value;
  if (!promptEvt || typeof promptEvt.prompt !== 'function') return;
  try {
    await promptEvt.prompt();
    const choice = await promptEvt.userChoice;
    if (choice?.outcome === 'accepted') {
      isPwaInstalled.value = true;
      deferredInstallPrompt.value = null;
    }
  } catch {
    // ignore cancelled install prompt
  }
}

const activePayload = ref<LgviewPayload | null>(null);
const activeTreeId = ref<string>('');
const myHenryCode = ref<string>('');
const pendingDeepLinkCode = ref<string | null>(null);

// --- Tree / UI State ---
const svgContainerRef = ref<HTMLDivElement | null>(null);
const bgImgRef = ref<HTMLImageElement | null>(null);
const searchQuery = ref<string>('');
const showSearchDropdown = ref<boolean>(false);
const showSpouses = ref<boolean>(true);
const isViewMenuOpen = ref<boolean>(false);
const isMobileMenuOpen = ref<boolean>(false);
const isSidebarOpen = ref<boolean>(true);
const isMobileDrawerOpen = ref<boolean>(false);
const selectedNodeData = ref<ExportTreeNode | null>(null);
const selectedSpouseContext = ref<{
  anchorNode: ExportTreeNode;
  spouse: ExportSpouseNode;
  spouseIdx: number;
  code: string;
} | null>(null);
const highlightedSpouseIdx = ref<number | null>(null);
const highlightedPathCodes = ref<Set<string>>(new Set());

// --- Modals ---
const showMyStartModal = ref<boolean>(false);
const myStartQuery = ref<string>('');
const showRelModal = ref<boolean>(false);
const relFromCode = ref<string>('');
const relToCode = ref<string>('');
const relSearchFrom = ref<string>('');
const relSearchTo = ref<string>('');
const relFromOpen = ref<boolean>(false);
const relToOpen = ref<boolean>(false);
const relFromActiveIdx = ref<number>(0);
const relToActiveIdx = ref<number>(0);
const relFromInputRef = ref<HTMLInputElement | null>(null);
const relToInputRef = ref<HTMLInputElement | null>(null);
const relResult = ref<RelationshipResult | null>(null);

const showQrModal = ref<boolean>(false);
const qrVideoRef = ref<HTMLVideoElement | null>(null);
const qrErrorMsg = ref<string>('');
const qrScanOverlay = ref<QrScanOutcome | null>(null);
let qrSelfToastTimer: number | null = null;
let stopQrScanFn: (() => void) | null = null;

function dismissQrScanOverlay() {
  if (qrSelfToastTimer !== null) {
    window.clearTimeout(qrSelfToastTimer);
    qrSelfToastTimer = null;
  }
  qrScanOverlay.value = null;
}

const showInfoModal = ref<boolean>(false);
const infoModalTab = ref<'legend' | 'info'>('legend');
const showStatsPanel = ref<boolean>(false);

const activeStatistics = computed<LgviewStatistics | null>(() => {
  const payload = activePayload.value;
  if (!payload?.rootNode) return null;
  if (payload.statistics) return payload.statistics;
  return computeViewerStatistics(
    payload.rootNode,
    payload.branches || [],
    payload.meta.privacyLevel
  );
});

function handleStatsJumpToCode(code: string) {
  showStatsPanel.value = false;
  if (jumpToIdentity(code)) {
    isSidebarOpen.value = true;
    if (isCompactViewport.value) {
      isMobileDrawerOpen.value = false;
    }
  }
}

function openInfoHelpModal(tab: 'legend' | 'info' = 'legend') {
  isViewMenuOpen.value = false;
  isMobileMenuOpen.value = false;
  infoModalTab.value = tab;
  showInfoModal.value = true;
}
const showFeedbackModal = ref<boolean>(false);
const fbTab = ref<'person' | 'spouse' | 'child' | 'parents_gap' | 'note'>('person');
const fbSenderName = ref<string>('');
const fbSenderContact = ref<string>('');
const fbStatusType = ref<'' | 'success' | 'error'>('');
const fbStatusMsg = ref<string>('');
const fbPerson = ref({
  first_name: '', last_name: '', sex: 'U',
  birth_date: '', birth_place: '',
  baptism_date: '', baptism_place: '',
  death_date: '', death_place: '',
  occupation: '', residence: '', notes: '',
});
const fbSpouseIdx = ref<number>(-1);
const fbSpouse = ref({
  name: '', marriage_date: '', marriage_place: '', divorce_date: '',
  birth_date: '', birth_place: '', death_date: '', death_place: '', note: '',
});
const fbChild = ref({
  first_name: '', last_name: '', sex: 'U', birth_date: '', birth_place: '', parentsNote: '', note: '',
});
const fbParents = ref({
  father_first_name: '', father_last_name: '', father_birth_date: '', father_birth_place: '', father_death_date: '', father_death_place: '',
  mother_first_name: '', mother_last_name: '', mother_birth_date: '', mother_birth_place: '', mother_death_date: '', mother_death_place: '',
  marriage_date: '', marriage_place: '', note: '',
});
const fbGeneralNote = ref<string>('');

// --- Kiosk Mode State ---
const isKioskMode = computed<boolean>(() => Boolean(activePayload.value?.meta.kiosk?.enabled));
const kioskTickets = ref<UpdateTicket[]>([]);
const showKioskAdminModal = ref<boolean>(false);
const kioskPinInput = ref<string>('');
const kioskPinError = ref<string>('');
const isKioskAdminUnlocked = ref<boolean>(false);
const confirmClearKiosk = ref<boolean>(false);
const kioskIdleCountdown = ref<number>(0);
let kioskIdleTimer: number | null = null;
let kioskLastActivityTs = Date.now();

function touchKioskActivity() {
  kioskLastActivityTs = Date.now();
  if (kioskIdleCountdown.value > 0) {
    kioskIdleCountdown.value = 0;
  }
}

function stopKioskIdleTimer() {
  if (kioskIdleTimer !== null) {
    window.clearInterval(kioskIdleTimer);
    kioskIdleTimer = null;
  }
  kioskIdleCountdown.value = 0;
}

function startKioskIdleTimer() {
  stopKioskIdleTimer();
  if (props.isEmbeddedPreview || !isKioskMode.value) return;
  const timeoutSec = activePayload.value?.meta.kiosk?.inactivityTimeoutSec || 0;
  if (timeoutSec < 30) return;
  kioskLastActivityTs = Date.now();
  kioskIdleTimer = window.setInterval(() => {
    if (showFeedbackModal.value || showKioskAdminModal.value || showQrModal.value) {
      kioskLastActivityTs = Date.now();
      kioskIdleCountdown.value = 0;
      return;
    }
    const elapsedSec = Math.floor((Date.now() - kioskLastActivityTs) / 1000);
    const remaining = timeoutSec - elapsedSec;
    if (remaining <= 0) {
      kioskIdleCountdown.value = 0;
      void resetForNextGuest();
    } else if (remaining <= 15) {
      kioskIdleCountdown.value = remaining;
    } else {
      kioskIdleCountdown.value = 0;
    }
  }, 1000);
}

async function refreshKioskTickets() {
  if (!activeTreeId.value || props.isEmbeddedPreview) return;
  kioskTickets.value = await listKioskTickets(activeTreeId.value);
}

async function resetForNextGuest() {
  touchKioskActivity();
  showFeedbackModal.value = false;
  showInfoModal.value = false;
  showMyStartModal.value = false;
  showRelModal.value = false;
  showStatsPanel.value = false;
  showKioskAdminModal.value = false;
  isKioskAdminUnlocked.value = false;
  kioskPinInput.value = '';
  kioskPinError.value = '';
  confirmClearKiosk.value = false;
  dismissQrScanOverlay();
  closeQrScanner();
  searchQuery.value = '';
  showSearchDropdown.value = false;
  highlightedPathCodes.value = new Set();
  myHenryCode.value = '';
  isMobileMenuOpen.value = false;
  isMobileDrawerOpen.value = false;
  if (d3Root) {
    d3Root.each(n => {
      if (n.depth >= 1 && n.children) collapseNode(n);
      else if (n.depth === 0 && n._children) {
        n.children = n._children;
        n._children = null;
      }
    });
    d3Selected = d3Root;
    selectedNodeData.value = d3Root.data;
    selectedSpouseContext.value = null;
    updateD3Tree(d3Root);
    centerOnNode(d3Root);
  }
}

function openKioskAdminModal() {
  isMobileMenuOpen.value = false;
  kioskPinInput.value = '';
  kioskPinError.value = '';
  isKioskAdminUnlocked.value = false;
  confirmClearKiosk.value = false;
  showKioskAdminModal.value = true;
}

async function verifyKioskAdminPin() {
  kioskPinError.value = '';
  const expectedHash = activePayload.value?.meta.kiosk?.adminPinHash || '';
  if (!expectedHash) {
    isKioskAdminUnlocked.value = true;
    await refreshKioskTickets();
    return;
  }
  const actualHash = await sha256Hex(kioskPinInput.value.trim());
  if (actualHash === expectedHash) {
    isKioskAdminUnlocked.value = true;
    kioskPinInput.value = '';
    await refreshKioskTickets();
  } else {
    kioskPinError.value = t('kioskPinWrong');
  }
}

function triggerTextDownload(fileName: string, content: string, mime = 'application/json;charset=utf-8') {
  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = fileName;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

function exportAllKioskTickets() {
  if (kioskTickets.value.length === 0) return;
  const dateSlug = new Date().toISOString().slice(0, 10);
  const content = serializePatchBundle(activeTreeId.value, kioskTickets.value);
  triggerTextDownload(`kiosk-tickets-${dateSlug}.lgpatch`, content);
}

async function removeSingleKioskTicket(ticketId: string) {
  await deleteKioskTicket(ticketId, activeTreeId.value);
  await refreshKioskTickets();
}

async function clearAllKioskTickets() {
  if (!confirmClearKiosk.value) {
    confirmClearKiosk.value = true;
    return;
  }
  await clearKioskTickets(activeTreeId.value);
  confirmClearKiosk.value = false;
  await refreshKioskTickets();
}

// --- D3 Internals ---
interface D3TreeNode extends d3.HierarchyNode<ExportTreeNode> {
  _children?: D3TreeNode[] | null;
  posX?: number;
  posY?: number;
  x0?: number;
  y0?: number;
  _selfHeight?: number;
  _subtreeHeight?: number;
  _measuredWidth?: number;
  _lastSpouseState?: boolean;
}

let d3Root: D3TreeNode | null = null;
let d3Selected: D3TreeNode | null = null;
let d3Svg: d3.Selection<SVGSVGElement, unknown, null, undefined> | null = null;
let d3G: d3.Selection<SVGGElement, unknown, null, undefined> | null = null;
let d3Zoom: d3.ZoomBehavior<SVGSVGElement, unknown> | null = null;
let allFlatNodes: D3TreeNode[] = [];
const nodeByHenry = new Map<string, D3TreeNode>();

const activeTitle = computed<string>(() => {
  const meta = activePayload.value?.meta;
  if (!meta) return t('appName');
  if (currentLang.value === 'de' && meta.titleDe) return meta.titleDe;
  if (currentLang.value === 'en' && meta.titleEn) return meta.titleEn;
  return meta.titleDe || meta.titleEn || activePayload.value?.rootNode.name || t('appName');
});

const allFlatData = computed<ExportTreeNode[]>(() => {
  const res: ExportTreeNode[] = [];
  const root = activePayload.value?.rootNode;
  if (!root) return res;
  const walk = (n: ExportTreeNode) => {
    res.push(n);
    for (const c of n.children || []) walk(c);
  };
  walk(root);
  return res;
});

const allFlatByCode = computed<Map<string, ExportTreeNode>>(() => {
  const map = new Map<string, ExportTreeNode>();
  for (const n of allFlatData.value) {
    if (n.henry_code) map.set(n.henry_code, n);
  }
  return map;
});

interface ParentDisplayRef {
  code: string;
  name: string;
  isInTree: boolean;
}

function parseParentRef(raw: string | undefined): ParentDisplayRef | null {
  const trimmed = (raw || '').trim();
  if (!trimmed) return null;
  const match = trimmed.match(/^(.*?)\s*\[([^\]]+)\]\s*$/);
  if (match) {
    const code = match[2].trim();
    const target = allFlatByCode.value.get(code);
    if (target) {
      return {
        code: target.henry_code,
        name: target.name,
        isInTree: true,
      };
    }
    const cleanName = match[1].trim();
    if (cleanName) {
      return { code: '', name: cleanName, isInTree: false };
    }
  }
  return { code: '', name: trimmed, isInTree: false };
}

const selectedFatherRef = computed<ParentDisplayRef | null>(() =>
  parseParentRef(selectedNodeData.value?.father)
);

const selectedMotherRef = computed<ParentDisplayRef | null>(() =>
  parseParentRef(selectedNodeData.value?.mother)
);

interface SidebarChildItem {
  henry_code: string;
  name: string;
  birth_date: string;
  death_date: string;
  isLinked: boolean;
  via_parent_code: string;
  via_parent_name: string;
}

function getSpouseDisplayCode(anchorCode: string, sp: ExportSpouseNode, idx: number): string {
  return (sp.partner_code || '').trim() || `${anchorCode}-${sp.order || idx + 1}`;
}

interface SpouseEntry {
  anchorNode: ExportTreeNode;
  spouse: ExportSpouseNode;
  spouseIdx: number;
  code: string;
  canonicalCode: string;
  isImplex: boolean;
}

const allSpouseEntries = computed<SpouseEntry[]>(() => {
  const res: SpouseEntry[] = [];
  for (const n of allFlatData.value) {
    if (!n.henry_code || !n.spouses) continue;
    n.spouses.forEach((sp, idx) => {
      const code = getSpouseDisplayCode(n.henry_code, sp, idx);
      const implexCode = (sp.implex_code || '').trim();
      const isImplex = Boolean(implexCode && allFlatByCode.value.has(implexCode));
      res.push({
        anchorNode: n,
        spouse: sp,
        spouseIdx: idx,
        code,
        canonicalCode: isImplex ? implexCode : code,
        isImplex,
      });
    });
  }
  return res;
});

const implexAliasesByTargetCode = computed<Map<string, string[]>>(() => {
  const map = new Map<string, string[]>();
  for (const e of allSpouseEntries.value) {
    if (!e.isImplex) continue;
    const list = map.get(e.canonicalCode) || [];
    if (!list.includes(e.code)) list.push(e.code);
    map.set(e.canonicalCode, list);
  }
  return map;
});

interface IdentityChoice {
  kind: 'person' | 'spouse';
  code: string;
  name: string;
  birth_date: string;
  death_date: string;
  birth_place: string;
  marriage_place?: string;
  is_unmarried?: boolean;
  anchorCode?: string;
  anchorName?: string;
  aliasCodes: string[];
}

const allIdentityChoices = computed<IdentityChoice[]>(() => {
  const choices: IdentityChoice[] = [];
  for (const n of allFlatData.value) {
    choices.push({
      kind: 'person',
      code: n.henry_code,
      name: n.name,
      birth_date: n.birth_date || '',
      death_date: n.death_date || '',
      birth_place: n.birth_place || '',
      aliasCodes: implexAliasesByTargetCode.value.get(n.henry_code) || [],
    });
  }
  for (const e of allSpouseEntries.value) {
    if (e.isImplex) continue; // Implex partners use their own Henry code as primary identity
    choices.push({
      kind: 'spouse',
      code: e.code,
      name: e.spouse.name,
      birth_date: e.spouse.birth_date || '',
      death_date: e.spouse.death_date || '',
      birth_place: e.spouse.birth_place || '',
      marriage_place: e.spouse.marriage_place || '',
      is_unmarried: Boolean(e.spouse.is_unmarried),
      anchorCode: e.anchorNode.henry_code,
      anchorName: e.anchorNode.name,
      aliasCodes: [],
    });
  }
  return choices;
});

const identityChoiceByCode = computed<Map<string, IdentityChoice>>(() => {
  const map = new Map<string, IdentityChoice>();
  for (const c of allIdentityChoices.value) {
    map.set(c.code, c);
  }
  return map;
});

const myIdentityInfo = computed<{ code: string; name: string; kind: 'person' | 'spouse'; anchorCode: string } | null>(() => {
  const root = activePayload.value?.rootNode;
  if (!root || !myHenryCode.value) return null;
  const resolved = resolveIdentity(root, myHenryCode.value);
  if (!resolved) return null;
  if (resolved.kind === 'person') {
    return { code: resolved.code, name: resolved.node.name, kind: 'person', anchorCode: resolved.code };
  }
  return {
    code: resolved.code,
    name: resolved.spouse.name,
    kind: 'spouse',
    anchorCode: resolved.anchorNode.henry_code,
  };
});

const activeSelectedCode = computed<string>(() => {
  if (selectedSpouseContext.value) return selectedSpouseContext.value.code;
  return selectedNodeData.value?.henry_code || '';
});

const selectedSpouseFatherRef = computed<ParentDisplayRef | null>(() =>
  parseParentRef(selectedSpouseContext.value?.spouse.father)
);

const selectedSpouseMotherRef = computed<ParentDisplayRef | null>(() =>
  parseParentRef(selectedSpouseContext.value?.spouse.mother)
);

function buildAllChildrenForNode(node: ExportTreeNode | null): SidebarChildItem[] {
  if (!node) return [];
  const items: SidebarChildItem[] = [];
  const seenCodes = new Set<string>();

  for (const ch of node.children || []) {
    if (!ch.henry_code || seenCodes.has(ch.henry_code)) continue;
    seenCodes.add(ch.henry_code);
    items.push({
      henry_code: ch.henry_code,
      name: ch.name,
      birth_date: ch.birth_date || '',
      death_date: ch.death_date || '',
      isLinked: false,
      via_parent_code: '',
      via_parent_name: '',
    });
  }

  if (node.linked_children && node.linked_children.length > 0) {
    for (const lc of node.linked_children) {
      if (!lc.henry_code || seenCodes.has(lc.henry_code)) continue;
      seenCodes.add(lc.henry_code);
      items.push({
        henry_code: lc.henry_code,
        name: lc.name,
        birth_date: lc.birth_date || '',
        death_date: lc.death_date || '',
        isLinked: true,
        via_parent_code: lc.via_parent_code || '',
        via_parent_name: lc.via_parent_name || '',
      });
    }
  } else if (node.henry_code) {
    const codeToken = `[${node.henry_code}]`;
    const parentByChildCode = new Map<string, ExportTreeNode>();
    const indexParents = (n: ExportTreeNode) => {
      for (const c of n.children || []) {
        if (c.henry_code) parentByChildCode.set(c.henry_code, n);
        indexParents(c);
      }
    };
    if (activePayload.value?.rootNode) {
      indexParents(activePayload.value.rootNode);
    }
    for (const candidate of allFlatData.value) {
      if (!candidate.henry_code || seenCodes.has(candidate.henry_code)) continue;
      if (candidate.henry_code === node.henry_code) continue;
      const matchesParent =
        (candidate.mother && candidate.mother.includes(codeToken)) ||
        (candidate.father && candidate.father.includes(codeToken));
      if (!matchesParent) continue;
      seenCodes.add(candidate.henry_code);
      const viaParent = parentByChildCode.get(candidate.henry_code);
      items.push({
        henry_code: candidate.henry_code,
        name: candidate.name,
        birth_date: candidate.birth_date || '',
        death_date: candidate.death_date || '',
        isLinked: true,
        via_parent_code: viaParent?.henry_code || '',
        via_parent_name: viaParent?.name || '',
      });
    }
  }

  return items;
}

const selectedNodeAllChildren = computed<SidebarChildItem[]>(() =>
  buildAllChildrenForNode(selectedNodeData.value)
);

const selectedSpouseSharedChildren = computed<SidebarChildItem[]>(() => {
  const ctx = selectedSpouseContext.value;
  if (!ctx) return [];
  const allAnchorChildren = buildAllChildrenForNode(ctx.anchorNode);
  const shared = ctx.spouse.shared_child_codes;
  if (shared && shared.length > 0) {
    const sharedSet = new Set(shared);
    return allAnchorChildren.filter(c => sharedSet.has(c.henry_code));
  }
  if (shared && shared.length === 0) {
    return [];
  }
  // Fallback for older .lgview exports without shared_child_codes:
  // only show all children if anchor has exactly 1 partner
  return (ctx.anchorNode.spouses?.length || 0) === 1 ? allAnchorChildren : [];
});

const quickRelToSelected = computed<RelationshipResult | null>(() => {
  const root = activePayload.value?.rootNode;
  const targetCode = activeSelectedCode.value;
  if (!root || !myHenryCode.value || !targetCode) return null;
  if (myIdentityInfo.value?.code === targetCode) return null;
  return findRelationship(root, myHenryCode.value, targetCode, currentLang.value);
});

const searchMatches = computed(() => {
  const q = searchQuery.value.trim().toLowerCase();
  const cleanQ = q.replace(/[\[\]]/g, '').trim();
  if (q.length < 2 && cleanQ.length < 1) return [];
  const personHits: Array<{ kind: 'person'; node: ExportTreeNode }> = [];
  const spouseHits: Array<{
    kind: 'spouse';
    node: ExportTreeNode;
    spouse: ExportSpouseNode;
    spouseIdx: number;
    code: string;
    canonicalCode: string;
  }> = [];
  for (const n of allFlatData.value) {
    const aliases = implexAliasesByTargetCode.value.get(n.henry_code) || [];
    const aliasMatch = aliases.some(a => a.toLowerCase().includes(cleanQ));
    if (
      n.name.toLowerCase().includes(q) ||
      n.henry_code.toLowerCase().includes(cleanQ) ||
      aliasMatch ||
      (n.birth_place && n.birth_place.toLowerCase().includes(q))
    ) {
      personHits.push({ kind: 'person', node: n });
    }
    (n.spouses || []).forEach((sp, idx) => {
      const code = getSpouseDisplayCode(n.henry_code, sp, idx);
      const implexCode = (sp.implex_code || '').trim();
      const canonicalCode = implexCode && allFlatByCode.value.has(implexCode) ? implexCode : code;
      if (
        (sp.name && sp.name.toLowerCase().includes(q)) ||
        code.toLowerCase().includes(cleanQ) ||
        (implexCode && implexCode.toLowerCase().includes(cleanQ)) ||
        (sp.birth_place && sp.birth_place.toLowerCase().includes(q)) ||
        (sp.marriage_place && sp.marriage_place.toLowerCase().includes(q))
      ) {
        spouseHits.push({ kind: 'spouse', node: n, spouse: sp, spouseIdx: idx, code, canonicalCode });
      }
    });
  }
  return [...personHits, ...spouseHits].slice(0, 25);
});

function formatIdentityChoice(c: { code: string; name: string }): string {
  return `[${c.code}] ${c.name}`;
}

function filterIdentitiesByQuery(qRaw: string, currentSelectedLabel?: string): IdentityChoice[] {
  const q = qRaw.trim().toLowerCase();
  const cleanQ = q.replace(/[\[\]]/g, '').trim();
  if (!q || (currentSelectedLabel && q === currentSelectedLabel.trim().toLowerCase())) {
    return allIdentityChoices.value.slice(0, 50);
  }
  return allIdentityChoices.value
    .filter(
      c =>
        c.name.toLowerCase().includes(q) ||
        c.code.toLowerCase().includes(cleanQ) ||
        c.aliasCodes.some(a => a.toLowerCase().includes(cleanQ)) ||
        formatIdentityChoice(c).toLowerCase().includes(q) ||
        (c.birth_date && c.birth_date.toLowerCase().includes(q)) ||
        (c.birth_place && c.birth_place.toLowerCase().includes(q)) ||
        (c.marriage_place && c.marriage_place.toLowerCase().includes(q))
    )
    .slice(0, 50);
}

const relFromSelectedChoice = computed<IdentityChoice | null>(
  () => identityChoiceByCode.value.get(relFromCode.value) || null
);
const relToSelectedChoice = computed<IdentityChoice | null>(
  () => identityChoiceByCode.value.get(relToCode.value) || null
);

const myStartFiltered = computed(() => filterIdentitiesByQuery(myStartQuery.value));
const relFromFiltered = computed(() =>
  filterIdentitiesByQuery(
    relSearchFrom.value,
    relFromSelectedChoice.value ? formatIdentityChoice(relFromSelectedChoice.value) : undefined
  )
);
const relToFiltered = computed(() =>
  filterIdentitiesByQuery(
    relSearchTo.value,
    relToSelectedChoice.value ? formatIdentityChoice(relToSelectedChoice.value) : undefined
  )
);

const isCreatorEmailValid = computed(() => {
  const e = (activePayload.value?.meta.creatorEmail || '').trim();
  return /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(e);
});

const cleanCreatorPhoneDigits = computed(() => {
  const p = (activePayload.value?.meta.creatorPhone || '').trim();
  return p.replace(/[^0-9]/g, '');
});

// --- Unlock / File Handling ---
async function refreshStoredTrees() {
  if (props.isEmbeddedPreview) return;
  storedTrees.value = await listStoredTrees();
}

async function handleExpiredTree(
  treeId: string,
  treeLabel: string,
  expiresAtIso: string,
  fromHosted: boolean,
  eventModeLabel?: string
) {
  stopExpiryTimer();
  dismissQrScanOverlay();
  showStatsPanel.value = false;
  await deleteStoredTree(treeId);
  if (fromHosted) {
    await clearCachedHostedTreeFromSwCache();
  }
  await refreshStoredTrees();
  activePayload.value = null;
  pendingEnvelope.value = null;
  selectedNodeData.value = null;
  selectedSpouseContext.value = null;
  highlightedPathCodes.value = new Set();
  d3Root = null;
  d3Selected = null;
  unlockError.value = '';
  expiredBanner.value = {
    treeLabel: treeLabel || t('appName'),
    eventModeLabel,
    expiresAtIso,
    isHosted: fromHosted,
  };
}

async function handleRawLgviewText(rawText: string, fromHosted = false) {
  unlockError.value = '';
  expiredBanner.value = null;
  isHostedEnvelope.value = fromHosted;
  try {
    const env = parseLgviewEnvelope(rawText);
    if (isLgviewExpired(env.expiresAtIso)) {
      await handleExpiredTree(
        env.treeId,
        env.treeLabel,
        env.expiresAtIso || '',
        fromHosted,
        env.eventModeLabel
      );
      return;
    }
    const envPolicy = normalizeCachePolicy(env.cachePolicy);
    if (envPolicy === 'ram_only') {
      rememberDevice.value = false;
    }
    pendingEnvelope.value = env;
    const existing = storedTrees.value.find(r => r.treeId === env.treeId);
    const savedMyStart = existing?.myHenryCode || getSavedMyStart(env.treeId);
    if (envPolicy !== 'ram_only' && existing?.cryptoKey) {
      try {
        const rawKey = toRaw(existing.cryptoKey);
        const payload = await decryptLgviewWithKey(env, rawKey);
        await activatePayload(payload, env, rawKey, savedMyStart);
        return;
      } catch {
        // Key changed (new password), fall back to password prompt
      }
    }
  } catch {
    unlockError.value = t('invalidFile');
  }
}

async function reloadHostedTree() {
  isReloadingHosted.value = true;
  unlockError.value = '';
  try {
    const resp = await fetch('./tree.lgview', { cache: 'no-store' });
    if (!resp.ok) {
      unlockError.value = t('expiredStillUnavailable');
      return;
    }
    const text = await resp.text();
    if (!text.includes('"LGVIEW1"')) {
      unlockError.value = t('expiredStillUnavailable');
      return;
    }
    const env = parseLgviewEnvelope(text);
    if (isLgviewExpired(env.expiresAtIso)) {
      unlockError.value = t('expiredStillUnavailable');
      return;
    }
    await handleRawLgviewText(text, true);
  } catch {
    unlockError.value = t('expiredStillUnavailable');
  } finally {
    isReloadingHosted.value = false;
  }
}

async function onFileSelected(event: Event) {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  input.value = '';
  if (!file) return;
  const text = await file.text();
  await handleRawLgviewText(text);
}

async function onFileDrop(event: DragEvent) {
  isDragOver.value = false;
  const file = event.dataTransfer?.files?.[0];
  if (!file) return;
  const text = await file.text();
  await handleRawLgviewText(text);
}

async function selectStoredTree(rec: StoredTreeRecord) {
  unlockError.value = '';
  expiredBanner.value = null;
  const rawEnvelope = toRaw(rec.envelope);
  const recPolicy = normalizeCachePolicy(rec.cachePolicy ?? rawEnvelope.cachePolicy);
  const recExpires = rec.expiresAtIso ?? rawEnvelope.expiresAtIso;
  if (recPolicy === 'ram_only' || isLgviewExpired(recExpires)) {
    if (isLgviewExpired(recExpires)) {
      await handleExpiredTree(
        rec.treeId,
        rec.treeLabel,
        recExpires || '',
        false,
        rawEnvelope.eventModeLabel
      );
    } else {
      await deleteStoredTree(rec.treeId);
      await refreshStoredTrees();
    }
    return;
  }
  isHostedEnvelope.value = false;
  pendingEnvelope.value = rawEnvelope;
  const savedMyStart = rec.myHenryCode || getSavedMyStart(rec.treeId);
  if (rec.cryptoKey) {
    isDecrypting.value = true;
    try {
      const rawKey = toRaw(rec.cryptoKey);
      const payload = await decryptLgviewWithKey(rawEnvelope, rawKey);
      await activatePayload(payload, rawEnvelope, rawKey, savedMyStart);
      return;
    } catch {
      // prompt for password
    } finally {
      isDecrypting.value = false;
    }
  }
}

async function removeStoredTree(treeId: string) {
  await deleteStoredTree(treeId);
  if (pendingEnvelope.value?.treeId === treeId) {
    pendingEnvelope.value = null;
  }
  await refreshStoredTrees();
}

async function submitUnlock() {
  if (!pendingEnvelope.value) return;
  unlockError.value = '';
  isDecrypting.value = true;
  try {
    const { payload, key } = await decryptLgviewEnvelope(
      pendingEnvelope.value,
      passwordInput.value
    );
    const effectivePolicy = resolveEffectiveCachePolicy(payload.meta, pendingEnvelope.value);
    const shouldRemember = effectivePolicy !== 'ram_only' && rememberDevice.value;
    const existing = storedTrees.value.find(r => r.treeId === pendingEnvelope.value!.treeId);
    const savedMyStart = existing?.myHenryCode || getSavedMyStart(pendingEnvelope.value.treeId);
    await activatePayload(
      payload,
      pendingEnvelope.value,
      shouldRemember ? key : undefined,
      savedMyStart
    );
    passwordInput.value = '';
  } catch {
    unlockError.value = t('wrongPassword');
  } finally {
    isDecrypting.value = false;
  }
}

async function activatePayload(
  payload: LgviewPayload,
  envelope?: LgviewEnvelope,
  rememberedKey?: CryptoKey,
  savedMyCode?: string
) {
  const effectivePolicy = resolveEffectiveCachePolicy(payload.meta, envelope);
  const effectiveExpiresAt = resolveEffectiveExpiresAt(payload.meta, envelope);
  payload.meta.cachePolicy = effectivePolicy;
  if (effectiveExpiresAt) {
    payload.meta.expiresAtIso = effectiveExpiresAt;
  }

  // Post-decrypt integrity check: unencrypted header edits cannot bypass encrypted expiry
  if (!props.isEmbeddedPreview && isLgviewExpired(effectiveExpiresAt)) {
    const label =
      payload.meta.titleDe ||
      payload.meta.titleEn ||
      envelope?.treeLabel ||
      payload.rootNode.name ||
      t('appName');
    await handleExpiredTree(
      payload.meta.treeId,
      label,
      effectiveExpiresAt || '',
      isHostedEnvelope.value,
      payload.meta.eventModeLabel || envelope?.eventModeLabel
    );
    return;
  }

  stopExpiryTimer();

  const resolvedSavedMyCode =
    savedMyCode || (!props.isEmbeddedPreview ? getSavedMyStart(payload.meta.treeId) : '');
  const preservePreviewMyStart =
    Boolean(props.isEmbeddedPreview) &&
    savedMyCode === undefined &&
    activeTreeId.value === payload.meta.treeId &&
    Boolean(myHenryCode.value);
  activePayload.value = payload;
  activeTreeId.value = payload.meta.treeId;
  myHenryCode.value = preservePreviewMyStart ? myHenryCode.value : resolvedSavedMyCode;
  if (payload.meta.defaultLang && !props.isEmbeddedPreview) {
    currentLang.value = payload.meta.defaultLang;
  }
  if (!props.isEmbeddedPreview) {
    if (effectivePolicy === 'ram_only') {
      await deleteStoredTree(payload.meta.treeId);
      await clearCachedHostedTreeFromSwCache();
      await refreshStoredTrees();
    } else if (envelope) {
      const rawEnvelope: LgviewEnvelope = {
        ...toRaw(envelope),
        ...(effectivePolicy !== 'persistent' ? { cachePolicy: effectivePolicy } : {}),
        ...(effectiveExpiresAt ? { expiresAtIso: effectiveExpiresAt } : {}),
      };
      const rawKey = rememberedKey ? toRaw(rememberedKey) : undefined;
      await saveStoredTree({
        treeId: rawEnvelope.treeId,
        treeLabel: rawEnvelope.treeLabel,
        createdAt: rawEnvelope.createdAt,
        updatedAt: Date.now(),
        envelope: rawEnvelope,
        cryptoKey: rawKey,
        myHenryCode: resolvedSavedMyCode || undefined,
        cachePolicy: effectivePolicy,
        expiresAtIso: effectiveExpiresAt,
      });
      await refreshStoredTrees();
    }

    if (effectiveExpiresAt) {
      const expLabel =
        payload.meta.titleDe ||
        payload.meta.titleEn ||
        envelope?.treeLabel ||
        payload.rootNode.name ||
        t('appName');
      expiryCheckTimer = window.setInterval(() => {
        if (isLgviewExpired(effectiveExpiresAt)) {
          void handleExpiredTree(
            payload.meta.treeId,
            expLabel,
            effectiveExpiresAt,
            isHostedEnvelope.value,
            payload.meta.eventModeLabel || envelope?.eventModeLabel
          );
        }
      }, 30_000);
    }
  }
  await nextTick();
  initD3Tree();
  fitBackgroundImage();
  if (!props.isEmbeddedPreview && payload.meta.kiosk?.enabled) {
    await refreshKioskTickets();
    startKioskIdleTimer();
  } else {
    stopKioskIdleTimer();
  }
  if (pendingDeepLinkCode.value) {
    const code = pendingDeepLinkCode.value;
    pendingDeepLinkCode.value = null;
    handleIncomingQrOrDeepLink(code);
  } else if (!props.isEmbeddedPreview && !myHenryCode.value) {
    myStartQuery.value = '';
    showMyStartModal.value = true;
  }
}

async function switchTreeView() {
  stopKioskIdleTimer();
  dismissQrScanOverlay();
  showStatsPanel.value = false;
  if (!props.isEmbeddedPreview) {
    await refreshStoredTrees();
  }
  pendingEnvelope.value = null;
  unlockError.value = '';
  activePayload.value = null;
  selectedNodeData.value = null;
  selectedSpouseContext.value = null;
  highlightedPathCodes.value = new Set();
  d3Root = null;
  d3Selected = null;
}

async function onTreeSelectChange(event: Event) {
  const select = event.target as HTMLSelectElement;
  const targetId = select.value;
  if (!targetId || targetId === activeTreeId.value) return;
  isMobileMenuOpen.value = false;
  if (targetId === '__open_other__') {
    await switchTreeView();
    return;
  }
  const rec = storedTrees.value.find(r => r.treeId === targetId);
  if (!rec) return;
  await selectStoredTree(rec);
  if (activeTreeId.value !== targetId) {
    activePayload.value = null;
    selectedNodeData.value = null;
    selectedSpouseContext.value = null;
    highlightedPathCodes.value = new Set();
    d3Root = null;
    d3Selected = null;
  }
}

async function lockViewer() {
  stopKioskIdleTimer();
  dismissQrScanOverlay();
  showStatsPanel.value = false;
  if (activeTreeId.value && !props.isEmbeddedPreview) {
    await updateStoredTreeMeta(activeTreeId.value, { cryptoKey: undefined });
    await refreshStoredTrees();
  }
  pendingEnvelope.value = null;
  unlockError.value = '';
  activePayload.value = null;
  selectedNodeData.value = null;
  selectedSpouseContext.value = null;
  highlightedPathCodes.value = new Set();
  d3Root = null;
  d3Selected = null;
}

// --- Background Image Fit ---
function fitBackgroundImage() {
  const img = bgImgRef.value;
  const host = svgContainerRef.value;
  if (!img || !host || !img.naturalWidth || !img.naturalHeight) return;
  const vw = host.clientWidth || window.innerWidth;
  const vh = host.clientHeight || window.innerHeight;
  const scale = Math.min(1, vw / img.naturalWidth, vh / img.naturalHeight);
  img.style.width = `${Math.floor(img.naturalWidth * scale)}px`;
  img.style.height = `${Math.floor(img.naturalHeight * scale)}px`;
}

// --- D3 Tree Rendering ---
function extractDatesLine(data: { birth_date?: string; death_date?: string }): string {
  const b = data.birth_date ? `* ${localizeViewerDate(data.birth_date, currentLang.value)}` : '';
  const d = data.death_date ? `† ${localizeViewerDate(data.death_date, currentLang.value)}` : '';
  if (b && d) return `${b}, ${d}`;
  return b || d;
}

function formatDivorceOrSeparationText(
  rawDate: string | undefined,
  fallbackKey: 'divorced' | 'separated'
): string {
  const clean = (rawDate || '').trim();
  if (!clean) return '';
  if (clean.toUpperCase() === 'Y') return t(fallbackKey);
  return localizeViewerDate(clean, currentLang.value);
}

function hasSpouseRelationshipMeta(sp: ExportSpouseNode): boolean {
  if (sp.is_unmarried) {
    return Boolean(sp.separation_date && sp.separation_date.trim());
  }
  return Boolean(
    (sp.marriage_date && sp.marriage_date.trim()) ||
    (sp.marriage_place && sp.marriage_place.trim()) ||
    (sp.divorce_date && sp.divorce_date.trim())
  );
}

function hasSpouseVitalMeta(sp: ExportSpouseNode): boolean {
  return Boolean(
    (sp.birth_date && sp.birth_date.trim()) ||
    (sp.birth_place && sp.birth_place.trim()) ||
    (sp.death_date && sp.death_date.trim()) ||
    (sp.death_place && sp.death_place.trim())
  );
}

function getSpouseLines(data: ExportTreeNode): string[] {
  if (!showSpouses.value || !data.spouses || data.spouses.length === 0) return [];
  return data.spouses.map((sp, idx) => {
    const prefix = data.spouses.length > 1 ? `(${idx + 1}) ` : '';
    const statusSymbol = sp.is_unmarried ? '⚯' : (sp.divorce_date ? '⚮' : '⚭');
    const parts: string[] = [];

    if (!sp.is_unmarried) {
      if (sp.marriage_date) {
        parts.push(`⚭ ${localizeViewerDate(sp.marriage_date, currentLang.value)}`);
      }
      if (sp.divorce_date) {
        const divText = formatDivorceOrSeparationText(sp.divorce_date, 'divorced');
        if (divText) parts.push(`⚮ ${divText}`);
      }
    } else if (sp.separation_date) {
      const sepText = formatDivorceOrSeparationText(sp.separation_date, 'separated');
      if (sepText) parts.push(`⚮ ${sepText}`);
    }

    if (sp.death_date) {
      parts.push(`† ${localizeViewerDate(sp.death_date, currentLang.value)}`);
    }

    return `${prefix}${statusSymbol} ${sp.name}${parts.length ? ` (${parts.join(', ')})` : ''}`;
  });
}

function collapseNode(d: D3TreeNode) {
  if (d.children) {
    d._children = d.children;
    d._children.forEach(collapseNode);
    d.children = undefined;
  }
}

function expandPathTo(target: D3TreeNode) {
  let curr = target.parent as D3TreeNode | null;
  const ancs: D3TreeNode[] = [];
  while (curr) {
    ancs.unshift(curr);
    curr = curr.parent as D3TreeNode | null;
  }
  for (const a of ancs) {
    if (a._children) {
      a.children = a._children;
      a._children = null;
    }
  }
}

function hexToRgba(hex: string | undefined, alpha: number): string {
  if (!hex) return '';
  const clean = hex.trim().replace(/^#/, '');
  let full = clean;
  if (/^[0-9a-fA-F]{3}$/.test(clean)) {
    full = clean[0] + clean[0] + clean[1] + clean[1] + clean[2] + clean[2];
  }
  if (!/^[0-9a-fA-F]{6}$/.test(full)) return '';
  const r = parseInt(full.slice(0, 2), 16);
  const g = parseInt(full.slice(2, 4), 16);
  const b = parseInt(full.slice(4, 6), 16);
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

function getBranchAnchorLabel(data: ExportTreeNode): string {
  if (!data.is_branch_anchor) return '';
  return (data.lineage_branch_short_code || data.lineage_branch_name || '').trim();
}

function getNodeTextWidth(d: D3TreeNode): number {
  if (d._measuredWidth && d._measuredWidth > 0 && d._lastSpouseState === showSpouses.value) {
    return d._measuredWidth;
  }
  const anchorTag = getBranchAnchorLabel(d.data);
  const pillExtra = anchorTag ? Math.max(22, anchorTag.length * 6.5 + 12) + 8 : 0;
  const nameLen = (`[${d.data.henry_code}] ${d.data.name}`).length;
  const dateLen = extractDatesLine(d.data).length;
  const spMax = getSpouseLines(d.data).reduce((m, s) => Math.max(m, s.length), 0);
  return Math.max(140, Math.max(nameLen * 7.2 + pillExtra, Math.max(dateLen, spMax) * 7.2) + 24);
}

function computeGenerationOffsets(nodes: D3TreeNode[]) {
  const depthMaxW = new Map<number, number>();
  for (const n of nodes) {
    const w = getNodeTextWidth(n);
    depthMaxW.set(n.depth, Math.max(depthMaxW.get(n.depth) || 160, w));
  }
  const depthX = new Map<number, number>();
  let curX = 0;
  const maxDepth = Math.max(0, ...Array.from(depthMaxW.keys()));
  for (let depth = 0; depth <= maxDepth; depth++) {
    depthX.set(depth, curX);
    curX += 12 + (depthMaxW.get(depth) || 160) + 74;
  }
  for (const n of nodes) {
    n.posX = depthX.get(n.depth) || 0;
  }
}

function computeTreeLayout(rootNode: D3TreeNode) {
  const calcH = (n: D3TreeNode): number => {
    const hasDates = !!extractDatesLine(n.data);
    const spCount = showSpouses.value ? (n.data.spouses?.length || 0) : 0;
    const selfH = 30 + (hasDates ? 15 : 0) + spCount * 14 + 10;
    n._selfHeight = selfH;
    const kids = (n.children as D3TreeNode[] | undefined) || [];
    if (kids.length === 0) {
      n._subtreeHeight = selfH;
      return selfH;
    }
    let total = 0;
    kids.forEach((k, i) => {
      total += calcH(k);
      if (i > 0) total += 12;
    });
    n._subtreeHeight = Math.max(selfH, total);
    return n._subtreeHeight;
  };
  calcH(rootNode);

  const assignY = (n: D3TreeNode, topY: number) => {
    const kids = (n.children as D3TreeNode[] | undefined) || [];
    if (kids.length === 0) {
      n.posY = topY + (n._subtreeHeight || 40) / 2;
      return;
    }
    let kidsTotal = 0;
    kids.forEach((k, i) => {
      kidsTotal += k._subtreeHeight || 40;
      if (i > 0) kidsTotal += 12;
    });
    let yCursor = topY + Math.max(0, ((n._subtreeHeight || 40) - kidsTotal) / 2);
    for (const k of kids) {
      assignY(k, yCursor);
      yCursor += (k._subtreeHeight || 40) + 12;
    }
    n.posY = ((kids[0].posY || 0) + (kids[kids.length - 1].posY || 0)) / 2;
  };
  assignY(rootNode, 0);
  computeGenerationOffsets(rootNode.descendants() as D3TreeNode[]);
}

function renderLinkPath(s: D3TreeNode, d: D3TreeNode): string {
  const sWidth = getNodeTextWidth(s);
  let sX = (s.posX ?? 0) + 12 + sWidth + 10;
  const sY = s.posY ?? 0;
  const tX = d.posX ?? 0;
  const tY = d.posY ?? 0;
  if (sX >= tX - 25) {
    sX = tX - 25;
  }
  const midX = (sX + tX) / 2;
  return `M ${sX} ${sY} C ${midX} ${sY}, ${midX} ${tY}, ${tX} ${tY}`;
}

function centerOnNode(target: D3TreeNode | null) {
  if (!target || !d3Svg || !d3Zoom || !svgContainerRef.value) return;
  const w = svgContainerRef.value.clientWidth || 800;
  const h = svgContainerRef.value.clientHeight || 600;
  const sidebarOffset = !isCompactViewport.value && isSidebarOpen.value ? 360 : 0;
  const availW = Math.max(240, w - sidebarOffset);
  const scale = isCompactViewport.value ? 0.85 : 1;
  const nodeMidX = (target.posX || 0) + (12 + getNodeTextWidth(target)) * 0.5;
  const tx = availW * 0.5 - nodeMidX * scale;
  const ty = h * 0.5 - (target.posY || 0) * scale;
  d3Svg.transition().duration(350).call(d3Zoom.transform, d3.zoomIdentity.translate(tx, ty).scale(scale));
}

function centerOnNodeWithNeighbors(target: D3TreeNode | null) {
  if (!target || !d3Svg || !d3Zoom || !svgContainerRef.value) return;
  const w = svgContainerRef.value.clientWidth || 800;
  const h = svgContainerRef.value.clientHeight || 600;
  const sidebarOffset = !isCompactViewport.value && isSidebarOpen.value ? 360 : 0;
  const availW = Math.max(240, w - sidebarOffset);

  const parent = target.parent as D3TreeNode | null;
  const children = (target.children as D3TreeNode[] | undefined) || [];
  const focusNodes: D3TreeNode[] = [target];
  if (parent) focusNodes.push(parent);
  for (const ch of children) focusNodes.push(ch);

  const padX = isCompactViewport.value ? 20 : 36;
  const minX = Math.min(...focusNodes.map(n => n.posX ?? 0)) - padX;
  const maxX = Math.max(...focusNodes.map(n => (n.posX ?? 0) + 12 + getNodeTextWidth(n))) + padX;
  const spanX = Math.max(180, maxX - minX);

  const maxScale = isCompactViewport.value ? 0.9 : 1;
  const minScale = isCompactViewport.value ? 0.42 : 0.6;
  const scale = Math.max(minScale, Math.min(maxScale, availW / spanX));

  const midX = (minX + maxX) / 2;
  const tx = availW * 0.5 - midX * scale;
  const ty = h * 0.5 - (target.posY ?? 0) * scale;
  d3Svg.transition().duration(350).call(d3Zoom.transform, d3.zoomIdentity.translate(tx, ty).scale(scale));
}

function applyMyStartView(target: D3TreeNode) {
  if (!d3Root) return;
  // Reset tree to collapsed state so only the path to 1 predecessor generation + target + 1 descendant generation opens
  collapseNode(d3Root);
  if (target !== d3Root) {
    expandPathTo(target);
  }
  if (target._children) {
    target.children = target._children;
    target._children = null;
    for (const ch of target.children as D3TreeNode[]) {
      collapseNode(ch);
    }
  }
  d3Selected = target;
  selectedNodeData.value = target.data;
  selectedSpouseContext.value = null;
  highlightedSpouseIdx.value = null;
  updateD3Tree(d3Root);
  centerOnNodeWithNeighbors(target);
}

function updateD3Tree(source?: D3TreeNode) {
  if (!d3Root || !d3G) return;
  computeTreeLayout(d3Root);
  const nodes = d3Root.descendants() as D3TreeNode[];
  const links = d3Root.links() as Array<d3.HierarchyLink<ExportTreeNode>>;
  const src = source || d3Root;
  const pathSet = highlightedPathCodes.value;

  const nodeSel = d3G
    .selectAll<SVGGElement, D3TreeNode>('g.viewer-node')
    .data(nodes, d => d.data.henry_code);

  const nodeEnter = nodeSel
    .enter()
    .append('g')
    .attr('class', 'viewer-node')
    .attr('transform', () => `translate(${src.posX || 0}, ${src.posY || 0})`);

  nodeEnter
    .append('circle')
    .attr('class', 'viewer-dot')
    .attr('r', 6.5)
    .on('click', (event, d) => {
      event.stopPropagation();
      if (d.children) {
        d._children = d.children;
        d.children = undefined;
      } else if (d._children) {
        d.children = d._children;
        d._children = null;
      }
      selectNode(d);
    });

  const textGroup = nodeEnter
    .append('g')
    .attr('class', 'viewer-text-group')
    .on('click', (event, d) => {
      event.stopPropagation();
      // Clicking the name/entry selects it and expands the next generation if collapsed (never collapses, never auto-opens mobile drawer)
      if (d._children) {
        d.children = d._children;
        d._children = null;
      }
      selectNode(d);
    });

  textGroup.append('text').attr('class', 'viewer-node-name').attr('x', 12).attr('y', -4);

  const branchPillEnter = textGroup
    .append('g')
    .attr('class', 'viewer-branch-pill')
    .style('display', 'none');
  branchPillEnter
    .append('rect')
    .attr('class', 'viewer-branch-pill-bg')
    .attr('y', -15.5)
    .attr('height', 16)
    .attr('rx', 7)
    .attr('stroke-width', 1);
  branchPillEnter
    .append('text')
    .attr('class', 'viewer-branch-pill-text')
    .attr('y', -4)
    .attr('text-anchor', 'middle');

  textGroup.append('text').attr('class', 'viewer-node-dates').attr('x', 12).attr('y', 10);
  textGroup.append('g').attr('class', 'viewer-spouses-g');

  const nodeMerge = nodeEnter.merge(nodeSel);

  nodeMerge.each(function (d) {
    const g = d3.select(this);
    const isMe = d.data.henry_code === myHenryCode.value;
    const isSel = d === d3Selected;
    const branchColor = d.data.lineage_branch_color || '';
    const nameEl = g.select<SVGTextElement>('text.viewer-node-name');
    nameEl
      .text(`${isMe ? '★ ' : ''}[${d.data.henry_code}] ${d.data.name}`)
      .attr('font-weight', isSel || isMe || pathSet.has(d.data.henry_code) ? '700' : '600')
      .attr(
        'fill',
        isSel
          ? '#dc2626'
          : pathSet.has(d.data.henry_code)
            ? '#92400e'
            : d.data.is_branch_anchor && branchColor
              ? branchColor
              : '#0f172a'
      );

    const dateStr = extractDatesLine(d.data);
    g.select<SVGTextElement>('text.viewer-node-dates')
      .text(dateStr)
      .style('display', dateStr ? 'block' : 'none');

    const spLines = getSpouseLines(d.data);
    const startY = dateStr ? 23 : 10;
    const spG = g.select<SVGGElement>('g.viewer-spouses-g');
    const spSel = spG
      .selectAll<SVGTextElement, { line: string; idx: number }>('text.viewer-node-spouse')
      .data(spLines.map((line, idx) => ({ line, idx })));
    spSel
      .enter()
      .append('text')
      .attr('class', 'viewer-node-spouse')
      .merge(spSel)
      .attr('x', 12)
      .attr('y', item => startY + item.idx * 14)
      .text(item => {
        const spObj = d.data.spouses?.[item.idx];
        const spCode = spObj ? getSpouseDisplayCode(d.data.henry_code, spObj, item.idx) : '';
        const isMeSpouse = Boolean(spCode && spCode === myIdentityInfo.value?.code && myIdentityInfo.value?.kind === 'spouse');
        return isMeSpouse ? `★ ${item.line}` : item.line;
      })
      .attr('font-weight', item => {
        const spObj = d.data.spouses?.[item.idx];
        const spCode = spObj ? getSpouseDisplayCode(d.data.henry_code, spObj, item.idx) : '';
        const isSelSpouse = Boolean(selectedSpouseContext.value && selectedSpouseContext.value.code === spCode);
        const isMeSpouse = Boolean(spCode && spCode === myIdentityInfo.value?.code && myIdentityInfo.value?.kind === 'spouse');
        return isSelSpouse || isMeSpouse ? '700' : '400';
      })
      .attr('fill', item => {
        const spObj = d.data.spouses?.[item.idx];
        const spCode = spObj ? getSpouseDisplayCode(d.data.henry_code, spObj, item.idx) : '';
        if (selectedSpouseContext.value && selectedSpouseContext.value.code === spCode) return '#dc2626';
        if (spCode && spCode === myIdentityInfo.value?.code && myIdentityInfo.value?.kind === 'spouse') return '#047857';
        return '#475569';
      })
      .on('click', (event, item) => {
        event.stopPropagation();
        const spObj = d.data.spouses?.[item.idx];
        if (!spObj) return;
        openSpouseCard(d.data, spObj, item.idx);
      });
    spSel.exit().remove();

    // Branch name chip on branch anchor nodes (matching HTML Export .branch-pill)
    const pillGroup = g.select<SVGGElement>('g.viewer-branch-pill');
    const anchorTag = getBranchAnchorLabel(d.data);
    if (anchorTag) {
      const pillColor = branchColor || '#0f766e';
      let nameWidth = 0;
      const nameNode = nameEl.node();
      if (nameNode && typeof nameNode.getComputedTextLength === 'function') {
        try {
          const len = nameNode.getComputedTextLength();
          if (len > 0) nameWidth = Math.ceil(len);
        } catch {
          // ignore measurement error
        }
      }
      if (nameWidth === 0) {
        const fallbackName = `${isMe ? '★ ' : ''}[${d.data.henry_code}] ${d.data.name}`;
        nameWidth = Math.ceil(fallbackName.length * 7.2);
      }

      pillGroup.style('display', 'block');
      const pillTextSel = pillGroup
        .select<SVGTextElement>('text.viewer-branch-pill-text')
        .text(anchorTag)
        .attr('fill', pillColor);
      let pillTextWidth = 0;
      const pillTextNode = pillTextSel.node();
      if (pillTextNode && typeof pillTextNode.getComputedTextLength === 'function') {
        try {
          const len = pillTextNode.getComputedTextLength();
          if (len > 0) pillTextWidth = Math.ceil(len);
        } catch {
          // ignore measurement error
        }
      }
      if (pillTextWidth === 0) {
        pillTextWidth = Math.ceil(anchorTag.length * 6.5);
      }
      const pillW = Math.max(22, pillTextWidth + 12);
      pillGroup.attr('transform', `translate(${12 + nameWidth + 7}, 0)`);
      pillGroup
        .select<SVGRectElement>('rect.viewer-branch-pill-bg')
        .attr('x', 0)
        .attr('width', pillW)
        .attr('fill', hexToRgba(pillColor, 0.13) || '#f0fdfa')
        .attr('stroke', hexToRgba(pillColor, 0.42) || pillColor);
      pillTextSel.attr('x', pillW / 2);
    } else {
      pillGroup.style('display', 'none');
    }

    try {
      const tg = this.querySelector<SVGGElement>('.viewer-text-group');
      const bbox = tg?.getBBox();
      if (bbox && bbox.width > 0) {
        d._measuredWidth = Math.max(140, Math.ceil(bbox.width));
        d._lastSpouseState = showSpouses.value;
      }
    } catch {
      // ignore getBBox error when hidden
    }
  });

  // Recompute horizontal generation offsets with exact measured text widths so outgoing links start cleanly to the right of names
  computeGenerationOffsets(nodes);

  nodeMerge
    .transition()
    .duration(260)
    .attr('transform', d => `translate(${d.posX || 0}, ${d.posY || 0})`);

  nodeMerge
    .select<SVGCircleElement>('circle.viewer-dot')
    .attr('fill', d => {
      if (pathSet.has(d.data.henry_code)) return '#f59e0b';
      if (d.data.henry_code === myHenryCode.value) return '#10b981';
      if (d.data.path_stopped) return '#fde68a';
      return d._children ? (d.data.lineage_branch_color || '#3b82f6') : '#ffffff';
    })
    .attr('stroke', d => {
      if (d === d3Selected) return '#dc2626';
      if (pathSet.has(d.data.henry_code)) return '#b45309';
      if (d.data.henry_code === myHenryCode.value) return '#047857';
      return d.data.lineage_branch_color || '#2563eb';
    })
    .attr('stroke-width', d => (d === d3Selected ? 3.5 : pathSet.has(d.data.henry_code) ? 3.2 : 2.2));

  nodeSel.exit().remove();

  const linkSel = d3G
    .selectAll<SVGPathElement, d3.HierarchyLink<ExportTreeNode>>('path.viewer-link')
    .data(links, d => (d.target as D3TreeNode).data.henry_code);

  linkSel
    .enter()
    .insert('path', 'g')
    .attr('class', 'viewer-link')
    .attr('d', () => renderLinkPath(src, src))
    .merge(linkSel)
    .transition()
    .duration(260)
    .attr('d', d => renderLinkPath(d.source as D3TreeNode, d.target as D3TreeNode))
    .attr('stroke', d => {
      const sCode = (d.source as D3TreeNode).data.henry_code;
      const tCode = (d.target as D3TreeNode).data.henry_code;
      if (pathSet.size > 0 && pathSet.has(sCode) && pathSet.has(tCode)) return '#f59e0b';
      return (d.target as D3TreeNode).data.lineage_branch_color || '#94a3b8';
    })
    .attr('stroke-width', d => {
      const sCode = (d.source as D3TreeNode).data.henry_code;
      const tCode = (d.target as D3TreeNode).data.henry_code;
      if (pathSet.size > 0 && pathSet.has(sCode) && pathSet.has(tCode)) return 3.5;
      return (d.target as D3TreeNode).data.lineage_branch_color ? 2.2 : 1.8;
    });

  linkSel.exit().remove();
}

function selectNode(node: D3TreeNode) {
  d3Selected = node;
  selectedNodeData.value = node.data;
  selectedSpouseContext.value = null;
  highlightedSpouseIdx.value = null;
  updateD3Tree(node);
}

function openSpouseCard(anchorNode: ExportTreeNode, sp: ExportSpouseNode, spouseIdx: number) {
  const implexCode = (sp.implex_code || '').trim();
  if (implexCode && nodeByHenry.has(implexCode)) {
    jumpToHenry(implexCode);
    return;
  }
  const target = nodeByHenry.get(anchorNode.henry_code);
  if (!target || !d3Root) return;
  if (!showSpouses.value) showSpouses.value = true;
  expandPathTo(target);
  d3Selected = target;
  selectedNodeData.value = target.data;
  const code = getSpouseDisplayCode(anchorNode.henry_code, sp, spouseIdx);
  selectedSpouseContext.value = { anchorNode: target.data, spouse: sp, spouseIdx, code };
  highlightedSpouseIdx.value = spouseIdx;
  updateD3Tree(d3Root);
  centerOnNode(target);
  showSearchDropdown.value = false;
  isSidebarOpen.value = true;
}

function jumpToIdentity(rawCode: string): boolean {
  const root = activePayload.value?.rootNode;
  if (!root || !d3Root) return false;
  const resolved = resolveIdentity(root, rawCode);
  if (!resolved) return false;
  if (resolved.kind === 'person') {
    jumpToHenry(resolved.code);
    return true;
  }
  openSpouseCard(resolved.anchorNode, resolved.spouse, resolved.spouseIdx);
  return true;
}

function jumpToHenry(code: string, spouseIdx?: number) {
  const target = nodeByHenry.get(code);
  if (!target || !d3Root) return;
  if (typeof spouseIdx === 'number') {
    const sp = target.data.spouses?.[spouseIdx];
    if (sp) {
      openSpouseCard(target.data, sp, spouseIdx);
      return;
    }
  }
  expandPathTo(target);
  d3Selected = target;
  selectedNodeData.value = target.data;
  selectedSpouseContext.value = null;
  highlightedSpouseIdx.value = null;
  updateD3Tree(d3Root);
  centerOnNode(target);
  showSearchDropdown.value = false;
}

function initD3Tree() {
  const host = svgContainerRef.value;
  const payload = activePayload.value;
  if (!host || !payload) return;
  host.innerHTML = '';

  d3Svg = d3.select(host).append('svg').attr('width', '100%').attr('height', '100%');
  d3G = d3Svg.append('g');
  d3Zoom = d3
    .zoom<SVGSVGElement, unknown>()
    .scaleExtent([0.15, 3.5])
    .on('zoom', event => {
      d3G?.attr('transform', event.transform);
    });
  d3Svg.call(d3Zoom);

  d3Root = d3.hierarchy<ExportTreeNode>(payload.rootNode) as D3TreeNode;
  nodeByHenry.clear();
  allFlatNodes = [];
  d3Root.each(n => {
    allFlatNodes.push(n);
    if (n.data.henry_code) nodeByHenry.set(n.data.henry_code, n);
  });

  const myResolved = myHenryCode.value ? resolveIdentity(payload.rootNode, myHenryCode.value) : null;
  const myTarget = myResolved
    ? nodeByHenry.get(myResolved.kind === 'person' ? myResolved.code : myResolved.anchorNode.henry_code)
    : undefined;
  if (myTarget && myResolved) {
    applyMyStartView(myTarget);
    if (myResolved.kind === 'spouse') {
      selectedSpouseContext.value = {
        anchorNode: myTarget.data,
        spouse: myResolved.spouse,
        spouseIdx: myResolved.spouseIdx,
        code: myResolved.code,
      };
      updateD3Tree(d3Root);
    }
  } else {
    // Default: only root ancestor (depth 0) + first descendant generation (depth 1) expanded
    d3Root.each(n => {
      if (n.depth >= 1 && n.children) {
        collapseNode(n);
      }
    });
    d3Selected = d3Root;
    selectedNodeData.value = d3Root.data;
    selectedSpouseContext.value = null;
    updateD3Tree(d3Root);
    centerOnNode(d3Root);
  }
}

// --- Toolbar Actions ---
function zoomBy(factor: number) {
  if (!d3Svg || !d3Zoom) return;
  d3Svg.transition().duration(200).call(d3Zoom.scaleBy, factor);
}

function isolateBranch() {
  if (!d3Root) return;
  const target = d3Selected || d3Root;
  const keep = new Set<D3TreeNode>();
  let c: D3TreeNode | null = target;
  while (c) {
    keep.add(c);
    c = c.parent as D3TreeNode | null;
  }
  const walk = (n: D3TreeNode) => {
    if (!keep.has(n) && n !== target) {
      collapseNode(n);
    } else {
      if (n._children && keep.has(n)) {
        n.children = n._children;
        n._children = null;
      }
      for (const ch of (n.children as D3TreeNode[] | undefined) || []) walk(ch);
    }
  };
  walk(d3Root);
  updateD3Tree(d3Root);
  centerOnNode(target);
}

function collapseAll() {
  if (!d3Root) return;
  for (const ch of (d3Root.children as D3TreeNode[] | undefined) || []) collapseNode(ch);
  d3Selected = d3Root;
  selectedNodeData.value = d3Root.data;
  selectedSpouseContext.value = null;
  updateD3Tree(d3Root);
  centerOnNode(d3Root);
}

function expandOneGeneration() {
  if (!d3Root) return;
  const start = d3Selected || d3Root;
  const queue: D3TreeNode[] = [start];
  let expandedAny = false;
  while (queue.length > 0 && !expandedAny) {
    const levelSize = queue.length;
    for (let i = 0; i < levelSize; i++) {
      const curr = queue.shift()!;
      if (curr._children) {
        curr.children = curr._children;
        curr._children = null;
        expandedAny = true;
      } else if (curr.children) {
        for (const ch of curr.children as D3TreeNode[]) queue.push(ch);
      }
    }
  }
  updateD3Tree(start);
}

function toggleSpouses() {
  showSpouses.value = !showSpouses.value;
  updateD3Tree(d3Selected || d3Root || undefined);
}

// --- Mein Einstieg ---
async function setMyStart(code: string) {
  myHenryCode.value = code;
  if (activeTreeId.value && !props.isEmbeddedPreview) {
    setSavedMyStart(activeTreeId.value, code || '');
    if (activeCachePolicy.value !== 'ram_only') {
      await updateStoredTreeMeta(activeTreeId.value, { myHenryCode: code || undefined });
    }
  }
  showMyStartModal.value = false;
  if (code && activePayload.value?.rootNode) {
    const resolved = resolveIdentity(activePayload.value.rootNode, code);
    if (resolved) {
      const anchorCode = resolved.kind === 'person' ? resolved.code : resolved.anchorNode.henry_code;
      const target = nodeByHenry.get(anchorCode);
      if (target) {
        applyMyStartView(target);
        if (resolved.kind === 'spouse') {
          selectedSpouseContext.value = {
            anchorNode: target.data,
            spouse: resolved.spouse,
            spouseIdx: resolved.spouseIdx,
            code: resolved.code,
          };
          updateD3Tree(d3Root || undefined);
        }
        return;
      }
    }
  }
  if (d3Root) {
    // Reset to default view (root + 1 descendant generation)
    collapseNode(d3Root);
    if (d3Root._children) {
      d3Root.children = d3Root._children;
      d3Root._children = null;
      for (const ch of d3Root.children as D3TreeNode[]) collapseNode(ch);
    }
    d3Selected = d3Root;
    selectedNodeData.value = d3Root.data;
    selectedSpouseContext.value = null;
    updateD3Tree(d3Root);
    centerOnNode(d3Root);
  }
}

// --- Relationship Finder ---
function recomputeRelationship() {
  const root = activePayload.value?.rootNode;
  if (!root || !relFromCode.value || !relToCode.value) {
    relResult.value = null;
    return;
  }
  relResult.value = findRelationship(root, relFromCode.value, relToCode.value, currentLang.value);
}

function openRelationshipModal(presetToCode?: string) {
  isMobileMenuOpen.value = false;
  const fromCode = myIdentityInfo.value?.code || activePayload.value?.rootNode.henry_code || '';
  const toCode = presetToCode || activeSelectedCode.value || '';
  relFromCode.value = fromCode;
  relToCode.value = toCode;
  const fromChoice = identityChoiceByCode.value.get(fromCode) || null;
  const toChoice = identityChoiceByCode.value.get(toCode) || null;
  relSearchFrom.value = fromChoice ? formatIdentityChoice(fromChoice) : '';
  relSearchTo.value = toChoice ? formatIdentityChoice(toChoice) : '';
  relFromOpen.value = false;
  relToOpen.value = false;
  relFromActiveIdx.value = 0;
  relToActiveIdx.value = 0;
  recomputeRelationship();
  showRelModal.value = true;
}

function pickRelPerson(which: 'from' | 'to', choice: IdentityChoice) {
  if (which === 'from') {
    relFromCode.value = choice.code;
    relSearchFrom.value = formatIdentityChoice(choice);
    relFromOpen.value = false;
  } else {
    relToCode.value = choice.code;
    relSearchTo.value = formatIdentityChoice(choice);
    relToOpen.value = false;
  }
  recomputeRelationship();
}

function clearRelField(which: 'from' | 'to') {
  if (which === 'from') {
    relFromCode.value = '';
    relSearchFrom.value = '';
    relFromOpen.value = true;
    relFromActiveIdx.value = 0;
    nextTick(() => relFromInputRef.value?.focus());
  } else {
    relToCode.value = '';
    relSearchTo.value = '';
    relToOpen.value = true;
    relToActiveIdx.value = 0;
    nextTick(() => relToInputRef.value?.focus());
  }
  recomputeRelationship();
}

function onRelInputFocus(which: 'from' | 'to', event: FocusEvent) {
  const input = event.target as HTMLInputElement | null;
  if (which === 'from') {
    relFromOpen.value = true;
    relToOpen.value = false;
    relFromActiveIdx.value = 0;
  } else {
    relToOpen.value = true;
    relFromOpen.value = false;
    relToActiveIdx.value = 0;
  }
  input?.select();
}

function onRelInputBlur(which: 'from' | 'to') {
  if (which === 'from') {
    relFromOpen.value = false;
    if (!relSearchFrom.value.trim()) {
      relFromCode.value = '';
      recomputeRelationship();
    } else if (relFromSelectedChoice.value) {
      relSearchFrom.value = formatIdentityChoice(relFromSelectedChoice.value);
    }
  } else {
    relToOpen.value = false;
    if (!relSearchTo.value.trim()) {
      relToCode.value = '';
      recomputeRelationship();
    } else if (relToSelectedChoice.value) {
      relSearchTo.value = formatIdentityChoice(relToSelectedChoice.value);
    }
  }
}

function onRelInputKeydown(which: 'from' | 'to', event: KeyboardEvent) {
  const list = which === 'from' ? relFromFiltered.value : relToFiltered.value;
  const activeIdx = which === 'from' ? relFromActiveIdx : relToActiveIdx;
  const isOpen = which === 'from' ? relFromOpen : relToOpen;

  if (event.key === 'ArrowDown') {
    event.preventDefault();
    isOpen.value = true;
    if (list.length > 0) activeIdx.value = (activeIdx.value + 1) % list.length;
  } else if (event.key === 'ArrowUp') {
    event.preventDefault();
    isOpen.value = true;
    if (list.length > 0) activeIdx.value = (activeIdx.value - 1 + list.length) % list.length;
  } else if (event.key === 'Enter') {
    event.preventDefault();
    if (list.length > 0) {
      const target = list[Math.min(activeIdx.value, list.length - 1)] || list[0];
      pickRelPerson(which, target);
    }
  } else if (event.key === 'Escape') {
    isOpen.value = false;
    onRelInputBlur(which);
  }
}

function swapRelPersons() {
  const tmpCode = relFromCode.value;
  const tmpText = relSearchFrom.value;
  relFromCode.value = relToCode.value;
  relSearchFrom.value = relSearchTo.value;
  relToCode.value = tmpCode;
  relSearchTo.value = tmpText;
  recomputeRelationship();
}

function highlightRelationshipPath() {
  if (!relResult.value || !d3Root) return;
  highlightedPathCodes.value = new Set(relResult.value.pathCodes);
  for (const code of relResult.value.pathCodes) {
    const n = nodeByHenry.get(code);
    if (n) expandPathTo(n);
  }
  showRelModal.value = false;
  updateD3Tree(d3Root);
  const root = activePayload.value?.rootNode;
  const toResolved = root ? resolveIdentity(root, relResult.value.toCode) : null;
  if (toResolved?.kind === 'spouse') {
    openSpouseCard(toResolved.anchorNode, toResolved.spouse, toResolved.spouseIdx);
  } else {
    const targetCode = toResolved?.kind === 'person' ? toResolved.code : relResult.value.toCode;
    const toNode = nodeByHenry.get(targetCode);
    if (toNode) centerOnNode(toNode);
  }
}

function clearPathHighlight() {
  highlightedPathCodes.value = new Set();
  updateD3Tree(d3Root || undefined);
}

// --- QR Scanner & Deep-Link ---
function handleIncomingQrOrDeepLink(code: string) {
  if (!props.isEmbeddedPreview) {
    clearDeepLinkUrlHash();
  }
  const root = activePayload.value?.rootNode;
  if (!root) return;

  dismissQrScanOverlay();
  const outcome = evaluateQrScanOutcome(root, code, myHenryCode.value, currentLang.value);
  if (outcome.kind === 'unknown') {
    qrErrorMsg.value = t('qrUnknownCode', { code });
    showQrModal.value = true;
    return;
  }

  jumpToIdentity(outcome.scanned.code);
  showMyStartModal.value = false;
  showRelModal.value = false;
  isMobileDrawerOpen.value = false;
  qrScanOverlay.value = outcome;

  if (outcome.kind === 'kinship_card' && outcome.relationship) {
    relFromCode.value = outcome.me.code;
    relToCode.value = outcome.scanned.code;
    relResult.value = outcome.relationship;
  } else if (outcome.kind === 'self_scan') {
    qrSelfToastTimer = window.setTimeout(() => {
      dismissQrScanOverlay();
    }, 4500);
  }
}

async function confirmQrMyStart() {
  if (qrScanOverlay.value?.kind !== 'prompt_my_start') return;
  const code = qrScanOverlay.value.scanned.code;
  dismissQrScanOverlay();
  await setMyStart(code);
}

function openQrScannedDetails() {
  dismissQrScanOverlay();
  isSidebarOpen.value = true;
  if (isCompactViewport.value) isMobileDrawerOpen.value = true;
}

function highlightQrKinshipPath() {
  highlightRelationshipPath();
  dismissQrScanOverlay();
}

function scanNextQrFromOverlay() {
  dismissQrScanOverlay();
  void openQrScanner();
}

async function openQrScanner() {
  isMobileMenuOpen.value = false;
  showRelModal.value = false;
  qrErrorMsg.value = '';
  showQrModal.value = true;
  await nextTick();
  if (!qrVideoRef.value) return;
  try {
    stopQrScanFn = await startQrCameraScan(qrVideoRef.value, detectedCode => {
      closeQrScanner();
      handleIncomingQrOrDeepLink(detectedCode);
    });
  } catch {
    qrErrorMsg.value = t('qrCameraError');
  }
}

function closeQrScanner() {
  if (stopQrScanFn) {
    stopQrScanFn();
    stopQrScanFn = null;
  }
  showQrModal.value = false;
}

// --- Hybrid Feedback Modal ---
function openFeedbackModal(preselectedSpouseIdx?: number) {
  showInfoModal.value = false;
  const p = selectedNodeData.value;
  fbTab.value = typeof preselectedSpouseIdx === 'number' && p ? 'spouse' : p ? 'person' : 'note';
  fbStatusType.value = '';
  fbStatusMsg.value = '';
  if (p) {
    fbPerson.value = {
      first_name: p.first_name || '',
      last_name: p.last_name || '',
      sex: ['M', 'F'].includes((p.sex || '').toUpperCase()) ? (p.sex || '').toUpperCase() : 'U',
      birth_date: p.birth_date || '',
      birth_place: p.birth_place || '',
      baptism_date: p.baptism_date || '',
      baptism_place: p.baptism_place || '',
      death_date: p.death_date || '',
      death_place: p.death_place || '',
      occupation: p.occupation || '',
      residence: p.residence || '',
      notes: p.notes || '',
    };
    if (typeof preselectedSpouseIdx === 'number' && p.spouses?.[preselectedSpouseIdx]) {
      loadSpouseIntoForm(preselectedSpouseIdx);
    } else if (p.spouses && p.spouses.length > 0) {
      loadSpouseIntoForm(0);
    } else {
      loadSpouseIntoForm(-1);
    }
    fbChild.value = {
      first_name: '', last_name: p.last_name || '', sex: 'U',
      birth_date: '', birth_place: '', parentsNote: '', note: '',
    };
    fbParents.value = {
      father_first_name: '', father_last_name: p.last_name || '', father_birth_date: '', father_birth_place: '', father_death_date: '', father_death_place: '',
      mother_first_name: '', mother_last_name: '', mother_birth_date: '', mother_birth_place: '', mother_death_date: '', mother_death_place: '',
      marriage_date: '', marriage_place: '', note: '',
    };
  }
  fbGeneralNote.value = '';
  showFeedbackModal.value = true;
}

function loadSpouseIntoForm(idx: number) {
  fbSpouseIdx.value = idx;
  const sp = idx >= 0 ? selectedNodeData.value?.spouses?.[idx] : null;
  fbSpouse.value = {
    name: sp?.name || '',
    marriage_date: sp?.marriage_date || '',
    marriage_place: sp?.marriage_place || '',
    divorce_date: sp?.divorce_date || '',
    birth_date: sp?.birth_date || '',
    birth_place: sp?.birth_place || '',
    death_date: sp?.death_date || '',
    death_place: sp?.death_place || '',
    note: '',
  };
}

function buildUpdateTicket(): UpdateTicket | null {
  const p = selectedNodeData.value;
  const meta = activePayload.value?.meta;
  const changes: Record<string, { old?: string; next: string }> = {};
  const newEntity: Record<string, string> = {};
  let hasContent = false;
  let noteText = '';
  let targetPersonId = p?.id || undefined;
  let targetHenryCode = p?.henry_code || 'ROOT';
  let targetDisplayName = p?.name || t('feedbackGeneral');

  const snapshotSource: Record<string, string | undefined> = p
    ? {
        first_name: p.first_name,
        last_name: p.last_name,
        sex: p.sex,
        birth_date: p.birth_date,
        birth_place: p.birth_place,
        baptism_date: p.baptism_date,
        baptism_place: p.baptism_place,
        death_date: p.death_date,
        death_place: p.death_place,
        occupation: p.occupation,
        residence: p.residence,
        notes: p.notes,
      }
    : {};

  const recordDiff = (fieldKey: string, oldVal: string | undefined, newVal: string) => {
    const o = (oldVal || '').trim();
    const n = (newVal || '').trim();
    if (o !== n) {
      hasContent = true;
      changes[fieldKey] = { old: o || undefined, next: n };
    }
  };
  const recordNew = (fieldKey: string, val: string) => {
    const v = (val || '').trim();
    if (v) {
      hasContent = true;
      newEntity[fieldKey] = v;
    }
  };

  if (fbTab.value === 'person' && p) {
    recordDiff('given_name', p.first_name, fbPerson.value.first_name);
    recordDiff('surname', p.last_name, fbPerson.value.last_name);
    const origSex = ['M', 'F'].includes((p.sex || '').toUpperCase()) ? (p.sex || '').toUpperCase() : 'U';
    recordDiff('sex', origSex, fbPerson.value.sex);
    recordDiff('birth_date', p.birth_date, fbPerson.value.birth_date);
    recordDiff('birth_place', p.birth_place, fbPerson.value.birth_place);
    recordDiff('baptism_date', p.baptism_date, fbPerson.value.baptism_date);
    recordDiff('baptism_place', p.baptism_place, fbPerson.value.baptism_place);
    recordDiff('death_date', p.death_date, fbPerson.value.death_date);
    recordDiff('death_place', p.death_place, fbPerson.value.death_place);
    recordDiff('occupation', p.occupation, fbPerson.value.occupation);
    recordDiff('residence', p.residence, fbPerson.value.residence);
    recordDiff('notes', p.notes, fbPerson.value.notes);
  } else if (fbTab.value === 'spouse' && p) {
    const sp = fbSpouseIdx.value >= 0 ? p.spouses?.[fbSpouseIdx.value] : null;
    if (sp) {
      if (sp.person_id) newEntity.spouse_person_id = sp.person_id;
      newEntity.spouse_partner_code = sp.partner_code || '';
      recordDiff('spouse_name', sp.name, fbSpouse.value.name);
      recordDiff('marriage_date', sp.marriage_date, fbSpouse.value.marriage_date);
      recordDiff('marriage_place', sp.marriage_place, fbSpouse.value.marriage_place);
      recordDiff('divorce_date', sp.divorce_date, fbSpouse.value.divorce_date);
      recordDiff('birth_date', sp.birth_date, fbSpouse.value.birth_date);
      recordDiff('birth_place', sp.birth_place, fbSpouse.value.birth_place);
      recordDiff('death_date', sp.death_date, fbSpouse.value.death_date);
      recordDiff('death_place', sp.death_place, fbSpouse.value.death_place);
    } else {
      recordNew('spouse_name', fbSpouse.value.name);
      recordNew('marriage_date', fbSpouse.value.marriage_date);
      recordNew('marriage_place', fbSpouse.value.marriage_place);
      recordNew('divorce_date', fbSpouse.value.divorce_date);
      recordNew('birth_date', fbSpouse.value.birth_date);
      recordNew('birth_place', fbSpouse.value.birth_place);
      recordNew('death_date', fbSpouse.value.death_date);
      recordNew('death_place', fbSpouse.value.death_place);
    }
    if (fbSpouse.value.note.trim()) {
      hasContent = true;
      noteText = fbSpouse.value.note.trim();
    }
  } else if (fbTab.value === 'child' && p) {
    recordNew('given_name', fbChild.value.first_name);
    if (fbChild.value.last_name.trim()) {
      newEntity.surname = fbChild.value.last_name.trim();
    }
    if (fbChild.value.sex !== 'U') newEntity.sex = fbChild.value.sex;
    recordNew('birth_date', fbChild.value.birth_date);
    recordNew('birth_place', fbChild.value.birth_place);
    if (fbChild.value.note.trim()) {
      hasContent = true;
      noteText = fbChild.value.note.trim();
    }
  } else if (fbTab.value === 'parents_gap' && p) {
    recordNew('father_first_name', fbParents.value.father_first_name);
    recordNew('father_last_name', fbParents.value.father_last_name);
    recordNew('father_birth_date', fbParents.value.father_birth_date);
    recordNew('father_birth_place', fbParents.value.father_birth_place);
    recordNew('father_death_date', fbParents.value.father_death_date);
    recordNew('father_death_place', fbParents.value.father_death_place);
    recordNew('mother_first_name', fbParents.value.mother_first_name);
    recordNew('mother_last_name', fbParents.value.mother_last_name);
    recordNew('mother_birth_date', fbParents.value.mother_birth_date);
    recordNew('mother_birth_place', fbParents.value.mother_birth_place);
    recordNew('mother_death_date', fbParents.value.mother_death_date);
    recordNew('mother_death_place', fbParents.value.mother_death_place);
    recordNew('marriage_date', fbParents.value.marriage_date);
    recordNew('marriage_place', fbParents.value.marriage_place);
    if (fbParents.value.note.trim()) {
      hasContent = true;
      noteText = fbParents.value.note.trim();
    }
  } else {
    if (fbGeneralNote.value.trim()) {
      hasContent = true;
      noteText = fbGeneralNote.value.trim();
    }
  }

  if (!hasContent) return null;

  return {
    ticketId: generateTicketId(),
    createdAt: new Date().toISOString(),
    source: isKioskMode.value ? 'kiosk_local' : 'pwa_mobile',
    treeId: activeTreeId.value || meta?.treeId || 'default',
    exportDateIso: meta?.exportDateIso || new Date().toISOString().slice(0, 10),
    targetPersonId,
    targetHenryCode,
    targetDisplayName,
    targetSnapshotHash: computeTicketSnapshotHash(snapshotSource),
    kind: fbTab.value,
    changes,
    ...(Object.keys(newEntity).length > 0 ? { newEntity } : {}),
    ...(noteText ? { note: noteText } : {}),
    ...(fbSenderName.value.trim() ? { senderName: fbSenderName.value.trim() } : {}),
    ...(fbSenderContact.value.trim() ? { senderContact: fbSenderContact.value.trim() } : {}),
  };
}

async function saveTicketInKiosk() {
  const ticket = buildUpdateTicket();
  if (!ticket) {
    fbStatusType.value = 'error';
    fbStatusMsg.value = t('noChangesError');
    return;
  }
  await saveKioskTicket(ticket);
  await refreshKioskTickets();
  fbStatusType.value = 'success';
  fbStatusMsg.value = t('kioskTicketSavedMsg', { count: String(kioskTickets.value.length) });
  touchKioskActivity();
}

function downloadSinglePatchFile() {
  const ticket = buildUpdateTicket();
  if (!ticket) {
    fbStatusType.value = 'error';
    fbStatusMsg.value = t('noChangesError');
    return;
  }
  const codeSlug = ticket.targetHenryCode.replace(/[^a-zA-Z0-9_-]+/g, '_') || 'ticket';
  triggerTextDownload(
    `ticket-${codeSlug}.lgpatch`,
    serializePatchBundle(ticket.treeId, [ticket])
  );
  fbStatusType.value = 'success';
  fbStatusMsg.value = t('feedbackPatchDownloaded');
}

function buildFeedbackReport(): { subject: string; body: string } | null {
  const ticket = buildUpdateTicket();
  if (!ticket) return null;
  const p = selectedNodeData.value;
  const meta = activePayload.value?.meta;
  const refText = p ? `[${p.henry_code}] ${p.name}` : t('feedbackGeneral');
  const lines: string[] = [
    `${activeTitle.value} — ${t('feedbackTitle')}`,
    `${t('exportDateLabel')}: ${formatIsoDateForLocale(meta?.exportDateIso || '', currentLang.value)}`,
    `${t('feedbackRef')}: ${refText}`,
    '',
  ];
  for (const [key, ch] of Object.entries(ticket.changes)) {
    lines.push(`- ${key}: "${ch.old || '—'}" → "${ch.next || '—'}"`);
  }
  if (ticket.newEntity) {
    for (const [key, val] of Object.entries(ticket.newEntity)) {
      lines.push(`- ${key}: ${val}`);
    }
  }
  if (ticket.note) {
    lines.push(`- ${t('noteLabel')}: ${ticket.note}`);
  }
  if (ticket.senderName || ticket.senderContact) {
    lines.push('');
    if (ticket.senderName) lines.push(`${t('senderName')}: ${ticket.senderName}`);
    if (ticket.senderContact) lines.push(`${t('senderContact')}: ${ticket.senderContact}`);
  }
  lines.push('', encodePatchBlock(ticket));

  return {
    subject: `${activeTitle.value}: ${t('feedbackTitle')} (${refText})`,
    body: lines.join('\n'),
  };
}

function sendFeedbackWhatsApp() {
  const rep = buildFeedbackReport();
  if (!rep) {
    fbStatusType.value = 'error';
    fbStatusMsg.value = t('noChangesError');
    return;
  }
  const fullText = `${rep.subject}\n\n${rep.body}`;
  const digits = cleanCreatorPhoneDigits.value;
  const waUrl = digits
    ? `https://wa.me/${digits}?text=${encodeURIComponent(fullText)}`
    : `https://wa.me/?text=${encodeURIComponent(fullText)}`;
  window.open(waUrl, '_blank', 'noopener,noreferrer');
}

function sendFeedbackEmail() {
  const rep = buildFeedbackReport();
  if (!rep) {
    fbStatusType.value = 'error';
    fbStatusMsg.value = t('noChangesError');
    return;
  }
  const email = (activePayload.value?.meta.creatorEmail || '').trim();
  if (!email) return;
  window.location.href = `mailto:${encodeURIComponent(email)}?subject=${encodeURIComponent(rep.subject)}&body=${encodeURIComponent(rep.body)}`;
}

async function copyFeedbackText() {
  const rep = buildFeedbackReport();
  if (!rep) {
    fbStatusType.value = 'error';
    fbStatusMsg.value = t('noChangesError');
    return;
  }
  const fullText = `${rep.subject}\n\n${rep.body}`;
  try {
    await navigator.clipboard.writeText(fullText);
  } catch {
    const ta = document.createElement('textarea');
    ta.value = fullText;
    ta.style.position = 'fixed';
    ta.style.opacity = '0';
    document.body.appendChild(ta);
    ta.select();
    document.execCommand('copy');
    document.body.removeChild(ta);
  }
  fbStatusType.value = 'success';
  fbStatusMsg.value = t('copiedOk');
}

// --- Lifecycle & Watchers ---
watch(
  () => props.previewPayload,
  async val => {
    if (val) {
      currentLang.value = val.meta.defaultLang || 'de';
      await activatePayload(val);
    } else if (props.isEmbeddedPreview) {
      activePayload.value = null;
    }
  },
  { immediate: true }
);

watch(currentLang, () => {
  if (d3Root) updateD3Tree(d3Root);
  if (showRelModal.value) recomputeRelationship();
  if (qrScanOverlay.value?.kind === 'kinship_card' && activePayload.value?.rootNode) {
    const refreshed = evaluateQrScanOutcome(
      activePayload.value.rootNode,
      qrScanOverlay.value.scanned.code,
      myHenryCode.value,
      currentLang.value
    );
    if (refreshed.kind === 'kinship_card') {
      qrScanOverlay.value = refreshed;
      relResult.value = refreshed.relationship;
    }
  }
});

const onHashChange = () => {
  const code = readDeepLinkHenryCode();
  if (!code) return;
  if (activePayload.value) {
    handleIncomingQrOrDeepLink(code);
  } else {
    pendingDeepLinkCode.value = code;
  }
};

const onResize = () => {
  if (rootRef.value) {
    containerWidth.value = rootRef.value.clientWidth || window.innerWidth;
  } else {
    containerWidth.value = window.innerWidth;
  }
  fitBackgroundImage();
};

watch(isCompactViewport, compact => {
  if (compact) {
    isMobileMenuOpen.value = false;
    isMobileDrawerOpen.value = false;
  }
});

onMounted(async () => {
  window.addEventListener('resize', onResize);
  window.addEventListener('hashchange', onHashChange);
  window.addEventListener('pointerdown', touchKioskActivity, { passive: true });
  window.addEventListener('keydown', touchKioskActivity, { passive: true });
  window.addEventListener('wheel', touchKioskActivity, { passive: true });
  window.addEventListener('touchstart', touchKioskActivity, { passive: true });
  isPwaInstalled.value = detectStandaloneInstalled();
  if (!props.isEmbeddedPreview) {
    window.addEventListener('beforeinstallprompt', onBeforeInstallPrompt);
    window.addEventListener('appinstalled', onAppInstalled);
  }
  if (rootRef.value && typeof ResizeObserver !== 'undefined') {
    containerWidth.value = rootRef.value.clientWidth || window.innerWidth;
    resizeObserver = new ResizeObserver(entries => {
      const w = entries[0]?.contentRect?.width;
      if (typeof w === 'number' && w > 0) {
        containerWidth.value = w;
      }
      fitBackgroundImage();
    });
    resizeObserver.observe(rootRef.value);
  }

  if (props.isEmbeddedPreview) return;

  pendingDeepLinkCode.value = readDeepLinkHenryCode();
  await purgeExpiredStoredTrees();
  await refreshStoredTrees();

  // 1. Check Android PWA Share Target handoff
  const sharedText = await consumePendingSharedFile();
  if (sharedText) {
    await handleRawLgviewText(sharedText, false);
    return;
  }

  // 2. Check embedded offline kiosk envelope (`kiosk-data.js`)
  const embeddedEnv = (window as unknown as { __LG_EMBEDDED_ENVELOPE__?: unknown })
    .__LG_EMBEDDED_ENVELOPE__;
  if (embeddedEnv) {
    try {
      const raw =
        typeof embeddedEnv === 'string' ? embeddedEnv : JSON.stringify(embeddedEnv);
      if (raw.includes('"LGVIEW1"')) {
        await handleRawLgviewText(raw, false);
        return;
      }
    } catch {
      // ignore malformed embedded envelope
    }
  }

  // 3. Check hosted `./tree.lgview` (1-click Web-Package mode)
  try {
    const resp = await fetch('./tree.lgview', { cache: 'no-cache' });
    if (resp.ok) {
      const text = await resp.text();
      if (text.includes('"LGVIEW1"')) {
        await handleRawLgviewText(text, true);
        return;
      }
    }
  } catch {
    // Not a hosted web-package; continue in central zero-knowledge viewer mode
  }

  // 3. Auto-open most recent stored tree if remembered key exists
  if (storedTrees.value.length > 0) {
    await selectStoredTree(storedTrees.value[0]);
  }
});

onBeforeUnmount(() => {
  stopExpiryTimer();
  stopKioskIdleTimer();
  dismissQrScanOverlay();
  showStatsPanel.value = false;
  closeQrScanner();
  resizeObserver?.disconnect();
  resizeObserver = null;
  window.removeEventListener('resize', onResize);
  window.removeEventListener('hashchange', onHashChange);
  window.removeEventListener('pointerdown', touchKioskActivity);
  window.removeEventListener('keydown', touchKioskActivity);
  window.removeEventListener('wheel', touchKioskActivity);
  window.removeEventListener('touchstart', touchKioskActivity);
  window.removeEventListener('beforeinstallprompt', onBeforeInstallPrompt);
  window.removeEventListener('appinstalled', onAppInstalled);
});
</script>

<template>
  <div ref="rootRef" class="lgv-root" :class="{ 'is-compact': isCompactViewport, 'is-standalone': !isEmbeddedPreview }">
    <!-- ========================================================= -->
    <!-- 1. UNLOCK / FILE PICKER SCREEN (Zero-Knowledge PWA)       -->
    <!-- ========================================================= -->
    <div
      v-if="!activePayload"
      class="lgv-unlock-screen"
      :class="{ 'drag-over': isDragOver }"
      @dragover.prevent="isDragOver = true"
      @dragleave.prevent="isDragOver = false"
      @drop.prevent="onFileDrop"
    >
      <div class="lgv-unlock-card">
        <div class="lgv-unlock-header">
          <img :src="ICON_LIGHT_FAVICON_DATA_URL" alt="LineageGraph" class="lgv-logo" />
          <div>
            <h1>{{ t('appName') }}</h1>
            <p class="lgv-subtitle">{{ t('unlockTitle') }}</p>
          </div>
          <select v-model="currentLang" class="lgv-lang-select" aria-label="Language">
            <option v-for="l in VIEWER_LOCALES" :key="l.code" :value="l.code">
              {{ l.code.toUpperCase() }}
            </option>
          </select>
        </div>

        <p class="lgv-privacy-note">🔒 {{ t('unlockSubtitle') }}</p>

        <!-- Expired Event Snapshot Banner -->
        <div v-if="expiredBanner" class="lgv-expired-card">
          <strong>⏳ {{ t('expiredTitle') }}</strong>
          <p>
            {{
              t('expiredDesc', {
                title: expiredBanner.eventModeLabel || expiredBanner.treeLabel,
                date: formatExpiryDateTime(expiredBanner.expiresAtIso, currentLang),
              })
            }}
          </p>
          <div v-if="unlockError" class="lgv-error">{{ unlockError }}</div>
          <div class="lgv-btn-row">
            <button
              v-if="expiredBanner.isHosted"
              type="button"
              class="lgv-btn-primary"
              :disabled="isReloadingHosted"
              @click="reloadHostedTree"
            >
              {{ isReloadingHosted ? '⏳ …' : '🔄 ' + t('expiredReloadBtn') }}
            </button>
            <button type="button" class="lgv-btn-secondary" @click="expiredBanner = null; unlockError = ''">
              {{ t('switchTree') }}
            </button>
          </div>
        </div>

        <!-- Password form when an envelope is loaded -->
        <form v-else-if="pendingEnvelope" class="lgv-pwd-box" @submit.prevent="submitUnlock">
          <div class="lgv-pending-banner">
            <strong>🌳 {{ pendingEnvelope.treeLabel }}</strong>
            <span>{{ formatIsoDateForLocale(pendingEnvelope.createdAt, currentLang) }}</span>
          </div>

          <div v-if="pendingCachePolicy === 'ram_only'" class="lgv-policy-pill ram-only">
            🔒 {{ pendingEnvelope.eventModeLabel ? `${pendingEnvelope.eventModeLabel} · ` : '' }}{{ t('ramOnlyBadge') }}
          </div>
          <div
            v-else-if="pendingCachePolicy === 'until_expiry' && pendingEnvelope.expiresAtIso"
            class="lgv-policy-pill event-expiry"
          >
            ⏳ {{ pendingEnvelope.eventModeLabel ? `${pendingEnvelope.eventModeLabel} · ` : '' }}{{ t('eventModeBadge', { date: formatExpiryDateTime(pendingEnvelope.expiresAtIso, currentLang) }) }}
          </div>

          <label class="lgv-field-label" for="lgv-pwd-input">{{ t('passwordLabel') }}</label>
          <input
            id="lgv-pwd-input"
            v-model="passwordInput"
            type="password"
            autocomplete="current-password"
            :placeholder="t('passwordPlaceholder')"
            class="lgv-input"
            required
          />

          <div v-if="pendingCachePolicy === 'ram_only'" class="lgv-ram-only-notice">
            🛡️ {{ t('ramOnlyNotice') }}
          </div>
          <label v-else class="lgv-check-row">
            <input type="checkbox" v-model="rememberDevice" />
            <span>
              {{
                pendingCachePolicy === 'until_expiry' && pendingEnvelope.expiresAtIso
                  ? t('rememberDeviceUntilExpiry', { date: formatExpiryDateTime(pendingEnvelope.expiresAtIso, currentLang) })
                  : t('rememberDevice')
              }}
            </span>
          </label>

          <div v-if="unlockError" class="lgv-error">{{ unlockError }}</div>

          <div class="lgv-btn-row">
            <button type="submit" class="lgv-btn-primary" :disabled="isDecrypting">
              {{ isDecrypting ? '⏳ …' : '🔓 ' + t('unlockBtn') }}
            </button>
            <button type="button" class="lgv-btn-secondary" @click="pendingEnvelope = null; unlockError = ''">
              {{ t('switchTree') }}
            </button>
          </div>
        </form>

        <!-- File Picker + Saved Trees -->
        <div v-else class="lgv-picker-area">
          <!-- Intentionally no restrictive accept filter for Android file picker compatibility -->
          <input
            ref="fileInputRef"
            type="file"
            class="lgv-hidden-file"
            @change="onFileSelected"
          />
          <button type="button" class="lgv-open-file-btn" @click="fileInputRef?.click()">
            📂 {{ t('openFileBtn') }}
          </button>
          <p class="lgv-drop-hint">{{ t('dropHint') }}</p>

          <div v-if="unlockError" class="lgv-error">{{ unlockError }}</div>

          <div v-if="storedTrees.length > 0" class="lgv-saved-section">
            <h3>{{ t('savedTreesTitle') }}</h3>
            <div class="lgv-saved-list">
              <div v-for="rec in storedTrees" :key="rec.treeId" class="lgv-saved-item">
                <button type="button" class="lgv-saved-open" @click="selectStoredTree(rec)">
                  <strong>🌳 {{ rec.treeLabel }}</strong>
                  <span>{{ formatIsoDateForLocale(rec.createdAt, currentLang) }}</span>
                </button>
                <button
                  type="button"
                  class="lgv-saved-del"
                  :title="t('deleteSavedTree')"
                  @click="removeStoredTree(rec.treeId)"
                >
                  ✕
                </button>
              </div>
            </div>
          </div>

        </div>

        <div class="lgv-howto-box">
          <strong>📱 {{ t('howToTitle') }}</strong>
          <template v-if="pendingEnvelope">
            <p>{{ t('howToHostedStep1') }}</p>
            <p>{{ t('howToHostedStep2') }}</p>
          </template>
          <template v-else>
            <p>{{ t('howToStep1') }}</p>
            <p>{{ t('howToStep2') }}</p>
            <p>{{ t('howToStep3') }}</p>
          </template>

          <div class="lgv-install-subbox">
            <strong>📲 {{ t('installSectionTitle') }}</strong>
            <div v-if="isPwaInstalled" class="lgv-install-done">{{ t('installInstalledMsg') }}</div>
            <template v-else>
              <button
                v-if="deferredInstallPrompt"
                type="button"
                class="lgv-btn-install"
                @click="triggerPwaInstall"
              >
                📲 {{ t('installNowBtn') }}
              </button>
              <p>• {{ t('installIos') }}</p>
              <p>• {{ t('installAndroid') }}</p>
            </template>
          </div>
        </div>
      </div>
    </div>

    <!-- ========================================================= -->
    <!-- 2. INTERACTIVE TREE VIEWER WORKSPACE                      -->
    <!-- ========================================================= -->
    <div v-else class="lgv-workspace">
      <!-- Background Image Layer (fitted up to natural resolution) -->
      <div
        v-if="activePayload.meta.backgroundImageDataUrl"
        class="lgv-bg-layer"
        aria-hidden="true"
      >
        <img
          ref="bgImgRef"
          :src="activePayload.meta.backgroundImageDataUrl"
          alt=""
          :style="{ opacity: (activePayload.meta.backgroundImageOpacity ?? 100) / 100 }"
          @load="fitBackgroundImage"
        />
      </div>

      <!-- Top Toolbar (Desktop) -->
      <header v-if="!isCompactViewport" class="lgv-toolbar">
        <select v-model="currentLang" class="lgv-lang-select" aria-label="Language">
          <option v-for="l in VIEWER_LOCALES" :key="l.code" :value="l.code">
            {{ l.code.toUpperCase() }}
          </option>
        </select>

        <select
          v-if="!isEmbeddedPreview && storedTrees.length > 1"
          class="lgv-tree-select"
          :value="activeTreeId"
          :title="t('switchTree')"
          :aria-label="t('switchTree')"
          @change="onTreeSelectChange"
        >
          <option v-for="rec in storedTrees" :key="rec.treeId" :value="rec.treeId">
            {{ rec.cryptoKey ? '🔓 ' : '🔒 ' }}{{ rec.treeLabel }}
          </option>
          <option value="__open_other__">📂 {{ t('openFileBtn') }}</option>
        </select>
        <h1 v-else class="lgv-tree-title" :title="activeTitle">{{ activeTitle }}</h1>

        <span
          v-if="activeCachePolicy === 'ram_only'"
          class="lgv-topbar-policy-pill ram-only"
          :title="t('ramOnlyNotice')"
        >
          🔒 {{ t('ramOnlyBadge') }}
        </span>
        <span
          v-else-if="activeCachePolicy === 'until_expiry' && activeExpiresAtIso"
          class="lgv-topbar-policy-pill event-expiry"
          :title="t('validUntilLabel') + ': ' + formatExpiryDateTime(activeExpiresAtIso, currentLang)"
        >
          ⏳ {{ t('eventModeBadge', { date: formatExpiryDateTime(activeExpiresAtIso, currentLang) }) }}
        </span>

        <!-- Search Box (Persons + Spouses) -->
        <div class="lgv-search-wrap">
          <input
            v-model="searchQuery"
            type="text"
            class="lgv-search-input"
            :placeholder="t('searchPlaceholder')"
            @focus="showSearchDropdown = true"
            @input="showSearchDropdown = true"
          />
          <div v-if="showSearchDropdown && searchQuery.trim().length >= 2" class="lgv-search-dropdown">
            <div v-if="searchMatches.length === 0" class="lgv-search-empty">
              {{ t('noResults') }}
            </div>
            <button
              v-for="(m, idx) in searchMatches"
              :key="idx"
              type="button"
              class="lgv-search-item"
              @click="jumpToIdentity(m.kind === 'spouse' ? m.canonicalCode : m.node.henry_code)"
            >
              <template v-if="m.kind === 'spouse'">
                <div class="lgv-search-row">
                  <span class="lgv-spouse-pill">{{ m.canonicalCode }}</span>
                  <strong>{{ m.spouse.name }}</strong>
                </div>
                <span class="lgv-search-sub">
                  ↳ {{ m.spouse.is_unmarried ? t('partner') : t('spouse') }} · {{ t('spouseOf') }} [{{ m.node.henry_code }}] {{ m.node.name }}
                </span>
              </template>
              <template v-else>
                <div class="lgv-search-row">
                  <span class="lgv-code-pill">{{ m.node.henry_code }}</span>
                  <strong>{{ m.node.name }}</strong>
                </div>
                <span v-if="m.node.birth_date || m.node.birth_place" class="lgv-search-sub">
                  {{ [m.node.birth_date ? '* ' + localizeViewerDate(m.node.birth_date, currentLang) : '', m.node.birth_place].filter(Boolean).join(' ' + t('inPlace') + ' ') }}
                </span>
              </template>
            </button>
          </div>
        </div>

        <!-- Desktop Action Buttons (Streamlined: 4 primary controls) -->
        <div class="lgv-desktop-actions">
          <div class="lgv-view-menu-wrap">
            <button
              type="button"
              class="lgv-tb-btn"
              :class="{ active: isViewMenuOpen || showSpouses }"
              :aria-expanded="isViewMenuOpen"
              @click.stop="isViewMenuOpen = !isViewMenuOpen"
            >
              🌳 {{ t('viewMenuBtn') }} ▾
            </button>
            <div v-if="isViewMenuOpen" class="lgv-view-dropdown" @click.stop>
              <button type="button" :class="{ active: showSpouses }" @click="toggleSpouses()">
                <span>👥 {{ showSpouses ? t('spousesOn') : t('spousesOff') }}</span>
                <span v-if="showSpouses" class="lgv-menu-check">✓</span>
              </button>
              <button type="button" @click="isViewMenuOpen = false; isolateBranch()">
                <span>🔍 {{ t('isolate') }}</span>
              </button>
              <button type="button" @click="isViewMenuOpen = false; expandOneGeneration()">
                <span>➕ {{ t('expandStep') }}</span>
              </button>
              <button type="button" @click="isViewMenuOpen = false; collapseAll()">
                <span>📁 {{ t('collapse') }}</span>
              </button>
            </div>
          </div>

          <button
            type="button"
            class="lgv-tb-btn"
            :class="{ active: !!myHenryCode }"
            @click="isViewMenuOpen = false; showMyStartModal = true"
          >
            🧭 {{ t('myStartBtn') }}
          </button>

          <button
            type="button"
            class="lgv-tb-btn"
            @click="isViewMenuOpen = false; openRelationshipModal()"
          >
            🔗 {{ t('relationshipBtn') }}
          </button>

          <button
            type="button"
            class="lgv-tb-btn"
            :class="{ active: showStatsPanel }"
            @click="isViewMenuOpen = false; showStatsPanel = true"
          >
            📊 {{ t('statsBtn') }}
          </button>

          <button
            type="button"
            class="lgv-tb-btn"
            @click="openInfoHelpModal('legend')"
          >
            {{ activePayload.meta.enableFeedbackForm ? '💬 ' + t('helpInfoBtn') : 'ℹ️ ' + t('helpInfoBtn') }}
          </button>

          <template v-if="isKioskMode">
            <button
              type="button"
              class="lgv-tb-btn lgv-kiosk-reset-btn"
              @click="resetForNextGuest"
            >
              🔄 {{ t('kioskNextGuestBtn') }}
            </button>
            <button
              type="button"
              class="lgv-tb-btn lgv-kiosk-ticket-btn"
              @click="openKioskAdminModal"
            >
              🎫 {{ t('kioskTicketsBtn', { count: String(kioskTickets.length) }) }}
            </button>
          </template>
        </div>
      </header>

      <!-- Mobile Compact Bar (Most controls collapsed by default; QR always 1-tap reachable) -->
      <div v-else class="lgv-mobile-topbar">
        <button
          type="button"
          class="lgv-mobile-pill-btn"
          :class="{ active: isMobileMenuOpen }"
          @click="isMobileMenuOpen = !isMobileMenuOpen"
          :aria-expanded="isMobileMenuOpen"
        >
          <span>{{ isMobileMenuOpen ? '✕' : '☰' }}</span>
          <span>{{ isMobileMenuOpen ? t('mobileCloseMenu') : t('mobileMenuBtn') }}</span>
        </button>

        <button
          type="button"
          class="lgv-mobile-qr-fab"
          @click="openQrScanner"
          :title="t('qrScanBtn')"
        >
          <span>📷</span>
          <span>{{ t('qrQuickLabel') }}</span>
        </button>
      </div>

      <!-- Mobile Collapsible Controls Sheet -->
      <div v-if="isCompactViewport && isMobileMenuOpen" class="lgv-mobile-sheet" @click.stop>
        <div class="lgv-mobile-sheet-head">
          <select
            v-if="!isEmbeddedPreview && storedTrees.length > 1"
            class="lgv-tree-select lgv-tree-select-mobile"
            :value="activeTreeId"
            :title="t('switchTree')"
            :aria-label="t('switchTree')"
            @change="onTreeSelectChange"
          >
            <option v-for="rec in storedTrees" :key="rec.treeId" :value="rec.treeId">
              {{ rec.cryptoKey ? '🔓 ' : '🔒 ' }}{{ rec.treeLabel }}
            </option>
            <option value="__open_other__">📂 {{ t('openFileBtn') }}</option>
          </select>
          <strong v-else class="lgv-mobile-sheet-title">{{ activeTitle }}</strong>
          <select v-model="currentLang" class="lgv-lang-select" aria-label="Language">
            <option v-for="l in VIEWER_LOCALES" :key="l.code" :value="l.code">
              {{ l.code.toUpperCase() }}
            </option>
          </select>
        </div>

        <!-- Collapsible Search (Persons & Spouses) -->
        <div class="lgv-mobile-search-wrap">
          <input
            v-model="searchQuery"
            type="text"
            class="lgv-search-input"
            :placeholder="t('searchPlaceholder')"
            @focus="showSearchDropdown = true"
            @input="showSearchDropdown = true"
          />
          <div v-if="showSearchDropdown && searchQuery.trim().length >= 2" class="lgv-mobile-search-results">
            <div v-if="searchMatches.length === 0" class="lgv-search-empty">
              {{ t('noResults') }}
            </div>
            <button
              v-for="(m, idx) in searchMatches"
              :key="idx"
              type="button"
              class="lgv-search-item"
              @click="isMobileMenuOpen = false; jumpToIdentity(m.kind === 'spouse' ? m.canonicalCode : m.node.henry_code)"
            >
              <template v-if="m.kind === 'spouse'">
                <div class="lgv-search-row">
                  <span class="lgv-spouse-pill">{{ m.canonicalCode }}</span>
                  <strong>{{ m.spouse.name }}</strong>
                </div>
                <span class="lgv-search-sub">
                  ↳ {{ m.spouse.is_unmarried ? t('partner') : t('spouse') }} · {{ t('spouseOf') }} [{{ m.node.henry_code }}] {{ m.node.name }}
                </span>
              </template>
              <template v-else>
                <div class="lgv-search-row">
                  <span class="lgv-code-pill">{{ m.node.henry_code }}</span>
                  <strong>{{ m.node.name }}</strong>
                </div>
                <span v-if="m.node.birth_date || m.node.birth_place" class="lgv-search-sub">
                  {{ [m.node.birth_date ? '* ' + localizeViewerDate(m.node.birth_date, currentLang) : '', m.node.birth_place].filter(Boolean).join(' ' + t('inPlace') + ' ') }}
                </span>
              </template>
            </button>
          </div>
        </div>

        <div class="lgv-mobile-grid">
          <button type="button" :class="{ active: !!myHenryCode }" @click="isMobileMenuOpen = false; showMyStartModal = true">
            🧭 {{ t('myStartBtn') }}
          </button>
          <button type="button" @click="openRelationshipModal()">
            🔗 {{ t('relationshipBtn') }}
          </button>
          <button type="button" @click="isMobileMenuOpen = false; showStatsPanel = true">
            📊 {{ t('statsBtn') }}
          </button>
          <button type="button" :class="{ active: showSpouses }" @click="toggleSpouses()">
            👥 {{ showSpouses ? t('spousesOn') : t('spousesOff') }}
          </button>
          <button type="button" @click="isMobileMenuOpen = false; isolateBranch()">
            🔍 {{ t('isolate') }}
          </button>
          <button type="button" @click="isMobileMenuOpen = false; collapseAll()">
            📁 {{ t('collapse') }}
          </button>
          <button type="button" @click="isMobileMenuOpen = false; centerOnNode(d3Selected || d3Root)">
            ⌖ {{ t('center') }}
          </button>
        </div>

        <button
          type="button"
          class="lgv-mobile-help-btn"
          @click="openInfoHelpModal('legend')"
        >
          {{ activePayload.meta.enableFeedbackForm ? '💬 ' + t('helpInfoBtn') : 'ℹ️ ' + t('helpInfoBtn') }}
        </button>
      </div>

      <!-- Kiosk Inactivity Countdown Banner -->
      <div v-if="isKioskMode && kioskIdleCountdown > 0" class="lgv-kiosk-idle-banner" role="alert">
        <span>⏳ {{ t('kioskIdleBanner', { sec: String(kioskIdleCountdown) }) }}</span>
        <button type="button" class="lgv-btn-primary" @click="touchKioskActivity">
          {{ t('kioskStayBtn') }}
        </button>
      </div>

      <!-- Path Highlight Banner -->
      <div v-if="highlightedPathCodes.size > 0" class="lgv-path-banner">
        <span>🔗 {{ relResult?.label }} ({{ relResult?.explanation }})</span>
        <button type="button" @click="clearPathHighlight">✕ {{ t('relClearPath') }}</button>
      </div>

      <!-- 2-Stage QR Scan Result Card / Onboarding Banner -->
      <div
        v-if="qrScanOverlay && qrScanOverlay.kind !== 'unknown'"
        class="lgv-qr-card"
        :class="'is-' + qrScanOverlay.kind"
        role="status"
        aria-live="polite"
      >
        <!-- Stage 1: First scan without My Start -->
        <template v-if="qrScanOverlay.kind === 'prompt_my_start'">
          <div class="lgv-qr-card-head">
            <strong>🧭 {{ t('qrPromptMyStartTitle', { name: qrScanOverlay.scanned.name }) }}</strong>
            <button type="button" class="lgv-qr-close" @click="dismissQrScanOverlay">✕</button>
          </div>
          <p class="lgv-qr-card-desc">
            <span class="lgv-code-pill">{{ qrScanOverlay.scanned.code }}</span>
            {{ t('qrPromptMyStartDesc') }}
          </p>
          <div class="lgv-qr-card-actions">
            <button type="button" class="lgv-btn-primary" @click="confirmQrMyStart">
              ✓ {{ t('qrSaveAsMyStartBtn') }}
            </button>
            <button type="button" class="lgv-btn-secondary" @click="openQrScannedDetails">
              👤 {{ t('qrViewDetailsBtn') }}
            </button>
          </div>
        </template>

        <!-- Self-scan toast -->
        <template v-else-if="qrScanOverlay.kind === 'self_scan'">
          <div class="lgv-qr-self-row">
            <span>🧭 {{ t('qrSelfScanToast', { name: qrScanOverlay.scanned.name }) }}</span>
            <div class="lgv-qr-self-btns">
              <button type="button" class="lgv-btn-secondary" @click="scanNextQrFromOverlay">
                📷 {{ t('qrScanNextBtn') }}
              </button>
              <button type="button" class="lgv-qr-close" @click="dismissQrScanOverlay">✕</button>
            </div>
          </div>
        </template>

        <!-- Stage 2: Instant Kinship Card -->
        <template v-else-if="qrScanOverlay.kind === 'kinship_card'">
          <div class="lgv-qr-card-head">
            <strong>🔗 {{ t('qrKinshipTitle') }}</strong>
            <button type="button" class="lgv-qr-close" @click="dismissQrScanOverlay">✕</button>
          </div>
          <div class="lgv-qr-pair">
            <span class="lgv-qr-person me">{{ qrScanOverlay.me.name }}</span>
            <span class="lgv-qr-arrow">↔</span>
            <span class="lgv-qr-person other">
              {{ qrScanOverlay.scanned.name }}
              <small>[{{ qrScanOverlay.scanned.code }}]</small>
            </span>
          </div>
          <div v-if="qrScanOverlay.relationship" class="lgv-qr-rel-box">
            <div class="lgv-qr-rel-label">{{ qrScanOverlay.relationship.label }}</div>
            <div class="lgv-qr-rel-expl">{{ qrScanOverlay.relationship.explanation }}</div>
            <div v-if="qrScanOverlay.relationship.commonAncestorName" class="lgv-qr-rel-ancestor">
              <strong>{{ t('qrCommonAncestor') }}:</strong>
              {{ qrScanOverlay.relationship.commonAncestorName }}
            </div>
          </div>
          <div v-else class="lgv-qr-card-desc">{{ t('relNotFound') }}</div>
          <div class="lgv-qr-card-actions">
            <button
              v-if="qrScanOverlay.relationship"
              type="button"
              class="lgv-btn-primary"
              @click="highlightQrKinshipPath"
            >
              ✨ {{ t('relHighlightPath') }}
            </button>
            <button type="button" class="lgv-btn-secondary" @click="openQrScannedDetails">
              👤 {{ t('qrViewDetailsBtn') }}
            </button>
            <button type="button" class="lgv-btn-secondary" @click="scanNextQrFromOverlay">
              📷 {{ t('qrScanNextBtn') }}
            </button>
          </div>
        </template>
      </div>

      <!-- Tree Canvas -->
      <div ref="svgContainerRef" class="lgv-tree-canvas" @click="showSearchDropdown = false; isViewMenuOpen = false; isMobileMenuOpen = false"></div>

      <!-- Zoom Controls (+ / - / Center) on Desktop -->
      <div v-if="!isCompactViewport" class="lgv-zoom-controls">
        <button type="button" :title="t('zoomIn')" @click="zoomBy(1.3)">+</button>
        <button type="button" :title="t('zoomOut')" @click="zoomBy(0.77)">−</button>
        <button type="button" :title="t('center')" @click="centerOnNode(d3Selected || d3Root)">⌖</button>
      </div>

      <!-- Floating Mobile Details Button -->
      <button
        v-if="isCompactViewport"
        type="button"
        class="lgv-mobile-details-fab"
        @click="isMobileDrawerOpen = true"
      >
        ℹ️ {{ t('detailsTitle') }}
      </button>

      <!-- Desktop Reopen Sidebar Button -->
      <button
        v-if="!isCompactViewport && !isSidebarOpen"
        type="button"
        class="lgv-reopen-sidebar-btn"
        @click="isSidebarOpen = true"
      >
        ◀ {{ t('detailsTitle') }}
      </button>

      <!-- Statistics & Facts Dashboard Overlay -->
      <ViewerStatsPanel
        v-if="showStatsPanel && activeStatistics"
        :stats="activeStatistics"
        :lang="currentLang"
        :compact-mode="isCompactViewport"
        :title="activeTitle"
        @close="showStatsPanel = false"
        @jump-to-code="handleStatsJumpToCode"
      />

      <!-- Details Sidebar / Mobile Drawer -->
      <aside
        class="lgv-sidebar"
        :class="{ collapsed: !isSidebarOpen, 'mobile-open': isMobileDrawerOpen }"
      >
        <button
          type="button"
          class="lgv-sidebar-close"
          @click="isSidebarOpen = false; isMobileDrawerOpen = false"
        >
          ✕
        </button>

        <!-- My Start Quick Pill -->
        <div v-if="myIdentityInfo" class="lgv-mystart-pill">
          <span>★ {{ t('myStartCurrent') }} <strong>{{ myIdentityInfo.name }}</strong></span>
          <button type="button" @click="showMyStartModal = true">{{ t('myStartChange') }}</button>
        </div>

        <!-- Partner Focus View -->
        <div v-if="selectedSpouseContext" class="lgv-details-body">
          <h2>{{ selectedSpouseContext.spouse.name }}</h2>
          <div class="lgv-badges">
            <span class="lgv-badge lgv-partner-code-badge">
              {{ t('badgePartnerCode') }}: {{ selectedSpouseContext.code }}
            </span>
            <span class="lgv-badge">
              {{ selectedSpouseContext.spouse.is_unmarried ? t('partner') : t('spouse') }}
            </span>
          </div>

          <!-- Instant Relationship Banner to "Me" -->
          <div v-if="quickRelToSelected" class="lgv-quick-rel">
            <div>
              <strong>🔗 {{ quickRelToSelected.label }}</strong>
              <div class="lgv-quick-rel-sub">{{ quickRelToSelected.explanation }}</div>
            </div>
            <button type="button" @click="openRelationshipModal(selectedSpouseContext.code)">→</button>
          </div>

          <!-- Vital Data (Partner) -->
          <div
            v-if="
              selectedSpouseContext.spouse.birth_date ||
              selectedSpouseContext.spouse.birth_place ||
              selectedSpouseContext.spouse.baptism_date ||
              selectedSpouseContext.spouse.baptism_place ||
              selectedSpouseContext.spouse.death_date ||
              selectedSpouseContext.spouse.death_place ||
              selectedSpouseContext.spouse.occupation ||
              selectedSpouseContext.spouse.residence ||
              selectedSpouseContext.spouse.religion ||
              selectedSpouseFatherRef ||
              selectedSpouseMotherRef
            "
            class="lgv-sec-title"
          >
            {{ t('secBio') }}
          </div>
          <div class="lgv-info-grid">
            <template v-if="selectedSpouseContext.spouse.birth_date || selectedSpouseContext.spouse.birth_place">
              <div class="lgv-k">{{ t('birth') }}:</div>
              <div class="lgv-v">{{ [localizeViewerDate(selectedSpouseContext.spouse.birth_date, currentLang), selectedSpouseContext.spouse.birth_place ? `${t('inPlace')} ${selectedSpouseContext.spouse.birth_place}` : ''].filter(Boolean).join(' ') }}</div>
            </template>
            <template v-if="selectedSpouseContext.spouse.baptism_date || selectedSpouseContext.spouse.baptism_place">
              <div class="lgv-k">{{ t('baptism') }}:</div>
              <div class="lgv-v">{{ [localizeViewerDate(selectedSpouseContext.spouse.baptism_date, currentLang), selectedSpouseContext.spouse.baptism_place ? `${t('inPlace')} ${selectedSpouseContext.spouse.baptism_place}` : ''].filter(Boolean).join(' ') }}</div>
            </template>
            <template v-if="selectedSpouseContext.spouse.death_date || selectedSpouseContext.spouse.death_place">
              <div class="lgv-k">{{ t('death') }}:</div>
              <div class="lgv-v">{{ [localizeViewerDate(selectedSpouseContext.spouse.death_date, currentLang), selectedSpouseContext.spouse.death_place ? `${t('inPlace')} ${selectedSpouseContext.spouse.death_place}` : ''].filter(Boolean).join(' ') }}</div>
            </template>
            <template v-if="selectedSpouseContext.spouse.occupation">
              <div class="lgv-k">{{ t('occupation') }}:</div>
              <div class="lgv-v">{{ selectedSpouseContext.spouse.occupation }}</div>
            </template>
            <template v-if="selectedSpouseContext.spouse.religion">
              <div class="lgv-k">{{ t('religion') }}:</div>
              <div class="lgv-v">{{ selectedSpouseContext.spouse.religion }}</div>
            </template>
            <template v-if="selectedSpouseContext.spouse.residence">
              <div class="lgv-k">{{ t('residence') }}:</div>
              <div class="lgv-v">{{ selectedSpouseContext.spouse.residence }}</div>
            </template>
            <template v-if="selectedSpouseFatherRef">
              <div class="lgv-k">{{ t('father') }}:</div>
              <div class="lgv-v">
                <button
                  v-if="selectedSpouseFatherRef.isInTree"
                  type="button"
                  class="lgv-parent-link"
                  @click="jumpToHenry(selectedSpouseFatherRef.code)"
                >
                  [{{ selectedSpouseFatherRef.code }}] {{ selectedSpouseFatherRef.name }} ↗
                </button>
                <template v-else>{{ selectedSpouseFatherRef.name }}</template>
              </div>
            </template>
            <template v-if="selectedSpouseMotherRef">
              <div class="lgv-k">{{ t('mother') }}:</div>
              <div class="lgv-v">
                <button
                  v-if="selectedSpouseMotherRef.isInTree"
                  type="button"
                  class="lgv-parent-link"
                  @click="jumpToHenry(selectedSpouseMotherRef.code)"
                >
                  [{{ selectedSpouseMotherRef.code }}] {{ selectedSpouseMotherRef.name }} ↗
                </button>
                <template v-else>{{ selectedSpouseMotherRef.name }}</template>
              </div>
            </template>
          </div>

          <div v-if="selectedSpouseContext.spouse.notes" class="lgv-notes-box">
            <div class="lgv-sec-title">{{ t('secNotes') }}</div>
            <p>{{ selectedSpouseContext.spouse.notes }}</p>
          </div>

          <!-- Partnership back to Anchor Descendant -->
          <div class="lgv-sec-title">{{ t('secMarriages') }}</div>
          <div
            class="lgv-spouse-card clickable"
            @click="jumpToHenry(selectedSpouseContext.anchorNode.henry_code)"
          >
            <div class="lgv-sp-title">
              {{ selectedSpouseContext.spouse.is_unmarried ? '⚯' : (selectedSpouseContext.spouse.divorce_date ? '⚮' : '⚭') }}
              <span class="lgv-sp-code">[{{ selectedSpouseContext.anchorNode.henry_code }}]</span>
              {{ selectedSpouseContext.anchorNode.name }} ↗
            </div>
            <div
              v-if="!selectedSpouseContext.spouse.is_unmarried && (selectedSpouseContext.spouse.marriage_date || selectedSpouseContext.spouse.marriage_place)"
              class="lgv-sp-meta"
              :title="t('marriage')"
            >
              ⚭ {{ [localizeViewerDate(selectedSpouseContext.spouse.marriage_date, currentLang), selectedSpouseContext.spouse.marriage_place ? `${t('inPlace')} ${selectedSpouseContext.spouse.marriage_place}` : ''].filter(Boolean).join(' ') }}
            </div>
            <div
              v-if="!selectedSpouseContext.spouse.is_unmarried && selectedSpouseContext.spouse.divorce_date"
              class="lgv-sp-meta"
              :title="t('divorce')"
            >
              ⚮ {{ formatDivorceOrSeparationText(selectedSpouseContext.spouse.divorce_date, 'divorced') }}
            </div>
            <div
              v-if="selectedSpouseContext.spouse.is_unmarried && selectedSpouseContext.spouse.separation_date"
              class="lgv-sp-meta"
              :title="t('separated')"
            >
              ⚮ {{ formatDivorceOrSeparationText(selectedSpouseContext.spouse.separation_date, 'separated') }}
            </div>
          </div>

          <!-- Shared Children -->
          <div v-if="selectedSpouseSharedChildren.length > 0">
            <div class="lgv-sec-title">{{ t('secSharedChildren') }} ({{ selectedSpouseSharedChildren.length }})</div>
            <div class="lgv-children-list">
              <button
                v-for="ch in selectedSpouseSharedChildren"
                :key="ch.henry_code"
                type="button"
                class="lgv-child-btn"
                :class="{ linked: ch.isLinked }"
                @click="jumpToHenry(ch.henry_code)"
              >
                <div class="lgv-child-name">[{{ ch.henry_code }}] {{ ch.name }}</div>
                <div v-if="ch.birth_date || ch.death_date" class="lgv-child-dates">
                  <span v-if="ch.birth_date" class="lgv-date-token">
                    *&#160;{{ localizeViewerDate(ch.birth_date, currentLang) }}
                  </span>
                  <span v-if="ch.birth_date && ch.death_date" class="lgv-date-sep" aria-hidden="true">·</span>
                  <span v-if="ch.death_date" class="lgv-date-token">
                    †&#160;{{ localizeViewerDate(ch.death_date, currentLang) }}
                  </span>
                </div>
                <div v-if="ch.isLinked" class="lgv-child-ref">
                  ↪ {{ ch.via_parent_code ? `${t('childListedUnder')} [${ch.via_parent_code}] ${ch.via_parent_name}`.trim() : `${t('seeLabel')} [${ch.henry_code}]` }}
                </div>
              </button>
            </div>
          </div>

          <!-- Feedback Button (pre-selected on Spouse tab) -->
          <button
            v-if="activePayload.meta.enableFeedbackForm"
            type="button"
            class="lgv-feedback-cta"
            @click="openFeedbackModal(selectedSpouseContext.spouseIdx)"
          >
            ✏️ {{ t('feedbackOpenBtn') }}
          </button>
        </div>

        <div v-else-if="selectedNodeData" class="lgv-details-body">
          <h2>{{ selectedNodeData.name }}</h2>
          <div class="lgv-badges">
            <span class="lgv-badge">{{ t('badgeHenry') }}: {{ selectedNodeData.henry_code }}</span>
            <span class="lgv-badge">{{ t('badgeGen') }}: {{ selectedNodeData.generation }}</span>
            <span
              v-if="selectedNodeData.lineage_branch_name"
              class="lgv-badge lgv-branch-badge"
              :style="selectedNodeData.lineage_branch_color ? {
                background: hexToRgba(selectedNodeData.lineage_branch_color, 0.13) || '#f0fdfa',
                borderColor: hexToRgba(selectedNodeData.lineage_branch_color, 0.42) || selectedNodeData.lineage_branch_color,
                color: selectedNodeData.lineage_branch_color
              } : {}"
            >
              <span
                class="lgv-branch-dot"
                :style="{ background: selectedNodeData.lineage_branch_color || '#0f766e' }"
              ></span>
              {{
                selectedNodeData.lineage_branch_short_code
                  ? `[${selectedNodeData.lineage_branch_short_code}] ${selectedNodeData.lineage_branch_name}`
                  : selectedNodeData.lineage_branch_name
              }}
            </span>
          </div>

          <!-- Instant Relationship Banner to "Me" -->
          <div v-if="quickRelToSelected" class="lgv-quick-rel">
            <div>
              <strong>🔗 {{ quickRelToSelected.label }}</strong>
              <div class="lgv-quick-rel-sub">{{ quickRelToSelected.explanation }}</div>
            </div>
            <button type="button" @click="openRelationshipModal(selectedNodeData.henry_code)">→</button>
          </div>

          <!-- Vital Data -->
          <div class="lgv-sec-title">{{ t('secBio') }}</div>
          <div class="lgv-info-grid">
            <template v-if="selectedNodeData.birth_date || selectedNodeData.birth_place">
              <div class="lgv-k">{{ t('birth') }}:</div>
              <div class="lgv-v">{{ [localizeViewerDate(selectedNodeData.birth_date, currentLang), selectedNodeData.birth_place ? `${t('inPlace')} ${selectedNodeData.birth_place}` : ''].filter(Boolean).join(' ') }}</div>
            </template>
            <template v-if="selectedNodeData.baptism_date || selectedNodeData.baptism_place">
              <div class="lgv-k">{{ t('baptism') }}:</div>
              <div class="lgv-v">{{ [localizeViewerDate(selectedNodeData.baptism_date, currentLang), selectedNodeData.baptism_place ? `${t('inPlace')} ${selectedNodeData.baptism_place}` : ''].filter(Boolean).join(' ') }}</div>
            </template>
            <template v-if="selectedNodeData.death_date || selectedNodeData.death_place">
              <div class="lgv-k">{{ t('death') }}:</div>
              <div class="lgv-v">{{ [localizeViewerDate(selectedNodeData.death_date, currentLang), selectedNodeData.death_place ? `${t('inPlace')} ${selectedNodeData.death_place}` : ''].filter(Boolean).join(' ') }}</div>
            </template>
            <template v-if="selectedNodeData.occupation">
              <div class="lgv-k">{{ t('occupation') }}:</div>
              <div class="lgv-v">{{ selectedNodeData.occupation }}</div>
            </template>
            <template v-if="selectedNodeData.residence">
              <div class="lgv-k">{{ t('residence') }}:</div>
              <div class="lgv-v">{{ selectedNodeData.residence }}</div>
            </template>
            <template v-if="selectedFatherRef">
              <div class="lgv-k">{{ t('father') }}:</div>
              <div class="lgv-v">
                <button
                  v-if="selectedFatherRef.isInTree"
                  type="button"
                  class="lgv-parent-link"
                  @click="jumpToHenry(selectedFatherRef.code)"
                >
                  [{{ selectedFatherRef.code }}] {{ selectedFatherRef.name }} ↗
                </button>
                <template v-else>{{ selectedFatherRef.name }}</template>
              </div>
            </template>
            <template v-if="selectedMotherRef">
              <div class="lgv-k">{{ t('mother') }}:</div>
              <div class="lgv-v">
                <button
                  v-if="selectedMotherRef.isInTree"
                  type="button"
                  class="lgv-parent-link"
                  @click="jumpToHenry(selectedMotherRef.code)"
                >
                  [{{ selectedMotherRef.code }}] {{ selectedMotherRef.name }} ↗
                </button>
                <template v-else>{{ selectedMotherRef.name }}</template>
              </div>
            </template>
          </div>

          <div v-if="selectedNodeData.notes" class="lgv-notes-box">
            <div class="lgv-sec-title">{{ t('secNotes') }}</div>
            <p>{{ selectedNodeData.notes }}</p>
          </div>

          <!-- Spouses -->
          <div v-if="selectedNodeData.spouses && selectedNodeData.spouses.length > 0">
            <div class="lgv-sec-title">{{ t('secMarriages') }} ({{ selectedNodeData.spouses.length }})</div>
            <div
              v-for="(sp, idx) in selectedNodeData.spouses"
              :key="idx"
              class="lgv-spouse-card clickable"
              :class="{ highlight: highlightedSpouseIdx === idx }"
              role="button"
              tabindex="0"
              :title="t('openPartnerDetails')"
              @click="openSpouseCard(selectedNodeData, sp, idx)"
              @keydown.enter="openSpouseCard(selectedNodeData, sp, idx)"
            >
              <div class="lgv-sp-title">
                <template v-if="selectedNodeData.spouses.length > 1">({{ idx + 1 }}) </template>{{ sp.is_unmarried ? '⚯' : (sp.divorce_date ? '⚮' : '⚭') }}
                <span class="lgv-sp-code">[{{ sp.implex_code || getSpouseDisplayCode(selectedNodeData.henry_code, sp, idx) }}]</span>
                {{ sp.name }} ↗
              </div>
              <div
                v-if="!sp.is_unmarried && (sp.marriage_date || sp.marriage_place)"
                class="lgv-sp-meta"
                :title="t('marriage')"
              >
                ⚭ {{ [localizeViewerDate(sp.marriage_date, currentLang), sp.marriage_place ? `${t('inPlace')} ${sp.marriage_place}` : ''].filter(Boolean).join(' ') }}
              </div>
              <div
                v-if="!sp.is_unmarried && sp.divorce_date"
                class="lgv-sp-meta"
                :title="t('divorce')"
              >
                ⚮ {{ formatDivorceOrSeparationText(sp.divorce_date, 'divorced') }}
              </div>
              <div
                v-if="sp.is_unmarried && sp.separation_date"
                class="lgv-sp-meta"
                :title="t('separated')"
              >
                ⚮ {{ formatDivorceOrSeparationText(sp.separation_date, 'separated') }}
              </div>
              <div
                v-if="hasSpouseRelationshipMeta(sp) && hasSpouseVitalMeta(sp)"
                class="lgv-sp-divider"
              ></div>
              <div
                v-if="sp.birth_date || sp.birth_place"
                class="lgv-sp-meta"
                :title="t('birth')"
              >
                * {{ [localizeViewerDate(sp.birth_date, currentLang), sp.birth_place ? `${t('inPlace')} ${sp.birth_place}` : ''].filter(Boolean).join(' ') }}
              </div>
              <div
                v-if="sp.death_date || sp.death_place"
                class="lgv-sp-meta"
                :title="t('death')"
              >
                † {{ [localizeViewerDate(sp.death_date, currentLang), sp.death_place ? `${t('inPlace')} ${sp.death_place}` : ''].filter(Boolean).join(' ') }}
              </div>
              <button
                v-if="sp.implex_code"
                type="button"
                class="lgv-link-btn"
                @click.stop="jumpToHenry(sp.implex_code)"
              >
                ↪ {{ t('seeLabel') }} [{{ sp.implex_code }}] {{ sp.implex_name }}
              </button>
            </div>
          </div>

          <!-- Children -->
          <div v-if="selectedNodeAllChildren.length > 0">
            <div class="lgv-sec-title">{{ t('secChildren') }} ({{ selectedNodeAllChildren.length }})</div>
            <div class="lgv-children-list">
              <button
                v-for="ch in selectedNodeAllChildren"
                :key="ch.henry_code"
                type="button"
                class="lgv-child-btn"
                :class="{ linked: ch.isLinked }"
                @click="jumpToHenry(ch.henry_code)"
              >
                <div class="lgv-child-name">[{{ ch.henry_code }}] {{ ch.name }}</div>
                <div v-if="ch.birth_date || ch.death_date" class="lgv-child-dates">
                  <span v-if="ch.birth_date" class="lgv-date-token">
                    *&#160;{{ localizeViewerDate(ch.birth_date, currentLang) }}
                  </span>
                  <span v-if="ch.birth_date && ch.death_date" class="lgv-date-sep" aria-hidden="true">·</span>
                  <span v-if="ch.death_date" class="lgv-date-token">
                    †&#160;{{ localizeViewerDate(ch.death_date, currentLang) }}
                  </span>
                </div>
                <div v-if="ch.isLinked" class="lgv-child-ref">
                  ↪ {{ ch.via_parent_code ? `${t('childListedUnder')} [${ch.via_parent_code}] ${ch.via_parent_name}`.trim() : `${t('seeLabel')} [${ch.henry_code}]` }}
                </div>
              </button>
            </div>
          </div>

          <!-- Feedback Button -->
          <button
            v-if="activePayload.meta.enableFeedbackForm"
            type="button"
            class="lgv-feedback-cta"
            @click="openFeedbackModal()"
          >
            ✏️ {{ t('feedbackOpenBtn') }}
          </button>
        </div>

        <!-- Privacy & Creator Footer -->
        <div class="lgv-sidebar-meta">
          <div><strong>{{ t('exportDateLabel') }}:</strong> {{ formatIsoDateForLocale(activePayload.meta.exportDateIso, currentLang) }}</div>
          <div v-if="activePayload.meta.creatorName"><strong>{{ t('creatorLabel') }}:</strong> {{ activePayload.meta.creatorName }}</div>
          <div v-if="activePayload.meta.privacyLevel === 'living_minimal'" class="lgv-priv-tag">🛡️ {{ t('privacyNoteMinimal') }}</div>
          <div v-else-if="activePayload.meta.privacyLevel === 'living_redacted'" class="lgv-priv-tag">🛡️ {{ t('privacyNoteRedacted') }}</div>
        </div>

        <div class="lgv-sidebar-credit">
          <img :src="ICON_LIGHT_FAVICON_DATA_URL" alt="LineageGraph" />
          <span>{{ t('creditText') }}</span>
        </div>
      </aside>

      <!-- ========================================================= -->
      <!-- MODALS: Mein Einstieg / Verwandtschaft / QR / Info / FB   -->
      <!-- ========================================================= -->

      <!-- Modal: Mein Einstieg -->
      <div v-if="showMyStartModal" class="lgv-modal-backdrop" @click.self="showMyStartModal = false">
        <div class="lgv-modal">
          <div class="lgv-modal-head">
            <h3>🧭 {{ t('myStartTitle') }}</h3>
            <button type="button" @click="showMyStartModal = false">✕</button>
          </div>
          <div class="lgv-modal-body">
            <p class="lgv-modal-desc">{{ t('myStartDesc') }}</p>
            <input v-model="myStartQuery" type="text" class="lgv-input" :placeholder="t('relSelectPerson')" />
            <div class="lgv-picker-list">
              <button
                v-for="c in myStartFiltered"
                :key="c.code"
                type="button"
                class="lgv-picker-row"
                :class="{ selected: c.code === myIdentityInfo?.code }"
                @click="setMyStart(c.code)"
              >
                <strong>[{{ c.code }}] {{ c.name }}</strong>
                <span v-if="c.kind === 'spouse'" class="lgv-picker-sub">
                  {{ c.is_unmarried ? t('partner') : t('spouse') }} · {{ t('spouseOf') }} [{{ c.anchorCode }}] {{ c.anchorName }}
                </span>
                <span v-else>{{ extractDatesLine(c) }}</span>
              </button>
            </div>
            <button v-if="myHenryCode" type="button" class="lgv-btn-secondary" @click="setMyStart('')">
              {{ t('myStartClear') }}
            </button>
          </div>
        </div>
      </div>

      <!-- Modal: Relationship Finder (Unified Search + Display Comboboxes) -->
      <div v-if="showRelModal" class="lgv-modal-backdrop" @click.self="showRelModal = false">
        <div class="lgv-modal">
          <div class="lgv-modal-head">
            <h3>🔗 {{ t('relTitle') }}</h3>
            <button type="button" @click="showRelModal = false">✕</button>
          </div>
          <div class="lgv-modal-body">
            <div class="lgv-rel-pickers-stack">
              <!-- Unified Combobox: From -->
              <div class="lgv-combobox-field">
                <label class="lgv-field-label">{{ t('relFrom') }}</label>
                <div class="lgv-combobox-wrap">
                  <input
                    ref="relFromInputRef"
                    v-model="relSearchFrom"
                    type="text"
                    class="lgv-input lgv-combobox-input"
                    :placeholder="t('relSelectPerson')"
                    autocomplete="off"
                    @focus="onRelInputFocus('from', $event)"
                    @input="relFromOpen = true; relFromActiveIdx = 0"
                    @blur="onRelInputBlur('from')"
                    @keydown="onRelInputKeydown('from', $event)"
                  />
                  <button
                    v-if="relSearchFrom"
                    type="button"
                    class="lgv-combobox-clear"
                    :title="t('clearSelection')"
                    @mousedown.prevent="clearRelField('from')"
                  >
                    ✕
                  </button>
                  <div v-if="relFromOpen" class="lgv-combobox-dropdown">
                    <div v-if="relFromFiltered.length === 0" class="lgv-search-empty">
                      {{ t('noResults') }}
                    </div>
                    <button
                      v-for="(c, idx) in relFromFiltered"
                      :key="c.code"
                      type="button"
                      class="lgv-combobox-item"
                      :class="{ selected: c.code === relFromCode, active: idx === relFromActiveIdx }"
                      @mousedown.prevent="pickRelPerson('from', c)"
                    >
                      <span class="lgv-combobox-main">
                        <span :class="c.kind === 'spouse' ? 'lgv-spouse-pill' : 'lgv-code-pill'">[{{ c.code }}]</span>
                        <strong>{{ c.name }}</strong>
                      </span>
                      <span v-if="c.kind === 'spouse'" class="lgv-combobox-sub">
                        {{ c.is_unmarried ? t('partner') : t('spouse') }} · {{ t('spouseOf') }} [{{ c.anchorCode }}] {{ c.anchorName }}
                      </span>
                      <span v-else-if="extractDatesLine(c)" class="lgv-combobox-sub">{{ extractDatesLine(c) }}</span>
                    </button>
                  </div>
                </div>
              </div>

              <div class="lgv-rel-swap-row">
                <button type="button" class="lgv-swap-btn" :title="t('relSwapPersons')" @click="swapRelPersons">
                  ⇅
                </button>
              </div>

              <!-- Unified Combobox: To + QR button -->
              <div class="lgv-combobox-field">
                <label class="lgv-field-label">{{ t('relTo') }}</label>
                <div class="lgv-rel-to-row">
                  <div class="lgv-combobox-wrap flex1">
                    <input
                      ref="relToInputRef"
                      v-model="relSearchTo"
                      type="text"
                      class="lgv-input lgv-combobox-input"
                      :placeholder="t('relSelectPerson')"
                      autocomplete="off"
                      @focus="onRelInputFocus('to', $event)"
                      @input="relToOpen = true; relToActiveIdx = 0"
                      @blur="onRelInputBlur('to')"
                      @keydown="onRelInputKeydown('to', $event)"
                    />
                    <button
                      v-if="relSearchTo"
                      type="button"
                      class="lgv-combobox-clear"
                      :title="t('clearSelection')"
                      @mousedown.prevent="clearRelField('to')"
                    >
                      ✕
                    </button>
                    <div v-if="relToOpen" class="lgv-combobox-dropdown">
                      <div v-if="relToFiltered.length === 0" class="lgv-search-empty">
                        {{ t('noResults') }}
                      </div>
                      <button
                        v-for="(c, idx) in relToFiltered"
                        :key="c.code"
                        type="button"
                        class="lgv-combobox-item"
                        :class="{ selected: c.code === relToCode, active: idx === relToActiveIdx }"
                        @mousedown.prevent="pickRelPerson('to', c)"
                      >
                        <span class="lgv-combobox-main">
                          <span :class="c.kind === 'spouse' ? 'lgv-spouse-pill' : 'lgv-code-pill'">[{{ c.code }}]</span>
                          <strong>{{ c.name }}</strong>
                        </span>
                        <span v-if="c.kind === 'spouse'" class="lgv-combobox-sub">
                          {{ c.is_unmarried ? t('partner') : t('spouse') }} · {{ t('spouseOf') }} [{{ c.anchorCode }}] {{ c.anchorName }}
                        </span>
                        <span v-else-if="extractDatesLine(c)" class="lgv-combobox-sub">{{ extractDatesLine(c) }}</span>
                      </button>
                    </div>
                  </div>
                  <button type="button" class="lgv-btn-secondary" :title="t('relScanQr')" @click="openQrScanner">📷</button>
                </div>
              </div>
            </div>

            <div v-if="relResult" class="lgv-rel-result">
              <div class="lgv-rel-badge">{{ relResult.label }}</div>
              <p class="lgv-rel-expl">{{ relResult.explanation }}</p>
              <div class="lgv-rel-chain">
                <button
                  v-for="st in relResult.steps"
                  :key="st.code"
                  type="button"
                  class="lgv-chain-chip"
                  @click="showRelModal = false; jumpToHenry(st.code)"
                >
                  {{ st.edge === 'up' ? '↑ ' : st.edge === 'down' ? '↓ ' : '' }}[{{ st.code }}] {{ st.name }}
                </button>
              </div>
              <button type="button" class="lgv-btn-primary" @click="highlightRelationshipPath">
                ✨ {{ t('relHighlightPath') }}
              </button>
            </div>
            <div v-else-if="relFromCode && relToCode" class="lgv-modal-desc">
              {{ t('relNotFound') }}
            </div>
          </div>
        </div>
      </div>

      <!-- Modal: 2D QR Code Scanner -->
      <div v-if="showQrModal" class="lgv-modal-backdrop" @click.self="closeQrScanner">
        <div class="lgv-modal">
          <div class="lgv-modal-head">
            <h3>📷 {{ t('qrTitle') }}</h3>
            <button type="button" @click="closeQrScanner">✕</button>
          </div>
          <div class="lgv-modal-body">
            <p class="lgv-modal-desc">{{ t('qrHint') }}</p>
            <div class="lgv-qr-video-box">
              <video ref="qrVideoRef" muted playsinline class="lgv-qr-video"></video>
              <div class="lgv-qr-reticle"></div>
            </div>
            <div v-if="qrErrorMsg" class="lgv-error">{{ qrErrorMsg }}</div>
            <button type="button" class="lgv-btn-secondary" @click="closeQrScanner">{{ t('qrCancel') }}</button>
          </div>
        </div>
      </div>

      <!-- Unified Modal: Info & Help (Tabs: Legend + Export Info / Feedback / Device Lock) -->
      <div v-if="showInfoModal" class="lgv-modal-backdrop" @click.self="showInfoModal = false">
        <div class="lgv-modal compact">
          <div class="lgv-modal-head">
            <h3>{{ activePayload.meta.enableFeedbackForm ? '💬 ' + t('helpInfoBtn') : 'ℹ️ ' + t('helpInfoBtn') }}</h3>
            <button type="button" @click="showInfoModal = false">✕</button>
          </div>
          <div class="lgv-modal-body">
            <div class="lgv-fb-tabs">
              <button
                type="button"
                :class="{ active: infoModalTab === 'legend' }"
                @click="infoModalTab = 'legend'"
              >
                📖 {{ t('tabLegend') }}
              </button>
              <button
                type="button"
                :class="{ active: infoModalTab === 'info' }"
                @click="infoModalTab = 'info'"
              >
                ℹ️ {{ t('tabExportInfo') }}
              </button>
            </div>

            <!-- Tab 1: Legend & Controls -->
            <template v-if="infoModalTab === 'legend'">
              <div class="lgv-legend-section">
                <div class="lgv-sec-title">{{ t('legendNodesTitle') }}</div>
                <div class="lgv-legend-item">
                  <span class="lgv-legend-dot selected"></span>
                  <span>{{ t('legendDotSelected') }}</span>
                </div>
                <div class="lgv-legend-item">
                  <span class="lgv-legend-dot filled"></span>
                  <span>{{ t('legendDotCollapsed') }}</span>
                </div>
                <div class="lgv-legend-item">
                  <span class="lgv-legend-dot open"></span>
                  <span>{{ t('legendDotExpanded') }}</span>
                </div>
                <div class="lgv-legend-item">
                  <span class="lgv-legend-dot me"></span>
                  <span>{{ t('legendDotMe') }}</span>
                </div>
                <div class="lgv-legend-item">
                  <span class="lgv-legend-dot path"></span>
                  <span>{{ t('legendDotPath') }}</span>
                </div>
                <div class="lgv-legend-item">
                  <span class="lgv-legend-dot stopped"></span>
                  <span>{{ t('legendDotStopped') }}</span>
                </div>
              </div>

              <div v-if="activePayload.branches && activePayload.branches.length > 0" class="lgv-legend-section">
                <div class="lgv-sec-title">{{ t('legendBranchesTitle') }}</div>
                <div class="lgv-legend-branches">
                  <div
                    v-for="br in activePayload.branches"
                    :key="br.id"
                    class="lgv-legend-branch-chip"
                  >
                    <span class="lgv-legend-swatch" :style="{ background: br.color || '#2563eb' }"></span>
                    <span>{{ br.name }}</span>
                  </div>
                </div>
              </div>

              <div class="lgv-legend-section">
                <div class="lgv-sec-title">{{ t('legendInteractionTitle') }}</div>
                <p class="lgv-legend-note">• {{ t('legendClickName') }}</p>
                <p class="lgv-legend-note">• {{ t('legendClickDot') }}</p>
                <p class="lgv-legend-note">• {{ t('legendSymbols') }}</p>
              </div>
            </template>

            <!-- Tab 2: Export Info, Feedback & Device Lock/Tree Switch -->
            <template v-else>
              <div class="lgv-info-box">
                <div><strong>{{ t('exportDateLabel') }}:</strong> {{ formatIsoDateForLocale(activePayload.meta.exportDateIso, currentLang) }}</div>
                <div v-if="activePayload.meta.eventModeLabel"><strong>Event:</strong> {{ activePayload.meta.eventModeLabel }}</div>
                <div v-if="activeCachePolicy === 'ram_only'"><strong>{{ t('cachePolicyLabel') }}:</strong> 🔒 {{ t('ramOnlyBadge') }}</div>
                <div v-else-if="activeCachePolicy === 'until_expiry' && activeExpiresAtIso">
                  <strong>{{ t('validUntilLabel') }}:</strong> ⏳ {{ formatExpiryDateTime(activeExpiresAtIso, currentLang) }}
                </div>
                <div v-if="activePayload.meta.creatorName"><strong>{{ t('creatorLabel') }}:</strong> {{ activePayload.meta.creatorName }}</div>
                <div v-if="activePayload.meta.creatorEmail">
                  <strong>{{ t('contactLabel') }}:</strong>
                  <a :href="'mailto:' + activePayload.meta.creatorEmail">{{ activePayload.meta.creatorEmail }}</a>
                </div>
                <div v-if="activePayload.meta.creatorPhone">
                  <strong>WhatsApp:</strong> {{ activePayload.meta.creatorPhone }}
                </div>
              </div>

              <button
                v-if="activePayload.meta.enableFeedbackForm"
                type="button"
                class="lgv-btn-primary"
                @click="openFeedbackModal()"
              >
                ✏️ {{ t('feedbackOpenBtn') }}
              </button>

              <div v-if="!isEmbeddedPreview" class="lgv-device-section">
                <div class="lgv-sec-title">📲 {{ t('installSectionTitle') }}</div>
                <div v-if="isPwaInstalled" class="lgv-install-done">{{ t('installInstalledMsg') }}</div>
                <template v-else>
                  <button
                    v-if="deferredInstallPrompt"
                    type="button"
                    class="lgv-btn-install"
                    @click="triggerPwaInstall"
                  >
                    📲 {{ t('installNowBtn') }}
                  </button>
                  <p class="lgv-legend-note">• {{ t('installIos') }}</p>
                  <p class="lgv-legend-note">• {{ t('installAndroid') }}</p>
                </template>
              </div>

              <div v-if="!isEmbeddedPreview" class="lgv-device-section">
                <div class="lgv-sec-title">{{ t('deviceSectionTitle') }}</div>
                <p class="lgv-legend-note">{{ t('deviceLockDesc') }}</p>
                <div class="lgv-btn-row">
                  <button
                    type="button"
                    class="lgv-btn-primary"
                    @click="showInfoModal = false; switchTreeView()"
                  >
                    🌳 {{ t('switchTree') }}
                  </button>
                  <button
                    type="button"
                    class="lgv-btn-secondary"
                    @click="showInfoModal = false; lockViewer()"
                  >
                    🔒 {{ t('lockForgetKeyBtn') }}
                  </button>
                </div>
              </div>
            </template>
          </div>
        </div>
      </div>

      <!-- Modal: Hybrid Feedback Form -->
      <div v-if="showFeedbackModal" class="lgv-modal-backdrop" @click.self="showFeedbackModal = false">
        <div class="lgv-modal">
          <div class="lgv-modal-head">
            <h3>✏️ {{ t('feedbackTitle') }}</h3>
            <button type="button" @click="showFeedbackModal = false">✕</button>
          </div>
          <div class="lgv-modal-body">
            <div class="lgv-fb-ctx">
              <strong>{{ t('feedbackRef') }}:</strong>
              {{ selectedNodeData ? `[${selectedNodeData.henry_code}] ${selectedNodeData.name}` : t('feedbackGeneral') }}
            </div>

            <div class="lgv-fb-tabs">
              <button v-if="selectedNodeData" type="button" :class="{ active: fbTab === 'person' }" @click="fbTab = 'person'">{{ t('feedbackTabPerson') }}</button>
              <button v-if="selectedNodeData" type="button" :class="{ active: fbTab === 'spouse' }" @click="fbTab = 'spouse'">{{ t('feedbackTabSpouse') }}</button>
              <button v-if="selectedNodeData" type="button" :class="{ active: fbTab === 'child' }" @click="fbTab = 'child'">{{ t('feedbackTabChild') }}</button>
              <button v-if="selectedNodeData" type="button" :class="{ active: fbTab === 'parents_gap' }" @click="fbTab = 'parents_gap'">{{ t('feedbackTabParentsGap') }}</button>
              <button type="button" :class="{ active: fbTab === 'note' }" @click="fbTab = 'note'">{{ t('feedbackTabNote') }}</button>
            </div>

            <div v-if="fbTab === 'person' && selectedNodeData" class="lgv-fb-grid">
              <div><label>{{ t('firstName') }}</label><input v-model="fbPerson.first_name" class="lgv-input" /></div>
              <div><label>{{ t('lastName') }}</label><input v-model="fbPerson.last_name" class="lgv-input" /></div>
              <div><label>{{ t('birth') }} ({{ t('dateLabel') }})</label><input v-model="fbPerson.birth_date" class="lgv-input" /></div>
              <div><label>{{ t('birth') }} ({{ t('placeLabel') }})</label><input v-model="fbPerson.birth_place" class="lgv-input" /></div>
              <div><label>{{ t('baptism') }} ({{ t('dateLabel') }})</label><input v-model="fbPerson.baptism_date" class="lgv-input" /></div>
              <div><label>{{ t('baptism') }} ({{ t('placeLabel') }})</label><input v-model="fbPerson.baptism_place" class="lgv-input" /></div>
              <div><label>{{ t('death') }} ({{ t('dateLabel') }})</label><input v-model="fbPerson.death_date" class="lgv-input" /></div>
              <div><label>{{ t('death') }} ({{ t('placeLabel') }})</label><input v-model="fbPerson.death_place" class="lgv-input" /></div>
              <div><label>{{ t('occupation') }}</label><input v-model="fbPerson.occupation" class="lgv-input" /></div>
              <div><label>{{ t('residence') }}</label><input v-model="fbPerson.residence" class="lgv-input" /></div>
              <div class="full"><label>{{ t('noteLabel') }}</label><textarea v-model="fbPerson.notes" rows="2" class="lgv-input" :placeholder="t('notePlaceholder')" /></div>
            </div>

            <div v-else-if="fbTab === 'spouse' && selectedNodeData" class="lgv-fb-grid">
              <div class="full">
                <label>{{ t('partner') }}</label>
                <select :value="fbSpouseIdx" class="lgv-input" @change="loadSpouseIntoForm(Number(($event.target as HTMLSelectElement).value))">
                  <option :value="-1">+ {{ t('partner') }}</option>
                  <option v-for="(sp, idx) in selectedNodeData.spouses" :key="idx" :value="idx">
                    ({{ sp.order }}) {{ sp.name }}
                  </option>
                </select>
              </div>
              <div class="full"><label>{{ t('partner') }}</label><input v-model="fbSpouse.name" class="lgv-input" /></div>
              <div><label>{{ t('marriage') }} ({{ t('dateLabel') }})</label><input v-model="fbSpouse.marriage_date" class="lgv-input" /></div>
              <div><label>{{ t('marriage') }} ({{ t('placeLabel') }})</label><input v-model="fbSpouse.marriage_place" class="lgv-input" /></div>
              <div><label>{{ t('birth') }} ({{ t('dateLabel') }})</label><input v-model="fbSpouse.birth_date" class="lgv-input" /></div>
              <div><label>{{ t('birth') }} ({{ t('placeLabel') }})</label><input v-model="fbSpouse.birth_place" class="lgv-input" /></div>
              <div class="full"><label>{{ t('noteLabel') }}</label><textarea v-model="fbSpouse.note" rows="2" class="lgv-input" :placeholder="t('notePlaceholder')" /></div>
            </div>

            <div v-else-if="fbTab === 'child' && selectedNodeData" class="lgv-fb-grid">
              <div><label>{{ t('firstName') }}</label><input v-model="fbChild.first_name" class="lgv-input" /></div>
              <div><label>{{ t('lastName') }}</label><input v-model="fbChild.last_name" class="lgv-input" /></div>
              <div><label>{{ t('birth') }} ({{ t('dateLabel') }})</label><input v-model="fbChild.birth_date" class="lgv-input" /></div>
              <div><label>{{ t('birth') }} ({{ t('placeLabel') }})</label><input v-model="fbChild.birth_place" class="lgv-input" /></div>
              <div class="full"><label>{{ t('noteLabel') }}</label><textarea v-model="fbChild.note" rows="2" class="lgv-input" :placeholder="t('notePlaceholder')" /></div>
            </div>

            <div v-else-if="fbTab === 'parents_gap' && selectedNodeData" class="lgv-fb-grid">
              <div class="full lgv-fb-subhead">{{ t('feedbackFatherSection') }}</div>
              <div><label>{{ t('firstName') }}</label><input v-model="fbParents.father_first_name" class="lgv-input" /></div>
              <div><label>{{ t('lastName') }}</label><input v-model="fbParents.father_last_name" class="lgv-input" /></div>
              <div><label>{{ t('birth') }} ({{ t('dateLabel') }})</label><input v-model="fbParents.father_birth_date" class="lgv-input" /></div>
              <div><label>{{ t('birth') }} ({{ t('placeLabel') }})</label><input v-model="fbParents.father_birth_place" class="lgv-input" /></div>
              <div><label>{{ t('death') }} ({{ t('dateLabel') }})</label><input v-model="fbParents.father_death_date" class="lgv-input" /></div>
              <div><label>{{ t('death') }} ({{ t('placeLabel') }})</label><input v-model="fbParents.father_death_place" class="lgv-input" /></div>
              <div class="full lgv-fb-subhead">{{ t('feedbackMotherSection') }}</div>
              <div><label>{{ t('firstName') }}</label><input v-model="fbParents.mother_first_name" class="lgv-input" /></div>
              <div><label>{{ t('lastName') }}</label><input v-model="fbParents.mother_last_name" class="lgv-input" /></div>
              <div><label>{{ t('birth') }} ({{ t('dateLabel') }})</label><input v-model="fbParents.mother_birth_date" class="lgv-input" /></div>
              <div><label>{{ t('birth') }} ({{ t('placeLabel') }})</label><input v-model="fbParents.mother_birth_place" class="lgv-input" /></div>
              <div><label>{{ t('death') }} ({{ t('dateLabel') }})</label><input v-model="fbParents.mother_death_date" class="lgv-input" /></div>
              <div><label>{{ t('death') }} ({{ t('placeLabel') }})</label><input v-model="fbParents.mother_death_place" class="lgv-input" /></div>
              <div class="full lgv-fb-subhead">{{ t('feedbackParentsMarriage') }}</div>
              <div><label>{{ t('marriage') }} ({{ t('dateLabel') }})</label><input v-model="fbParents.marriage_date" class="lgv-input" /></div>
              <div><label>{{ t('marriage') }} ({{ t('placeLabel') }})</label><input v-model="fbParents.marriage_place" class="lgv-input" /></div>
              <div class="full"><label>{{ t('noteLabel') }}</label><textarea v-model="fbParents.note" rows="2" class="lgv-input" :placeholder="t('notePlaceholder')" /></div>
            </div>

            <div v-else class="lgv-fb-grid">
              <div class="full"><label>{{ t('noteLabel') }}</label><textarea v-model="fbGeneralNote" rows="4" class="lgv-input" :placeholder="t('notePlaceholder')" /></div>
            </div>

            <div class="lgv-fb-grid lgv-fb-sender">
              <div><label>{{ t('senderName') }}</label><input v-model="fbSenderName" class="lgv-input" /></div>
              <div><label>{{ t('senderContact') }}</label><input v-model="fbSenderContact" class="lgv-input" /></div>
            </div>

            <div v-if="fbStatusMsg" :class="fbStatusType === 'error' ? 'lgv-error' : 'lgv-success'">
              {{ fbStatusMsg }}
            </div>

            <div v-if="isKioskMode" class="lgv-fb-actions">
              <button type="button" class="lgv-btn-primary" @click="saveTicketInKiosk">
                💾 {{ t('kioskTicketSaveBtn') }}
              </button>
              <button type="button" class="lgv-btn-secondary" @click="showFeedbackModal = false">
                {{ t('qrCancel') }}
              </button>
            </div>
            <div v-else class="lgv-fb-actions">
              <button type="button" class="lgv-btn-whatsapp" @click="sendFeedbackWhatsApp">
                💬 {{ t('sendWhatsApp') }}
              </button>
              <button v-if="isCreatorEmailValid" type="button" class="lgv-btn-primary" @click="sendFeedbackEmail">
                ✉️ {{ t('sendEmail') }}
              </button>
              <button type="button" class="lgv-btn-secondary" @click="copyFeedbackText">
                📋 {{ t('copyText') }}
              </button>
              <button type="button" class="lgv-btn-secondary" @click="downloadSinglePatchFile">
                💾 {{ t('feedbackDownloadPatchBtn') }}
              </button>
            </div>
          </div>
        </div>
      </div>

      <!-- Modal: Kiosk Admin Ticket Export -->
      <div v-if="showKioskAdminModal" class="lgv-modal-backdrop" @click.self="showKioskAdminModal = false">
        <div class="lgv-modal">
          <div class="lgv-modal-head">
            <h3>🎫 {{ t('kioskAdminTitle') }}</h3>
            <button type="button" @click="showKioskAdminModal = false">✕</button>
          </div>
          <div class="lgv-modal-body">
            <form v-if="!isKioskAdminUnlocked" class="lgv-pwd-box" @submit.prevent="verifyKioskAdminPin">
              <label class="lgv-field-label">{{ t('kioskPinLabel') }}</label>
              <input
                v-model="kioskPinInput"
                type="password"
                class="lgv-input"
                :placeholder="t('kioskPinPlaceholder')"
                autocomplete="off"
                required
              />
              <div v-if="kioskPinError" class="lgv-error">{{ kioskPinError }}</div>
              <button type="submit" class="lgv-btn-primary">
                🔓 {{ t('kioskUnlockAdminBtn') }}
              </button>
            </form>
            <template v-else>
              <p v-if="kioskTickets.length === 0" class="lgv-muted">{{ t('kioskNoTickets') }}</p>
              <div v-else class="lgv-kiosk-ticket-list">
                <div v-for="tk in kioskTickets" :key="tk.ticketId" class="lgv-kiosk-ticket-row">
                  <div>
                    <strong>[{{ tk.targetHenryCode }}] {{ tk.targetDisplayName }}</strong>
                    <div class="lgv-kiosk-ticket-meta">
                      {{ tk.kind }} · {{ tk.createdAt.slice(0, 16).replace('T', ' ') }}
                      <span v-if="tk.senderName"> · {{ tk.senderName }}</span>
                    </div>
                  </div>
                  <button type="button" class="lgv-qr-close" @click="removeSingleKioskTicket(tk.ticketId)">✕</button>
                </div>
              </div>
              <div class="lgv-fb-actions">
                <button
                  type="button"
                  class="lgv-btn-primary"
                  :disabled="kioskTickets.length === 0"
                  @click="exportAllKioskTickets"
                >
                  📥 {{ t('kioskExportTicketsBtn') }} ({{ kioskTickets.length }})
                </button>
                <button
                  v-if="kioskTickets.length > 0"
                  type="button"
                  class="lgv-btn-secondary"
                  @click="clearAllKioskTickets"
                >
                  🗑️ {{ confirmClearKiosk ? t('kioskClearConfirm') : t('kioskClearTicketsBtn') }}
                </button>
              </div>
            </template>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.lgv-root {
  width: 100%;
  height: 100%;
  min-height: 100%;
  position: relative;
  overflow: hidden;
  background: #f8fafc;
  color: #1e293b;
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif;
}

.lgv-root.is-standalone {
  width: 100vw;
  height: 100vh;
  height: 100dvh;
}

.lgv-unlock-screen {
  width: 100%;
  height: 100%;
  overflow-y: auto;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 16px;
  box-sizing: border-box;
}

.lgv-unlock-screen.drag-over {
  background: #eff6ff;
}

.lgv-unlock-card {
  width: 100%;
  max-width: 480px;
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 14px;
  padding: 22px;
  box-shadow: 0 12px 32px rgba(15, 23, 42, 0.08);
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.lgv-unlock-header {
  display: flex;
  align-items: center;
  gap: 12px;
}

.lgv-logo {
  width: 42px;
  height: 42px;
  border-radius: 8px;
  border: 1px solid #e2e8f0;
  flex-shrink: 0;
}

.lgv-unlock-header h1 {
  margin: 0;
  font-size: 1.05rem;
  color: #0f172a;
}

.lgv-subtitle {
  margin: 2px 0 0;
  font-size: 0.82rem;
  color: #64748b;
}

.lgv-lang-select {
  margin-left: auto;
  padding: 5px 8px;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  background: #f8fafc;
  font-size: 12px;
  font-weight: 600;
  color: #0f172a;
}

.lgv-privacy-note {
  margin: 0;
  padding: 8px 10px;
  border-radius: 8px;
  background: #f0fdf4;
  border: 1px solid #bbf7d0;
  color: #166534;
  font-size: 12px;
  line-height: 1.4;
}

.lgv-hidden-file {
  display: none;
}

.lgv-open-file-btn {
  width: 100%;
  padding: 12px 16px;
  background: #2563eb;
  color: #ffffff;
  border: none;
  border-radius: 8px;
  font-size: 14px;
  font-weight: 600;
  cursor: pointer;
}

.lgv-open-file-btn:hover {
  background: #1d4ed8;
}

.lgv-drop-hint {
  text-align: center;
  font-size: 12px;
  color: #64748b;
  margin: 6px 0 0;
}

.lgv-pending-banner {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 10px 12px;
  background: #eff6ff;
  border: 1px solid #bfdbfe;
  border-radius: 8px;
  font-size: 13px;
  margin-bottom: 10px;
}

.lgv-field-label {
  display: block;
  font-size: 12px;
  font-weight: 600;
  color: #475569;
  margin-bottom: 4px;
}

.lgv-input {
  width: 100%;
  padding: 8px 10px;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  font-size: 14px;
  color: #0f172a;
  background: #ffffff;
  box-sizing: border-box;
  font-family: inherit;
}

.lgv-check-row {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 12.5px;
  color: #334155;
  margin: 10px 0;
  cursor: pointer;
}

.lgv-btn-row {
  display: flex;
  gap: 8px;
}

.lgv-btn-primary {
  flex: 1;
  padding: 9px 14px;
  background: #2563eb;
  color: #ffffff;
  border: none;
  border-radius: 6px;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
}

.lgv-btn-whatsapp {
  flex: 1;
  padding: 9px 14px;
  background: #16a34a;
  color: #ffffff;
  border: none;
  border-radius: 6px;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
}

.lgv-btn-secondary {
  padding: 9px 14px;
  background: #f1f5f9;
  color: #1e293b;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
}

.lgv-error {
  padding: 8px 10px;
  border-radius: 6px;
  background: #fef2f2;
  border: 1px solid #fecaca;
  color: #b91c1c;
  font-size: 12px;
  margin-top: 8px;
}

.lgv-success {
  padding: 8px 10px;
  border-radius: 6px;
  background: #ecfdf5;
  border: 1px solid #a7f3d0;
  color: #047857;
  font-size: 12px;
}

.lgv-saved-section h3 {
  font-size: 12px;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: #64748b;
  margin: 12px 0 6px;
}

.lgv-saved-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.lgv-saved-item {
  display: flex;
  gap: 6px;
}

.lgv-saved-open {
  flex: 1;
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 9px 12px;
  background: #f8fafc;
  border: 1px solid #cbd5e1;
  border-radius: 8px;
  cursor: pointer;
  font-size: 13px;
}

.lgv-saved-del {
  padding: 0 10px;
  background: #fef2f2;
  border: 1px solid #fecaca;
  border-radius: 8px;
  color: #dc2626;
  cursor: pointer;
}

.lgv-howto-box {
  margin-top: 12px;
  padding: 10px 12px;
  border-radius: 8px;
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  font-size: 12px;
  color: #475569;
  line-height: 1.45;
}

.lgv-howto-box p {
  margin: 4px 0 0;
}

.lgv-install-subbox {
  margin-top: 10px;
  padding-top: 8px;
  border-top: 1px solid #e2e8f0;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.lgv-btn-install {
  margin-top: 4px;
  padding: 8px 12px;
  background: #0f766e;
  color: #ffffff;
  border: none;
  border-radius: 6px;
  font-size: 12.5px;
  font-weight: 600;
  cursor: pointer;
}

.lgv-btn-install:hover {
  background: #115e59;
}

.lgv-install-done {
  font-size: 12px;
  font-weight: 600;
  color: #047857;
}

/* Workspace */
.lgv-workspace {
  position: relative;
  width: 100%;
  height: 100%;
  overflow: hidden;
}

.lgv-bg-layer {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  pointer-events: none;
  z-index: 0;
}

.lgv-bg-layer img {
  display: block;
  max-width: 100%;
  max-height: 100%;
  object-fit: contain;
}

.lgv-toolbar {
  position: absolute;
  top: 10px;
  left: 10px;
  width: fit-content;
  max-width: calc(100% - 390px);
  z-index: 100;
  background: rgba(255, 255, 255, 0.96);
  border: 1px solid #e2e8f0;
  border-radius: 10px;
  box-shadow: 0 4px 16px rgba(15, 23, 42, 0.08);
  padding: 6px 10px;
  display: flex;
  align-items: center;
  justify-content: flex-start;
  flex-wrap: wrap;
  gap: 6px;
}

.lgv-toolbar .lgv-lang-select {
  margin-left: 0;
}

.lgv-tree-title {
  margin: 0;
  font-size: 14px;
  font-weight: 700;
  color: #0f172a;
  white-space: nowrap;
  max-width: 200px;
  overflow: hidden;
  text-overflow: ellipsis;
}

.lgv-tree-select {
  height: 32px;
  max-width: 220px;
  padding: 0 24px 0 9px;
  border: 1px solid #cbd5e1;
  border-radius: 7px;
  background: #f8fafc;
  font-size: 13.5px;
  font-weight: 700;
  color: #0f172a;
  cursor: pointer;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.lgv-tree-select:hover {
  border-color: #94a3b8;
  background: #f1f5f9;
}

.lgv-tree-select-mobile {
  flex: 1 1 auto;
  min-width: 0;
  max-width: none;
  height: 36px;
}

.lgv-search-wrap {
  position: relative;
  flex: 0 1 220px;
  width: 220px;
  min-width: 150px;
  max-width: 260px;
}

.lgv-search-input {
  width: 100%;
  padding: 6px 10px;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  font-size: 13px;
  box-sizing: border-box;
}

.lgv-search-dropdown {
  position: absolute;
  top: calc(100% + 4px);
  left: 0;
  width: 290px;
  max-height: 260px;
  overflow-y: auto;
  background: #ffffff;
  border: 1px solid #cbd5e1;
  border-radius: 8px;
  box-shadow: 0 8px 24px rgba(15, 23, 42, 0.14);
  z-index: 200;
}

.lgv-search-empty {
  padding: 10px;
  font-size: 12.5px;
  color: #64748b;
}

.lgv-search-item {
  width: 100%;
  text-align: left;
  background: none;
  border: none;
  border-bottom: 1px solid #f1f5f9;
  padding: 8px 10px;
  cursor: pointer;
  display: flex;
  flex-direction: column;
  gap: 2px;
  font-size: 12.5px;
}

.lgv-search-item:hover {
  background: #eff6ff;
}

.lgv-search-row {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
}

.lgv-code-pill {
  color: #2563eb;
  font-weight: 700;
}

.lgv-spouse-pill {
  padding: 1px 6px;
  border-radius: 999px;
  font-size: 10.5px;
  font-weight: 700;
  background: #fef3c7;
  color: #92400e;
}

.lgv-search-sub {
  font-size: 11px;
  color: #64748b;
}

.lgv-desktop-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
  align-items: center;
}

.lgv-view-menu-wrap {
  position: relative;
}

.lgv-view-dropdown {
  position: absolute;
  top: calc(100% + 6px);
  left: 0;
  min-width: 210px;
  background: #ffffff;
  border: 1px solid #cbd5e1;
  border-radius: 8px;
  box-shadow: 0 12px 28px rgba(15, 23, 42, 0.16);
  display: flex;
  flex-direction: column;
  overflow: hidden;
  z-index: 260;
}

.lgv-view-dropdown button {
  padding: 9px 12px;
  background: #ffffff;
  border: none;
  border-bottom: 1px solid #f1f5f9;
  font-size: 12.5px;
  font-weight: 600;
  color: #1e293b;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  text-align: left;
  cursor: pointer;
}

.lgv-view-dropdown button:last-child {
  border-bottom: none;
}

.lgv-view-dropdown button:hover {
  background: #f8fafc;
}

.lgv-view-dropdown button.active {
  background: #eff6ff;
  color: #1d4ed8;
}

.lgv-menu-check {
  font-weight: 700;
  color: #2563eb;
}

.lgv-tb-btn {
  padding: 6px 9px;
  min-height: 32px;
  background: #f8fafc;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  font-size: 12px;
  font-weight: 600;
  color: #334155;
  cursor: pointer;
  white-space: nowrap;
}

.lgv-tb-btn.active {
  background: #eff6ff;
  border-color: #2563eb;
  color: #1d4ed8;
}

.lgv-mobile-topbar {
  position: absolute;
  top: 10px;
  left: 10px;
  right: 10px;
  z-index: 105;
  display: flex;
  align-items: center;
  justify-content: space-between;
  pointer-events: none;
}

.lgv-mobile-pill-btn {
  pointer-events: auto;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-height: 40px;
  padding: 0 14px;
  background: rgba(255, 255, 255, 0.96);
  color: #0f172a;
  border: 1px solid #cbd5e1;
  border-radius: 999px;
  font-size: 13px;
  font-weight: 700;
  box-shadow: 0 4px 14px rgba(15, 23, 42, 0.14);
  cursor: pointer;
}

.lgv-mobile-pill-btn.active {
  background: #0f172a;
  color: #ffffff;
  border-color: #0f172a;
}

.lgv-mobile-qr-fab {
  pointer-events: auto;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-height: 40px;
  padding: 0 15px;
  background: #2563eb;
  color: #ffffff;
  border: none;
  border-radius: 999px;
  font-size: 13px;
  font-weight: 700;
  box-shadow: 0 6px 16px rgba(37, 99, 235, 0.38);
  cursor: pointer;
}

.lgv-mobile-qr-fab:hover {
  background: #1d4ed8;
}

.lgv-mobile-sheet {
  position: absolute;
  top: 58px;
  left: 10px;
  right: 10px;
  max-height: calc(100% - 76px);
  overflow-y: auto;
  z-index: 110;
  background: rgba(255, 255, 255, 0.98);
  border: 1px solid #cbd5e1;
  border-radius: 12px;
  box-shadow: 0 14px 32px rgba(15, 23, 42, 0.2);
  padding: 12px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.lgv-mobile-sheet-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.lgv-mobile-sheet-title {
  font-size: 13.5px;
  color: #0f172a;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.lgv-mobile-search-wrap {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.lgv-mobile-search-results {
  max-height: 180px;
  overflow-y: auto;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  background: #ffffff;
}

.lgv-mobile-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 6px;
}

.lgv-mobile-grid button {
  padding: 9px 10px;
  min-height: 38px;
  background: #f8fafc;
  border: 1px solid #cbd5e1;
  border-radius: 8px;
  font-size: 12.5px;
  font-weight: 600;
  color: #1e293b;
  text-align: left;
  cursor: pointer;
}

.lgv-mobile-grid button.active {
  background: #eff6ff;
  border-color: #2563eb;
  color: #1d4ed8;
}

.lgv-mobile-help-btn {
  width: 100%;
  padding: 9px 12px;
  min-height: 38px;
  background: #eff6ff;
  border: 1px solid #bfdbfe;
  border-radius: 8px;
  font-size: 12.5px;
  font-weight: 700;
  color: #1d4ed8;
  text-align: center;
  cursor: pointer;
}

.lgv-device-section {
  border-top: 1px solid #e2e8f0;
  padding-top: 10px;
  margin-top: 2px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.lgv-path-banner {
  position: absolute;
  bottom: 14px;
  left: 64px;
  max-width: calc(100% - 440px);
  z-index: 90;
  background: #fffbeb;
  border: 1px solid #f59e0b;
  color: #92400e;
  border-radius: 8px;
  padding: 6px 12px;
  font-size: 12px;
  font-weight: 600;
  display: flex;
  align-items: center;
  gap: 10px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.08);
}

.lgv-path-banner button {
  background: #ffffff;
  border: 1px solid #fcd34d;
  border-radius: 4px;
  padding: 2px 6px;
  cursor: pointer;
  font-size: 11px;
  flex-shrink: 0;
}

.lgv-tree-canvas {
  position: absolute;
  inset: 0;
  z-index: 1;
  cursor: grab;
  touch-action: none;
}

.lgv-tree-canvas :deep(.viewer-link) {
  fill: none;
}

.lgv-tree-canvas :deep(.viewer-node) {
  cursor: pointer;
}

.lgv-tree-canvas :deep(.viewer-node-name) {
  font-size: 12.5px;
}

.lgv-tree-canvas :deep(.viewer-branch-pill-text) {
  font-size: 10px;
  font-weight: 700;
  dominant-baseline: alphabetic;
}

.lgv-tree-canvas :deep(.viewer-node-dates) {
  font-size: 10.5px;
  fill: #64748b;
}

.lgv-tree-canvas :deep(.viewer-node-spouse) {
  font-size: 10.5px;
  fill: #475569;
  font-style: italic;
  cursor: pointer;
}

.lgv-tree-canvas :deep(.viewer-node-spouse:hover) {
  text-decoration: underline;
  fill: #2563eb;
}

.lgv-zoom-controls {
  position: absolute;
  bottom: 16px;
  left: 14px;
  z-index: 85;
  display: flex;
  flex-direction: column;
  background: rgba(255, 255, 255, 0.95);
  border: 1px solid #cbd5e1;
  border-radius: 8px;
  overflow: hidden;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.08);
}

.lgv-zoom-controls button {
  width: 36px;
  height: 36px;
  border: none;
  background: transparent;
  font-size: 17px;
  font-weight: 600;
  color: #334155;
  cursor: pointer;
}

.lgv-zoom-controls button + button {
  border-top: 1px solid #e2e8f0;
}

.lgv-mobile-details-fab {
  position: absolute;
  bottom: 14px;
  right: 14px;
  z-index: 95;
  padding: 9px 15px;
  background: rgba(15, 23, 42, 0.9);
  color: #ffffff;
  border: none;
  border-radius: 999px;
  font-size: 12.5px;
  font-weight: 600;
  box-shadow: 0 6px 16px rgba(15, 23, 42, 0.25);
  cursor: pointer;
}

.lgv-reopen-sidebar-btn {
  position: absolute;
  top: 12px;
  right: 12px;
  z-index: 95;
  padding: 8px 12px;
  background: #ffffff;
  border: 1px solid #cbd5e1;
  border-radius: 8px;
  font-size: 12.5px;
  font-weight: 600;
  cursor: pointer;
}

.lgv-sidebar {
  position: absolute;
  top: 0;
  right: 0;
  width: 360px;
  height: 100%;
  background: #ffffff;
  border-left: 1px solid #e2e8f0;
  box-shadow: -4px 0 18px rgba(15, 23, 42, 0.06);
  z-index: 120;
  padding: 18px;
  box-sizing: border-box;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 12px;
  transition: transform 0.25s ease;
}

.lgv-sidebar.collapsed {
  transform: translateX(100%);
}

.lgv-sidebar-close {
  position: absolute;
  top: 10px;
  right: 10px;
  width: 30px;
  height: 30px;
  border-radius: 6px;
  border: 1px solid #cbd5e1;
  background: #f8fafc;
  cursor: pointer;
}

.lgv-mystart-pill {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 6px 10px;
  margin-right: 34px;
  background: #ecfdf5;
  border: 1px solid #a7f3d0;
  border-radius: 6px;
  font-size: 11.5px;
  color: #065f46;
}

.lgv-mystart-pill button {
  background: #ffffff;
  border: 1px solid #6ee7b7;
  border-radius: 4px;
  padding: 2px 6px;
  font-size: 11px;
  cursor: pointer;
}

.lgv-details-body h2 {
  margin: 0 32px 6px 0;
  font-size: 16px;
  color: #0f172a;
}

.lgv-badges {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
  margin-bottom: 10px;
}

.lgv-badge {
  font-size: 11px;
  padding: 2px 7px;
  border-radius: 999px;
  background: #f1f5f9;
  border: 1px solid #cbd5e1;
  color: #334155;
  font-weight: 600;
}

.lgv-branch-badge {
  display: inline-flex;
  align-items: center;
  gap: 5px;
}

.lgv-branch-dot {
  width: 7px;
  height: 7px;
  border-radius: 999px;
  flex-shrink: 0;
}

.lgv-quick-rel {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 10px;
  background: #fffbeb;
  border: 1px solid #fde68a;
  border-radius: 8px;
  margin-bottom: 10px;
  font-size: 12.5px;
  color: #92400e;
}

.lgv-quick-rel-sub {
  font-size: 11px;
  color: #b45309;
}

.lgv-quick-rel button {
  background: #ffffff;
  border: 1px solid #fcd34d;
  border-radius: 6px;
  padding: 4px 8px;
  cursor: pointer;
}

.lgv-sec-title {
  font-size: 11px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: #64748b;
  margin: 10px 0 6px;
}

.lgv-info-grid {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 4px 10px;
  font-size: 12.5px;
}

.lgv-k {
  color: #64748b;
  font-weight: 600;
}

.lgv-parent-link {
  display: inline;
  background: none;
  border: none;
  padding: 0;
  color: #2563eb;
  font: inherit;
  font-weight: 600;
  text-align: left;
  cursor: pointer;
}

.lgv-parent-link:hover {
  text-decoration: underline;
  color: #1d4ed8;
}

.lgv-notes-box p {
  margin: 0;
  font-size: 12.5px;
  white-space: pre-wrap;
  background: #f8fafc;
  padding: 8px;
  border-radius: 6px;
  border: 1px solid #e2e8f0;
}

.lgv-spouse-card {
  padding: 8px 10px;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  background: #f8fafc;
  margin-bottom: 6px;
  font-size: 12px;
}

.lgv-spouse-card.clickable {
  cursor: pointer;
  transition: background-color 0.15s ease, border-color 0.15s ease;
}

.lgv-spouse-card.clickable:hover {
  background: #eff6ff;
  border-color: #93c5fd;
}

.lgv-spouse-card.highlight {
  background: #fffbeb;
  border-color: #f59e0b;
}

.lgv-sp-title {
  font-weight: 700;
  color: #0f172a;
}

.lgv-sp-code {
  font-size: 11px;
  font-weight: 600;
  color: #2563eb;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  margin-right: 3px;
}

.lgv-partner-code-badge {
  background: #fff7ed;
  border-color: #fed7aa;
  color: #9a3412;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
}

.lgv-picker-sub {
  font-size: 11px;
  color: #64748b;
}

.lgv-sp-meta {
  color: #475569;
  margin-top: 2px;
}

.lgv-sp-divider {
  height: 1px;
  background: #e2e8f0;
  margin: 5px 0 4px;
}

.lgv-link-btn {
  margin-top: 4px;
  background: none;
  border: none;
  padding: 0;
  color: #2563eb;
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
}

.lgv-children-list {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.lgv-child-btn {
  display: flex;
  flex-direction: column;
  align-items: stretch;
  gap: 2px;
  padding: 6px 8px;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  background: #f8fafc;
  cursor: pointer;
  font-size: 12px;
  text-align: left;
}

.lgv-child-btn.linked {
  background: #fffbeb;
  border-color: #fde68a;
}

.lgv-child-name {
  font-weight: 600;
  color: #0f172a;
  line-height: 1.3;
}

.lgv-child-dates {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 2px 6px;
  font-size: 11px;
  color: #64748b;
}

.lgv-date-token {
  white-space: nowrap;
}

.lgv-date-sep {
  color: #94a3b8;
}

.lgv-child-ref {
  font-size: 11px;
  color: #92400e;
}

.lgv-feedback-cta {
  width: 100%;
  margin-top: 12px;
  padding: 9px 12px;
  background: #eff6ff;
  border: 1px solid #bfdbfe;
  border-radius: 6px;
  color: #1d4ed8;
  font-size: 12.5px;
  font-weight: 600;
  cursor: pointer;
}

.lgv-sidebar-meta {
  margin-top: auto;
  padding: 8px 10px;
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  font-size: 11.5px;
  color: #475569;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.lgv-priv-tag {
  color: #166534;
  font-weight: 600;
}

.lgv-sidebar-credit {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  padding-top: 8px;
  border-top: 1px solid #e2e8f0;
  font-size: 11px;
  color: #64748b;
}

.lgv-sidebar-credit img {
  width: 22px;
  height: 22px;
  border-radius: 4px;
  border: 1px solid #e2e8f0;
}

/* Modals */
.lgv-modal-backdrop {
  position: absolute;
  inset: 0;
  background: rgba(15, 23, 42, 0.5);
  z-index: 300;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 14px;
}

.lgv-modal {
  width: 100%;
  max-width: 540px;
  max-height: 88%;
  background: #ffffff;
  border-radius: 12px;
  box-shadow: 0 20px 44px rgba(15, 23, 42, 0.25);
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.lgv-modal.compact {
  max-width: 400px;
}

.lgv-modal-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 16px;
  background: #f8fafc;
  border-bottom: 1px solid #e2e8f0;
}

.lgv-modal-head h3 {
  margin: 0;
  font-size: 15px;
}

.lgv-modal-head button {
  width: 30px;
  height: 30px;
  border-radius: 6px;
  border: 1px solid #cbd5e1;
  background: #ffffff;
  cursor: pointer;
}

.lgv-modal-body {
  padding: 14px 16px;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.lgv-modal-desc {
  margin: 0;
  font-size: 12.5px;
  color: #475569;
}

.lgv-picker-list {
  max-height: 220px;
  overflow-y: auto;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
}

.lgv-picker-row {
  width: 100%;
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 8px 10px;
  background: #ffffff;
  border: none;
  border-bottom: 1px solid #f1f5f9;
  font-size: 12.5px;
  cursor: pointer;
  text-align: left;
}

.lgv-picker-row.selected {
  background: #ecfdf5;
}

.lgv-rel-pickers-stack {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.lgv-combobox-field {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.lgv-combobox-wrap {
  position: relative;
}

.lgv-combobox-wrap.flex1 {
  flex: 1;
}

.lgv-combobox-input {
  padding-right: 30px;
}

.lgv-combobox-clear {
  position: absolute;
  top: 50%;
  right: 6px;
  transform: translateY(-50%);
  width: 22px;
  height: 22px;
  border: none;
  border-radius: 999px;
  background: #e2e8f0;
  color: #475569;
  font-size: 11px;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.lgv-combobox-clear:hover {
  background: #cbd5e1;
  color: #0f172a;
}

.lgv-combobox-dropdown {
  position: static;
  margin-top: 4px;
  max-height: 190px;
  overflow-y: auto;
  background: #ffffff;
  border: 1px solid #94a3b8;
  border-radius: 8px;
  box-shadow: 0 6px 18px rgba(15, 23, 42, 0.12);
}

.lgv-combobox-item {
  width: 100%;
  padding: 8px 10px;
  background: #ffffff;
  border: none;
  border-bottom: 1px solid #f1f5f9;
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 8px;
  text-align: left;
  font-size: 12.5px;
  cursor: pointer;
}

.lgv-combobox-item:hover,
.lgv-combobox-item.active {
  background: #eff6ff;
}

.lgv-combobox-item.selected {
  background: #ecfdf5;
}

.lgv-combobox-main {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  min-width: 0;
}

.lgv-combobox-sub {
  font-size: 11px;
  color: #64748b;
  white-space: nowrap;
}

.lgv-rel-swap-row {
  display: flex;
  justify-content: center;
  margin: -2px 0;
}

.lgv-swap-btn {
  width: 30px;
  height: 26px;
  border: 1px solid #cbd5e1;
  border-radius: 999px;
  background: #f8fafc;
  color: #475569;
  font-size: 13px;
  cursor: pointer;
}

.lgv-swap-btn:hover {
  background: #eff6ff;
  border-color: #2563eb;
  color: #1d4ed8;
}

.lgv-rel-to-row {
  display: flex;
  gap: 6px;
  align-items: stretch;
}

/* Legend Modal */
.lgv-legend-section {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.lgv-legend-item {
  display: flex;
  align-items: center;
  gap: 9px;
  font-size: 12.5px;
  color: #334155;
}

.lgv-legend-dot {
  width: 13px;
  height: 13px;
  border-radius: 999px;
  flex-shrink: 0;
  border: 2.2px solid #2563eb;
  box-sizing: border-box;
}

.lgv-legend-dot.selected {
  background: #ffffff;
  border-color: #dc2626;
  border-width: 3px;
}

.lgv-legend-dot.filled {
  background: #3b82f6;
}

.lgv-legend-dot.open {
  background: #ffffff;
}

.lgv-legend-dot.me {
  background: #10b981;
  border-color: #047857;
}

.lgv-legend-dot.path {
  background: #f59e0b;
  border-color: #b45309;
}

.lgv-legend-dot.stopped {
  background: #fde68a;
  border-color: #d97706;
}

.lgv-legend-branches {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.lgv-legend-branch-chip {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 4px 8px;
  border: 1px solid #e2e8f0;
  border-radius: 999px;
  background: #f8fafc;
  font-size: 12px;
  color: #1e293b;
}

.lgv-legend-swatch {
  width: 12px;
  height: 12px;
  border-radius: 3px;
  flex-shrink: 0;
}

.lgv-legend-note {
  margin: 0;
  font-size: 12px;
  color: #475569;
  line-height: 1.45;
}

.lgv-rel-result {
  padding: 12px;
  background: #fffbeb;
  border: 1px solid #fde68a;
  border-radius: 8px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.lgv-rel-badge {
  font-size: 15px;
  font-weight: 700;
  color: #92400e;
}

.lgv-rel-expl {
  margin: 0;
  font-size: 12.5px;
  color: #78350f;
}

.lgv-rel-chain {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
}

.lgv-chain-chip {
  padding: 4px 8px;
  border-radius: 999px;
  border: 1px solid #fcd34d;
  background: #ffffff;
  font-size: 11.5px;
  cursor: pointer;
}

.lgv-qr-video-box {
  position: relative;
  width: 100%;
  aspect-ratio: 4 / 3;
  background: #0f172a;
  border-radius: 8px;
  overflow: hidden;
}

.lgv-qr-video {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.lgv-qr-reticle {
  position: absolute;
  inset: 18%;
  border: 3px solid #22c55e;
  border-radius: 12px;
  pointer-events: none;
}

.lgv-info-box {
  padding: 10px 12px;
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-size: 13px;
}

.lgv-fb-ctx {
  padding: 7px 10px;
  background: #eff6ff;
  border: 1px solid #bfdbfe;
  border-radius: 6px;
  font-size: 12px;
}

.lgv-fb-tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.lgv-fb-tabs button {
  padding: 5px 10px;
  border-radius: 6px;
  border: 1px solid #cbd5e1;
  background: #f8fafc;
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
}

.lgv-fb-tabs button.active {
  background: #2563eb;
  border-color: #2563eb;
  color: #ffffff;
}

.lgv-fb-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
}

.lgv-fb-grid .full {
  grid-column: 1 / -1;
}

.lgv-fb-grid label {
  display: block;
  font-size: 11px;
  font-weight: 600;
  color: #475569;
  margin-bottom: 3px;
}

.lgv-fb-sender {
  border-top: 1px solid #e2e8f0;
  padding-top: 8px;
}

.lgv-fb-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.lgv-root.is-compact .lgv-sidebar {
  width: 100%;
  transform: translateX(100%);
}

.lgv-root.is-compact .lgv-sidebar.mobile-open {
  transform: translateX(0);
}

.lgv-root.is-compact .lgv-path-banner {
  left: 10px;
  right: 10px;
  max-width: none;
  bottom: 62px;
  font-size: 11.5px;
  justify-content: space-between;
}

.lgv-root.is-compact .lgv-fb-grid {
  grid-template-columns: 1fr;
}

@media (max-width: 900px) {
  .lgv-sidebar {
    width: 100%;
    transform: translateX(100%);
  }
  .lgv-sidebar.mobile-open {
    transform: translateX(0);
  }
  .lgv-fb-grid {
    grid-template-columns: 1fr;
  }
}

.lgv-expired-card {
  background: #fffbeb;
  border: 1px solid #fcd34d;
  border-radius: 10px;
  padding: 14px;
  color: #78350f;
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-bottom: 12px;
}

.lgv-expired-card p {
  margin: 0;
  font-size: 13px;
  line-height: 1.45;
}

.lgv-policy-pill,
.lgv-topbar-policy-pill {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  border-radius: 999px;
  font-size: 11px;
  font-weight: 600;
  padding: 3px 9px;
  white-space: nowrap;
}

.lgv-policy-pill.event-expiry,
.lgv-topbar-policy-pill.event-expiry {
  background: #fef3c7;
  color: #92400e;
  border: 1px solid #fcd34d;
}

.lgv-policy-pill.ram-only,
.lgv-topbar-policy-pill.ram-only {
  background: #eef2ff;
  color: #3730a3;
  border: 1px solid #c7d2fe;
}

.lgv-ram-only-notice {
  background: #eef2ff;
  border: 1px solid #c7d2fe;
  color: #312e81;
  border-radius: 8px;
  padding: 8px 10px;
  font-size: 12px;
  line-height: 1.4;
}

.lgv-qr-card {
  position: absolute;
  left: 16px;
  bottom: 16px;
  z-index: 45;
  width: min(440px, calc(100% - 32px));
  background: rgba(255, 255, 255, 0.98);
  border: 1.5px solid #bfdbfe;
  border-radius: 14px;
  box-shadow: 0 12px 32px rgba(15, 23, 42, 0.18);
  padding: 14px 16px;
  display: flex;
  flex-direction: column;
  gap: 10px;
  color: #0f172a;
}

.lgv-qr-card.is-prompt_my_start {
  border-color: #6ee7b7;
}

.lgv-qr-card.is-self_scan {
  width: min(420px, calc(100% - 32px));
  padding: 10px 14px;
  border-color: #cbd5e1;
}

.lgv-qr-card-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  font-size: 14.5px;
}

.lgv-qr-close {
  border: none;
  background: #f1f5f9;
  color: #475569;
  width: 28px;
  height: 28px;
  border-radius: 999px;
  cursor: pointer;
  font-size: 13px;
  flex-shrink: 0;
}

.lgv-qr-close:hover {
  background: #e2e8f0;
  color: #0f172a;
}

.lgv-qr-card-desc {
  margin: 0;
  font-size: 12.5px;
  color: #475569;
  line-height: 1.45;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
}

.lgv-qr-pair {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
  font-size: 12.5px;
}

.lgv-qr-person {
  padding: 4px 9px;
  border-radius: 999px;
  font-weight: 600;
}

.lgv-qr-person.me {
  background: #ecfdf5;
  color: #065f46;
  border: 1px solid #a7f3d0;
}

.lgv-qr-person.other {
  background: #eff6ff;
  color: #1e40af;
  border: 1px solid #bfdbfe;
}

.lgv-qr-person small {
  font-weight: 500;
  opacity: 0.85;
  margin-left: 3px;
}

.lgv-qr-arrow {
  color: #64748b;
  font-weight: 700;
}

.lgv-qr-rel-box {
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 10px;
  padding: 10px 12px;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.lgv-qr-rel-label {
  font-size: 16px;
  font-weight: 800;
  color: #1d4ed8;
}

.lgv-qr-rel-expl {
  font-size: 12.5px;
  color: #334155;
}

.lgv-qr-rel-ancestor {
  font-size: 11.5px;
  color: #475569;
  margin-top: 2px;
}

.lgv-qr-card-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.lgv-qr-card-actions button {
  min-height: 38px;
  font-size: 12.5px;
  padding: 7px 12px;
}

.lgv-qr-self-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  font-size: 13px;
  font-weight: 600;
}

.lgv-qr-self-btns {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}

.lgv-root.is-compact .lgv-qr-card {
  left: 10px;
  right: 10px;
  bottom: 62px;
  width: auto;
  padding: 12px 13px;
}

@media (max-width: 900px) {
  .lgv-qr-card {
    left: 10px;
    right: 10px;
    bottom: 62px;
    width: auto;
  }
}

.lgv-kiosk-reset-btn {
  border-color: #bbf7d0;
  background: #f0fdf4;
  color: #166534;
}

.lgv-kiosk-ticket-btn {
  border-color: #fde68a;
  background: #fffbeb;
  color: #92400e;
}

.lgv-kiosk-idle-banner {
  position: absolute;
  top: 64px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 60;
  display: flex;
  align-items: center;
  gap: 12px;
  background: #fef3c7;
  color: #78350f;
  border: 1.5px solid #f59e0b;
  border-radius: 999px;
  padding: 8px 16px;
  font-size: 13px;
  font-weight: 700;
  box-shadow: 0 10px 28px rgba(15, 23, 42, 0.2);
}

.lgv-fb-subhead {
  font-size: 11.5px;
  font-weight: 800;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: #1d4ed8;
  border-bottom: 1px solid #e2e8f0;
  padding-bottom: 3px;
  margin-top: 6px;
}

.lgv-kiosk-ticket-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
  max-height: 280px;
  overflow-y: auto;
}

.lgv-kiosk-ticket-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  padding: 8px 10px;
  font-size: 12.5px;
}

.lgv-kiosk-ticket-meta {
  font-size: 11px;
  color: #64748b;
}
</style>
