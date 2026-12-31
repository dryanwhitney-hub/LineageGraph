<script setup lang="ts">
import { ref, computed, watch, nextTick, onMounted, onBeforeUnmount } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { save } from '@tauri-apps/plugin-dialog';
import { useI18n } from 'vue-i18n';
import packageJson from '../../../package.json';
import { FALLBACK_LOCALE, resolveLocale } from '../../locales/registry';
import {
  buildInteractiveExportTree,
  type ExportPersonInput,
} from '../../utils/exportTreeBuilder';
import { useLineageBranches } from '../../composables/useLineageBranches';
import type { Person } from '../../composables/usePersons';
import {
  DEFAULT_VIEWER_BASE_URL,
  computeTreeId,
  encryptLgviewPayload,
  generateStrongPassphrase,
  normalizeCachePolicy,
  type LgviewCachePolicy,
  type LgviewPayload,
} from '../../viewer/shared/lgviewFormat';
import { applyPrivacyFilter, type PrivacyLevel } from '../../viewer/shared/privacyFilter';
import { computeViewerStatistics } from '../../viewer/shared/viewerStatistics';
import { sha256Hex } from '../../viewer/shared/patchFormat';
import ViewerApp from '../../viewer/ViewerApp.vue';

interface RootAncestorConfig {
  person_id: string;
  starting_code: string;
  given_name: string | null;
  surname: string | null;
}

const props = defineProps<{
  persons: ExportPersonInput[];
  rootAncestors: RootAncestorConfig[];
  activeProbandId: string | null;
  selectedExportRootId: string;
  exportStartCode: string;
}>();

const emit = defineEmits<{
  (e: 'update:selectedExportRootId', id: string): void;
  (e: 'update:exportStartCode', code: string): void;
  (e: 'select-proband', personId: string): void;
}>();

const { t, locale } = useI18n();
const { useResolvedBranchIndex } = useLineageBranches();
const APP_VERSION = packageJson.version || '0.3.5';

const resolvedBranchIndex = useResolvedBranchIndex(() => ({
  rootPersonId: props.selectedExportRootId || null,
  persons: props.persons.map(p => ({
    ...p,
    proband_data: (p as unknown as Person).proband_data || {},
  })),
  startCode: props.exportStartCode || '1',
  locale: resolveLocale(locale.value) ?? FALLBACK_LOCALE,
}));

// --- State ---
const personSearchQuery = ref<string>('');
const showCustomPersonPicker = ref<boolean>(props.rootAncestors.length === 0);
const isLeftPanelCollapsed = ref<boolean>(false);
const previewViewport = ref<'desktop' | 'mobile'>('desktop');
const mobileOrientation = ref<'portrait' | 'landscape'>('portrait');

const customTitleDe = ref<string>('');
const customTitleEn = ref<string>('');
const privacyLevel = ref<PrivacyLevel>(
  (localStorage.getItem('lineagegraph_share_privacy_level') as PrivacyLevel) || 'living_minimal'
);
const cachePolicy = ref<LgviewCachePolicy>(
  normalizeCachePolicy(localStorage.getItem('lineagegraph_share_cache_policy'))
);
const expiresAtLocal = ref<string>(localStorage.getItem('lineagegraph_share_expires_at') || '');
const eventModeLabel = ref<string>(localStorage.getItem('lineagegraph_share_event_label') || '');
const enableKioskMode = ref<boolean>(localStorage.getItem('lineagegraph_share_kiosk_enabled') === '1');
const kioskAdminPin = ref<string>('');
const kioskTimeoutSec = ref<number>(Number(localStorage.getItem('lineagegraph_share_kiosk_timeout') || '180'));
const exportPassword = ref<string>('');
const showPassword = ref<boolean>(false);

const creatorName = ref<string>(localStorage.getItem('lineagegraph_export_creator_name') || '');
const creatorEmail = ref<string>(localStorage.getItem('lineagegraph_export_creator_contact') || '');
const creatorPhone = ref<string>(localStorage.getItem('lineagegraph_share_creator_phone') || '');
const viewerBaseUrl = ref<string>(
  localStorage.getItem('lineagegraph_share_viewer_url') || DEFAULT_VIEWER_BASE_URL
);
const enableFeedbackForm = ref<boolean>(
  localStorage.getItem('lineagegraph_export_feedback_enabled') !== '0'
);

const bgImageInputRef = ref<HTMLInputElement | null>(null);
const backgroundImageDataUrl = ref<string>('');
const backgroundImageName = ref<string>('');
const backgroundImageOpacity = ref<number>(100);

const isExporting = ref<boolean>(false);
const statusMsg = ref<string>('');
const errorMsg = ref<string>('');
const lastSavedTarget = ref<'lgview' | 'zip' | null>(null);
const showInvitePreview = ref<boolean>(false);
const inviteMode = ref<'web' | 'lgview'>(
  viewerBaseUrl.value.trim() && viewerBaseUrl.value.trim() !== DEFAULT_VIEWER_BASE_URL
    ? 'web'
    : 'lgview'
);
const includeInstallGuide = ref<boolean>(true);
const customInviteText = ref<string>('');
const hasCustomInviteEdit = ref<boolean>(false);
const exportModalTarget = ref<'lgview' | 'zip' | null>(null);
const modalErrorMsg = ref<string>('');
const passwordInputRef = ref<HTMLInputElement | null>(null);
let backdropMouseDown = false;

const defaultInviteText = computed<string>(() => {
  const url = (viewerBaseUrl.value || DEFAULT_VIEWER_BASE_URL).trim();
  const title = customTitleDe.value || customTitleEn.value || 'Stammbaum';
  const baseKey =
    inviteMode.value === 'web'
      ? 'export_share_whatsapp_template_web'
      : 'export_share_whatsapp_template';
  const base = t(baseKey, { title, url });
  if (!includeInstallGuide.value) return base;
  return `${base}\n\n${t('export_share_whatsapp_install_block')}`;
});

function selectInviteMode(mode: 'web' | 'lgview') {
  inviteMode.value = mode;
  hasCustomInviteEdit.value = false;
  customInviteText.value = defaultInviteText.value;
}

watch(includeInstallGuide, () => {
  hasCustomInviteEdit.value = false;
  customInviteText.value = defaultInviteText.value;
});

const effectiveInviteText = computed<string>({
  get: () => (hasCustomInviteEdit.value ? customInviteText.value : defaultInviteText.value),
  set: val => {
    customInviteText.value = val;
    hasCustomInviteEdit.value = val !== defaultInviteText.value;
  },
});

function resetInviteText() {
  hasCustomInviteEdit.value = false;
  customInviteText.value = defaultInviteText.value;
}

function openExportModal(target: 'lgview' | 'zip') {
  modalErrorMsg.value = '';
  errorMsg.value = '';
  statusMsg.value = '';
  backdropMouseDown = false;
  exportModalTarget.value = target;
  nextTick(() => {
    passwordInputRef.value?.focus();
  });
}

function closeExportModal() {
  if (isExporting.value) return;
  backdropMouseDown = false;
  exportModalTarget.value = null;
  modalErrorMsg.value = '';
}

