import type { ExportSpouseNode, ExportTreeNode } from '../../utils/exportTreeBuilder';

export interface RelationshipStep {
  code: string;
  name: string;
  edge: 'start' | 'up' | 'down' | 'implex' | 'spouse';
}

export interface RelationshipResult {
  fromCode: string;
  toCode: string;
  fromName: string;
  toName: string;
  upSteps: number;
  downSteps: number;
  commonAncestorCode: string | null;
  commonAncestorName: string | null;
  label: string;
  explanation: string;
  pathCodes: string[];
  steps: RelationshipStep[];
}

interface IndexedNode {
  node: ExportTreeNode;
  parentCode: string | null;
  parentCodes: string[];
}

export type ResolvedIdentity =
  | { kind: 'person'; code: string; node: ExportTreeNode }
  | {
      kind: 'spouse';
      code: string;
      anchorNode: ExportTreeNode;
      spouse: ExportSpouseNode;
      spouseIdx: number;
    };

function getSpouseCode(anchorCode: string, sp: ExportSpouseNode, idx: number): string {
  return (sp.partner_code || '').trim() || `${anchorCode}-${sp.order || idx + 1}`;
}

function isSpouseEnded(sp: ExportSpouseNode): boolean {
  if (sp.is_unmarried) {
    return Boolean(sp.is_separated || (sp.separation_date && sp.separation_date.trim()));
  }
  return Boolean(sp.divorce_date && sp.divorce_date.trim());
}

function extractTrailingBracketCode(raw: string | undefined): string | null {
  if (!raw) return null;
  const m = raw.trim().match(/\[([^\]]+)\]\s*$/);
  return m && m[1] ? m[1].trim() : null;
}

function normalizeParentIdentity(raw: string | undefined): { key: string; hasCode: boolean } {
  const trimmed = (raw || '').trim();
  if (!trimmed) return { key: '', hasCode: false };
  const code = extractTrailingBracketCode(trimmed);
  if (code) return { key: `code:${code.toLowerCase()}`, hasCode: true };
  return { key: `name:${trimmed.toLowerCase().replace(/\s+/g, ' ')}`, hasCode: false };
}

function addUniqueParent(list: string[], code: string | null | undefined) {
  if (!code) return;
  if (!list.includes(code)) list.push(code);
}

function indexTree(root: ExportTreeNode): Map<string, IndexedNode> {
  const map = new Map<string, IndexedNode>();
  function walk(n: ExportTreeNode, parentCode: string | null) {
    if (n.henry_code) {
      map.set(n.henry_code, {
        node: n,
        parentCode,
        parentCodes: parentCode ? [parentCode] : [],
      });
    }
    for (const c of n.children || []) {
      walk(c, n.henry_code || parentCode);
    }
  }
  walk(root, null);

  // Enrich every node with ALL biological parents present in the tree (implex mothers/fathers)
  // 1. From explicit `[code]` references in `node.father` and `node.mother`
  for (const entry of map.values()) {
    const fCode = extractTrailingBracketCode(entry.node.father);
    if (fCode && fCode !== entry.node.henry_code && map.has(fCode)) {
      addUniqueParent(entry.parentCodes, fCode);
    }
    const mCode = extractTrailingBracketCode(entry.node.mother);
    if (mCode && mCode !== entry.node.henry_code && map.has(mCode)) {
      addUniqueParent(entry.parentCodes, mCode);
    }
  }

  // 2. From `linked_children` (covers older or redacted records even without bracket codes)
  for (const entry of map.values()) {
    const pCode = entry.node.henry_code;
    if (!pCode || !entry.node.linked_children) continue;
    for (const lc of entry.node.linked_children) {
      const childEntry = map.get(lc.henry_code);
      if (childEntry && lc.henry_code !== pCode) {
        addUniqueParent(childEntry.parentCodes, pCode);
      }
    }
  }

  return map;
}

function buildSpouseIndex(
  treeIndex: Map<string, IndexedNode>
): Map<string, { anchorNode: ExportTreeNode; spouse: ExportSpouseNode; spouseIdx: number; code: string }> {
  const map = new Map<
    string,
    { anchorNode: ExportTreeNode; spouse: ExportSpouseNode; spouseIdx: number; code: string }
  >();
  for (const { node } of treeIndex.values()) {
    if (!node.henry_code || !node.spouses) continue;
    node.spouses.forEach((sp, idx) => {
      const code = getSpouseCode(node.henry_code, sp, idx);
      if (!map.has(code)) {
        map.set(code, { anchorNode: node, spouse: sp, spouseIdx: idx, code });
      }
    });
  }
  return map;
}

