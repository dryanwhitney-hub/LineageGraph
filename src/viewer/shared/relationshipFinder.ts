import type { ExportTreeNode } from '../../utils/htmlExport';

export interface RelationshipStep {
  code: string;
  name: string;
  edge: 'start' | 'up' | 'down' | 'implex';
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
}

function indexTree(root: ExportTreeNode): Map<string, IndexedNode> {
  const map = new Map<string, IndexedNode>();
  function walk(n: ExportTreeNode, parentCode: string | null) {
    if (n.henry_code) {
      map.set(n.henry_code, { node: n, parentCode });
    }
    for (const c of n.children || []) {
      walk(c, n.henry_code || parentCode);
    }
  }
  walk(root, null);
  return map;
}

function getAncestors(
  code: string,
  index: Map<string, IndexedNode>
): string[] {
  const chain: string[] = [];
  let curr: string | null = code;
  const seen = new Set<string>();
  while (curr && !seen.has(curr)) {
    seen.add(curr);
    chain.push(curr);
    curr = index.get(curr)?.parentCode ?? null;
  }
  return chain;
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

export function findRelationship(
  root: ExportTreeNode,
  fromCode: string,
  toCode: string,
  lang: 'de' | 'en' | 'fr' | 'pt' = 'de'
): RelationshipResult | null {
  const index = indexTree(root);
  const fromEntry = index.get(fromCode);
  const toEntry = index.get(toCode);
  if (!fromEntry || !toEntry) return null;

  const fromAncestors = getAncestors(fromCode, index);
  const toAncestors = getAncestors(toCode, index);
  const toPos = new Map<string, number>();
  toAncestors.forEach((c, idx) => toPos.set(c, idx));

  let lcaCode: string | null = null;
  let upSteps = 0;
  let downSteps = 0;

  for (let i = 0; i < fromAncestors.length; i++) {
    const anc = fromAncestors[i];
    if (toPos.has(anc)) {
      lcaCode = anc;
      upSteps = i;
      downSteps = toPos.get(anc)!;
      break;
    }
  }

  if (!lcaCode) return null;

  const upPath = fromAncestors.slice(0, upSteps + 1); // from -> ... -> lca
  const downPath = toAncestors.slice(0, downSteps).reverse(); // child of lca -> ... -> to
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

  const lcaNode = index.get(lcaCode)!.node;
  const label = describeBloodRelationship(upSteps, downSteps, toEntry.node.sex, lang);

  let explanation = '';
  if (upSteps === 0 && downSteps === 0) {
    explanation = label;
  } else if (upSteps === 0 || downSteps === 0) {
    explanation =
      lang === 'de'
        ? `Direkte Linie (${Math.max(upSteps, downSteps)} Generation${Math.max(upSteps, downSteps) > 1 ? 'en' : ''})`
        : lang === 'en'
          ? `Direct lineage (${Math.max(upSteps, downSteps)} generation${Math.max(upSteps, downSteps) > 1 ? 's' : ''})`
          : lang === 'fr'
            ? `Ligne directe (${Math.max(upSteps, downSteps)} génération${Math.max(upSteps, downSteps) > 1 ? 's' : ''})`
            : `Linha direta (${Math.max(upSteps, downSteps)} geraç${Math.max(upSteps, downSteps) > 1 ? 'ões' : 'ão'})`;
  } else {
    explanation =
      lang === 'de'
        ? `Gemeinsamer Vorfahre: [${lcaCode}] ${lcaNode.name}`
        : lang === 'en'
          ? `Common ancestor: [${lcaCode}] ${lcaNode.name}`
          : lang === 'fr'
            ? `Ancêtre commun : [${lcaCode}] ${lcaNode.name}`
            : `Antepassado comum: [${lcaCode}] ${lcaNode.name}`;
  }

  return {
    fromCode,
    toCode,
    fromName: fromEntry.node.name,
    toName: toEntry.node.name,
    upSteps,
    downSteps,
    commonAncestorCode: lcaCode,
    commonAncestorName: lcaNode.name,
    label,
    explanation,
    pathCodes,
    steps,
  };
}
