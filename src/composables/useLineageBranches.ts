import { computed, ref, type ComputedRef } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import type { Person } from './usePersons';
import type { LineagePolicy } from '../domain/design/sceneTypes';
import type { SupportedLocale } from '../locales/registry';
import {
  resolveLineageBranchIndex,
  type LineageBranch,
  type LineageBranchIndex,
  type LineageBranchInput,
} from '../domain/lineage/branchHierarchy';

const allLineageBranches = ref<LineageBranch[]>([]);
const isLoadingLineageBranches = ref(false);
const lineageBranchError = ref('');

export function useLineageBranches() {
  async function loadLineageBranches(): Promise<LineageBranch[]> {
    try {
      isLoadingLineageBranches.value = true;
      lineageBranchError.value = '';
      const result = await invoke<LineageBranch[]>('get_lineage_branches', {
        rootPersonId: null,
      });
      allLineageBranches.value = result || [];
      return allLineageBranches.value;
    } catch (e) {
      lineageBranchError.value = String(e);
      return allLineageBranches.value;
    } finally {
      isLoadingLineageBranches.value = false;
    }
  }

  function clearLineageBranches() {
    allLineageBranches.value = [];
    lineageBranchError.value = '';
  }

  async function upsertLineageBranch(input: LineageBranchInput): Promise<LineageBranch | null> {
    try {
      lineageBranchError.value = '';
      const saved = await invoke<LineageBranch>('upsert_lineage_branch', {
        input: {
          id: input.id ?? null,
          root_person_id: input.root_person_id,
          anchor_person_id: input.anchor_person_id,
          name: (input.name || '').trim(),
          short_code: (input.short_code || '').trim(),
          color: (input.color || '').trim(),
          notes: (input.notes || '').trim(),
        },
      });
      const idx = allLineageBranches.value.findIndex(
        b =>
          b.id === saved.id ||
          (b.root_person_id === saved.root_person_id &&
            b.anchor_person_id === saved.anchor_person_id)
      );
      if (idx >= 0) {
        const next = [...allLineageBranches.value];
        next[idx] = saved;
        allLineageBranches.value = next;
      } else {
        allLineageBranches.value = [...allLineageBranches.value, saved];
      }
      return saved;
    } catch (e) {
      lineageBranchError.value = String(e);
      throw e;
    }
  }

  async function deleteLineageBranch(id: string): Promise<void> {
    try {
      lineageBranchError.value = '';
      await invoke('delete_lineage_branch', { id });
      allLineageBranches.value = allLineageBranches.value.filter(b => b.id !== id);
    } catch (e) {
      lineageBranchError.value = String(e);
      throw e;
    }
  }

  async function bulkCreateLineageBranches(
    rootPersonId: string,
    anchorPersonIds: string[]
  ): Promise<LineageBranch[]> {
    try {
      lineageBranchError.value = '';
      const updatedForRoot = await invoke<LineageBranch[]>('bulk_create_lineage_branches', {
        input: {
          root_person_id: rootPersonId,
          anchor_person_ids: anchorPersonIds,
        },
      });
      const others = allLineageBranches.value.filter(b => b.root_person_id !== rootPersonId);
      allLineageBranches.value = [...others, ...updatedForRoot];
      return updatedForRoot;
    } catch (e) {
      lineageBranchError.value = String(e);
      throw e;
    }
  }

  async function cleanupOrphanedLineageBranches(
    rootPersonId?: string | null,
    branchIds?: string[] | null
  ): Promise<number> {
    try {
      lineageBranchError.value = '';
      const removed = await invoke<number>('cleanup_orphaned_lineage_branches', {
        rootPersonId: rootPersonId ?? null,
        branchIds: branchIds ?? null,
      });
      await loadLineageBranches();
      return removed;
    } catch (e) {
      lineageBranchError.value = String(e);
      throw e;
    }
  }

  function getBranchesForRoot(rootPersonId: string): LineageBranch[] {
    return allLineageBranches.value.filter(b => b.root_person_id === rootPersonId);
  }

  function countBranchesForRoot(rootPersonId: string): number {
    let count = 0;
    for (const b of allLineageBranches.value) {
      if (b.root_person_id === rootPersonId) count++;
    }
    return count;
  }

  function getOrphanedBranches(validRootIds: Set<string>): LineageBranch[] {
    return allLineageBranches.value.filter(b => !validRootIds.has(b.root_person_id));
  }

  function useResolvedBranchIndex(
    getOptions: () => {
      rootPersonId: string | null | undefined;
      lineagePolicy?: LineagePolicy;
      persons: Person[];
      startCode?: string | null;
      locale?: SupportedLocale | string;
    }
  ): ComputedRef<LineageBranchIndex | null> {
    return computed(() => {
      const opts = getOptions();
      const rootId = (opts.rootPersonId || '').trim();
      if (!rootId) return null;
      return resolveLineageBranchIndex({
        rootPersonId: rootId,
        lineagePolicy: opts.lineagePolicy || 'patrilinear',
        persons: opts.persons,
        branches: allLineageBranches.value,
        startCode: opts.startCode,
        locale: opts.locale || 'de',
      });
    });
  }

  return {
    allLineageBranches,
    isLoadingLineageBranches,
    lineageBranchError,
    loadLineageBranches,
    clearLineageBranches,
    upsertLineageBranch,
    deleteLineageBranch,
    bulkCreateLineageBranches,
    cleanupOrphanedLineageBranches,
    getBranchesForRoot,
    countBranchesForRoot,
    getOrphanedBranches,
    useResolvedBranchIndex,
  };
}
