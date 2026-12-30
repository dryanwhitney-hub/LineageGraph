import { ref, computed, watch, type Ref } from 'vue';
import type { Person, RootAncestorConfig } from './usePersons';
import {
  buildDesktopPartnerCodeMap,
  type PartnerCodeIndex,
} from '../domain/lineage/partnerCodes';
import { centerTreeOnPerson } from '../components/tree/TreeCanvasView.vue';
import { measureSyncPerf } from '../utils/perfDiagnostics';

export interface PersonGraphIndex {
  byId: Map<string, Person>;
  childrenByParentId: Map<string, string[]>;
  spousesAndCoParentsById: Map<string, Set<string>>;
}

export interface ProbandPathIndex {
  partnerCodeIndex: PartnerCodeIndex;
  personByHenryCode: Map<string, Person>;
  childrenByParentHenryCode: Map<string, string[]>;
  searchEntries: Array<{
    person: Person;
    idLower: string;
    surnameLower: string;
    givenLower: string;
    henryLower: string;
    partnerAliasesLower: string[];
    hasActiveProband: boolean;
  }>;
}

export function getParentHenryCode(hCode: string, startCode: string): string | null {
  if (!hCode || hCode === startCode || hCode.length <= startCode.length) return null;
  const xMatch = hCode.match(/^(.*?)X\d+$/);
  if (xMatch && xMatch[1].length >= startCode.length) {
    return xMatch[1];
  }
  return hCode.slice(0, -1);
}

export function buildPersonGraphIndex(allPersons: Person[]): PersonGraphIndex {
  const byId = new Map<string, Person>();
  const childrenByParentId = new Map<string, string[]>();
  const spousesAndCoParentsById = new Map<string, Set<string>>();

  const addSpouseLink = (aId: string, bId: string) => {
    if (!aId || !bId || aId === bId) return;
    let setA = spousesAndCoParentsById.get(aId);
    if (!setA) {
      setA = new Set<string>();
      spousesAndCoParentsById.set(aId, setA);
    }
    setA.add(bId);

    let setB = spousesAndCoParentsById.get(bId);
    if (!setB) {
      setB = new Set<string>();
      spousesAndCoParentsById.set(bId, setB);
    }
    setB.add(aId);
  };

  for (let i = 0; i < allPersons.length; i++) {
    const p = allPersons[i];
    byId.set(p.id, p);

    const pIds = p.parent_ids;
    for (let j = 0; j < pIds.length; j++) {
      const parentId = pIds[j];
      let kids = childrenByParentId.get(parentId);
      if (!kids) {
        kids = [];
        childrenByParentId.set(parentId, kids);
      }
      kids.push(p.id);
    }
    if (pIds.length > 1) {
      for (let a = 0; a < pIds.length; a++) {
        for (let b = a + 1; b < pIds.length; b++) {
          addSpouseLink(pIds[a], pIds[b]);
        }
      }
    }

    const spouses = p.spouses;
    for (let j = 0; j < spouses.length; j++) {
      addSpouseLink(p.id, spouses[j].id);
    }
  }

  return { byId, childrenByParentId, spousesAndCoParentsById };
}

export function getTreeAncestorChain(
  person: Person,
  allPersons: Person[],
  pid: string,
  startCode: string,
  personByHenryCode?: Map<string, Person>
): Person[] {
  let henryMap = personByHenryCode;
  if (!henryMap) {
    henryMap = new Map<string, Person>();
    for (let i = 0; i < allPersons.length; i++) {
      const p = allPersons[i];
      const hc = p.proband_data[pid]?.henry_code;
      if (hc) henryMap.set(hc, p);
    }
  }

  const chain: Person[] = [person];
  const visitedCodes = new Set<string>();
  let currCode = person.proband_data[pid]?.henry_code;
  while (currCode && !visitedCodes.has(currCode)) {
    visitedCodes.add(currCode);
    const parentCode = getParentHenryCode(currCode, startCode);
    if (!parentCode) break;
    const parent = henryMap.get(parentCode);
    if (!parent) break;
    chain.push(parent);
    currCode = parentCode;
  }
  return chain;
}

