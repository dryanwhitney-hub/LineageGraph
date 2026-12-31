import type { LineageBranchIndex } from '../domain/lineage/branchHierarchy';
import type { PersonNameDto } from '../composables/usePersons';

function sanitizeOptionalCssColor(raw?: string | null): string | undefined {
  const trimmed = (raw || '').trim();
  return /^#[0-9a-fA-F]{3,8}$/.test(trimmed) ? trimmed : undefined;
}

export interface ExportSpouseConnection {
  id: string;
  date: string | null;
  place: string | null;
  divorce_date: string | null;
  is_divorced: boolean;
  is_unmarried?: boolean;
  is_separated?: boolean;
  separation_date?: string | null;
}

export interface ExportPersonInput {
  id: string;
  given_name: string | null;
  surname: string | null;
  sex: string | null;
  birth_date: string | null;
  birth_place: string | null;
  death_date: string | null;
  death_place: string | null;
  gedcom_extra: Record<string, any>;
  spouses: ExportSpouseConnection[];
  parent_ids: string[];
  alt_names?: PersonNameDto[];
}

export interface ExportSpouseNode {
  order: number;
  partner_code: string;
  person_id?: string;
  sex?: string;
  name: string;
  first_name?: string;
  last_name?: string;
  is_unmarried: boolean;
  is_separated: boolean;
  separation_date: string;
  marriage_date: string;
  marriage_place: string;
  divorce_date: string;
  birth_date: string;
  birth_place: string;
  baptism_date?: string;
  baptism_place?: string;
  death_date: string;
  death_place: string;
  occupation?: string;
  religion?: string;
  residence?: string;
  notes?: string;
  father: string;
  mother: string;
  implex_code: string;
  implex_name: string;
  shared_child_codes?: string[];
}

export interface ExportBranchSummary {
  id: string;
  anchor_person_id: string;
  anchor_henry_code: string;
  name: string;
  short_code: string;
  color: string;
  depth: number;
  parent_branch_id: string | null;
  ancestor_branch_ids: string[];
  total_count: number;
}

export interface ExportLinkedChild {
  id: string;
  henry_code: string;
  name: string;
  birth_date: string;
  death_date: string;
  via_parent_code: string;
  via_parent_name: string;
}

export interface ExportTreeNode {
  id: string;
  henry_code: string;
  name: string;
  first_name: string;
  last_name: string;
  sex: string;
  branch: string | number;
  lineage_branch_id?: string;
  lineage_branch_name?: string;
  lineage_branch_short_code?: string;
  lineage_branch_color?: string;
  is_branch_anchor?: boolean;
  lineage_ancestor_branch_ids?: string[];
  generation: number;
  birth_date: string;
  birth_place: string;
  baptism_date: string;
  baptism_place: string;
  death_date: string;
  death_place: string;
  occupation: string;
  religion: string;
  residence: string;
  notes: string;
  father: string;
  mother: string;
  spouses: ExportSpouseNode[];
  path_stopped: boolean;
  continued_code: string;
  continued_name: string;
  children: ExportTreeNode[];
  linked_children?: ExportLinkedChild[];
}

export interface ExportStats {
  totalNodes: number;
  maxGeneration: number;
  implexCount: number;
  marriageCount: number;
  branchCount: number;
}

function readGedcomSub(extra: Record<string, any> | undefined, tag: string, subKey: string): string {
  if (!extra || !extra[tag]) return '';
  const entry = extra[tag];
  if (typeof entry === 'string') {
    return subKey === '_val' ? entry : '';
  }
  if (typeof entry === 'object' && entry !== null) {
    const val = entry[subKey];
    return typeof val === 'string' ? val : '';
  }
  return '';
}

