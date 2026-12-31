/**
 * Shared deterministic Partner Code logic (`<Henry>-<Order>`).
 *
 * Rules:
 * - Every partnership of a descendant with Henry code `H` receives the code `H-<order>` (1-based,
 *   including unmarried and implex partnerships, so codes remain stable even when there is only 1 partner).
 * - If a partner is themselves a descendant (implex), their own Henry code remains their primary identity,
 *   while `H-<order>` works additionally as a searchable/scannable alias.
 */

export interface PartnerCodePersonLike {
  id: string;
  proband_data?: Record<string, { henry_code: string; generation?: number }>;
  spouses?: Array<{ id: string }>;
}

export interface PartnerCodeIndex {
  /** Non-descendant personId -> canonical partner codes (e.g. ["121-1"]). */
  codesByPersonId: Map<string, string[]>;
  /** All partner codes (including implex aliases) -> partner personId. */
  aliasToPersonId: Map<string, string>;
  /** All partner codes (including implex aliases) per personId (used for search matching). */
  allAliasesByPersonId: Map<string, string[]>;
}

export function formatPartnerCode(parentHenryCode: string, order: number): string {
  const cleanParent = (parentHenryCode || '').trim();
  if (!cleanParent || !Number.isFinite(order) || order < 1) return '';
  return `${cleanParent}-${Math.floor(order)}`;
}

/**
 * Builds an index of partner codes relative to a specific proband (`probandId`).
 *
 * When a descendant has multiple partnerships, `<order>` follows the exact order of `p.spouses`
 * (matching `buildInteractiveExportTree` in `exportTreeBuilder.ts` and `csv_export.rs`).
 */
export function buildDesktopPartnerCodeMap(
  persons: PartnerCodePersonLike[],
  probandId: string | null | undefined
): PartnerCodeIndex {
  const codesByPersonId = new Map<string, string[]>();
  const aliasToPersonId = new Map<string, string>();
  const allAliasesByPersonId = new Map<string, string[]>();

  if (!probandId || !Array.isArray(persons) || persons.length === 0) {
    return { codesByPersonId, aliasToPersonId, allAliasesByPersonId };
  }

  const descendantIds = new Set<string>();
  const descendants: Array<{ person: PartnerCodePersonLike; henryCode: string }> = [];

  for (const p of persons) {
    const h = p.proband_data?.[probandId]?.henry_code?.trim();
    if (h) {
      descendantIds.add(p.id);
      descendants.push({ person: p, henryCode: h });
    }
  }

  // Deterministic ordering by Henry code (so multi-partner external spouses get stable display ordering)
  descendants.sort((a, b) =>
    a.henryCode.localeCompare(b.henryCode, undefined, { numeric: true, sensitivity: 'base' })
  );

  for (const { person, henryCode } of descendants) {
    const spouses = person.spouses || [];
    for (let idx = 0; idx < spouses.length; idx++) {
      const spId = spouses[idx].id;
      if (!spId) continue;
      const partnerCode = formatPartnerCode(henryCode, idx + 1);
      if (!partnerCode) continue;

      if (!aliasToPersonId.has(partnerCode)) {
        aliasToPersonId.set(partnerCode, spId);
      }

      let aliasList = allAliasesByPersonId.get(spId);
      if (!aliasList) {
        aliasList = [];
        allAliasesByPersonId.set(spId, aliasList);
      }
      if (!aliasList.includes(partnerCode)) {
        aliasList.push(partnerCode);
      }

      if (!descendantIds.has(spId)) {
        let primaryList = codesByPersonId.get(spId);
        if (!primaryList) {
          primaryList = [];
          codesByPersonId.set(spId, primaryList);
        }
        if (!primaryList.includes(partnerCode)) {
          primaryList.push(partnerCode);
        }
      }
    }
  }

  return { codesByPersonId, aliasToPersonId, allAliasesByPersonId };
}

/**
 * Returns the primary partner codes for display (empty if the person has their own Henry code).
 */
export function getPrimaryPartnerCodes(
  personId: string,
  index: PartnerCodeIndex | null | undefined
): string[] {
  if (!index || !personId) return [];
  return index.codesByPersonId.get(personId) || [];
}

/**
 * Returns the first display code for a person under `probandId`:
 * - own Henry code if descendant (including implex)
 * - otherwise first partner code (e.g. `121-1`)
 */
export function getEffectiveDisplayCode(
  person: PartnerCodePersonLike | null | undefined,
  probandId: string | null | undefined,
  index: PartnerCodeIndex | null | undefined
): string | null {
  if (!person || !probandId) return null;
  const own = person.proband_data?.[probandId]?.henry_code?.trim();
  if (own) return own;
  const pCodes = getPrimaryPartnerCodes(person.id, index);
  return pCodes.length > 0 ? pCodes[0] : null;
}

/**
 * Checks whether a query string matches a person's own Henry code(s) or any associated partner code/alias.
 */
export function matchesPersonCodeQuery(
  person: PartnerCodePersonLike,
  rawQuery: string,
  probandId: string | null | undefined,
  index: PartnerCodeIndex | null | undefined,
  matchAllProbands: boolean = false
): boolean {
  const qLower = (rawQuery || '').toLowerCase().trim();
  if (!qLower) return false;
  const cleanQuery = qLower.replace(/[\[\]]/g, '').trim();
  if (!cleanQuery) return false;

  const matchesSingle = (code: string): boolean => {
    const cLower = code.toLowerCase();
    return cLower.includes(cleanQuery) || `[${cLower}]`.includes(qLower);
  };

  if (probandId) {
    const ownActive = person.proband_data?.[probandId]?.henry_code;
    if (ownActive && matchesSingle(ownActive)) return true;
  }

  if (matchAllProbands && person.proband_data) {
    for (const pb of Object.values(person.proband_data)) {
      if (pb?.henry_code && matchesSingle(pb.henry_code)) return true;
    }
  }

  if (index) {
    const aliases = index.allAliasesByPersonId.get(person.id);
    if (aliases) {
      for (const alias of aliases) {
        if (matchesSingle(alias)) return true;
      }
    }
  }

  return false;
}