// Erstellt per Breitensuche (BFS) eine Map aller Vorfahren einer Person (ancestorId -> kürzeste Kette [person, ..., ancestor])
export function buildAncestorPathsMap(
  startPerson: Person,
  allPersons: Person[],
  graphIndex?: PersonGraphIndex
): Map<string, Person[]> {
  const byId = graphIndex?.byId ?? buildPersonGraphIndex(allPersons).byId;
  const map = new Map<string, Person[]>();
  const queue: { person: Person; chain: Person[] }[] = [
    { person: startPerson, chain: [startPerson] },
  ];
  map.set(startPerson.id, [startPerson]);

  let head = 0;
  while (head < queue.length) {
    const current = queue[head++];
    const parentIds = current.person.parent_ids;
    for (let i = 0; i < parentIds.length; i++) {
      const parentId = parentIds[i];
      if (!map.has(parentId)) {
        const parentObj = byId.get(parentId);
        if (parentObj) {
          const nextChain = [...current.chain, parentObj];
          map.set(parentId, nextChain);
          queue.push({ person: parentObj, chain: nextChain });
        }
      }
    }
  }
  return map;
}

// Findet per Breitensuche (BFS) in O(N + E) den kürzesten Pfad zwischen zwei Personen
// unter Einbeziehung von Eltern-, Kind- und Ehepartner-/Co-Eltern-Verbindungen.
export function findShortestPathWithSpouses(
  personA: Person,
  personB: Person,
  allPersons: Person[],
  pid: string | null,
  startCode: string,
  graphIndex?: PersonGraphIndex,
  probandIndex?: Pick<ProbandPathIndex, 'personByHenryCode' | 'childrenByParentHenryCode'>
): Person[] {
  if (personA.id === personB.id) return [personA];

  const g = graphIndex ?? buildPersonGraphIndex(allPersons);
  const { byId, childrenByParentId, spousesAndCoParentsById } = g;

  let personByHenryCode = probandIndex?.personByHenryCode;
  let childrenByParentHenryCode = probandIndex?.childrenByParentHenryCode;
  if (pid && (!personByHenryCode || !childrenByParentHenryCode)) {
    personByHenryCode = new Map<string, Person>();
    childrenByParentHenryCode = new Map<string, string[]>();
    for (let i = 0; i < allPersons.length; i++) {
      const p = allPersons[i];
      const hc = p.proband_data[pid]?.henry_code;
      if (hc) {
        personByHenryCode.set(hc, p);
        const parentHc = getParentHenryCode(hc, startCode);
        if (parentHc) {
          let kids = childrenByParentHenryCode.get(parentHc);
          if (!kids) {
            kids = [];
            childrenByParentHenryCode.set(parentHc, kids);
          }
          kids.push(p.id);
        }
      }
    }
  }

  const visited = new Set<string>([personA.id]);
  const prevById = new Map<string, string>();
  const queue: string[] = [personA.id];

  const reconstructPath = (endId: string): Person[] => {
    const rev: Person[] = [];
    let cur: string | undefined = endId;
    while (cur !== undefined) {
      const obj = byId.get(cur);
      if (obj) rev.push(obj);
      cur = prevById.get(cur);
    }
    rev.reverse();
    return rev;
  };

  let head = 0;
  while (head < queue.length) {
    const uId = queue[head++];
    const u = byId.get(uId);
    if (!u) continue;

    if (uId === personB.id) {
      return reconstructPath(uId);
    }

    const tryVisit = (nId: string): Person[] | null => {
      if (visited.has(nId) || !byId.has(nId)) return null;
      visited.add(nId);
      prevById.set(nId, uId);
      if (nId === personB.id) {
        return reconstructPath(nId);
      }
      queue.push(nId);
      return null;
    };

    // 1. Eltern
    const pIds = u.parent_ids;
    for (let i = 0; i < pIds.length; i++) {
      const found = tryVisit(pIds[i]);
      if (found) return found;
    }
    if (pid && personByHenryCode) {
      const uCode = u.proband_data[pid]?.henry_code;
      if (uCode) {
        const pCode = getParentHenryCode(uCode, startCode);
        if (pCode) {
          const hp = personByHenryCode.get(pCode);
          if (hp) {
            const found = tryVisit(hp.id);
            if (found) return found;
          }
        }
      }
    }

    // 2. Kinder
    const directChildren = childrenByParentId.get(uId);
    if (directChildren) {
      for (let i = 0; i < directChildren.length; i++) {
        const found = tryVisit(directChildren[i]);
        if (found) return found;
      }
    }
    if (pid && childrenByParentHenryCode) {
      const uCode = u.proband_data[pid]?.henry_code;
      if (uCode) {
        const henryChildren = childrenByParentHenryCode.get(uCode);
        if (henryChildren) {
          for (let i = 0; i < henryChildren.length; i++) {
            const found = tryVisit(henryChildren[i]);
            if (found) return found;
          }
        }
      }
    }

    // 3. Ehepartner & Co-Elternteile
    const spouses = spousesAndCoParentsById.get(uId);
    if (spouses) {
      for (const spId of spouses) {
        const found = tryVisit(spId);
        if (found) return found;
      }
    }
  }

  return [];
}