function onBackdropMouseDown(event: MouseEvent) {
  backdropMouseDown = event.target === event.currentTarget;
}

function onBackdropClick(event: MouseEvent) {
  const startedOnBackdrop = backdropMouseDown;
  backdropMouseDown = false;
  if (startedOnBackdrop && event.target === event.currentTarget) {
    closeExportModal();
  }
}

function onGlobalKeydown(event: KeyboardEvent) {
  if (!exportModalTarget.value) return;
  if (event.key === 'Escape') {
    event.preventDefault();
    event.stopPropagation();
    closeExportModal();
  }
}

onMounted(() => {
  window.addEventListener('keydown', onGlobalKeydown, true);
});

onBeforeUnmount(() => {
  window.removeEventListener('keydown', onGlobalKeydown, true);
});

async function confirmModalExport() {
  if (exportModalTarget.value === 'lgview') {
    await saveLgviewFile();
  } else if (exportModalTarget.value === 'zip') {
    await saveWebPackageZip();
  }
}

function buildDefaultEventExpiryLocal(daysAhead = 3): string {
  const d = new Date();
  d.setDate(d.getDate() + daysAhead);
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}T23:59`;
}

watch(cachePolicy, v => {
  try { localStorage.setItem('lineagegraph_share_cache_policy', v); } catch {}
  if (v === 'until_expiry') {
    const parsed = expiresAtLocal.value ? Date.parse(expiresAtLocal.value) : NaN;
    if (!Number.isFinite(parsed) || parsed <= Date.now()) {
      expiresAtLocal.value = buildDefaultEventExpiryLocal(3);
    }
  }
});
watch(expiresAtLocal, v => { try { localStorage.setItem('lineagegraph_share_expires_at', v); } catch {} });
watch(eventModeLabel, v => { try { localStorage.setItem('lineagegraph_share_event_label', v); } catch {} });
watch(enableKioskMode, v => { try { localStorage.setItem('lineagegraph_share_kiosk_enabled', v ? '1' : '0'); } catch {} });
watch(kioskTimeoutSec, v => { try { localStorage.setItem('lineagegraph_share_kiosk_timeout', String(v)); } catch {} });

function enableRecommendedEventMode() {
  cachePolicy.value = 'until_expiry';
  const parsed = expiresAtLocal.value ? Date.parse(expiresAtLocal.value) : NaN;
  if (!Number.isFinite(parsed) || parsed <= Date.now()) {
    expiresAtLocal.value = buildDefaultEventExpiryLocal(3);
  }
}

const resolvedExpiresAtIso = computed<string | undefined>(() => {
  if (cachePolicy.value !== 'until_expiry') return undefined;
  const raw = expiresAtLocal.value.trim();
  if (!raw) return undefined;
  const ms = Date.parse(raw);
  if (!Number.isFinite(ms)) return undefined;
  return new Date(ms).toISOString();
});

watch(privacyLevel, v => { try { localStorage.setItem('lineagegraph_share_privacy_level', v); } catch {} });
watch(creatorName, v => { try { localStorage.setItem('lineagegraph_export_creator_name', v); } catch {} });
watch(creatorEmail, v => { try { localStorage.setItem('lineagegraph_export_creator_contact', v); } catch {} });
watch(creatorPhone, v => { try { localStorage.setItem('lineagegraph_share_creator_phone', v); } catch {} });
watch(viewerBaseUrl, v => { try { localStorage.setItem('lineagegraph_share_viewer_url', v); } catch {} });
watch(enableFeedbackForm, v => { try { localStorage.setItem('lineagegraph_export_feedback_enabled', v ? '1' : '0'); } catch {} });

const isSelectedRootInDefinedList = computed(() =>
  props.rootAncestors.some(r => r.person_id === props.selectedExportRootId)
);

const selectedRootPerson = computed<ExportPersonInput | null>(() => {
  if (!props.selectedExportRootId) return null;
  return props.persons.find(p => p.id === props.selectedExportRootId) || null;
});

watch(
  () => props.selectedExportRootId,
  newId => {
    if (!newId) return;
    const p = props.persons.find(x => x.id === newId);
    if (p) {
      const label = (p.surname || `${p.given_name || ''} ${p.surname || ''}`).trim() || 'Familie';
      if (!customTitleDe.value) customTitleDe.value = `Stammbaum ${label}`;
      if (!customTitleEn.value) customTitleEn.value = `${label} Family Tree`;
    }
  },
  { immediate: true }
);

function selectRootPerson(personId: string, startCode?: string) {
  emit('update:selectedExportRootId', personId);
  const configured = props.rootAncestors.find(r => r.person_id === personId);
  if (startCode !== undefined) {
    emit('update:exportStartCode', startCode);
  } else if (configured) {
    emit('update:exportStartCode', configured.starting_code || '1');
  } else if (!props.exportStartCode.trim()) {
    emit('update:exportStartCode', '1');
  }
  const p = props.persons.find(x => x.id === personId);
  if (p) {
    const label = (p.surname || `${p.given_name || ''} ${p.surname || ''}`).trim() || 'Familie';
    customTitleDe.value = `Stammbaum ${label}`;
    customTitleEn.value = `${label} Family Tree`;
  }
  statusMsg.value = '';
  errorMsg.value = '';
}

function onDefinedRootDropdownChange(personId: string) {
  if (!personId) return;
  const configured = props.rootAncestors.find(r => r.person_id === personId);
  selectRootPerson(personId, configured?.starting_code);
  emit('select-proband', personId);
}

const filteredPersonsList = computed<ExportPersonInput[]>(() => {
  const q = personSearchQuery.value.trim().toLowerCase();
  if (!q) return props.persons.slice(0, 80);
  return props.persons
    .filter(p => {
      const full = `${p.given_name || ''} ${p.surname || ''}`.toLowerCase();
      return full.includes(q) || p.id.toLowerCase().includes(q) || (p.birth_date || '').toLowerCase().includes(q);
    })
    .slice(0, 80);
});

const rawTreeResult = computed(() => {
  if (!props.selectedExportRootId) return null;
  return buildInteractiveExportTree(
    props.persons,
    props.selectedExportRootId,
    props.exportStartCode || '1',
    resolvedBranchIndex.value
  );
});

const activeLocaleCode = computed<'de' | 'en' | 'fr' | 'pt'>(() => {
  const resolved = resolveLocale(locale.value) ?? FALLBACK_LOCALE;
  return (['de', 'en', 'fr', 'pt'].includes(resolved) ? resolved : 'de') as 'de' | 'en' | 'fr' | 'pt';
});

const privacyResult = computed(() => {
  const res = rawTreeResult.value;
  if (!res || !res.rootNode) return null;
  return applyPrivacyFilter(res.rootNode, privacyLevel.value, activeLocaleCode.value);
});

const potentiallyLivingCount = computed(() => privacyResult.value?.potentiallyLivingCount ?? 0);

const previewPayload = computed<LgviewPayload | null>(() => {
  const raw = rawTreeResult.value;
  const priv = privacyResult.value;
  if (!raw || !priv) return null;
  const treeLabel = customTitleDe.value || customTitleEn.value || priv.rootNode.name || 'Familie';
  return {
    meta: {
      treeId: computeTreeId(priv.rootNode.id, treeLabel),
      titleDe: customTitleDe.value.trim(),
      titleEn: customTitleEn.value.trim(),
      defaultLang: activeLocaleCode.value,
      exportDateIso: new Date().toISOString().slice(0, 10),
      appVersion: APP_VERSION,
      privacyLevel: privacyLevel.value,
      filteredLivingCount: priv.filteredLivingCount,
      creatorName: creatorName.value.trim(),
      creatorEmail: creatorEmail.value.trim(),
      creatorPhone: creatorPhone.value.trim(),
      enableFeedbackForm: enableFeedbackForm.value,
      viewerBaseUrl: (viewerBaseUrl.value || DEFAULT_VIEWER_BASE_URL).trim(),
      backgroundImageDataUrl: backgroundImageDataUrl.value || undefined,
      backgroundImageOpacity: backgroundImageOpacity.value,
      cachePolicy: cachePolicy.value,
      expiresAtIso: resolvedExpiresAtIso.value,
      eventModeLabel: eventModeLabel.value.trim() || undefined,
      ...(enableKioskMode.value
        ? {
            kiosk: {
              enabled: true,
              adminPinHash: '',
              inactivityTimeoutSec: kioskTimeoutSec.value,
            },
          }
        : {}),
    },
    rootNode: priv.rootNode,
    branches: raw.branches,
    statistics: computeViewerStatistics(priv.rootNode, raw.branches, privacyLevel.value),
  };
});

// Entkoppelte Vorschau-Payload: pausiert D3-Neuaufbau im Hintergrund, während im Export-Modal getippt wird
const livePreviewPayload = ref<LgviewPayload | null>(null);
watch(
  [previewPayload, exportModalTarget],
  ([nextPayload, modalOpen]) => {
    if (!modalOpen || !livePreviewPayload.value) {
      livePreviewPayload.value = nextPayload;
    }
  },
  { immediate: true }
);

const passwordStrength = computed<'empty' | 'weak' | 'medium' | 'strong'>(() => {
  const p = exportPassword.value.trim();
  if (!p) return 'empty';
  if (p.length < 8) return 'weak';
  const hasMix = /[A-Z]/.test(p) && /[a-z]/.test(p) && /[0-9]/.test(p);
  if (p.length >= 12 && hasMix) return 'strong';
  return 'medium';
});

function handleGeneratePassword() {
  exportPassword.value = generateStrongPassphrase();
  showPassword.value = true;
}

function onBgImageFileChange(event: Event) {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  input.value = '';
  if (!file || !file.type.startsWith('image/')) return;
  const reader = new FileReader();
  reader.onload = () => {
    const res = typeof reader.result === 'string' ? reader.result : '';
    if (!res.startsWith('data:image/')) return;
    backgroundImageDataUrl.value = res;
    backgroundImageName.value = file.name;
  };
  reader.readAsDataURL(file);
}

function buildSafeBaseFileName(): string {
  const p = selectedRootPerson.value;
  const rawName = `${p?.given_name || ''}_${p?.surname || p?.id || 'export'}`
    .trim()
    .replace(/[^a-zA-Z0-9äöüÄÖÜß_-]+/g, '_')
    .replace(/^_+|_+$/g, '');
  return rawName || 'stammbaum';
}

function uint8ToBase64(bytes: Uint8Array): string {
  const chunks: string[] = [];
  const chunkSize = 0x8000;
  for (let i = 0; i < bytes.length; i += chunkSize) {
    chunks.push(String.fromCharCode(...bytes.subarray(i, i + chunkSize)));
  }
  return btoa(chunks.join(''));
}

function validateExportInputs(): boolean {
  if (exportPassword.value.trim().length < 4) {
    modalErrorMsg.value = t('export_share_password_required');
    return false;
  }
  if (cachePolicy.value === 'until_expiry') {
    const expIso = resolvedExpiresAtIso.value;
    if (!expIso || Date.parse(expIso) <= Date.now()) {
      modalErrorMsg.value = t('export_share_event_expiry_invalid');
      return false;
    }
  }
  if (enableKioskMode.value && kioskAdminPin.value.trim().length < 4) {
    modalErrorMsg.value = t('export_share_kiosk_pin_required');
    return false;
  }
  return true;
}

async function buildPayloadForExport(): Promise<LgviewPayload> {
  const base = previewPayload.value!;
  if (!enableKioskMode.value) return base;
  const pinHash = await sha256Hex(kioskAdminPin.value.trim());
  return {
    ...base,
    meta: {
      ...base.meta,
      kiosk: {
        enabled: true,
        adminPinHash: pinHash,
        inactivityTimeoutSec: kioskTimeoutSec.value,
      },
    },
  };
}

function buildWindowsKioskBat(): string {
  return [
    '@echo off',
    'title LineageGraph Kiosk Server',
    'set PORT=8787',
    'set "ROOT=%~dp0"',
    'echo Starting local LineageGraph Kiosk on http://127.0.0.1:%PORT%/ ...',
    'echo Keep this window open while the Kiosk is running.',
    'start "" "http://127.0.0.1:%PORT%/"',
    'powershell -NoProfile -ExecutionPolicy Bypass -Command "$root = \'%ROOT%\'.TrimEnd(\'\\\'); $listener = New-Object System.Net.HttpListener; $listener.Prefixes.Add(\'http://127.0.0.1:%PORT%/\'); $listener.Start(); $mime = @{ \'.html\'=\'text/html; charset=utf-8\'; \'.js\'=\'application/javascript; charset=utf-8\'; \'.css\'=\'text/css; charset=utf-8\'; \'.json\'=\'application/json; charset=utf-8\'; \'.webmanifest\'=\'application/manifest+json\'; \'.png\'=\'image/png\'; \'.svg\'=\'image/svg+xml\'; \'.lgview\'=\'application/json; charset=utf-8\' }; try { while ($listener.IsListening) { $ctx = $listener.GetContext(); $rel = [Uri]::UnescapeDataString($ctx.Request.Url.AbsolutePath.TrimStart(\'/\')); if ([string]::IsNullOrEmpty($rel)) { $rel = \'index.html\' }; $full = [System.IO.Path]::GetFullPath((Join-Path $root $rel)); if (-not $full.StartsWith($root) -or -not (Test-Path $full -PathType Leaf)) { $ctx.Response.StatusCode = 404; $ctx.Response.Close(); continue }; $ext = [System.IO.Path]::GetExtension($full).ToLowerInvariant(); $ctx.Response.ContentType = if ($mime.ContainsKey($ext)) { $mime[$ext] } else { \'application/octet-stream\' }; $bytes = [System.IO.File]::ReadAllBytes($full); $ctx.Response.ContentLength64 = $bytes.Length; $ctx.Response.OutputStream.Write($bytes, 0, $bytes.Length); $ctx.Response.Close() } } finally { $listener.Stop() }"',
    '',
  ].join('\r\n');
}

function buildUnixKioskLauncher(): string {
  return [
    '#!/usr/bin/env bash',
    'set -e',
    'cd "$(dirname "$0")"',
    'PORT=8787',
    'URL="http://127.0.0.1:${PORT}/"',
    'if command -v open >/dev/null 2>&1; then',
    '  (sleep 1 && open "$URL") &',
    'elif command -v xdg-open >/dev/null 2>&1; then',
    '  (sleep 1 && xdg-open "$URL") &',
    'fi',
    'echo "LineageGraph Kiosk running at $URL (Ctrl+C to stop)"',
    'exec python3 -m http.server "$PORT" --bind 127.0.0.1',
    '',
  ].join('\n');
}

function buildKioskReadme(): string {
  return [
    'LineageGraph Offline Browser-Kiosk',
    '==================================',
    '',
    'Windows:',
    '  1. Entpacken Sie dieses ZIP-Archiv in einen lokalen Ordner.',
    '  2. Doppelklick auf Start-Kiosk.bat (kein Node.js/Python/Admin nötig).',
    '  3. Druecken Sie im Browser F11 fuer den Vollbildmodus.',
    '  4. Am Abend: Button "Tickets" -> Admin-PIN -> "Alle Tickets als .lgpatch speichern".',
    '',
    'macOS / Linux:',
    '  1. ZIP entpacken und Start-Kiosk.command ausfuehren (chmod +x Start-Kiosk.command).',
    '  2. Browser im Vollbild starten und am Abend alle Tickets als .lgpatch sichern.',
    '',
    'Hinweis: WebCrypto & IndexedDB benoetigen eine lokale HTTP-Adresse (127.0.0.1).',
    '',
  ].join('\r\n');
}

async function saveLgviewFile() {
  statusMsg.value = '';
  errorMsg.value = '';
  modalErrorMsg.value = '';
  if (!previewPayload.value) return;
  if (!validateExportInputs()) return;

  isExporting.value = true;
  try {
    const defaultName = `stammbaum_${buildSafeBaseFileName()}.lgview`;
    const filePath = await save({
      title: t('export_share_save_lgview_title'),
      defaultPath: defaultName,
      filters: [{ name: 'LineageGraph Viewer (*.lgview)', extensions: ['lgview'] }],
    });
    if (!filePath) return;

    const payloadToEncrypt = await buildPayloadForExport();
    const envelope = await encryptLgviewPayload(payloadToEncrypt, exportPassword.value);
    await invoke('save_design_file', {
      filePath,
      content: JSON.stringify(envelope),
    });
    statusMsg.value = t('export_share_save_lgview_success', { path: filePath });
    lastSavedTarget.value = 'lgview';
    selectInviteMode('lgview');
    exportModalTarget.value = null;
  } catch (err: any) {
    modalErrorMsg.value = t('export_save_error', { error: String(err) });
  } finally {
    isExporting.value = false;
  }
}

async function saveWebPackageZip() {
  statusMsg.value = '';
  errorMsg.value = '';
  modalErrorMsg.value = '';
  if (!previewPayload.value) return;
  if (!validateExportInputs()) return;

  isExporting.value = true;
  try {
    const defaultName = `stammbaum_web_${buildSafeBaseFileName()}.zip`;
    const filePath = await save({
      title: t('export_share_save_zip_title'),
      defaultPath: defaultName,
      filters: [{ name: 'ZIP-Archiv (*.zip)', extensions: ['zip'] }],
    });
    if (!filePath) return;

    const payload = await buildPayloadForExport();
    const pwd = exportPassword.value;

    const [envelope, bundleFiles] = await Promise.all([
      encryptLgviewPayload(payload, pwd),
      (async () => {
        const manifestResp = await fetch('/viewer-bundle/bundle-manifest.json');
        if (!manifestResp.ok) {
          throw new Error('Viewer bundle manifest not found. Please run npm run build:viewer.');
        }
        const manifestJson = (await manifestResp.json()) as { files: string[] };
        return Promise.all(
          manifestJson.files.map(async relPath => {
            const resp = await fetch(`/viewer-bundle/${relPath}`);
            if (!resp.ok) throw new Error(`Missing viewer asset: ${relPath}`);
            const lower = relPath.toLowerCase();
            if (
              lower.endsWith('.html') ||
              lower.endsWith('.js') ||
              lower.endsWith('.css') ||
              lower.endsWith('.json') ||
              lower.endsWith('.webmanifest') ||
              lower.endsWith('.svg')
            ) {
              return { path: relPath, text: await resp.text() };
            }
            const buf = new Uint8Array(await resp.arrayBuffer());
            return { path: relPath, data_base64: uint8ToBase64(buf) };
          })
        );
      })(),
    ]);

    const finalBundleFiles = enableKioskMode.value
      ? bundleFiles.map(f => {
          if (f.path === 'index.html' && typeof f.text === 'string') {
            return {
              ...f,
              text: f.text.replace(
                '</head>',
                '    <script src="./kiosk-data.js"></' + 'script>\n  </head>'
              ),
            };
          }
          return f;
        })
      : bundleFiles;

    const envelopeJson = JSON.stringify(envelope);
    const zipFiles: Array<{ path: string; text?: string; data_base64?: string }> = [
      ...finalBundleFiles,
      { path: 'tree.lgview', text: envelopeJson },
      ...(enableKioskMode.value
        ? [
            { path: 'kiosk-data.js', text: `window.__LG_EMBEDDED_ENVELOPE__ = ${envelopeJson};\n` },
            { path: 'Start-Kiosk.bat', text: buildWindowsKioskBat() },
            { path: 'Start-Kiosk.command', text: buildUnixKioskLauncher() },
            { path: 'KIOSK-README.txt', text: buildKioskReadme() },
          ]
        : []),
    ];

    await invoke('export_web_viewer_zip', {
      filePath,
      files: zipFiles,
    });
    statusMsg.value = t('export_share_save_zip_success', { path: filePath });
    lastSavedTarget.value = 'zip';
    selectInviteMode('web');
    exportModalTarget.value = null;
  } catch (err: any) {
    modalErrorMsg.value = t('export_save_error', { error: String(err) });
  } finally {
    isExporting.value = false;
  }
}

async function copyWhatsAppGuideText() {
  const msg = effectiveInviteText.value;
  try {
    await navigator.clipboard.writeText(msg);
    statusMsg.value = t('export_share_whatsapp_copied');
    lastSavedTarget.value = null;
  } catch {
    errorMsg.value = t('export_save_error', { error: 'Clipboard unavailable' });
  }
}
</script>

<template>
  <div class="share-workspace">
    <!-- Left Configuration Sidebar -->
    <aside class="share-sidebar" :class="{ collapsed: isLeftPanelCollapsed }">
      <button
        type="button"
        class="sidebar-collapse-toggle"
        @click="isLeftPanelCollapsed = !isLeftPanelCollapsed"
        :title="isLeftPanelCollapsed ? t('export_show_panel') : t('export_hide_panel')"
      >
        {{ isLeftPanelCollapsed ? '▶' : '◀' }}
      </button>

      <div v-if="!isLeftPanelCollapsed" class="share-sidebar-inner">
        <div class="share-header">
          <h2>📱 {{ t('export_share_panel_title') }}</h2>
          <p class="share-subtitle">{{ t('export_share_panel_subtitle') }}</p>
        </div>

        <!-- 1. Root Ancestor Selection -->
        <div class="share-section">
          <label class="share-section-label">🌳 {{ t('export_defined_roots_label') }}</label>
          <select
            class="share-input"
            :value="isSelectedRootInDefinedList ? selectedExportRootId : ''"
            @change="onDefinedRootDropdownChange(($event.target as HTMLSelectElement).value)"
          >
            <option value="" :disabled="rootAncestors.length > 0">
              {{ rootAncestors.length === 0 ? t('no_probands') : t('please_select') }}
            </option>
            <option v-for="r in rootAncestors" :key="r.person_id" :value="r.person_id">
              [{{ r.starting_code }}] {{ r.surname || 'N.N.' }}, {{ r.given_name || 'N.N.' }}
            </option>
          </select>

          <button
            type="button"
            class="btn-toggle-picker"
            @click="showCustomPersonPicker = !showCustomPersonPicker"
          >
            {{ showCustomPersonPicker ? '▲' : '▼' }} {{ t('export_other_person_toggle') }}
          </button>

          <div v-if="showCustomPersonPicker" class="picker-box">
            <input
              v-model="personSearchQuery"
              type="text"
              class="share-input"
              :placeholder="t('export_person_search_placeholder')"
            />
            <div class="picker-list">
              <div
                v-for="p in filteredPersonsList"
                :key="p.id"
                class="picker-item"
                :class="{ selected: selectedExportRootId === p.id }"
                @click="selectRootPerson(p.id)"
              >
                <strong>{{ p.surname || 'N.N.' }}, {{ p.given_name || 'N.N.' }}</strong>
                <span>{{ p.id }}</span>
              </div>
            </div>
          </div>
        </div>

        <!-- 2. Privacy Level (directly affects live preview) -->
        <div v-if="selectedRootPerson" class="share-section">
          <label class="share-section-label">🛡️ {{ t('export_share_privacy_title') }}</label>

          <div class="form-row">
            <label>{{ t('export_share_privacy_level_label') }}</label>
            <select v-model="privacyLevel" class="share-input">
              <option value="living_minimal">
                {{ t('export_share_privacy_minimal') }} ({{ t('export_share_privacy_option_count', { count: String(potentiallyLivingCount) }) }})
              </option>
              <option value="living_redacted">
                {{ t('export_share_privacy_redacted') }} ({{ t('export_share_privacy_option_count', { count: String(potentiallyLivingCount) }) }})
              </option>
              <option value="full">
                {{ t('export_share_privacy_full') }} ({{ t('export_share_privacy_option_count', { count: String(potentiallyLivingCount) }) }})
              </option>
            </select>

            <p v-if="privacyResult && privacyLevel === 'living_minimal'" class="hint-text ok">
              ✓ {{ t('export_share_privacy_count_minimal', { count: String(potentiallyLivingCount) }) }}
            </p>
            <p v-else-if="privacyResult && privacyLevel === 'living_redacted'" class="hint-text ok">
              ✓ {{ t('export_share_privacy_count_redacted', { count: String(potentiallyLivingCount) }) }}
            </p>
            <p v-else-if="privacyResult && privacyLevel === 'full' && potentiallyLivingCount > 0" class="hint-text medium">
              ⚠️ {{ t('export_share_privacy_count_full_warn', { count: String(potentiallyLivingCount) }) }}
            </p>
            <p v-else-if="privacyResult" class="hint-text ok">
              ✓ {{ t('export_share_privacy_count_none') }}
            </p>

            <details class="privacy-legend">
              <summary>📖 {{ t('export_share_privacy_legend_toggle') }}</summary>
              <ul class="privacy-legend-list">
                <li>{{ t('export_share_privacy_legend_rule') }}</li>
                <li>{{ t('export_share_privacy_legend_minimal') }}</li>
                <li>{{ t('export_share_privacy_legend_redacted') }}</li>
                <li>{{ t('export_share_privacy_legend_full') }}</li>
              </ul>
            </details>
          </div>
        </div>

        <!-- 2b. Event Deployment & Offline Cache Policy -->
        <div v-if="selectedRootPerson" class="share-section">
          <label class="share-section-label">⏱️ {{ t('export_share_event_section_title') }}</label>

          <div class="form-row">
            <label>{{ t('export_share_cache_policy_label') }}</label>
            <select v-model="cachePolicy" class="share-input">
              <option value="persistent">{{ t('export_share_cache_policy_persistent') }}</option>
              <option value="until_expiry">{{ t('export_share_cache_policy_until_expiry') }}</option>
              <option value="ram_only">{{ t('export_share_cache_policy_ram_only') }}</option>
            </select>
          </div>

          <div v-if="privacyLevel === 'full' && cachePolicy === 'persistent'" class="event-recommend-box">
            <p class="hint-text medium">⚠️ {{ t('export_share_event_recommend_full') }}</p>
            <button type="button" class="btn-mini" @click="enableRecommendedEventMode">
              ⏱️ {{ t('export_share_event_enable_btn') }}
            </button>
          </div>

          <template v-if="cachePolicy === 'until_expiry'">
            <div class="form-row">
              <label>{{ t('export_share_event_expiry_label') }}</label>
              <input v-model="expiresAtLocal" type="datetime-local" class="share-input" />
            </div>
            <div class="form-row">
              <label>{{ t('export_share_event_label_label') }}</label>
              <input
                v-model="eventModeLabel"
                type="text"
                class="share-input"
                :placeholder="t('export_share_event_label_placeholder')"
              />
            </div>
            <p class="hint-text ok">✓ {{ t('export_share_cache_policy_until_expiry_hint') }}</p>
          </template>

          <template v-else-if="cachePolicy === 'ram_only'">
            <div class="form-row">
              <label>{{ t('export_share_event_label_label') }}</label>
              <input
                v-model="eventModeLabel"
                type="text"
                class="share-input"
                :placeholder="t('export_share_event_label_placeholder')"
              />
            </div>
            <p class="hint-text">🔒 {{ t('export_share_cache_policy_ram_only_hint') }}</p>
          </template>
        </div>

        <!-- 2c. Offline Browser-Kiosk Mode -->
        <div v-if="selectedRootPerson" class="share-section">
          <label class="checkbox-row">
            <input type="checkbox" v-model="enableKioskMode" />
            <span class="share-section-label">🖥️ {{ t('export_share_kiosk_toggle') }}</span>
          </label>
          <template v-if="enableKioskMode">
            <div class="form-row">
              <label>{{ t('export_share_kiosk_pin_label') }}</label>
              <input
                v-model="kioskAdminPin"
                type="password"
                class="share-input"
                :placeholder="t('export_share_kiosk_pin_placeholder')"
                autocomplete="new-password"
              />
            </div>
            <div class="form-row">
              <label>{{ t('export_share_kiosk_timeout_label') }}</label>
              <select v-model.number="kioskTimeoutSec" class="share-input">
                <option :value="0">{{ t('export_share_kiosk_timeout_off') }}</option>
                <option :value="120">2 min (120 s)</option>
                <option :value="180">3 min (180 s)</option>
                <option :value="300">5 min (300 s)</option>
              </select>
            </div>
            <p class="hint-text ok">✓ {{ t('export_share_kiosk_hint') }}</p>
          </template>
        </div>

        <!-- 3. Titles & Optional Background Image (directly affect live preview) -->
        <div v-if="selectedRootPerson" class="share-section">
          <label class="share-section-label">🎨 {{ t('export_options_label') }}</label>

          <div class="form-row">
            <label>{{ t('export_title_de_label') }}</label>
            <input v-model="customTitleDe" type="text" class="share-input" />
          </div>
          <div class="form-row">
            <label>{{ t('export_title_en_label') }}</label>
            <input v-model="customTitleEn" type="text" class="share-input" />
          </div>

          <!-- Optional Background Image -->
          <div class="form-row">
            <label>{{ t('export_bg_image_label') }}</label>
            <input ref="bgImageInputRef" type="file" accept="image/*" style="display:none" @change="onBgImageFileChange" />
            <div class="pwd-row">
              <button type="button" class="btn-mini flex1" @click="bgImageInputRef?.click()">
                🖼️ {{ backgroundImageDataUrl ? t('export_bg_image_replace') : t('export_bg_image_select') }}
              </button>
              <button v-if="backgroundImageDataUrl" type="button" class="btn-mini danger" @click="backgroundImageDataUrl = ''; backgroundImageName = ''">
                ✕
              </button>
            </div>
            <div v-if="backgroundImageDataUrl" class="form-row">
              <label>{{ t('export_bg_image_opacity_label') }} {{ backgroundImageOpacity }} %</label>
              <input v-model.number="backgroundImageOpacity" type="range" min="5" max="100" step="5" />
            </div>
          </div>
        </div>

        <!-- 4. Export Actions (immediately visible without long scrolling) -->
        <div v-if="selectedRootPerson" class="share-actions">
          <button
            type="button"
            class="btn-primary-export"
            :disabled="isExporting || !previewPayload"
            :data-tooltip="t('export_share_btn_lgview_tooltip')"
            @click="openExportModal('lgview')"
          >
            🔒 {{ t('export_share_btn_lgview') }}
          </button>
          <button
            type="button"
            class="btn-secondary-export"
            :disabled="isExporting || !previewPayload"
            :data-tooltip="t('export_share_btn_zip_tooltip')"
            @click="openExportModal('zip')"
          >
            🌐 {{ t('export_share_btn_zip') }}
          </button>
          <div class="invite-action-row">
            <button
              type="button"
              class="btn-secondary-export flex1"
              :disabled="!previewPayload"
              :data-tooltip="t('export_share_btn_copy_wa_tooltip')"
              @click="copyWhatsAppGuideText"
            >
              📋 {{ t('export_share_btn_copy_wa') }}
            </button>
            <button
              type="button"
              class="btn-secondary-export btn-preview-eye"
              :class="{ active: showInvitePreview }"
              :disabled="!previewPayload"
              :data-tooltip="t('export_share_invite_preview_tooltip')"
              :aria-expanded="showInvitePreview"
              @click="showInvitePreview = !showInvitePreview"
            >
              👁️
            </button>
          </div>

          <div v-if="showInvitePreview" class="invite-preview-card">
            <div class="invite-preview-head">
              <span>📝 {{ t('export_share_invite_preview_title') }}</span>
              <button
                v-if="hasCustomInviteEdit"
                type="button"
                class="btn-mini"
                :title="t('export_share_invite_reset')"
                @click="resetInviteText"
              >
                ↺
              </button>
            </div>
            <div class="invite-mode-toggle">
              <button
                type="button"
                class="invite-mode-btn"
                :class="{ active: inviteMode === 'web' }"
                @click="selectInviteMode('web')"
              >
                🌐 {{ t('export_share_invite_mode_web') }}
              </button>
              <button
                type="button"
                class="invite-mode-btn"
                :class="{ active: inviteMode === 'lgview' }"
                @click="selectInviteMode('lgview')"
              >
                🔒 {{ t('export_share_invite_mode_lgview') }}
              </button>
            </div>
            <label class="checkbox-row">
              <input type="checkbox" v-model="includeInstallGuide" />
              <span>{{ t('export_share_invite_include_install') }}</span>
            </label>
            <textarea
              v-model="effectiveInviteText"
              rows="8"
              class="share-input invite-textarea"
            ></textarea>
            <p class="hint-text">🔒 {{ t('export_share_invite_no_pwd_hint') }}</p>
          </div>

          <div v-if="statusMsg" class="alert-box ok">
            <div>✅ {{ statusMsg }}</div>
            <div v-if="lastSavedTarget === 'lgview' || lastSavedTarget === 'zip'" class="post-save-cta">
              <p>{{ lastSavedTarget === 'zip' ? t('export_share_after_zip_hint') : t('export_share_after_lgview_hint') }}</p>
              <div class="post-save-actions">
                <button type="button" class="btn-mini" @click="copyWhatsAppGuideText">
                  📋 {{ t('export_share_btn_copy_wa') }}
                </button>
                <button type="button" class="btn-mini" @click="showInvitePreview = true">
                  👁️
                </button>
              </div>
            </div>
          </div>
          <div v-if="errorMsg" class="alert-box err">⚠️ {{ errorMsg }}</div>
        </div>

        <!-- 5. Roadmap Notice: Name Badges & QR Sheets -->
        <div class="roadmap-card">
          <div class="roadmap-title">🏷️ {{ t('export_share_qr_roadmap_title') }}</div>
          <p class="roadmap-desc">{{ t('export_share_qr_roadmap_desc') }}</p>
        </div>
      </div>
    </aside>

    <!-- Right Live Interactive Preview (Direct Vue Component, zero CSP issues) -->
    <section class="share-preview-pane">
      <div v-if="previewPayload" class="preview-topbar">
        <div class="preview-info">
          <span class="preview-pill">📱 {{ t('export_share_preview_badge') }}</span>
          <strong>{{ previewPayload.meta.titleDe || previewPayload.meta.titleEn }}</strong>
          <span class="platform-pill">✓ iOS · Android · Desktop · Offline PWA</span>
        </div>
        <div class="viewport-group">
          <button type="button" :class="{ active: previewViewport === 'desktop' }" @click="previewViewport = 'desktop'">
            🖥️ {{ t('export_viewport_desktop') }}
          </button>
          <button type="button" :class="{ active: previewViewport === 'mobile' }" @click="previewViewport = 'mobile'">
            📱 {{ t('export_viewport_mobile') }}
          </button>
          <button
            v-if="previewViewport === 'mobile'"
            type="button"
            @click="mobileOrientation = mobileOrientation === 'portrait' ? 'landscape' : 'portrait'"
          >
            🔄 {{ mobileOrientation === 'portrait' ? '390×844' : '844×390' }}
          </button>
        </div>
      </div>

      <div v-if="livePreviewPayload" class="preview-stage" :class="{ mobile: previewViewport === 'mobile' }">
        <div v-if="previewViewport === 'desktop'" class="desktop-stage">
          <ViewerApp :preview-payload="livePreviewPayload" :is-embedded-preview="true" :compact-mode="false" />
        </div>
        <div v-else class="phone-stage" :class="mobileOrientation">
          <div class="phone-frame">
            <ViewerApp :preview-payload="livePreviewPayload" :is-embedded-preview="true" :compact-mode="true" />
          </div>
        </div>
      </div>

      <div v-else class="empty-stage">
        <p>{{ t('export_empty_hint') }}</p>
      </div>
    </section>

    <!-- Stage 2: Export Modal (Password, Creator & Contact Metadata) -->
    <Teleport to="body">
      <div
        v-if="exportModalTarget"
        class="export-modal-backdrop"
        @mousedown="onBackdropMouseDown"
        @click="onBackdropClick"
      >
        <div class="export-modal-card" role="dialog" aria-modal="true" @keydown.enter.prevent>
          <div class="export-modal-head">
            <h3>
              {{
                exportModalTarget === 'lgview'
                  ? '🔒 ' + t('export_share_modal_title_lgview')
                  : '🌐 ' + t('export_share_modal_title_zip')
              }}
            </h3>
            <button type="button" class="btn-mini" :disabled="isExporting" @click="closeExportModal">✕</button>
          </div>

          <div class="export-modal-body">
            <div class="form-row">
              <label>{{ t('export_share_password_label') }}</label>
              <div class="pwd-row">
                <input
                  ref="passwordInputRef"
                  v-model="exportPassword"
                  :type="showPassword ? 'text' : 'password'"
                  class="share-input"
                  :placeholder="t('export_share_password_placeholder')"
                  autocomplete="new-password"
                />
                <button type="button" class="btn-mini" :disabled="isExporting" @click="showPassword = !showPassword">
                  {{ showPassword ? '🙈' : '👁️' }}
                </button>
                <button
                  type="button"
                  class="btn-mini"
                  :disabled="isExporting"
                  @click="handleGeneratePassword"
                  :title="t('export_share_password_generate')"
                >
                  🎲
                </button>
              </div>
              <p v-if="passwordStrength !== 'empty'" class="hint-text" :class="passwordStrength">
                {{ t('export_share_password_strength_' + passwordStrength) }}
              </p>
            </div>

            <div class="modal-divider">{{ t('export_share_modal_creator_section') }}</div>

            <div class="modal-grid">
              <div class="form-row">
                <label>{{ t('export_creator_name_label') }}</label>
                <input
                  v-model="creatorName"
                  type="text"
                  class="share-input"
                  :placeholder="t('export_creator_name_placeholder')"
                />
              </div>
              <div class="form-row">
                <label>{{ t('export_share_creator_phone_label') }}</label>
                <input
                  v-model="creatorPhone"
                  type="text"
                  class="share-input"
                  :placeholder="t('export_share_creator_phone_placeholder')"
                />
              </div>
            </div>

            <div class="form-row">
              <label>{{ t('export_creator_contact_label') }}</label>
              <input
                v-model="creatorEmail"
                type="text"
                class="share-input"
                :placeholder="t('export_creator_contact_placeholder')"
              />
            </div>

            <div class="form-row">
              <label>{{ t('export_share_viewer_url_label') }}</label>
              <input v-model="viewerBaseUrl" type="url" class="share-input" />
            </div>

            <label class="checkbox-row">
              <input type="checkbox" v-model="enableFeedbackForm" />
              <span>{{ t('export_feedback_enable_label') }}</span>
            </label>

            <div v-if="modalErrorMsg" class="alert-box err">⚠️ {{ modalErrorMsg }}</div>

            <div class="export-modal-footer">
              <button type="button" class="btn-secondary-export" :disabled="isExporting" @click="closeExportModal">
                {{ t('cancel') }}
              </button>
              <button type="button" class="btn-primary-export" :disabled="isExporting" @click="confirmModalExport">
                {{ isExporting ? '⏳ …' : '🔒 ' + t('export_share_modal_confirm') }}
              </button>
            </div>
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>

<style scoped>
.share-workspace {
  display: flex;
  flex: 1;
  min-height: 0;
  height: 100%;
  background: #f8fafc;
}

.share-sidebar {
  width: 340px;
  min-width: 340px;
  background: #ffffff;
  border-right: 1px solid #e2e8f0;
  position: relative;
  display: flex;
  flex-direction: column;
  min-height: 0;
}

.share-sidebar.collapsed {
  width: 34px;
  min-width: 34px;
}

.sidebar-collapse-toggle {
  position: absolute;
  top: 10px;
  right: 8px;
  z-index: 5;
  width: 24px;
  height: 24px;
  border: 1px solid #cbd5e1;
  border-radius: 5px;
  background: #f8fafc;
  cursor: pointer;
  font-size: 11px;
}

.share-sidebar-inner {
  padding: 14px;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.share-header h2 {
  margin: 0 28px 4px 0;
  font-size: 1rem;
  color: #0f172a;
}

.share-subtitle {
  margin: 0;
  font-size: 0.78rem;
  color: #64748b;
  line-height: 1.4;
}

.share-section {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 10px;
  background: #f8fafc;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
}

.share-section-label {
  font-size: 0.78rem;
  font-weight: 700;
  color: #1e293b;
}

.form-row {
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.form-row label {
  font-size: 0.75rem;
  font-weight: 600;
  color: #475569;
}

.share-input {
  width: 100%;
  padding: 6px 8px;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  font-size: 0.82rem;
  background: #ffffff;
  box-sizing: border-box;
}

.pwd-row {
  display: flex;
  gap: 5px;
}

.btn-mini {
  padding: 5px 8px;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  background: #ffffff;
  cursor: pointer;
  font-size: 0.78rem;
}

.btn-mini.flex1 {
  flex: 1;
  text-align: left;
}

.btn-mini.danger {
  color: #dc2626;
  border-color: #fecaca;
  background: #fef2f2;
}

.btn-toggle-picker {
  padding: 5px 8px;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  background: #ffffff;
  font-size: 0.76rem;
  text-align: left;
  cursor: pointer;
}

.picker-box {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.picker-list {
  max-height: 140px;
  overflow-y: auto;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  background: #ffffff;
}

.picker-item {
  display: flex;
  justify-content: space-between;
  padding: 5px 8px;
  font-size: 0.78rem;
  cursor: pointer;
  border-bottom: 1px solid #f1f5f9;
}

.picker-item.selected {
  background: #eff6ff;
}

.checkbox-row {
  display: flex;
  align-items: flex-start;
  gap: 7px;
  font-size: 0.76rem;
  color: #334155;
  cursor: pointer;
}

.hint-text {
  margin: 0;
  font-size: 0.72rem;
  color: #64748b;
}

.hint-text.ok,
.hint-text.strong {
  color: #15803d;
  font-weight: 600;
}

.hint-text.medium {
  color: #b45309;
}

.hint-text.weak {
  color: #dc2626;
}

.privacy-legend {
  margin-top: 4px;
  padding: 6px 8px;
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-radius: 6px;
  font-size: 0.72rem;
  color: #475569;
}

.privacy-legend summary {
  cursor: pointer;
  font-weight: 600;
  color: #334155;
  user-select: none;
}

.privacy-legend-list {
  margin: 6px 0 0;
  padding-left: 16px;
  display: flex;
  flex-direction: column;
  gap: 4px;
  line-height: 1.38;
}

.roadmap-card {
  padding: 10px 12px;
  background: #fffbeb;
  border: 1px solid #fde68a;
  border-radius: 8px;
  font-size: 0.76rem;
  color: #78350f;
}

.roadmap-title {
  font-weight: 700;
  margin-bottom: 4px;
}

.roadmap-desc {
  margin: 0;
  line-height: 1.4;
}

.share-actions {
  display: flex;
  flex-direction: column;
  gap: 7px;
}

.btn-primary-export {
  padding: 10px 12px;
  background: #2563eb;
  color: #ffffff;
  border: none;
  border-radius: 8px;
  font-size: 0.85rem;
  font-weight: 700;
  cursor: pointer;
}

.btn-primary-export:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

.btn-secondary-export {
  padding: 8px 12px;
  background: #ffffff;
  color: #1e293b;
  border: 1px solid #cbd5e1;
  border-radius: 8px;
  font-size: 0.8rem;
  font-weight: 600;
  cursor: pointer;
}

.invite-action-row {
  display: flex;
  gap: 6px;
}

.invite-action-row .flex1 {
  flex: 1;
}

.btn-preview-eye {
  padding: 8px 10px;
  flex-shrink: 0;
}

.btn-preview-eye.active {
  background: #eff6ff;
  border-color: #2563eb;
  color: #1d4ed8;
}

.invite-preview-card {
  padding: 9px 10px;
  background: #f8fafc;
  border: 1px solid #cbd5e1;
  border-radius: 8px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.invite-preview-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  font-size: 0.74rem;
  font-weight: 700;
  color: #334155;
}

.invite-textarea {
  resize: vertical;
  font-family: inherit;
  font-size: 0.76rem;
  line-height: 1.42;
}

.post-save-cta {
  margin-top: 7px;
  padding-top: 7px;
  border-top: 1px solid #a7f3d0;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.post-save-cta p {
  margin: 0;
  font-size: 0.74rem;
  line-height: 1.38;
}

.post-save-actions {
  display: flex;
  gap: 5px;
}

.alert-box {
  padding: 8px 10px;
  border-radius: 6px;
  font-size: 0.76rem;
  word-break: break-word;
}

.alert-box.ok {
  background: #ecfdf5;
  border: 1px solid #a7f3d0;
  color: #065f46;
}

.alert-box.err {
  background: #fef2f2;
  border: 1px solid #fecaca;
  color: #991b1b;
}

/* Preview Pane */
.share-preview-pane {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
}

.preview-topbar {
  padding: 8px 14px;
  background: #ffffff;
  border-bottom: 1px solid #e2e8f0;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  flex-wrap: wrap;
}

.preview-info {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 0.84rem;
}

.preview-pill {
  padding: 2px 8px;
  border-radius: 999px;
  background: #eff6ff;
  color: #1d4ed8;
  font-weight: 700;
  font-size: 0.74rem;
}

.platform-pill {
  padding: 2px 8px;
  border-radius: 999px;
  background: #ecfdf5;
  color: #047857;
  font-weight: 600;
  font-size: 0.72rem;
}

.viewport-group {
  display: flex;
  gap: 5px;
}

.viewport-group button {
  padding: 5px 10px;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  background: #f8fafc;
  font-size: 0.76rem;
  font-weight: 600;
  cursor: pointer;
}

.viewport-group button.active {
  background: #2563eb;
  border-color: #2563eb;
  color: #ffffff;
}

.preview-stage {
  flex: 1;
  min-height: 0;
  position: relative;
  display: flex;
}

.preview-stage.mobile {
  align-items: center;
  justify-content: center;
  background: #e2e8f0;
  overflow: auto;
  padding: 16px;
}

.desktop-stage {
  width: 100%;
  height: 100%;
}

.phone-stage.portrait .phone-frame {
  width: 390px;
  height: 760px;
  max-height: 100%;
}

.phone-stage.landscape .phone-frame {
  width: 760px;
  height: 390px;
  max-width: 100%;
}

.phone-frame {
  border: 10px solid #0f172a;
  border-radius: 28px;
  overflow: hidden;
  background: #ffffff;
  box-shadow: 0 18px 40px rgba(15, 23, 42, 0.25);
}

.empty-stage {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  color: #64748b;
}

.export-modal-backdrop {
  position: fixed;
  inset: 0;
  background: rgba(15, 23, 42, 0.52);
  z-index: 2000;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 16px;
}

.export-modal-card {
  width: 100%;
  max-width: 500px;
  max-height: 90vh;
  background: #ffffff;
  border-radius: 12px;
  box-shadow: 0 20px 48px rgba(15, 23, 42, 0.28);
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

.export-modal-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 14px 18px;
  background: #f8fafc;
  border-bottom: 1px solid #e2e8f0;
  flex-shrink: 0;
}

.export-modal-head h3 {
  margin: 0;
  font-size: 0.96rem;
  color: #0f172a;
}

.export-modal-body {
  padding: 16px 18px;
  display: flex;
  flex-direction: column;
  gap: 11px;
  overflow-y: auto;
}

.modal-divider {
  font-size: 0.72rem;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: #64748b;
  border-top: 1px solid #e2e8f0;
  padding-top: 10px;
  margin-top: 2px;
}

.modal-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 10px;
}

.export-modal-footer {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  padding-top: 8px;
  border-top: 1px solid #e2e8f0;
}

.invite-mode-toggle {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 4px;
  background: #e2e8f0;
  padding: 3px;
  border-radius: 7px;
}

.invite-mode-btn {
  border: none;
  background: transparent;
  padding: 5px 8px;
  border-radius: 5px;
  font-size: 0.74rem;
  font-weight: 600;
  color: #475569;
  cursor: pointer;
  transition: background 0.15s, color 0.15s;
}

.invite-mode-btn.active {
  background: #ffffff;
  color: #1d4ed8;
  box-shadow: 0 1px 2px rgba(15, 23, 42, 0.08);
}

.event-recommend-box {
  display: flex;
  flex-direction: column;
  gap: 6px;
  background: #fffbeb;
  border: 1px solid #fcd34d;
  border-radius: 7px;
  padding: 8px 10px;
}

.event-recommend-box .hint-text {
  margin: 0;
}
</style>
