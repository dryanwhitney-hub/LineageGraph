export type DatePrecision = 'exact' | 'month_year' | 'year_only' | 'approx' | 'excluded' | 'empty';

export interface ParsedGedcomDate {
  raw: string;
  year: number | null;
  month: number | null; // 1..12
  day: number | null;   // 1..31
  precision: DatePrecision;
}

const MONTH_MAP: Record<string, number> = {
  JAN: 1,
  FEB: 2,
  MAR: 3,
  MRZ: 3,
  APR: 4,
  MAY: 5,
  MAI: 5,
  JUN: 6,
  JUL: 7,
  AUG: 8,
  SEP: 9,
  SEPT: 9,
  OCT: 10,
  OKT: 10,
  NOV: 11,
  DEC: 12,
  DEZ: 12,
};

const EXCLUDED_PREFIX_RE = /^(BEF|AFT|BET|FROM|TO|INT|VOR|NACH|ZWISCHEN|BIS)\b/i;
const APPROX_PREFIX_RE = /^(ABT|CA\.?|CAL|EST|CIR|UM)\s+/i;

/**
 * Parses a GEDCOM or ISO/German date string into structured components and precision.
 */
export function parseGedcomDate(raw: string | null | undefined): ParsedGedcomDate {
  const trimmed = (raw ?? '').trim();
  if (!trimmed) {
    return { raw: '', year: null, month: null, day: null, precision: 'empty' };
  }

  // Range / boundary qualifiers are excluded from point-in-time & age calculations
  if (EXCLUDED_PREFIX_RE.test(trimmed) || /\b(AND|UND)\b/i.test(trimmed)) {
    return { raw: trimmed, year: null, month: null, day: null, precision: 'excluded' };
  }

  let isApprox = false;
  let cleaned = trimmed;
  if (APPROX_PREFIX_RE.test(cleaned)) {
    isApprox = true;
    cleaned = cleaned.replace(APPROX_PREFIX_RE, '').trim();
  }

  // Handle dual-dating like 1720/21 or 1720/1721 -> treat as approx first year
  const dualYearMatch = cleaned.match(/^(\d{4})\/\d{2,4}$/);
  if (dualYearMatch) {
    return {
      raw: trimmed,
      year: parseInt(dualYearMatch[1], 10),
      month: null,
      day: null,
      precision: 'approx',
    };
  }

  // ISO: YYYY-MM-DD
  const isoMatch = cleaned.match(/^(\d{4})-(\d{1,2})-(\d{1,2})$/);
  if (isoMatch) {
    const year = parseInt(isoMatch[1], 10);
    const month = parseInt(isoMatch[2], 10);
    const day = parseInt(isoMatch[3], 10);
    if (month >= 1 && month <= 12 && day >= 1 && day <= 31) {
      return {
        raw: trimmed,
        year,
        month,
        day,
        precision: isApprox ? 'approx' : 'exact',
      };
    }
  }

  // German: DD.MM.YYYY
  const deMatch = cleaned.match(/^(\d{1,2})\.(\d{1,2})\.(\d{4})$/);
  if (deMatch) {
    const day = parseInt(deMatch[1], 10);
    const month = parseInt(deMatch[2], 10);
    const year = parseInt(deMatch[3], 10);
    if (month >= 1 && month <= 12 && day >= 1 && day <= 31) {
      return {
        raw: trimmed,
        year,
        month,
        day,
        precision: isApprox ? 'approx' : 'exact',
      };
    }
  }

  // GEDCOM: DD MMM YYYY
  const gedcomFullMatch = cleaned.match(/^(\d{1,2})\s+([A-Za-z]+)\.?\s+(\d{3,4})$/);
  if (gedcomFullMatch) {
    const day = parseInt(gedcomFullMatch[1], 10);
    const month = MONTH_MAP[gedcomFullMatch[2].toUpperCase()] ?? null;
    const year = parseInt(gedcomFullMatch[3], 10);
    if (month && day >= 1 && day <= 31) {
      return {
        raw: trimmed,
        year,
        month,
        day,
        precision: isApprox ? 'approx' : 'exact',
      };
    }
  }

  // GEDCOM: MMM YYYY
  const gedcomMonthYearMatch = cleaned.match(/^([A-Za-z]+)\.?\s+(\d{3,4})$/);
  if (gedcomMonthYearMatch) {
    const month = MONTH_MAP[gedcomMonthYearMatch[1].toUpperCase()] ?? null;
    const year = parseInt(gedcomMonthYearMatch[2], 10);
    if (month) {
      return {
        raw: trimmed,
        year,
        month,
        day: null,
        precision: isApprox ? 'approx' : 'month_year',
      };
    }
  }

  // ISO month: YYYY-MM or MM.YYYY
  const isoMonthMatch = cleaned.match(/^(\d{4})-(\d{1,2})$/);
  if (isoMonthMatch) {
    const year = parseInt(isoMonthMatch[1], 10);
    const month = parseInt(isoMonthMatch[2], 10);
    if (month >= 1 && month <= 12) {
      return {
        raw: trimmed,
        year,
        month,
        day: null,
        precision: isApprox ? 'approx' : 'month_year',
      };
    }
  }

  // Year only: YYYY (or 3-4 digits)
  const yearOnlyMatch = cleaned.match(/^(\d{3,4})$/);
  if (yearOnlyMatch) {
    return {
      raw: trimmed,
      year: parseInt(yearOnlyMatch[1], 10),
      month: null,
      day: null,
      precision: isApprox ? 'approx' : 'year_only',
    };
  }

  return { raw: trimmed, year: null, month: null, day: null, precision: 'excluded' };
}