/**
 * Resolves a descendant Henry code or partner code (including implex aliases) to a canonical identity.
 * Descendant codes always take precedence over partner codes (safe for custom start codes containing `-`).
 */
export function resolveIdentity(
  root: ExportTreeNode,
  rawCode: string,
  precomputedIndex?: Map<string, IndexedNode>
): ResolvedIdentity | null {
  const code = (rawCode || '').trim();
  if (!code) return null;
  const treeIndex = precomputedIndex ?? indexTree(root);

  const direct = treeIndex.get(code);
  if (direct) {
    return { kind: 'person', code: direct.node.henry_code, node: direct.node };
  }

  const spouseIndex = buildSpouseIndex(treeIndex);
  const spEntry = spouseIndex.get(code);
  if (!spEntry) return null;

  if (spEntry.spouse.implex_code) {
    const implexTarget = treeIndex.get(spEntry.spouse.implex_code);
    if (implexTarget) {
      return { kind: 'person', code: implexTarget.node.henry_code, node: implexTarget.node };
    }
  }

  return {
    kind: 'spouse',
    code: spEntry.code,
    anchorNode: spEntry.anchorNode,
    spouse: spEntry.spouse,
    spouseIdx: spEntry.spouseIdx,
  };
}

interface AncestorDistEntry {
  dist: number;
  /** Child code on the shortest path back towards the starting node. */
  prevCode: string | null;
}

function getAncestorDistances(
  startCode: string,
  index: Map<string, IndexedNode>
): Map<string, AncestorDistEntry> {
  const dists = new Map<string, AncestorDistEntry>();
  const queue: string[] = [startCode];
  dists.set(startCode, { dist: 0, prevCode: null });

  while (queue.length > 0) {
    const curr = queue.shift()!;
    const currDist = dists.get(curr)!.dist;
    const entry = index.get(curr);
    if (!entry) continue;
    for (const pCode of entry.parentCodes) {
      if (!dists.has(pCode)) {
        dists.set(pCode, { dist: currDist + 1, prevCode: curr });
        queue.push(pCode);
      }
    }
  }
  return dists;
}

function isHalfSiblingPair(
  a: IndexedNode,
  b: IndexedNode
): boolean {
  const fA = normalizeParentIdentity(a.node.father);
  const fB = normalizeParentIdentity(b.node.father);
  const mA = normalizeParentIdentity(a.node.mother);
  const mB = normalizeParentIdentity(b.node.mother);

  const sameFather = Boolean(fA.key && fB.key && fA.key === fB.key);
  const sameMother = Boolean(mA.key && mB.key && mA.key === mB.key);

  if (sameFather && sameMother) return false;

  if (sameFather) {
    if (mA.key && mB.key && mA.key !== mB.key) return true;
    if ((mA.hasCode && !mB.key) || (mB.hasCode && !mA.key)) return true;
    return false;
  }

  if (sameMother) {
    if (fA.key && fB.key && fA.key !== fB.key) return true;
    if ((fA.hasCode && !fB.key) || (fB.hasCode && !fA.key)) return true;
    return false;
  }

  // Fallback when names were redacted/omitted: compare tree parent sets directly
  const setA = new Set(a.parentCodes);
  const setB = new Set(b.parentCodes);
  let sharedCount = 0;
  for (const p of setA) {
    if (setB.has(p)) sharedCount++;
  }
  if (sharedCount >= 2) return false;
  if (sharedCount === 1 && (setA.size > 1 || setB.size > 1)) return true;
  return false;
}

function describeHalfSibling(
  targetSex: string,
  lang: 'de' | 'en' | 'fr' | 'pt'
): string {
  const isF = (targetSex || '').toUpperCase() === 'F';
  const isM = (targetSex || '').toUpperCase() === 'M';
  if (lang === 'de') return isF ? 'Halbschwester' : isM ? 'Halbbruder' : 'Halbgeschwister';
  if (lang === 'en') return isF ? 'Half-sister' : isM ? 'Half-brother' : 'Half-sibling';
  if (lang === 'fr') return isF ? 'Demi-sœur' : isM ? 'Demi-frère' : 'Demi-frère/sœur';
  return isF ? 'Meia-irmã' : isM ? 'Meio-irmão' : 'Meio-irmão/irmã';
}

function formatOrdinalDe(n: number): string {
  return `${n}.`;
}

function formatOrdinalEn(n: number): string {
  const mod100 = n % 100;
  if (mod100 >= 11 && mod100 <= 13) return `${n}th`;
  switch (n % 10) {
    case 1: return `${n}st`;
    case 2: return `${n}nd`;
    case 3: return `${n}rd`;
    default: return `${n}th`;
  }
}