export function parseBirthSortKey(dateStr: string | null | undefined): [number, number, number] {
  const s = (dateStr || '').trim().toUpperCase();
  if (!s) return [9999, 99, 99];

  const partsDash = s.split(/[-/]/);
  if (partsDash.length >= 2 && partsDash[0].length === 4) {
    const y = parseInt(partsDash[0], 10);
    if (!isNaN(y)) {
      const m = partsDash[1] ? parseInt(partsDash[1], 10) || 99 : 99;
      const d = partsDash[2] ? parseInt(partsDash[2].split(/\s+/)[0], 10) || 99 : 99;
      return [y, m, d];
    }
  }

  const partsDot = s.split('.');
  if (partsDot.length === 3) {
    const yStr = partsDot[2].split(/\s+/)[0];
    const y = parseInt(yStr, 10);
    if (!isNaN(y) && y >= 100 && y <= 2999) {
      const d = parseInt(partsDot[0].replace(/\D/g, ''), 10) || 99;
      const m = parseInt(partsDot[1].trim(), 10) || 99;
      return [y, m, d];
    }
  }

  let year = 9999;
  let month = 99;
  let day = 99;

  const monthMap: Record<string, number> = {
    JAN: 1, JANUAR: 1, JANUARY: 1,
    FEB: 2, FEBRUAR: 2, FEBRUARY: 2,
    MAR: 3, 'MÄR': 3, MAER: 3, 'MÄRZ': 3, MARCH: 3,
    APR: 4, APRIL: 4,
    MAY: 5, MAI: 5,
    JUN: 6, JUNI: 6, JUNE: 6,
    JUL: 7, JULI: 7, JULY: 7,
    AUG: 8, AUGUST: 8,
    SEP: 9, SEPT: 9, SEPTEMBER: 9,
    OCT: 10, OKT: 10, OKTOBER: 10, OCTOBER: 10,
    NOV: 11, NOVEMBER: 11,
    DEC: 12, DEZ: 12, DEZEMBER: 12, DECEMBER: 12,
  };

  const tokens = s.split(/[^A-Z0-9ÄÖÜ]+/).filter(Boolean);
  for (const token of tokens) {
    if ((token.length === 4 || token.length === 3) && /^\d+$/.test(token)) {
      const y = parseInt(token, 10);
      if (y >= 100 && y <= 2999) {
        year = y;
        continue;
      }
    }
    if (monthMap[token] !== undefined) {
      month = monthMap[token];
      continue;
    }
    if (token.length <= 2 && /^\d+$/.test(token)) {
      const d = parseInt(token, 10);
      if (d >= 1 && d <= 31 && day === 99) {
        day = d;
      }
    }
  }

  return [year, month, day];
}

export function generateNextHenryCode(parentCode: string, childIndex: number): string {
  let suffix: string;
  if (childIndex >= 1 && childIndex <= 9) {
    suffix = String(childIndex);
  } else if (childIndex >= 10 && childIndex <= 20) {
    suffix = String.fromCharCode('A'.charCodeAt(0) + (childIndex - 10));
  } else {
    suffix = `X${childIndex}`;
  }
  return parentCode ? `${parentCode}${suffix}` : suffix;
}

function getFullName(p: ExportPersonInput | undefined, fallback = 'Unbekannt'): string {
  if (!p) return fallback;
  const fn = (p.given_name || '').trim();
  const ln = (p.surname || '').trim();
  const full = `${fn} ${ln}`.trim();
  return full || fallback;
}

function resolveFatherMother(
  person: ExportPersonInput,
  personMap: Map<string, ExportPersonInput>
): { father: ExportPersonInput | undefined; mother: ExportPersonInput | undefined } {
  const pids = person.parent_ids || [];
  if (pids.length === 0) return { father: undefined, mother: undefined };
  if (pids.length === 1) {
    const p0 = personMap.get(pids[0]);
    if (p0?.sex === 'F') return { father: undefined, mother: p0 };
    return { father: p0, mother: undefined };
  }
  const p0 = personMap.get(pids[0]);
  const p1 = personMap.get(pids[1]);
  if (p0?.sex === 'F' && p1?.sex === 'M') {
    return { father: p1, mother: p0 };
  }
  return { father: p0, mother: p1 };
}

