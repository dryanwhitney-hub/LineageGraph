import { computed, ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { AiPrivacyMode } from '../domain/design/aiLayoutContract';

export interface CuratedLocalModelDto {
  id: string;
  familyId: string;
  familyName: string;
  variantLabel: string;
  displayName: string;
  provider: string;
  region: string;
  originCode: string;
  parameters: string;
  sizeGb: number;
  minVramGb: number;
  supportsVision: boolean;
  tier: 'high' | 'medium' | 'compact';
  fitsVram: boolean;
  fitsDisk: boolean;
  recommended: boolean;
  description: string;
}

export interface LocalAiHardwareReport {
  gpuName: string;
  gpuVramGb: number;
  gpuDetectionMethod: string;
  totalRamGb: number;
  availableRamGb: number;
  cpuCores: number;
  freeDiskGb: number;
  modelStorageHint: string;
  hardwareTier: 'high' | 'medium' | 'compact' | 'cpu_only';
  canRunLocalSmoothly: boolean;
  recommendedModelId: string | null;
  diskWarning: string | null;
  curatedModels: CuratedLocalModelDto[];
}

export interface LocalInstalledModel {
  id: string;
  sizeGb?: number | null;
  family?: string | null;
  supportsVision?: boolean;
  originCode?: string | null;
}

export function matchesModelTag(a: string, b: string): boolean {
  const norm = (s: string) => s.trim().toLowerCase().replace(/:latest$/, '');
  return norm(a) === norm(b);
}

export interface LocalAiEngineStatus {
  reachable: boolean;
  endpointUrl: string;
  engineKind: 'ollama' | 'none';
  ollamaCliInstalled: boolean;
  ollamaVersion?: string | null;
  installedModels: LocalInstalledModel[];
  error?: string | null;
}

export interface LocalAiPullProgressPayload {
  modelId: string;
  status: string;
  completed: number;
  total: number;
  percent: number;
  done: boolean;
  cancelled: boolean;
}

const DEFAULT_OLLAMA_ENDPOINT = 'http://127.0.0.1:11434';
const STORAGE_ENDPOINT_KEY = 'lineagegraph_local_ai_endpoint';
const STORAGE_MODEL_KEY = 'lineagegraph_local_ai_model';
const STORAGE_PRIVACY_KEY = 'lineagegraph_local_ai_privacy';

function readStored(key: string, fallback: string): string {
  try {
    return localStorage.getItem(key) || fallback;
  } catch {
    return fallback;
  }
}

function readInitialOllamaEndpoint(): string {
  const raw = readStored(STORAGE_ENDPOINT_KEY, DEFAULT_OLLAMA_ENDPOINT).trim();
  if (!raw || raw === 'http://127.0.0.1:1234' || raw === 'http://localhost:1234') {
    try {
      localStorage.setItem(STORAGE_ENDPOINT_KEY, DEFAULT_OLLAMA_ENDPOINT);
    } catch {}
    return DEFAULT_OLLAMA_ENDPOINT;
  }
  return raw;
}

const endpointUrl = ref<string>(readInitialOllamaEndpoint());
const selectedModelId = ref<string>(readStored(STORAGE_MODEL_KEY, ''));
const localPrivacyMode = ref<AiPrivacyMode>(
  readStored(STORAGE_PRIVACY_KEY, 'zero_pii') === 'local_full' ? 'local_full' : 'zero_pii'
);

const hardwareReport = ref<LocalAiHardwareReport | null>(null);
const engineStatus = ref<LocalAiEngineStatus | null>(null);
const isDetectingHardware = ref(false);
const isCheckingEngine = ref(false);
const isEngineActionBusy = ref(false);
const isPullingModel = ref(false);
const pullProgress = ref<LocalAiPullProgressPayload | null>(null);
const localAiFeedback = ref<string>('');
const localAiError = ref<string>('');

export function useLocalAiSettings() {
  function setEndpointUrl(next: string) {
    endpointUrl.value = next.trim();
    try {
      localStorage.setItem(STORAGE_ENDPOINT_KEY, endpointUrl.value);
    } catch {}
  }

  function setSelectedModelId(next: string) {
    selectedModelId.value = next.trim();
    try {
      localStorage.setItem(STORAGE_MODEL_KEY, selectedModelId.value);
    } catch {}
  }

  function setLocalPrivacyMode(next: AiPrivacyMode) {
    localPrivacyMode.value = next;
    try {
      localStorage.setItem(STORAGE_PRIVACY_KEY, next);
    } catch {}
  }

  const isLocalAiReady = computed<boolean>(() => {
    const st = engineStatus.value;
    if (!st?.reachable) return false;
    if (st.installedModels.length === 0) return false;
    return Boolean(selectedModelId.value || st.installedModels[0]?.id);
  });

  const effectiveModelId = computed<string>(() => {
    const installed = engineStatus.value?.installedModels || [];
    if (selectedModelId.value && installed.some(m => m.id === selectedModelId.value)) {
      return selectedModelId.value;
    }
    return installed[0]?.id || selectedModelId.value || '';
  });

  async function detectHardware(): Promise<LocalAiHardwareReport | null> {
    isDetectingHardware.value = true;
    localAiError.value = '';
    try {
      const rep = await invoke<LocalAiHardwareReport>('detect_local_ai_hardware');
      hardwareReport.value = rep;
      return rep;
    } catch (err) {
      localAiError.value = String(err);
      return null;
    } finally {
      isDetectingHardware.value = false;
    }
  }

  async function checkEngine(): Promise<LocalAiEngineStatus | null> {
    isCheckingEngine.value = true;
    localAiError.value = '';
    try {
      const st = await invoke<LocalAiEngineStatus>('check_local_ai_engine', {
        endpointUrl: endpointUrl.value,
      });
      engineStatus.value = st;
      if (st.reachable && st.installedModels.length > 0) {
        const hasCurrent = st.installedModels.some(m => m.id === selectedModelId.value);
        if (!hasCurrent) {
          setSelectedModelId(st.installedModels[0].id);
        }
      }
      return st;
    } catch (err) {
      engineStatus.value = {
        reachable: false,
        endpointUrl: endpointUrl.value,
        engineKind: 'none',
        ollamaCliInstalled: false,
        installedModels: [],
        error: String(err),
      };
      localAiError.value = String(err);
      return null;
    } finally {
      isCheckingEngine.value = false;
    }
  }

  async function runEngineAction(action: 'start_ollama' | 'install_ollama_winget'): Promise<boolean> {
    isEngineActionBusy.value = true;
    localAiFeedback.value = '';
    localAiError.value = '';
    try {
      const msg = await invoke<string>('install_or_start_local_ai_engine', { action });
      localAiFeedback.value = msg;
      await checkEngine();
      return true;
    } catch (err) {
      localAiError.value = String(err);
      return false;
    } finally {
      isEngineActionBusy.value = false;
    }
  }

  async function pullModel(modelId: string): Promise<boolean> {
    if (isPullingModel.value) return false;
    isPullingModel.value = true;
    localAiFeedback.value = '';
    localAiError.value = '';
    pullProgress.value = {
      modelId,
      status: 'Verbinde…',
      completed: 0,
      total: 0,
      percent: 0,
      done: false,
      cancelled: false,
    };

    let unlisten: UnlistenFn | null = null;
    try {
      unlisten = await listen<LocalAiPullProgressPayload>('local-ai-pull-progress', event => {
        pullProgress.value = event.payload;
      });
      const msg = await invoke<string>('pull_local_ai_model', {
        endpointUrl: endpointUrl.value,
        modelId,
      });
      localAiFeedback.value = msg;
      setSelectedModelId(modelId);
      await checkEngine();
      await detectHardware();
      return true;
    } catch (err) {
      localAiError.value = String(err);
      return false;
    } finally {
      if (unlisten) unlisten();
      isPullingModel.value = false;
    }
  }

  async function cancelPull(): Promise<void> {
    try {
      await invoke('cancel_local_ai_pull');
    } catch {}
  }

  async function deleteModel(modelId: string): Promise<boolean> {
    isEngineActionBusy.value = true;
    localAiFeedback.value = '';
    localAiError.value = '';
    try {
      const msg = await invoke<string>('delete_local_ai_model', {
        endpointUrl: endpointUrl.value,
        modelId,
      });
      localAiFeedback.value = msg;
      const st = await checkEngine();
      if (st?.reachable) {
        if (st.installedModels.length === 0) {
          setSelectedModelId('');
        } else if (matchesModelTag(selectedModelId.value, modelId)) {
          setSelectedModelId(st.installedModels[0].id);
        }
      }
      await detectHardware();
      return true;
    } catch (err) {
      localAiError.value = String(err);
      return false;
    } finally {
      isEngineActionBusy.value = false;
    }
  }

  return {
    endpointUrl,
    selectedModelId,
    localPrivacyMode,
    hardwareReport,
    engineStatus,
    isDetectingHardware,
    isCheckingEngine,
    isEngineActionBusy,
    isPullingModel,
    pullProgress,
    localAiFeedback,
    localAiError,
    isLocalAiReady,
    effectiveModelId,
    setEndpointUrl,
    setSelectedModelId,
    setLocalPrivacyMode,
    detectHardware,
    checkEngine,
    runEngineAction,
    pullModel,
    cancelPull,
    deleteModel,
  };
}