export function describeBloodRelationship(
  up: number,
  down: number,
  targetSex: string,
  lang: 'de' | 'en' | 'fr' | 'pt'
): string {
  const isF = (targetSex || '').toUpperCase() === 'F';
  const isM = (targetSex || '').toUpperCase() === 'M';

  if (up === 0 && down === 0) {
    return { de: 'Dieselbe Person', en: 'Same person', fr: 'Même personne', pt: 'Mesma pessoa' }[lang];
  }

  // Direct ancestors (target is older)
  if (down === 0) {
    if (up === 1) {
      if (lang === 'de') return isF ? 'Mutter' : isM ? 'Vater' : 'Elternteil';
      if (lang === 'en') return isF ? 'Mother' : isM ? 'Father' : 'Parent';
      if (lang === 'fr') return isF ? 'Mère' : isM ? 'Père' : 'Parent';
      return isF ? 'Mãe' : isM ? 'Pai' : 'Progenitor';
    }
    if (up === 2) {
      if (lang === 'de') return isF ? 'Großmutter' : isM ? 'Großvater' : 'Großelternteil';
      if (lang === 'en') return isF ? 'Grandmother' : isM ? 'Grandfather' : 'Grandparent';
      if (lang === 'fr') return isF ? 'Grand-mère' : isM ? 'Grand-père' : 'Grand-parent';
      return isF ? 'Avó' : isM ? 'Avô' : 'Avô/Avó';
    }
    if (up === 3) {
      if (lang === 'de') return isF ? 'Urgroßmutter' : isM ? 'Urgroßvater' : 'Urgroßelternteil';
      if (lang === 'en') return isF ? 'Great-grandmother' : isM ? 'Great-grandfather' : 'Great-grandparent';
      if (lang === 'fr') return isF ? 'Arrière-grand-mère' : isM ? 'Arrière-grand-père' : 'Arrière-grand-parent';
      return isF ? 'Bisavó' : isM ? 'Bisavô' : 'Bisavô/Bisavó';
    }
    const greats = up - 2;
    if (lang === 'de') return `Vorfahre (${up}. Generation · ${greats}× Ur-Großeltern)`;
    if (lang === 'en') return `${greats}× Great-grandparent (Gen. -${up})`;
    if (lang === 'fr') return `Ancêtre (${up}e génération)`;
    return `Antepassado (${up}ª geração)`;
  }

  // Direct descendants (target is younger)
  if (up === 0) {
    if (down === 1) {
      if (lang === 'de') return isF ? 'Tochter' : isM ? 'Sohn' : 'Kind';
      if (lang === 'en') return isF ? 'Daughter' : isM ? 'Son' : 'Child';
      if (lang === 'fr') return isF ? 'Fille' : isM ? 'Fils' : 'Enfant';
      return isF ? 'Filha' : isM ? 'Filho' : 'Filho(a)';
    }
    if (down === 2) {
      if (lang === 'de') return isF ? 'Enkelin' : isM ? 'Enkel' : 'Enkelkind';
      if (lang === 'en') return isF ? 'Granddaughter' : isM ? 'Grandson' : 'Grandchild';
      if (lang === 'fr') return isF ? 'Petite-fille' : isM ? 'Petit-fils' : 'Petit-enfant';
      return isF ? 'Neta' : isM ? 'Neto' : 'Neto(a)';
    }
    if (down === 3) {
      if (lang === 'de') return isF ? 'Urenkelin' : isM ? 'Urenkel' : 'Urenkelkind';
      if (lang === 'en') return isF ? 'Great-granddaughter' : isM ? 'Great-grandson' : 'Great-grandchild';
      if (lang === 'fr') return isF ? 'Arrière-petite-fille' : isM ? 'Arrière-petit-fils' : 'Arrière-petit-enfant';
      return isF ? 'Bisneta' : isM ? 'Bisneto' : 'Bisneto(a)';
    }
    if (lang === 'de') return `Nachkomme (${down}. Generation)`;
    if (lang === 'en') return `Descendant (${down} generations down)`;
    if (lang === 'fr') return `Descendant (${down}e génération)`;
    return `Descendente (${down}ª geração)`;
  }

  // Siblings
  if (up === 1 && down === 1) {
    if (lang === 'de') return isF ? 'Schwester' : isM ? 'Bruder' : 'Geschwister';
    if (lang === 'en') return isF ? 'Sister' : isM ? 'Brother' : 'Sibling';
    if (lang === 'fr') return isF ? 'Sœur' : isM ? 'Frère' : 'Frère/Sœur';
    return isF ? 'Irmã' : isM ? 'Irmão' : 'Irmão/Irmã';
  }

  // Aunt / Uncle & Great-aunt / Great-uncle
  if (down === 1 && up >= 2) {
    if (up === 2) {
      if (lang === 'de') return isF ? 'Tante' : isM ? 'Onkel' : 'Onkel / Tante';
      if (lang === 'en') return isF ? 'Aunt' : isM ? 'Uncle' : 'Aunt / Uncle';
      if (lang === 'fr') return isF ? 'Tante' : isM ? 'Oncle' : 'Oncle / Tante';
      return isF ? 'Tia' : isM ? 'Tio' : 'Tio / Tia';
    }
    if (up === 3) {
      if (lang === 'de') return isF ? 'Großtante' : isM ? 'Großonkel' : 'Großonkel / Großtante';
      if (lang === 'en') return isF ? 'Great-aunt' : isM ? 'Great-uncle' : 'Great-aunt / Great-uncle';
      if (lang === 'fr') return isF ? 'Grand-tante' : isM ? 'Grand-oncle' : 'Grand-oncle / Grand-tante';
      return isF ? 'Tia-avó' : isM ? 'Tio-avô' : 'Tio-avô / Tia-avó';
    }
    const g = up - 2;
    if (lang === 'de') return `${g}× Ur-Groß${isF ? 'tante' : isM ? 'onkel' : 'onkel/-tante'}`;
    if (lang === 'en') return `${g}× Great-${isF ? 'aunt' : isM ? 'uncle' : 'aunt/uncle'}`;
    if (lang === 'fr') return `Arrière-grand-${isF ? 'tante' : 'oncle'} (${up - 1}e gén.)`;
    return `Tio-avô / Tia-avó (${up - 1}ª ger.)`;
  }

  // Niece / Nephew
  if (up === 1 && down >= 2) {
    if (down === 2) {
      if (lang === 'de') return isF ? 'Nichte' : isM ? 'Neffe' : 'Neffe / Nichte';
      if (lang === 'en') return isF ? 'Niece' : isM ? 'Nephew' : 'Niece / Nephew';
      if (lang === 'fr') return isF ? 'Nièce' : isM ? 'Neveu' : 'Neveu / Nièce';
      return isF ? 'Sobrinha' : isM ? 'Sobrinho' : 'Sobrinho(a)';
    }
    if (down === 3) {
      if (lang === 'de') return isF ? 'Großnichte' : isM ? 'Großneffe' : 'Großneffe / Großnichte';
      if (lang === 'en') return isF ? 'Grand-niece' : isM ? 'Grand-nephew' : 'Grand-niece / Grand-nephew';
      if (lang === 'fr') return isF ? 'Petite-nièce' : isM ? 'Petit-neveu' : 'Petit-neveu / Petite-nièce';
      return isF ? 'Sobrinha-neta' : isM ? 'Sobrinho-neto' : 'Sobrinho-neto(a)';
    }
    if (lang === 'de') return `Nachkomme von Geschwistern (${down - 1}. Gen.)`;
    if (lang === 'en') return `Great-grand-${isF ? 'niece' : isM ? 'nephew' : 'niece/nephew'} (${down - 2}×)`;
    if (lang === 'fr') return `Descendant de frère/sœur (${down - 1}e gén.)`;
    return `Descendente de irmão/irmã (${down - 1}ª ger.)`;
  }

  // Cousins (up >= 2 && down >= 2)
  const degree = Math.min(up, down) - 1;
  const removed = Math.abs(up - down);
  if (lang === 'de') {
    const base = isF ? 'Cousine' : isM ? 'Cousin' : 'Cousin/Cousine';
    if (removed === 0) return `${base} ${formatOrdinalDe(degree)} Grades`;
    return `${base} ${formatOrdinalDe(degree)} Grades (${removed} Gen. versetzt)`;
  }
  if (lang === 'en') {
    if (removed === 0) return `${formatOrdinalEn(degree)} cousin`;
    return `${formatOrdinalEn(degree)} cousin ${removed}× removed`;
  }
  if (lang === 'fr') {
    const base = isF ? 'Cousine' : 'Cousin';
    if (removed === 0) return `${base} au ${degree}e degré`;
    return `${base} au ${degree}e degré (${removed} gén. d'écart)`;
  }
  const base = isF ? 'Prima' : 'Primo';
  if (removed === 0) return `${base} em ${degree}º grau`;
  return `${base} em ${degree}º grau (${removed} ger. de diferença)`;
}