export function buildInteractiveExportTree(
  persons: ExportPersonInput[],
  rootPersonId: string,
  startCode = '1',
  branchIndex?: LineageBranchIndex | null
): {
  rootNode: ExportTreeNode | null;
  stats: ExportStats;
  henryCodeMap: Map<string, { code: string; generation: number; branch: string | number }>;
  branches: ExportBranchSummary[];
} {
  const cleanStartCode = (startCode || '1').trim() || '1';
  const personMap = new Map<string, ExportPersonInput>();
  for (const p of persons) {
    personMap.set(p.id, p);
  }

  const rootPerson = personMap.get(rootPersonId);
  if (!rootPerson) {
    return {
      rootNode: null,
      stats: { totalNodes: 0, maxGeneration: 0, implexCount: 0, marriageCount: 0, branchCount: 0 },
      henryCodeMap: new Map(),
      branches: [],
    };
  }

  // Build parent -> children map
  const childrenByParent = new Map<string, string[]>();
  for (const p of persons) {
    for (const pid of p.parent_ids || []) {
      let list = childrenByParent.get(pid);
      if (!list) {
        list = [];
        childrenByParent.set(pid, list);
      }
      if (!list.includes(p.id)) {
        list.push(p.id);
      }
    }
  }

  // 1. Find all biological descendants of rootPersonId (tree_members)
  const treeMembers = new Set<string>([rootPersonId]);
  const memberQueue: string[] = [rootPersonId];
  while (memberQueue.length > 0) {
    const currId = memberQueue.shift()!;
    const kids = childrenByParent.get(currId) || [];
    for (const cid of kids) {
      if (cid !== currId && !treeMembers.has(cid)) {
        treeMembers.add(cid);
        memberQueue.push(cid);
      }
    }
  }

  // 2. Assign Henry codes, generations, main branch, and parent-child tree links via BFS
  // Following patrilineal preference on implex (if father is in treeMembers, children continue under father;
  // otherwise under mother; if both are in treeMembers, mother's branch is marked path_stopped -> continued under father).
  const henryCodeMap = new Map<string, { code: string; generation: number; branch: string | number }>();
  const treeChildrenIds = new Map<string, string[]>();
  const treeParentIdByChild = new Map<string, string>();
  const continuedUnderIdMap = new Map<string, string>();
  const visited = new Set<string>();

  interface QueueItem {
    id: string;
    code: string;
    generation: number;
    branch: string | number;
  }

  const initialBranch: string | number = rootPerson.sex === 'F' ? 'Ahnin' : 'Stammvater';
  const queue: QueueItem[] = [
    { id: rootPersonId, code: cleanStartCode, generation: 1, branch: initialBranch },
  ];

  while (queue.length > 0) {
    const { id: currId, code, generation, branch } = queue.shift()!;
    if (visited.has(currId)) continue;
    visited.add(currId);

    henryCodeMap.set(currId, { code, generation, branch });

    const candidateChildren = childrenByParent.get(currId) || [];
    const continuingChildren: string[] = [];

    for (const cid of candidateChildren) {
      if (cid === currId) continue;
      const childPerson = personMap.get(cid);
      if (!childPerson) continue;

      const { father, mother } = resolveFatherMother(childPerson, personMap);
      const fatherInTree = father ? treeMembers.has(father.id) : false;
      const motherInTree = mother ? treeMembers.has(mother.id) : false;

      let shouldContinueHere = false;
      if (fatherInTree) {
        shouldContinueHere = father!.id === currId;
        // If current person is the mother and both parents are in treeMembers, record implex continuation under father
        if (motherInTree && mother!.id === currId && father!.id !== currId) {
          if (!continuedUnderIdMap.has(currId)) {
            continuedUnderIdMap.set(currId, father!.id);
          }
        }
      } else if (motherInTree) {
        shouldContinueHere = mother!.id === currId;
      } else {
        shouldContinueHere = true;
      }

      if (shouldContinueHere && !visited.has(cid) && !continuingChildren.includes(cid)) {
        continuingChildren.push(cid);
      }
    }

    // Sort children chronologically by birth date (with ID as tie-breaker)
    continuingChildren.sort((aId, bId) => {
      const pA = personMap.get(aId);
      const pB = personMap.get(bId);
      const kA = parseBirthSortKey(pA?.birth_date);
      const kB = parseBirthSortKey(pB?.birth_date);
      for (let i = 0; i < 3; i++) {
        if (kA[i] !== kB[i]) return kA[i] - kB[i];
      }
      return aId.localeCompare(bId);
    });

    treeChildrenIds.set(currId, continuingChildren);

    for (let idx = 0; idx < continuingChildren.length; idx++) {
      const childId = continuingChildren[idx];
      treeParentIdByChild.set(childId, currId);
      const nextCode = generateNextHenryCode(code, idx + 1);
      const nextGen = generation + 1;
      const nextBranch: string | number = generation === 1 ? idx + 1 : branch;
      queue.push({
        id: childId,
        code: nextCode,
        generation: nextGen,
        branch: nextBranch,
      });
    }
  }

  // 3. Build ExportTreeNode hierarchy recursively
  let totalNodes = 0;
  let maxGeneration = 0;
  let implexCount = 0;
  let marriageCount = 0;
  const branchSet = new Set<string | number>();

  function buildNode(personId: string): ExportTreeNode {
    const p = personMap.get(personId)!;
    const hInfo = henryCodeMap.get(personId)!;
    totalNodes++;
    if (hInfo.generation > maxGeneration) maxGeneration = hInfo.generation;
    if (typeof hInfo.branch === 'number') branchSet.add(hInfo.branch);

    // Parents with Henry codes if available
    const { father, mother } = resolveFatherMother(p, personMap);
    let fatherStr = '';
    if (father) {
      fatherStr = getFullName(father, '');
      const fCode = henryCodeMap.get(father.id)?.code;
      if (fatherStr && fCode) fatherStr += ` [${fCode}]`;
    }
    let motherStr = '';
    if (mother) {
      motherStr = getFullName(mother, '');
      const mCode = henryCodeMap.get(mother.id)?.code;
      if (motherStr && mCode) motherStr += ` [${mCode}]`;
    }

    const childIds = treeChildrenIds.get(personId) || [];
    const childIdSet = new Set(childIds);
    const childNodes = childIds
      .filter(cid => henryCodeMap.has(cid))
      .map(cid => buildNode(cid));

    // Children of this person who are listed under the other parent in the tree (e.g. patrilineal implex)
    const rawCandidateChildren = childrenByParent.get(personId) || [];
    const linkedChildIds = Array.from(
      new Set(
        rawCandidateChildren.filter(
          cid => cid !== personId && !childIdSet.has(cid) && henryCodeMap.has(cid)
        )
      )
    );
    linkedChildIds.sort((aId, bId) => {
      const pA = personMap.get(aId);
      const pB = personMap.get(bId);
      const kA = parseBirthSortKey(pA?.birth_date);
      const kB = parseBirthSortKey(pB?.birth_date);
      for (let i = 0; i < 3; i++) {
        if (kA[i] !== kB[i]) return kA[i] - kB[i];
      }
      return aId.localeCompare(bId);
    });
    const linkedChildren: ExportLinkedChild[] = linkedChildIds.map(cid => {
      const cPerson = personMap.get(cid);
      const cCode = henryCodeMap.get(cid)!.code;
      const viaParentId = treeParentIdByChild.get(cid);
      const viaParentCode = viaParentId ? henryCodeMap.get(viaParentId)?.code || '' : '';
      const viaParentPerson = viaParentId ? personMap.get(viaParentId) : undefined;
      return {
        id: cid,
        henry_code: cCode,
        name: getFullName(cPerson, 'Unbekannt'),
        birth_date: cPerson?.birth_date || '',
        death_date: cPerson?.death_date || '',
        via_parent_code: viaParentCode,
        via_parent_name: viaParentPerson ? getFullName(viaParentPerson, '') : '',
      };
    });

    const allOwnChildIdsInTree = Array.from(
      new Set([
        ...childIds.filter(cid => henryCodeMap.has(cid)),
        ...linkedChildIds,
      ])
    );

    // Spouses
    const spousesList: ExportSpouseNode[] = (p.spouses || []).map((spConn, idx) => {
      const isUnmarried = Boolean(spConn.is_unmarried);
      if (!isUnmarried) {
        marriageCount++;
      }
      const spPerson = personMap.get(spConn.id);
      const spName = getFullName(spPerson, 'Unbekannt');
      const spCode = henryCodeMap.get(spConn.id)?.code || '';
      const order = idx + 1;
      const partnerCode = `${hInfo.code}-${order}`;

      let spFatherStr = '';
      let spMotherStr = '';
      if (spPerson) {
        const spParents = resolveFatherMother(spPerson, personMap);
        if (spParents.father) {
          spFatherStr = getFullName(spParents.father, '');
          const sfCode = henryCodeMap.get(spParents.father.id)?.code;
          if (spFatherStr && sfCode) spFatherStr += ` [${sfCode}]`;
        }
        if (spParents.mother) {
          spMotherStr = getFullName(spParents.mother, '');
          const smCode = henryCodeMap.get(spParents.mother.id)?.code;
          if (spMotherStr && smCode) spMotherStr += ` [${smCode}]`;
        }
      }

      const rawDivDate = (spConn.divorce_date || '').trim();
      const divorceDateVal = isUnmarried ? '' : rawDivDate || (spConn.is_divorced ? 'Y' : '');
      const rawSepDate = (spConn.separation_date || '').trim();
      const separationDateVal = isUnmarried ? rawSepDate || (spConn.is_separated ? 'Y' : '') : '';

      const sharedChildCodes = allOwnChildIdsInTree
        .filter(cid => {
          const cp = personMap.get(cid);
          if (!cp) return false;
          const { father: cf, mother: cm } = resolveFatherMother(cp, personMap);
          return cf?.id === spConn.id || cm?.id === spConn.id;
        })
        .map(cid => henryCodeMap.get(cid)!.code);

      return {
        order,
        partner_code: partnerCode,
        person_id: spConn.id,
        sex: spPerson?.sex || '',
        name: spName,
        first_name: spPerson?.given_name || '',
        last_name: spPerson?.surname || '',
        is_unmarried: isUnmarried,
        is_separated: Boolean(isUnmarried && (spConn.is_separated || rawSepDate)),
        separation_date: separationDateVal,
        marriage_date: isUnmarried ? '' : spConn.date || '',
        marriage_place: isUnmarried ? '' : spConn.place || '',
        divorce_date: divorceDateVal,
        birth_date: spPerson?.birth_date || '',
        birth_place: spPerson?.birth_place || '',
        baptism_date: readGedcomSub(spPerson?.gedcom_extra, 'CHR', 'DATE'),
        baptism_place: readGedcomSub(spPerson?.gedcom_extra, 'CHR', 'PLAC'),
        death_date: spPerson?.death_date || '',
        death_place: spPerson?.death_place || '',
        occupation: readGedcomSub(spPerson?.gedcom_extra, 'OCCU', '_val'),
        religion: readGedcomSub(spPerson?.gedcom_extra, 'RELI', '_val'),
        residence:
          readGedcomSub(spPerson?.gedcom_extra, 'RESI', '_val') ||
          readGedcomSub(spPerson?.gedcom_extra, 'RESI', 'PLAC'),
        notes: readGedcomSub(spPerson?.gedcom_extra, 'NOTE', '_val'),
        father: spFatherStr,
        mother: spMotherStr,
        implex_code: spCode && spCode !== cleanStartCode ? spCode : '',
        implex_name: spName,
        ...(sharedChildCodes.length > 0 ? { shared_child_codes: sharedChildCodes } : {}),
      };
    });

    // Implex continuation (path_stopped)
    const continuedUnderId = continuedUnderIdMap.get(personId);
    let pathStopped = false;
    let continuedCode = '';
    let continuedName = '';
    if (continuedUnderId) {
      const cInfo = henryCodeMap.get(continuedUnderId);
      const cPerson = personMap.get(continuedUnderId);
      if (cInfo && cInfo.code) {
        pathStopped = true;
        continuedCode = cInfo.code;
        continuedName = getFullName(cPerson, '');
        implexCount++;
      }
    }

    const assignedBranch = branchIndex?.personToBranchMap.get(personId);
    const assignedBranchName = assignedBranch
      ? assignedBranch.name?.trim() || assignedBranch.progenitorName || assignedBranch.henryCode
      : '';

    return {
      id: p.id,
      henry_code: hInfo.code,
      name: getFullName(p, 'Unbekannt'),
      first_name: p.given_name || '',
      last_name: p.surname || '',
      sex: p.sex || '',
      branch: hInfo.branch,
      ...(assignedBranch
        ? {
            lineage_branch_id: assignedBranch.id,
            lineage_branch_name: assignedBranchName,
            lineage_branch_short_code: (assignedBranch.short_code || '').trim(),
            lineage_branch_color: sanitizeOptionalCssColor(assignedBranch.color),
            is_branch_anchor: assignedBranch.anchor_person_id === personId,
            lineage_ancestor_branch_ids: [...assignedBranch.ancestorBranchIds],
          }
        : {}),
      generation: hInfo.generation,
      birth_date: p.birth_date || '',
      birth_place: p.birth_place || '',
      baptism_date: readGedcomSub(p.gedcom_extra, 'CHR', 'DATE'),
      baptism_place: readGedcomSub(p.gedcom_extra, 'CHR', 'PLAC'),
      death_date: p.death_date || '',
      death_place: p.death_place || '',
      occupation: readGedcomSub(p.gedcom_extra, 'OCCU', '_val'),
      religion: readGedcomSub(p.gedcom_extra, 'RELI', '_val'),
      residence:
        readGedcomSub(p.gedcom_extra, 'RESI', '_val') ||
        readGedcomSub(p.gedcom_extra, 'RESI', 'PLAC'),
      notes: readGedcomSub(p.gedcom_extra, 'NOTE', '_val'),
      father: fatherStr,
      mother: motherStr,
      spouses: spousesList,
      path_stopped: pathStopped,
      continued_code: continuedCode,
      continued_name: continuedName,
      children: childNodes,
      ...(linkedChildren.length > 0 ? { linked_children: linkedChildren } : {}),
    };
  }

  const rootNode = buildNode(rootPersonId);

  const exportedBranches: ExportBranchSummary[] = [];
  if (branchIndex && branchIndex.branches.length > 0) {
    for (const br of branchIndex.branches) {
      const hEntry = henryCodeMap.get(br.anchor_person_id);
      if (!hEntry) continue;
      exportedBranches.push({
        id: br.id,
        anchor_person_id: br.anchor_person_id,
        anchor_henry_code: hEntry.code || br.henryCode,
        name: br.name?.trim() || br.progenitorName || `[${hEntry.code || br.henryCode}]`,
        short_code: (br.short_code || '').trim(),
        color: sanitizeOptionalCssColor(br.color) || '',
        depth: br.depth,
        parent_branch_id: br.parentBranchId,
        ancestor_branch_ids: [...br.ancestorBranchIds],
        total_count: br.totalDescendantCount,
      });
    }
  }

  return {
    rootNode,
    stats: {
      totalNodes,
      maxGeneration,
      implexCount,
      marriageCount: Math.round(marriageCount / 2) || marriageCount,
      branchCount: branchSet.size,
    },
    henryCodeMap,
    branches: exportedBranches,
  };
}
