import type { ExportTreeNode } from '../../utils/exportTreeBuilder';
import {
  findRelationship,
  resolveIdentity,
  type RelationshipResult,
} from './relationshipFinder.ts';
import type { ViewerLocale } from './viewerI18n';

export interface QrScannedIdentity {
  code: string;
  name: string;
  isSpouse: boolean;
}

export type QrScanOutcome =
  | { kind: 'unknown'; rawCode: string }
  | { kind: 'prompt_my_start'; scanned: QrScannedIdentity }
  | { kind: 'self_scan'; scanned: QrScannedIdentity }
  | {
      kind: 'kinship_card';
      me: QrScannedIdentity;
      scanned: QrScannedIdentity;
      relationship: RelationshipResult | null;
    };

function toIdentity(
  resolved: NonNullable<ReturnType<typeof resolveIdentity>>
): QrScannedIdentity {
  if (resolved.kind === 'spouse') {
    return {
      code: resolved.code,
      name: resolved.spouse.name,
      isSpouse: true,
    };
  }
  return {
    code: resolved.code,
    name: resolved.node.name,
    isSpouse: false,
  };
}

/**
 * Evaluates a scanned QR / deep-link code according to the 2-stage reunion workflow:
 * - Unknown code -> `unknown`
 * - No `myHenryCode` configured yet -> `prompt_my_start`
 * - Scanning own badge -> `self_scan`
 * - Scanning another guest -> `kinship_card` with computed relationship
 */
export function evaluateQrScanOutcome(
  rootNode: ExportTreeNode,
  scannedCode: string,
  myHenryCode: string | null | undefined,
  lang: ViewerLocale
): QrScanOutcome {
  const scannedResolved = resolveIdentity(rootNode, scannedCode);
  if (!scannedResolved) {
    return { kind: 'unknown', rawCode: scannedCode };
  }
  const scanned = toIdentity(scannedResolved);

  const myResolved = myHenryCode ? resolveIdentity(rootNode, myHenryCode) : null;
  if (!myResolved) {
    return { kind: 'prompt_my_start', scanned };
  }
  const me = toIdentity(myResolved);

  if (me.code === scanned.code) {
    return { kind: 'self_scan', scanned };
  }

  const relationship = findRelationship(rootNode, me.code, scanned.code, lang);
  return {
    kind: 'kinship_card',
    me,
    scanned,
    relationship,
  };
}