function partnerNoun(
  sp: ExportSpouseNode,
  lang: 'de' | 'en' | 'fr' | 'pt'
): string {
  const ended = isSpouseEnded(sp);
  const unmarried = Boolean(sp.is_unmarried);
  if (lang === 'de') {
    if (unmarried) return ended ? 'Ex-Partner' : 'Partner';
    return ended ? 'Ex-Ehepartner' : 'Ehepartner';
  }
  if (lang === 'en') {
    if (unmarried) return ended ? 'Ex-partner' : 'Partner';
    return ended ? 'Ex-spouse' : 'Spouse';
  }
  if (lang === 'fr') {
    if (unmarried) return ended ? 'Ex-partenaire' : 'Partenaire';
    return ended ? 'Ex-conjoint' : 'Conjoint';
  }
  if (unmarried) return ended ? 'Ex-parceiro(a)' : 'Parceiro(a)';
  return ended ? 'Ex-cônjuge' : 'Cônjuge';
}

function partnerOfPossessive(
  sp: ExportSpouseNode,
  lang: 'de' | 'en' | 'fr' | 'pt'
): string {
  const ended = isSpouseEnded(sp);
  const unmarried = Boolean(sp.is_unmarried);
  if (lang === 'de') {
    if (unmarried) return ended ? 'meines Ex-Partners' : 'meines Partners';
    return ended ? 'meines Ex-Ehepartners' : 'meines Ehepartners';
  }
  if (lang === 'en') {
    if (unmarried) return ended ? "my ex-partner's" : "my partner's";
    return ended ? "my ex-spouse's" : "my spouse's";
  }
  if (lang === 'fr') {
    if (unmarried) return ended ? 'de mon ex-partenaire' : 'de mon partenaire';
    return ended ? 'de mon ex-conjoint' : 'de mon conjoint';
  }
  if (unmarried) return ended ? 'do meu ex-parceiro(a)' : 'do meu parceiro(a)';
  return ended ? 'do meu ex-cônjuge' : 'do meu cônjuge';
}

