import { ref, computed, watch } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { timedInvoke, measureSyncPerf } from '../utils/perfDiagnostics';
import type { Person, RootAncestorConfig } from './usePersons';
import { useLineageBranches } from './useLineageBranches';
import {
  BRANCH_FILTER_UNASSIGNED,
  matchesLineageBranchFilter,
} from '../domain/lineage/branchHierarchy';
import type {
  ResearchTaskDto,
  ResearchStatsDto,
  ResearchSettings,
  ResearchScope,
  ScopeType,
  TaskStatus,
  IsolatedBranchDto,
  IsolatedBranchStatus,
  IsolatedBranchesResultDto,
} from '../types/research';

const STORAGE_KEY_SETTINGS = 'lineagegraph_research_settings';

export interface UseResearchAssistantOptions {
  persons?: () => Person[];
  rootAncestors?: () => RootAncestorConfig[];
  locale?: () => string;
  isActiveView?: () => boolean;
}

export function useResearchAssistant(
  activeProbandId: () => string | null,
  selectedPersonId: () => string | null,
  options?: UseResearchAssistantOptions
) {
  const tasks = ref<ResearchTaskDto[]>([]);
  const isLoading = ref<boolean>(false);
  const error = ref<string | null>(null);

  // Isolated Branches state
  const isolatedBranchesData = ref<IsolatedBranchesResultDto | null>(null);
  const isLoadingBranches = ref<boolean>(false);
  const errorBranches = ref<string | null>(null);

  // Filter & Scope state
  const scopeType = ref<ScopeType>('all');
  const scopePersonIds = ref<string[]>([]);
  const scopeLabel = ref<string | null>(null);
  const selectedGapType = ref<string>('all');
  const selectedStatus = ref<string>('all');
  const selectedBranchId = ref<string>('all');
  const includeSubBranches = ref<boolean>(true);
  const searchQuery = ref<string>('');
  const sortBy = ref<'priority' | 'name' | 'generation'>('priority');

  const isProbandScope = computed(() => {
    const st = String(scopeType.value);
    return st === 'proband_ancestors' || st === 'proband_descendants' || st === 'proband';
  });

  const { useResolvedBranchIndex } = useLineageBranches();
  const resolvedBranchIndex = useResolvedBranchIndex(() => {
    const pid = activeProbandId();
    const roots = options?.rootAncestors ? options.rootAncestors() : [];
    const rootCfg = pid ? roots.find(r => r.person_id === pid) : null;
    return {
      rootPersonId: pid,
      persons: options?.persons ? options.persons() : [],
      startCode: rootCfg?.starting_code || '1',
      locale: options?.locale ? options.locale() : 'de',
    };
  });

  watch([activeProbandId, scopeType], () => {
    selectedBranchId.value = 'all';
    includeSubBranches.value = true;
  });

  watch(resolvedBranchIndex, idx => {
    if (
      selectedBranchId.value !== 'all' &&
      selectedBranchId.value !== BRANCH_FILTER_UNASSIGNED &&
      !idx?.branchById.has(selectedBranchId.value)
    ) {
      selectedBranchId.value = 'all';
    }
  });

  // Load persistent settings or fallback to sensible defaults
  const settings = ref<ResearchSettings>({
    max_age_years: 110,
    child_gap_years: 3.5,
  });

  try {
    const raw = localStorage.getItem(STORAGE_KEY_SETTINGS);
    if (raw) {
      const parsed = JSON.parse(raw);
      if (typeof parsed.max_age_years === 'number') settings.value.max_age_years = parsed.max_age_years;
      if (typeof parsed.child_gap_years === 'number') settings.value.child_gap_years = parsed.child_gap_years;
    }
  } catch (e) {
    console.warn('Could not parse stored research settings:', e);
  }

  const saveSettings = (newSettings: ResearchSettings) => {
    settings.value = { ...settings.value, ...newSettings };
    try {
      localStorage.setItem(STORAGE_KEY_SETTINGS, JSON.stringify(settings.value));
    } catch (e) {
      console.warn('Could not persist research settings:', e);
    }
    loadTasks();
  };

  const loadTasks = async () => {
    isLoading.value = true;
    error.value = null;

    try {
      const scope: ResearchScope = {
        scope_type: scopeType.value,
        proband_id: activeProbandId(),
        person_id: selectedPersonId(),
        person_ids: scopeType.value === 'person_ids' ? scopePersonIds.value : null,
      };

      const result = await timedInvoke<ResearchTaskDto[]>(
        'analyze_research_gaps',
        {
          scope,
          settings: settings.value,
        },
        { scope_type: String(scopeType.value) }
      );

      tasks.value = result;
    } catch (err: any) {
      console.error('Failed to analyze research gaps:', err);
      error.value = err?.toString() || 'Fehler beim Ermitteln der Recherche-Lücken';
    } finally {
      isLoading.value = false;
    }
  };

  const updateTask = async (
    task: ResearchTaskDto,
    newStatus: TaskStatus,
    newNotes?: string | null
  ) => {
    try {
      const notesToSave = newNotes !== undefined ? newNotes : task.notes;

      await invoke('update_research_task_status', {
        taskId: task.id,
        personId: task.person_id,
        gapType: task.gap_type,
        contextJson: task.context_json,
        status: newStatus,
        notes: notesToSave,
        priorityScore: task.priority_score,
      });

      task.status = newStatus;
      if (newNotes !== undefined) {
        task.notes = newNotes;
      }
      task.updated_at = new Date().toISOString();
    } catch (err: any) {
      console.error('Failed to update task status:', err);
      error.value = err?.toString() || 'Fehler beim Aktualisieren der Aufgabe';
    }
  };

  const stats = computed<ResearchStatsDto>(() => {
    const list = tasks.value;
    let openCount = 0;
    let inProgressCount = 0;
    let completedCount = 0;
    let ignoredCount = 0;
    let missingParentsCount = 0;
    let missingDeathCount = 0;
    let missingPlaceCount = 0;
    let childGapCount = 0;

    for (const t of list) {
      if (t.status === 'open') openCount++;
      else if (t.status === 'in_progress') inProgressCount++;
      else if (t.status === 'completed') completedCount++;
      else if (t.status === 'ignored') ignoredCount++;

      if (t.gap_type === 'MISSING_PARENTS') missingParentsCount++;
      else if (t.gap_type === 'MISSING_DEATH') missingDeathCount++;
      else if (t.gap_type === 'MISSING_PLACE') missingPlaceCount++;
      else if (t.gap_type === 'CHILD_GAP') childGapCount++;
    }

    return {
      total_gaps: list.length,
      open_count: openCount,
      in_progress_count: inProgressCount,
      completed_count: completedCount,
      ignored_count: ignoredCount,
      missing_parents_count: missingParentsCount,
      missing_death_count: missingDeathCount,
      missing_place_count: missingPlaceCount,
      child_gap_count: childGapCount,
    };
  });

  const filteredTasks = computed(() =>
    measureSyncPerf(
      'research.filterTasks',
      () => {
        let list = tasks.value;

        // Filter Lineage Branch (bei Probanden-Scope & gesetztem activeProbandId)
        if (
          isProbandScope.value &&
          activeProbandId() &&
          selectedBranchId.value !== 'all' &&
          resolvedBranchIndex.value
        ) {
          const idx = resolvedBranchIndex.value;
          const bId = selectedBranchId.value;
          const incSub = includeSubBranches.value;
          list = list.filter((t) => matchesLineageBranchFilter(t.person_id, idx, bId, incSub));
        }

        // Filter Gap Type
        if (selectedGapType.value !== 'all') {
          list = list.filter((t) => t.gap_type === selectedGapType.value);
        }

        // Filter Status
        if (selectedStatus.value !== 'all') {
          list = list.filter((t) => t.status === selectedStatus.value);
        }

        // Filter Search Query
        if (searchQuery.value.trim()) {
          const q = searchQuery.value.trim().toLowerCase();
          list = list.filter(
            (t) =>
              t.person_name.toLowerCase().includes(q) ||
              t.title.toLowerCase().includes(q) ||
              t.description.toLowerCase().includes(q) ||
              (t.proband_code && t.proband_code.toLowerCase().includes(q)) ||
              (t.notes && t.notes.toLowerCase().includes(q)) ||
              (t.person_birth_place && t.person_birth_place.toLowerCase().includes(q)) ||
              (t.person_death_place && t.person_death_place.toLowerCase().includes(q))
          );
        }

        // Sorting
        return [...list].sort((a, b) => {
          if (sortBy.value === 'priority') {
            // First sort by status urgency (in_progress, open, completed, ignored)
            const statusOrder: Record<string, number> = { in_progress: 0, open: 1, completed: 2, ignored: 3 };
            const orderDiff = (statusOrder[a.status] ?? 4) - (statusOrder[b.status] ?? 4);
            if (orderDiff !== 0) return orderDiff;
            return b.priority_score - a.priority_score;
          } else if (sortBy.value === 'name') {
            return a.person_name.localeCompare(b.person_name);
          } else if (sortBy.value === 'generation') {
            return (a.generation ?? 999) - (b.generation ?? 999);
          }
          return 0;
        });
      },
      tasks.value.length
    )
  );

  const loadIsolatedBranches = async () => {
    isLoadingBranches.value = true;
    errorBranches.value = null;
    try {
      const result = await timedInvoke<IsolatedBranchesResultDto>('get_isolated_branches', {
        activeProbandId: activeProbandId() || null,
      });
      isolatedBranchesData.value = result;
    } catch (err: any) {
      console.error('Failed to get isolated branches:', err);
      errorBranches.value = err?.toString() || 'Fehler beim Laden der isolierten Zweige';
    } finally {
      isLoadingBranches.value = false;
    }
  };

  const updateIsolatedBranchState = async (
    branch: IsolatedBranchDto,
    newStatus: IsolatedBranchStatus,
    newNotes?: string | null
  ) => {
    try {
      const notesToSave = newNotes !== undefined ? newNotes : branch.notes;
      await invoke('update_isolated_branch_state', {
        anchorPersonId: branch.anchor_person_id,
        memberPersonIds: branch.persons.map(p => p.id),
        status: newStatus,
        notes: notesToSave,
      });
      branch.status = newStatus;
      branch.notes = notesToSave?.trim() ? notesToSave.trim() : null;
      if (isolatedBranchesData.value) {
        isolatedBranchesData.value.ignored_or_separate_count = isolatedBranchesData.value.branches.filter(
          b => !b.is_configured_tree && (b.status === 'ignored' || b.status === 'separate')
        ).length;
      }
    } catch (err: any) {
      console.error('Failed to update isolated branch state:', err);
      errorBranches.value = err?.toString() || 'Fehler beim Speichern des Zweig-Status';
    }
  };

  const setPersonIdsScope = (ids: string[], label: string) => {
    scopePersonIds.value = [...ids];
    scopeLabel.value = label;
    scopeType.value = 'person_ids';
    loadTasks();
  };

  const clearPersonIdsScope = () => {
    scopePersonIds.value = [];
    scopeLabel.value = null;
    if (scopeType.value === 'person_ids') {
      scopeType.value = 'all';
    }
  };

  const isViewActive = () => (options?.isActiveView ? options.isActiveView() : true);
  const isPersonScoped = (st: ScopeType) =>
    st === 'single_person' || st === 'person_ancestors' || st === 'person_descendants';

  // Nur neu laden, wenn der Forschungsassistent aktiv sichtbar ist (verhindert unnötige Hintergrund-IPC-Last)
  watch([scopeType, activeProbandId], () => {
    if (scopeType.value !== 'person_ids') {
      scopePersonIds.value = [];
      scopeLabel.value = null;
    }
    if (isViewActive()) {
      loadTasks();
    }
  });

  watch(selectedPersonId, () => {
    if (isViewActive() && isPersonScoped(scopeType.value)) {
      loadTasks();
    }
  });

  watch(activeProbandId, () => {
    if (isViewActive() && isolatedBranchesData.value !== null) {
      loadIsolatedBranches();
    } else {
      isolatedBranchesData.value = null;
    }
  });

  return {
    tasks,
    stats,
    isLoading,
    error,
    scopeType,
    scopePersonIds,
    scopeLabel,
    setPersonIdsScope,
    clearPersonIdsScope,
    selectedGapType,
    selectedStatus,
    selectedBranchId,
    includeSubBranches,
    resolvedBranchIndex,
    searchQuery,
    sortBy,
    settings,
    saveSettings,
    filteredTasks,
    loadTasks,
    updateTask,
    isolatedBranchesData,
    isLoadingBranches,
    errorBranches,
    loadIsolatedBranches,
    updateIsolatedBranchState,
  };
}
