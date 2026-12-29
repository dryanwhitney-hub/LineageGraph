import type { ExportSpouseNode, ExportTreeNode } from '../../utils/htmlExport';

export type PrivacyLevel = 'full' | 'living_minimal' | 'living_redacted';

export interface PrivacyFilterResult {
  rootNode: ExportTreeNode;
  filteredLivingCount: number;
  potentiallyLivingCount: number;
  totalNodes: number;
}

const DEFAULT_LIVING_CUTOFF_YEARS = 100;

function extractYear(dateStr: string | null | undefined): number | null {
  if (!dateStr) return null;
  const m = String(dateStr).match(/\b(1\d{3}|20\d{2})\b/);
  return m ? Number(m[1]) : null;
}

/**
 * Heuristic to detect potentially living individuals:
 * - If any death date or death place is present -> deceased (false).
 * - If birth or baptism year is present: living iff (currentYear - year) < cutoffYears.
 * - If no dates at all: uses parent birth year (+30y) or marriage year (-25y) if available.
 */
export function isPotentiallyLiving(
  birthDate: string | null | undefined,
  baptismDate: string | null | undefined,
  deathDate: string | null | undefined,
  deathPlace: string | null | undefined,
  referenceYear: number = new Date().getFullYear(),
  cutoffYears: number = DEFAULT_LIVING_CUTOFF_YEARS,
  estimatedFallbackBirthYear?: number | null
): boolean {
  if ((deathDate && deathDate.trim()) || (deathPlace && deathPlace.trim())) {
    return false;
  }
  const bYear = extractYear(birthDate) ?? extractYear(baptismDate) ?? estimatedFallbackBirthYear ?? null;
  if (bYear !== null) {
    return referenceYear - bYear < cutoffYears;
  }
  return false;
}

const REDACTED_LABELS: Record<string, string> = {
  de: 'Lebende Person',
  en: 'Living Person',
  fr: 'Personne vivante',
  pt: 'Pessoa viva',
};

function filterSpouse(
  sp: ExportSpouseNode,
  level: PrivacyLevel,
  redactedLabel: string,
  referenceYear: number,
  cutoffYears: number,
  partnerBirthYear: number | null
): ExportSpouseNode {
  if (level === 'full') return { ...sp };

  const marriageYear = extractYear(sp.marriage_date);
  const fallbackYear = marriageYear ? marriageYear - 25 : partnerBirthYear;
  const living = isPotentiallyLiving(
    sp.birth_date,
    null,
    sp.death_date,
    sp.death_place,
    referenceYear,
    cutoffYears,
    fallbackYear
  );

  if (!living) return { ...sp };

  if (level === 'living_redacted') {
    return {
      ...sp,
      name: redactedLabel,
      marriage_date: '',
      marriage_place: '',
      divorce_date: '',
      separation_date: '',
      birth_date: '',
      birth_place: '',
      death_date: '',
      death_place: '',
      father: '',
      mother: '',
      implex_name: sp.implex_code ? redactedLabel : '',
    };
  }

  // living_minimal: keep name & partnership link, strip sensitive dates/places
  return {
    ...sp,
    marriage_date: '',
    marriage_place: '',
    divorce_date: '',
    separation_date: '',
    birth_date: '',
    birth_place: '',
    father: '',
    mother: '',
  };
}

export function applyPrivacyFilter(
  rootNode: ExportTreeNode,
  level: PrivacyLevel,
  locale: 'de' | 'en' | 'fr' | 'pt' = 'de',
  referenceYear: number = new Date().getFullYear(),
  cutoffYears: number = DEFAULT_LIVING_CUTOFF_YEARS
): PrivacyFilterResult {
  const redactedLabel = REDACTED_LABELS[locale] || REDACTED_LABELS.de;
  let filteredLivingCount = 0;
  let potentiallyLivingCount = 0;
  let totalNodes = 0;

  function cloneAndFilter(
    node: ExportTreeNode,
    parentEstimatedBirthYear: number | null
  ): ExportTreeNode {
    totalNodes++;
    const ownBirthYear = extractYear(node.birth_date) ?? extractYear(node.baptism_date);
    const estBirthYear =
      ownBirthYear ?? (parentEstimatedBirthYear !== null ? parentEstimatedBirthYear + 28 : null);

    const living = isPotentiallyLiving(
      node.birth_date,
      node.baptism_date,
      node.death_date,
      node.death_place,
      referenceYear,
      cutoffYears,
      estBirthYear
    );

    const filteredChildren = (node.children || []).map(child =>
      cloneAndFilter(child, estBirthYear)
    );

    const filteredSpouses = (node.spouses || []).map(sp =>
      filterSpouse(sp, level, redactedLabel, referenceYear, cutoffYears, estBirthYear)
    );

    if (living) {
      potentiallyLivingCount++;
    }

    if (level === 'full' || !living) {
      return {
        ...node,
        spouses: filteredSpouses,
        children: filteredChildren,
      };
    }

    filteredLivingCount++;

    if (level === 'living_redacted') {
      return {
        ...node,
        name: redactedLabel,
        first_name: redactedLabel,
        last_name: '',
        birth_date: '',
        birth_place: '',
        baptism_date: '',
        baptism_place: '',
        death_date: '',
        death_place: '',
        occupation: '',
        religion: '',
        residence: '',
        notes: '',
        spouses: filteredSpouses,
        children: filteredChildren,
      };
    }

    // living_minimal: keep name + family relationships, hide exact vital dates, places, occupation, notes
    return {
      ...node,
      birth_date: '',
      birth_place: '',
      baptism_date: '',
      baptism_place: '',
      occupation: '',
      religion: '',
      residence: '',
      notes: '',
      spouses: filteredSpouses,
      children: filteredChildren,
    };
  }

  return {
    rootNode: cloneAndFilter(rootNode, null),
    filteredLivingCount,
    potentiallyLivingCount,
    totalNodes,
  };
}