function siblingInLawLabel(
  sex: string | undefined,
  ended: boolean,
  lang: 'de' | 'en' | 'fr' | 'pt'
): string {
  const isF = (sex || '').toUpperCase() === 'F';
  const isM = (sex || '').toUpperCase() === 'M';
  const exPrefix = ended ? 'Ex-' : '';
  if (lang === 'de') {
    if (isF) return `${exPrefix}Schwägerin`;
    if (isM) return `${exPrefix}Schwager`;
    return `${exPrefix}Schwager / Schwägerin`;
  }
  if (lang === 'en') {
    if (isF) return `${exPrefix}Sister-in-law`;
    if (isM) return `${exPrefix}Brother-in-law`;
    return `${exPrefix}Sibling-in-law`;
  }
  if (lang === 'fr') {
    if (isF) return `${exPrefix}Belle-sœur`;
    if (isM) return `${exPrefix}Beau-frère`;
    return `${exPrefix}Beau-frère / Belle-sœur`;
  }
  if (isF) return `${exPrefix}Cunhada`;
  if (isM) return `${exPrefix}Cunhado`;
  return `${exPrefix}Cunhado(a)`;
}

function parentInLawLabel(
  sex: string | undefined,
  ended: boolean,
  lang: 'de' | 'en' | 'fr' | 'pt'
): string {
  const isF = (sex || '').toUpperCase() === 'F';
  const isM = (sex || '').toUpperCase() === 'M';
  const exPrefix = ended ? 'Ex-' : '';
  if (lang === 'de') {
    if (isF) return `${exPrefix}Schwiegermutter`;
    if (isM) return `${exPrefix}Schwiegervater`;
    return `${exPrefix}Schwiegerelternteil`;
  }
  if (lang === 'en') {
    if (isF) return `${exPrefix}Mother-in-law`;
    if (isM) return `${exPrefix}Father-in-law`;
    return `${exPrefix}Parent-in-law`;
  }
  if (lang === 'fr') {
    if (isF) return `${exPrefix}Belle-mère`;
    if (isM) return `${exPrefix}Beau-père`;
    return `${exPrefix}Beau-parent`;
  }
  if (isF) return `${exPrefix}Sogra`;
  if (isM) return `${exPrefix}Sogro`;
  return `${exPrefix}Sogro(a)`;
}

function childInLawLabel(
  sex: string | undefined,
  ended: boolean,
  lang: 'de' | 'en' | 'fr' | 'pt'
): string {
  const isF = (sex || '').toUpperCase() === 'F';
  const isM = (sex || '').toUpperCase() === 'M';
  const exPrefix = ended ? 'Ex-' : '';
  if (lang === 'de') {
    if (isF) return `${exPrefix}Schwiegertochter`;
    if (isM) return `${exPrefix}Schwiegersohn`;
    return `${exPrefix}Schwiegerkind`;
  }
  if (lang === 'en') {
    if (isF) return `${exPrefix}Daughter-in-law`;
    if (isM) return `${exPrefix}Son-in-law`;
    return `${exPrefix}Child-in-law`;
  }
  if (lang === 'fr') {
    if (isF) return `${exPrefix}Belle-fille`;
    if (isM) return `${exPrefix}Gendre`;
    return `${exPrefix}Gendre / Belle-fille`;
  }
  if (isF) return `${exPrefix}Nora`;
  if (isM) return `${exPrefix}Genro`;
  return `${exPrefix}Genro / Nora`;
}