export function isParentChildStep(
  parentCandidate: Person,
  childCandidate: Person,
  pid: string | null,
  startCode: string
): boolean {
  if (childCandidate.parent_ids.includes(parentCandidate.id)) return true;
  if (pid) {
    const pCode = parentCandidate.proband_data[pid]?.henry_code;
    const cCode = childCandidate.proband_data[pid]?.henry_code;
    if (pCode && cCode && getParentHenryCode(cCode, startCode) === pCode) return true;
  }
  return false;
}

export function areSpousesOrCoParents(
  a: Person,
  b: Person,
  allPersons: Person[],
  graphIndex?: PersonGraphIndex
): boolean {
  if (graphIndex) {
    return Boolean(graphIndex.spousesAndCoParentsById.get(a.id)?.has(b.id));
  }
  if (a.spouses.some(s => s.id === b.id) || b.spouses.some(s => s.id === a.id)) return true;
  return allPersons.some(c => c.parent_ids.includes(a.id) && c.parent_ids.includes(b.id));
}

export interface UseShortestPathOptions {
  persons: Ref<Person[]>;
  selectedPerson: Ref<Person | null>;
  activeProbandTab: Ref<string | null>;
  getActiveStartCode: () => string;
  currentView: Ref<'table' | 'tree' | 'design' | 'export' | 'research' | 'stats'>;
  currentTreeRootId: Ref<string | null>;
  freeInitialRootId: Ref<string | null>;
  pan: Ref<{ x: number; y: number }>;
  expandedNodes: Ref<Map<string, boolean>>;
  expandedSideNodes: Ref<Map<string, { spouses: boolean; parents: boolean }>>;
  expandedFromChildMap: Ref<Map<string, string>>;
  rootAncestors?: Ref<RootAncestorConfig[]>;
  setProbandTab?: (probandId: string | null) => void;
}