/**
 * Checks if a parsed date is usable under the current exactness setting.
 */
export function isDateUsable(parsed: ParsedGedcomDate, onlyExactDates: boolean): boolean {
  if (parsed.year === null || parsed.precision === 'empty' || parsed.precision === 'excluded') {
    return false;
  }
  if (onlyExactDates) {
    return parsed.precision === 'exact';
  }
  return true;
}

function rawDiffYears(d1: ParsedGedcomDate, d2: ParsedGedcomDate): number | null {
  if (d1.year === null || d2.year === null) return null;
  if (d1.month && d1.day && d2.month && d2.day) {
    const t1 = Date.UTC(d1.year, d1.month - 1, d1.day);
    const t2 = Date.UTC(d2.year, d2.month - 1, d2.day);
    return (t2 - t1) / (365.2425 * 24 * 60 * 60 * 1000);
  }
  if (d1.month && d2.month) {
    return d2.year - d1.year + (d2.month - d1.month) / 12;
  }
  return d2.year - d1.year;
}

/**
 * Computes fractional age in years between two parsed dates.
 * Returns null if dates are unusable or result is outside plausible human bounds [0, 115].
 */
export function computeAgeYears(
  birth: ParsedGedcomDate,
  event: ParsedGedcomDate,
  onlyExactDates: boolean
): number | null {
  if (!isDateUsable(birth, onlyExactDates) || !isDateUsable(event, onlyExactDates)) {
    return null;
  }
  const years = rawDiffYears(birth, event);
  if (years === null || years < 0 || years > 115) return null;
  return years;
}

/**
 * Computes fractional years between two events (e.g. sibling birth interval).
 */
export function computeIntervalYears(
  earlier: ParsedGedcomDate,
  later: ParsedGedcomDate,
  onlyExactDates: boolean
): number | null {
  if (!isDateUsable(earlier, onlyExactDates) || !isDateUsable(later, onlyExactDates)) {
    return null;
  }
  const years = rawDiffYears(earlier, later);
  if (years === null || years < 0 || years > 50) return null;
  return years;
}

/**
 * Computes signed fractional difference in years (later - earlier) between two parsed dates.
 * Returns null if dates are unusable or outside [minDiff, maxDiff].
 */
export function computeSignedDiffYears(
  earlier: ParsedGedcomDate,
  later: ParsedGedcomDate,
  onlyExactDates: boolean,
  minDiff = -70,
  maxDiff = 70
): number | null {
  if (!isDateUsable(earlier, onlyExactDates) || !isDateUsable(later, onlyExactDates)) {
    return null;
  }
  const years = rawDiffYears(earlier, later);
  if (years === null || years < minDiff || years > maxDiff) return null;
  return years;
}

/**
 * Returns the 1-based century for a year (e.g. 1842 -> 19).
 */
export function getCentury(year: number): number {
  return Math.floor((year - 1) / 100) + 1;
}

export type YearBoundKind = 'exact' | 'approx' | 'bef' | 'aft' | 'bet' | 'none';

export interface YearBounds {
  min: number | null;
  max: number | null;
  mid: number | null;
  kind: YearBoundKind;
}