function composePartnerOfRelation(
  sp: ExportSpouseNode,
  relLabel: string,
  lang: 'de' | 'en' | 'fr' | 'pt'
): string {
  const noun = partnerNoun(sp, lang);
  if (lang === 'de') return `${noun} von ${relLabel}`;
  if (lang === 'en') return `${noun} of ${relLabel}`;
  if (lang === 'fr') return `${noun} de ${relLabel}`;
  return `${noun} de ${relLabel}`;
}

function composeRelationOfMyPartner(
  fromSp: ExportSpouseNode,
  relLabel: string,
  lang: 'de' | 'en' | 'fr' | 'pt'
): string {
  const poss = partnerOfPossessive(fromSp, lang);
  if (lang === 'en') return `${poss} ${relLabel}`;
  return `${relLabel} ${poss}`;
}

function reconstructUpPath(
  lcaCode: string,
  dists: Map<string, AncestorDistEntry>
): string[] {
  const fromLcaToStart: string[] = [];
  let curr: string | null = lcaCode;
  while (curr) {
    fromLcaToStart.push(curr);
    curr = dists.get(curr)?.prevCode ?? null;
  }
  return fromLcaToStart.reverse();
}

function computeBloodPath(
  fromCode: string,
  toCode: string,
  index: Map<string, IndexedNode>
): {
  lcaCode: string;
  lcaNode: ExportTreeNode;
  upSteps: number;
  downSteps: number;
  isHalfSibling: boolean;
  pathCodes: string[];
  steps: RelationshipStep[];
} | null {
  const fromDists = getAncestorDistances(fromCode, index);
  const toDists = getAncestorDistances(toCode, index);

  let bestLca: string | null = null;
  let bestUp = Infinity;
  let bestDown = Infinity;

  for (const [anc, fEntry] of fromDists.entries()) {
    const tEntry = toDists.get(anc);
    if (!tEntry) continue;
    const up = fEntry.dist;
    const down = tEntry.dist;
    const total = up + down;
    const bestTotal = bestUp + bestDown;

    const isDirect = up === 0 || down === 0;
    const bestIsDirect = bestUp === 0 || bestDown === 0;

    if (
      total < bestTotal ||
      (total === bestTotal && isDirect && !bestIsDirect) ||
      (total === bestTotal && isDirect === bestIsDirect && Math.abs(up - down) < Math.abs(bestUp - bestDown))
    ) {
      bestLca = anc;
      bestUp = up;
      bestDown = down;
    }
  }

  if (!bestLca) return null;

  const upPath = reconstructUpPath(bestLca, fromDists); // from -> ... -> lca
  const downFull = reconstructUpPath(bestLca, toDists).reverse(); // lca -> ... -> to
  const downPath = downFull.slice(1); // child of lca -> ... -> to
  const pathCodes = [...upPath, ...downPath];

  const steps: RelationshipStep[] = [];
  upPath.forEach((c, i) => {
    const n = index.get(c)!.node;
    steps.push({ code: c, name: n.name, edge: i === 0 ? 'start' : 'up' });
  });
  downPath.forEach(c => {
    const n = index.get(c)!.node;
    steps.push({ code: c, name: n.name, edge: 'down' });
  });

  const fromEntry = index.get(fromCode);
  const toEntry = index.get(toCode);
  const isHalf =
    bestUp === 1 && bestDown === 1 && Boolean(fromEntry && toEntry && isHalfSiblingPair(fromEntry, toEntry));

  return {
    lcaCode: bestLca,
    lcaNode: index.get(bestLca)!.node,
    upSteps: bestUp,
    downSteps: bestDown,
    isHalfSibling: isHalf,
    pathCodes,
    steps,
  };
}

function formatViaExplanation(
  anchorA: ExportTreeNode,
  anchorB: ExportTreeNode | null,
  lang: 'de' | 'en' | 'fr' | 'pt'
): string {
  const prefix = { de: 'Über', en: 'Via', fr: 'Via', pt: 'Via' }[lang];
  if (!anchorB || anchorA.henry_code === anchorB.henry_code) {
    return `${prefix} [${anchorA.henry_code}] ${anchorA.name}`;
  }
  return `${prefix} [${anchorA.henry_code}] ${anchorA.name} ↔ [${anchorB.henry_code}] ${anchorB.name}`;
}