export function useShortestPath(options: UseShortestPathOptions) {
  const {
    persons,
    selectedPerson,
    activeProbandTab,
    getActiveStartCode,
    currentView,
    currentTreeRootId,
    freeInitialRootId,
    pan,
    expandedNodes,
    expandedSideNodes,
    expandedFromChildMap,
    rootAncestors,
    setProbandTab,
  } = options;

  const activePartnerPath = ref<Person[]>([]);
  const highlightedPathIds = computed<Set<string>>(
    () => new Set(activePartnerPath.value.map(p => p.id))
  );
  const shortestPathIncludeSpouses = ref<boolean>(false);
  const shortestPathEndpoints = ref<{ aId: string; bId: string } | null>(null);
  const shortestPathSearchQuery = ref<string>('');

  // Memoizierter Graph-Index: wird nur bei Änderung der Personenliste neu aufgebaut
  const personGraphIndex = computed<PersonGraphIndex>(() =>
    measureSyncPerf(
      'shortestPath.buildGraphIndex',
      () => buildPersonGraphIndex(persons.value),
      persons.value.length
    )
  );

  // Memoizierter Probanden-, PartnerCode- und Such-Index: niemals bei Tastenanschlägen neu berechnet!
  const probandPathIndex = computed<ProbandPathIndex>(() =>
    measureSyncPerf(
      'shortestPath.buildSearchIndex',
      () => {
        const list = persons.value;
        const pid = activeProbandTab.value;
        const startCode = getActiveStartCode();
        const partnerCodeIndex = buildDesktopPartnerCodeMap(list, pid);
        const personByHenryCode = new Map<string, Person>();
        const childrenByParentHenryCode = new Map<string, string[]>();
        const searchEntries: ProbandPathIndex['searchEntries'] = new Array(list.length);

        for (let i = 0; i < list.length; i++) {
          const p = list[i];
          const pData = pid ? p.proband_data[pid] : undefined;
          const hc = pData?.henry_code || '';
          if (pid && hc) {
            personByHenryCode.set(hc, p);
            const parentHc = getParentHenryCode(hc, startCode);
            if (parentHc) {
              let kids = childrenByParentHenryCode.get(parentHc);
              if (!kids) {
                kids = [];
                childrenByParentHenryCode.set(parentHc, kids);
              }
              kids.push(p.id);
            }
          }

          const rawAliases = partnerCodeIndex.allAliasesByPersonId.get(p.id);
          const partnerAliasesLower = rawAliases
            ? rawAliases.map(a => a.toLowerCase())
            : [];

          searchEntries[i] = {
            person: p,
            idLower: p.id.toLowerCase(),
            surnameLower: (p.surname || '').toLowerCase(),
            givenLower: (p.given_name || '').toLowerCase(),
            henryLower: hc.toLowerCase(),
            partnerAliasesLower,
            hasActiveProband: Boolean(pData),
          };
        }

        return {
          partnerCodeIndex,
          personByHenryCode,
          childrenByParentHenryCode,
          searchEntries,
        };
      },
      persons.value.length
    )
  );

  const shortestPathSearchResults = computed(() => {
    const rawQuery = shortestPathSearchQuery.value.toLowerCase().trim();
    const sel = selectedPerson.value;
    if (!rawQuery || !sel) return [];

    return measureSyncPerf(
      'shortestPath.search',
      () => {
        const pid = activeProbandTab.value;
        const requireActiveProband = Boolean(pid && !shortestPathIncludeSpouses.value);
        const cleanCodeQuery = rawQuery.replace(/[\[\]]/g, '').trim();
        const entries = probandPathIndex.value.searchEntries;
        const selId = sel.id;
        const results: Person[] = [];

        for (let i = 0; i < entries.length; i++) {
          const e = entries[i];
          if (e.person.id === selId) continue;
          if (requireActiveProband && !e.hasActiveProband) continue;

          let matched =
            e.surnameLower.includes(rawQuery) ||
            e.givenLower.includes(rawQuery) ||
            e.idLower.includes(rawQuery);

          if (!matched && cleanCodeQuery) {
            if (
              e.henryLower &&
              (e.henryLower.includes(cleanCodeQuery) || `[${e.henryLower}]`.includes(rawQuery))
            ) {
              matched = true;
            } else if (e.partnerAliasesLower.length > 0) {
              for (let j = 0; j < e.partnerAliasesLower.length; j++) {
                const alias = e.partnerAliasesLower[j];
                if (alias.includes(cleanCodeQuery) || `[${alias}]`.includes(rawQuery)) {
                  matched = true;
                  break;
                }
              }
            }
          }

          if (matched) {
            results.push(e.person);
            if (results.length >= 10) break;
          }
        }

        return results;
      },
      persons.value.length,
      { include_spouses: String(shortestPathIncludeSpouses.value) }
    );
  });

  function clearPartnerPath() {
    activePartnerPath.value = [];
    shortestPathEndpoints.value = null;
  }

  function showPartnerPath(partnerAId: string, partnerBId: string) {
    measureSyncPerf(
      'shortestPath.compute',
      () => {
        const graph = personGraphIndex.value;
        const pIndex = probandPathIndex.value;
        const personA = graph.byId.get(partnerAId);
        const personB = graph.byId.get(partnerBId);
        if (!personA || !personB) return;

        shortestPathEndpoints.value = { aId: partnerAId, bId: partnerBId };

        const pid = activeProbandTab.value;
        const startCode = getActiveStartCode();

        let lcaPerson: Person | null = null;
        let fullPath: Person[] = [];

        if (shortestPathIncludeSpouses.value) {
          fullPath = findShortestPathWithSpouses(
            personA,
            personB,
            persons.value,
            pid,
            startCode,
            graph,
            pIndex
          );
          if (fullPath.length > 0) {
            // Relative Generationsebene entlang des Pfades bestimmen (Elternteil = -1, Kind = +1, Ehepartner = 0)
            const levels: number[] = [0];
            for (let i = 0; i < fullPath.length - 1; i++) {
              const curr = fullPath[i];
              const next = fullPath[i + 1];
              if (isParentChildStep(next, curr, pid, startCode)) {
                levels.push(levels[i] - 1);
              } else if (isParentChildStep(curr, next, pid, startCode)) {
                levels.push(levels[i] + 1);
              } else {
                levels.push(levels[i]);
              }
            }
            const minLevel = Math.min(...levels);
            const topCandidates = fullPath.filter((_, idx) => levels[idx] === minLevel);
            lcaPerson =
              (pid ? topCandidates.find(p => p.proband_data[pid]?.henry_code) : undefined) ||
              topCandidates.find(p =>
                fullPath.some(
                  other => other.id !== p.id && isParentChildStep(p, other, pid, startCode)
                )
              ) ||
              topCandidates[0];
          } else {
            lcaPerson = personA;
            fullPath = [personA, personB];
          }
        } else {
          // Nur Blutsverwandtschaft (Eltern-Kind-Linien ohne Ehepartner-Abkürzung)
          if (pid && personA.proband_data[pid]?.henry_code && personB.proband_data[pid]?.henry_code) {
            const chainA = getTreeAncestorChain(
              personA,
              persons.value,
              pid,
              startCode,
              pIndex.personByHenryCode
            );
            const chainB = getTreeAncestorChain(
              personB,
              persons.value,
              pid,
              startCode,
              pIndex.personByHenryCode
            );

            const setBIds = new Set(chainB.map(p => p.id));
            lcaPerson =
              chainA.find(p => setBIds.has(p.id)) ||
              graph.byId.get(pid) ||
              chainA[chainA.length - 1];

            const idxA = chainA.findIndex(p => p.id === lcaPerson!.id);
            const idxB = chainB.findIndex(p => p.id === lcaPerson!.id);

            const pathAtoLCA = idxA >= 0 ? chainA.slice(0, idxA + 1) : chainA;
            const pathLCAtoB =
              idxB > 0
                ? chainB.slice(0, idxB).reverse()
                : idxB === -1
                  ? chainB.slice().reverse()
                  : [];

            fullPath = [...pathAtoLCA, ...pathLCAtoB];
          } else {
            // Allgemeine Suche nach dem nächsten gemeinsamen Vorfahren über Eltern-Kind-Kanten
            const ancMapA = buildAncestorPathsMap(personA, persons.value, graph);
            const ancMapB = buildAncestorPathsMap(personB, persons.value, graph);

            let bestLcaId: string | null = null;
            let bestDist = Infinity;

            ancMapA.forEach((chainA, ancId) => {
              const chainB = ancMapB.get(ancId);
              if (chainB) {
                const totalDist = chainA.length + chainB.length;
                if (totalDist < bestDist) {
                  bestDist = totalDist;
                  bestLcaId = ancId;
                }
              }
            });

            if (bestLcaId) {
              const chainA = ancMapA.get(bestLcaId)!;
              const chainB = ancMapB.get(bestLcaId)!;
              lcaPerson = chainA[chainA.length - 1];
              fullPath = [...chainA, ...chainB.slice(0, -1).reverse()];
            } else {
              lcaPerson = personA;
              fullPath = [personA, personB];
            }
          }
        }

        if (!lcaPerson) return;

        activePartnerPath.value = fullPath;
        currentView.value = 'tree';
        currentTreeRootId.value = lcaPerson.id;
        pan.value = { x: 0, y: 0 };

        expandedNodes.value.clear();
        expandedSideNodes.value.clear();
        expandedFromChildMap.value.clear();

        const pathIdSet = new Set(fullPath.map(p => p.id));

        fullPath.forEach(p => {
          const hasOwnChildInPath = fullPath.some(
            other => other.id !== p.id && isParentChildStep(p, other, pid, startCode)
          );
          const hasSpouseChildInPath =
            shortestPathIncludeSpouses.value &&
            fullPath.some(
              sp =>
                sp.id !== p.id &&
                areSpousesOrCoParents(p, sp, persons.value, graph) &&
                fullPath.some(
                  other =>
                    other.id !== sp.id &&
                    other.id !== p.id &&
                    isParentChildStep(sp, other, pid, startCode)
                )
            );
          if (hasOwnChildInPath || hasSpouseChildInPath) {
            expandedNodes.value.set(p.id, true);
          }

          const hasSpouseInPath = fullPath.some(
            other => other.id !== p.id && areSpousesOrCoParents(p, other, persons.value, graph)
          );
          if (hasSpouseInPath && pathIdSet.has(p.id)) {
            const side = expandedSideNodes.value.get(p.id) || { spouses: false, parents: false };
            side.spouses = true;
            expandedSideNodes.value.set(p.id, side);
          }
        });
      },
      persons.value.length,
      { include_spouses: String(shortestPathIncludeSpouses.value) }
    );
  }

  function startShortestPathTo(targetId: string) {
    if (!selectedPerson.value) return;
    shortestPathSearchQuery.value = '';
    showPartnerPath(selectedPerson.value.id, targetId);
  }

  // Öffnet nur den gewählten Eintrag und die dazu nötigen Generationen im Stammbaum (ohne "Kürzesten Pfad")
  function jumpToTreePerson(personId: string) {
    const graph = personGraphIndex.value;
    const pIndex = probandPathIndex.value;
    const target = graph.byId.get(personId);
    if (!target) return;

    clearPartnerPath();
    selectedPerson.value = target;
    currentView.value = 'tree';

    expandedNodes.value.clear();
    expandedSideNodes.value.clear();
    expandedFromChildMap.value.clear();

    let pid = activeProbandTab.value;
    const startCode = getActiveStartCode();

    // 1. Prüfen, ob target (oder Ehepartner) im aktuell aktiven Probanden liegt
    const targetHasActiveCode = !!(pid && target.proband_data[pid]?.henry_code);
    const partnerHasActiveCode = !!(
      pid &&
      target.spouses.some(s => {
        const sp = graph.byId.get(s.id);
        return sp && pid && sp.proband_data[pid]?.henry_code;
      })
    );

    if (!targetHasActiveCode && !partnerHasActiveCode && rootAncestors?.value) {
      // 2. Prüfen, ob target zu einem anderen konfigurierten Probanden gehört
      for (const ra of rootAncestors.value) {
        if (target.proband_data[ra.person_id]?.henry_code) {
          pid = ra.person_id;
          break;
        }
        const spMatch = target.spouses.some(s => {
          const sp = graph.byId.get(s.id);
          return sp && sp.proband_data[ra.person_id]?.henry_code;
        });
        if (spMatch) {
          pid = ra.person_id;
          break;
        }
      }

      if (pid && pid !== activeProbandTab.value) {
        if (setProbandTab) {
          setProbandTab(pid);
        } else {
          activeProbandTab.value = pid;
        }
      }
    }

    const tCode = pid ? target.proband_data[pid]?.henry_code : null;
    const activeHenryMap = pid === activeProbandTab.value ? pIndex.personByHenryCode : undefined;

    if (pid && tCode) {
      currentTreeRootId.value = null;
      const chain = getTreeAncestorChain(target, persons.value, pid, startCode, activeHenryMap);
      chain.slice(1).forEach(anc => {
        expandedNodes.value.set(anc.id, true);
      });
      expandedNodes.value.set(target.id, true);
    } else if (pid) {
      const partnerWithCode = target.spouses
        .map(s => graph.byId.get(s.id))
        .find(p => p && p.proband_data[pid]?.henry_code);
      if (partnerWithCode) {
        currentTreeRootId.value = null;
        const chain = getTreeAncestorChain(
          partnerWithCode,
          persons.value,
          pid,
          startCode,
          activeHenryMap
        );
        chain.slice(1).forEach(anc => {
          expandedNodes.value.set(anc.id, true);
        });
        expandedSideNodes.value.set(partnerWithCode.id, { spouses: true, parents: false });
        expandedNodes.value.set(target.id, true);
      } else {
        if (setProbandTab) {
          setProbandTab(null);
        } else {
          activeProbandTab.value = null;
        }
        setupFreeTreeForTarget(target, graph);
      }
    } else {
      setupFreeTreeForTarget(target, graph);
    }

    centerTreeOnPerson(target.id, pan);
  }

  function setupFreeTreeForTarget(target: Person, graph?: PersonGraphIndex) {
    const ancMap = buildAncestorPathsMap(target, persons.value, graph ?? personGraphIndex.value);
    let oldestAncestorId = target.id;
    let maxDepth = 0;
    ancMap.forEach((chain, ancId) => {
      if (chain.length > maxDepth) {
        maxDepth = chain.length;
        oldestAncestorId = ancId;
      }
    });

    currentTreeRootId.value = oldestAncestorId;
    freeInitialRootId.value = oldestAncestorId;

    const chain = ancMap.get(oldestAncestorId);
    if (chain) {
      chain.forEach(anc => {
        expandedNodes.value.set(anc.id, true);
      });
    }
    expandedNodes.value.set(target.id, true);
  }

  watch(shortestPathIncludeSpouses, () => {
    if (shortestPathEndpoints.value && activePartnerPath.value.length > 0) {
      showPartnerPath(shortestPathEndpoints.value.aId, shortestPathEndpoints.value.bId);
    }
  });

  return {
    activePartnerPath,
    highlightedPathIds,
    shortestPathIncludeSpouses,
    shortestPathEndpoints,
    shortestPathSearchQuery,
    shortestPathSearchResults,
    clearPartnerPath,
    showPartnerPath,
    startShortestPathTo,
    jumpToTreePerson,
  };
}