const NONE_BOUNDS: YearBounds = { min: null, max: null, mid: null, kind: 'none' };

function extractYearFromFragment(fragment: string): number | null {
  const cleaned = fragment.trim();
  if (!cleaned) return null;

  // Try full parser first (handles DD MMM YYYY, YYYY-MM-DD, DD.MM.YYYY, ABT YYYY, dual-year, YYYY)
  const parsed = parseGedcomDate(cleaned);
  if (parsed.year !== null) return parsed.year;

  // Fallback for fragments like "1720/21" or trailing 3-4 digit year after month/day
  const dualMatch = cleaned.match(/\b(\d{4})\/\d{2,4}\b/);
  if (dualMatch) return parseInt(dualMatch[1], 10);

  const isoMatch = cleaned.match(/^(\d{4})-\d{1,2}(?:-\d{1,2})?$/);
  if (isoMatch) return parseInt(isoMatch[1], 10);

  const deMatch = cleaned.match(/^\d{1,2}\.\d{1,2}\.(\d{4})$/);
  if (deMatch) return parseInt(deMatch[1], 10);

  const yearMatch = cleaned.match(/(?:^|\s)(\d{3,4})$/);
  if (yearMatch) return parseInt(yearMatch[1], 10);

  return null;
}

/**
 * Additive GEDCOM year-bound extractor that also understands BEF/VOR, AFT/NACH,
 * BET..AND / ZWISCHEN..UND and FROM..TO / VON..BIS ranges without altering parseGedcomDate().
 */
export function extractYearBounds(raw: string | null | undefined): YearBounds {
  const trimmed = (raw ?? '').trim();
  if (!trimmed) return NONE_BOUNDS;

  // 1. BET ... AND ... / ZWISCHEN ... UND ...
  const betMatch = trimmed.match(/^(?:BET|ZWISCHEN)\s+(.+?)\s+(?:AND|UND)\s+(.+)$/i);
  if (betMatch) {
    const y1 = extractYearFromFragment(betMatch[1]);
    const y2 = extractYearFromFragment(betMatch[2]);
    if (y1 !== null && y2 !== null) {
      const min = Math.min(y1, y2);
      const max = Math.max(y1, y2);
      return { min, max, mid: Math.round((min + max) / 2), kind: 'bet' };
    }
    return NONE_BOUNDS;
  }

  // 2. FROM ... TO ... / VON ... BIS ...
  const fromToMatch = trimmed.match(/^(?:FROM|VON)\s+(.+?)\s+(?:TO|BIS)\s+(.+)$/i);
  if (fromToMatch) {
    const y1 = extractYearFromFragment(fromToMatch[1]);
    const y2 = extractYearFromFragment(fromToMatch[2]);
    if (y1 !== null && y2 !== null) {
      const min = Math.min(y1, y2);
      const max = Math.max(y1, y2);
      return { min, max, mid: Math.round((min + max) / 2), kind: 'bet' };
    }
    return NONE_BOUNDS;
  }

  // 3. BEF / VOR / TO / BIS (upper bound)
  const befMatch = trimmed.match(/^(?:BEF|VOR|TO|BIS)\.?\s+(.+)$/i);
  if (befMatch) {
    const y = extractYearFromFragment(befMatch[1]);
    if (y !== null) {
      return { min: null, max: y, mid: null, kind: 'bef' };
    }
    return NONE_BOUNDS;
  }

  // 4. AFT / NACH / FROM / VON (lower bound)
  const aftMatch = trimmed.match(/^(?:AFT|NACH|FROM|VON)\.?\s+(.+)$/i);
  if (aftMatch) {
    const y = extractYearFromFragment(aftMatch[1]);
    if (y !== null) {
      return { min: y, max: null, mid: null, kind: 'aft' };
    }
    return NONE_BOUNDS;
  }

  // 5. Standard point dates (exact, month_year, year_only, approx / ABT / CA. / CAL / EST / CIR / UM / dual-year)
  const parsed = parseGedcomDate(trimmed);
  if (parsed.year !== null) {
    if (parsed.precision === 'approx') {
      return { min: parsed.year, max: parsed.year, mid: parsed.year, kind: 'approx' };
    }
    if (
      parsed.precision === 'exact' ||
      parsed.precision === 'month_year' ||
      parsed.precision === 'year_only'
    ) {
      return { min: parsed.year, max: parsed.year, mid: parsed.year, kind: 'exact' };
    }
  }

  return NONE_BOUNDS;
}