export function findRelationship(
  root: ExportTreeNode,
  fromCode: string,
  toCode: string,
  lang: 'de' | 'en' | 'fr' | 'pt' = 'de'
): RelationshipResult | null {
  const index = indexTree(root);
  const fromId = resolveIdentity(root, fromCode, index);
  const toId = resolveIdentity(root, toCode, index);
  if (!fromId || !toId) return null;

  // Same canonical identity
  if (fromId.code === toId.code) {
    const sameName = fromId.kind === 'person' ? fromId.node.name : fromId.spouse.name;
    const sameLabel = {
      de: 'Dieselbe Person',
      en: 'Same person',
      fr: 'Même personne',
      pt: 'Mesma pessoa',
    }[lang];
    return {
      fromCode: fromId.code,
      toCode: toId.code,
      fromName: sameName,
      toName: sameName,
      upSteps: 0,
      downSteps: 0,
      commonAncestorCode: fromId.kind === 'person' ? fromId.code : fromId.anchorNode.henry_code,
      commonAncestorName: fromId.kind === 'person' ? fromId.node.name : fromId.anchorNode.name,
      label: sameLabel,
      explanation: sameLabel,
      pathCodes: [fromId.kind === 'person' ? fromId.code : fromId.anchorNode.henry_code],
      steps: [{ code: fromId.code, name: sameName, edge: 'start' }],
    };
  }

  // Case 1: Person -> Person (blood relationship)
  if (fromId.kind === 'person' && toId.kind === 'person') {
    const bp = computeBloodPath(fromId.code, toId.code, index);
    if (!bp) return null;
    const label = bp.isHalfSibling
      ? describeHalfSibling(toId.node.sex, lang)
      : describeBloodRelationship(bp.upSteps, bp.downSteps, toId.node.sex, lang);
    let explanation = '';
    if (bp.upSteps === 0 || bp.downSteps === 0) {
      const dist = Math.max(bp.upSteps, bp.downSteps);
      explanation =
        lang === 'de'
          ? `Direkte Linie (${dist} Generation${dist > 1 ? 'en' : ''})`
          : lang === 'en'
            ? `Direct lineage (${dist} generation${dist > 1 ? 's' : ''})`
            : lang === 'fr'
              ? `Ligne directe (${dist} génération${dist > 1 ? 's' : ''})`
              : `Linha direta (${dist} geraç${dist > 1 ? 'ões' : 'ão'})`;
    } else if (bp.isHalfSibling) {
      explanation =
        lang === 'de'
          ? `Gemeinsamer Elternteil: [${bp.lcaCode}] ${bp.lcaNode.name}`
          : lang === 'en'
            ? `Common parent: [${bp.lcaCode}] ${bp.lcaNode.name}`
            : lang === 'fr'
              ? `Parent commun : [${bp.lcaCode}] ${bp.lcaNode.name}`
              : `Progenitor comum: [${bp.lcaCode}] ${bp.lcaNode.name}`;
    } else {
      explanation =
        lang === 'de'
          ? `Gemeinsamer Vorfahre: [${bp.lcaCode}] ${bp.lcaNode.name}`
          : lang === 'en'
            ? `Common ancestor: [${bp.lcaCode}] ${bp.lcaNode.name}`
            : lang === 'fr'
              ? `Ancêtre commun : [${bp.lcaCode}] ${bp.lcaNode.name}`
              : `Antepassado comum: [${bp.lcaCode}] ${bp.lcaNode.name}`;
    }

    return {
      fromCode: fromId.code,
      toCode: toId.code,
      fromName: fromId.node.name,
      toName: toId.node.name,
      upSteps: bp.upSteps,
      downSteps: bp.downSteps,
      commonAncestorCode: bp.lcaCode,
      commonAncestorName: bp.lcaNode.name,
      label,
      explanation,
      pathCodes: bp.pathCodes,
      steps: bp.steps,
    };
  }

  // Case 2: Person -> Married-in Spouse
  if (fromId.kind === 'person' && toId.kind === 'spouse') {
    const bp = computeBloodPath(fromId.code, toId.anchorNode.henry_code, index);
    if (!bp) return null;
    const ended = isSpouseEnded(toId.spouse);
    let label = '';
    if (bp.upSteps === 0 && bp.downSteps === 0) {
      label = partnerNoun(toId.spouse, lang);
    } else if (bp.upSteps === 1 && bp.downSteps === 1) {
      label = siblingInLawLabel(toId.spouse.sex, ended, lang);
    } else if (bp.upSteps === 0 && bp.downSteps === 1) {
      label = childInLawLabel(toId.spouse.sex, ended, lang);
    } else {
      const bloodLabel = describeBloodRelationship(bp.upSteps, bp.downSteps, toId.anchorNode.sex, lang);
      label = composePartnerOfRelation(toId.spouse, bloodLabel, lang);
    }

    return {
      fromCode: fromId.code,
      toCode: toId.code,
      fromName: fromId.node.name,
      toName: toId.spouse.name,
      upSteps: bp.upSteps,
      downSteps: bp.downSteps,
      commonAncestorCode: bp.lcaCode,
      commonAncestorName: bp.lcaNode.name,
      label,
      explanation: formatViaExplanation(toId.anchorNode, null, lang),
      pathCodes: bp.pathCodes,
      steps: [...bp.steps, { code: toId.code, name: toId.spouse.name, edge: 'spouse' }],
    };
  }

  // Case 3: Married-in Spouse -> Person
  if (fromId.kind === 'spouse' && toId.kind === 'person') {
    const bp = computeBloodPath(fromId.anchorNode.henry_code, toId.code, index);
    if (!bp) return null;
    const ended = isSpouseEnded(fromId.spouse);
    let label = '';
    if (bp.upSteps === 0 && bp.downSteps === 0) {
      label = partnerNoun(fromId.spouse, lang);
    } else if (bp.upSteps === 1 && bp.downSteps === 0) {
      label = parentInLawLabel(toId.node.sex, ended, lang);
    } else if (bp.upSteps === 1 && bp.downSteps === 1) {
      label = siblingInLawLabel(toId.node.sex, ended, lang);
    } else {
      const bloodLabel = describeBloodRelationship(bp.upSteps, bp.downSteps, toId.node.sex, lang);
      label = composeRelationOfMyPartner(fromId.spouse, bloodLabel, lang);
    }

    const steps = [...bp.steps];
    if (steps.length > 0) steps[0] = { ...steps[0], edge: 'spouse' };
    steps.unshift({ code: fromId.code, name: fromId.spouse.name, edge: 'start' });

    return {
      fromCode: fromId.code,
      toCode: toId.code,
      fromName: fromId.spouse.name,
      toName: toId.node.name,
      upSteps: bp.upSteps,
      downSteps: bp.downSteps,
      commonAncestorCode: bp.lcaCode,
      commonAncestorName: bp.lcaNode.name,
      label,
      explanation: formatViaExplanation(fromId.anchorNode, null, lang),
      pathCodes: bp.pathCodes,
      steps,
    };
  }

  // Case 4: Married-in Spouse -> Married-in Spouse
  if (fromId.kind === 'spouse' && toId.kind === 'spouse') {
    const bp = computeBloodPath(fromId.anchorNode.henry_code, toId.anchorNode.henry_code, index);
    if (!bp) return null;

    let label = '';
    if (fromId.anchorNode.henry_code === toId.anchorNode.henry_code) {
      const toNoun = partnerNoun(toId.spouse, lang);
      const fromPoss = partnerOfPossessive(fromId.spouse, lang);
      if (lang === 'de') label = `Weiterer ${toNoun} ${fromPoss}`;
      else if (lang === 'en') label = `Another ${toNoun.toLowerCase()} of ${fromPoss.replace(/'s$/, '')}`;
      else if (lang === 'fr') label = `Autre ${toNoun.toLowerCase()} ${fromPoss}`;
      else label = `Outro(a) ${toNoun.toLowerCase()} ${fromPoss}`;
    } else {
      const bloodBetweenAnchors = bp.isHalfSibling
        ? describeHalfSibling(toId.anchorNode.sex, lang)
        : describeBloodRelationship(
            bp.upSteps,
            bp.downSteps,
            toId.anchorNode.sex,
            lang
          );
      const inner = composeRelationOfMyPartner(fromId.spouse, bloodBetweenAnchors, lang);
      label = composePartnerOfRelation(toId.spouse, inner, lang);
    }

    const steps = [...bp.steps];
    if (steps.length > 0) steps[0] = { ...steps[0], edge: 'spouse' };
    steps.unshift({ code: fromId.code, name: fromId.spouse.name, edge: 'start' });
    steps.push({ code: toId.code, name: toId.spouse.name, edge: 'spouse' });

    return {
      fromCode: fromId.code,
      toCode: toId.code,
      fromName: fromId.spouse.name,
      toName: toId.spouse.name,
      upSteps: bp.upSteps,
      downSteps: bp.downSteps,
      commonAncestorCode: bp.lcaCode,
      commonAncestorName: bp.lcaNode.name,
      label,
      explanation: formatViaExplanation(fromId.anchorNode, toId.anchorNode, lang),
      pathCodes: bp.pathCodes,
      steps,
    };
  }

  return null;
}
