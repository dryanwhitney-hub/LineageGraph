import assert from 'node:assert/strict';
import { buildQrTargetUrl, parseQrHenryCode } from '../src/viewer/qrScanner.ts';
import { evaluateQrScanOutcome } from '../src/viewer/shared/qrWorkflow.ts';

function makeSpouse(order, parentCode, name, sex = 'F') {
  return {
    order,
    partner_code: `${parentCode}-${order}`,
    sex,
    name,
    is_unmarried: false,
    is_separated: false,
    separation_date: '',
    marriage_date: '1950',
    marriage_place: '',
    divorce_date: '',
    birth_date: '',
    birth_place: '',
    death_date: '',
    death_place: '',
    father: '',
    mother: '',
    implex_code: '',
    implex_name: '',
  };
}

function makeNode(code, name, sex, spouses = [], children = [], father = '') {
  return {
    id: `@I_${code}@`,
    henry_code: code,
    name,
    first_name: name.split(' ')[0],
    last_name: name.split(' ').slice(1).join(' '),
    sex,
    branch: 1,
    generation: code.length,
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
    father,
    mother: '',
    spouses,
    path_stopped: false,
    continued_code: '',
    continued_name: '',
    children,
  };
}

// Build 3-generation sample family:
// 1 (Root) -> 11 (+ spouse 11-1) -> 111
//          -> 12 (+ spouse 12-1) -> 121
const rootTree = makeNode(
  '1',
  'Johann Ahnherr',
  'M',
  [],
  [
    makeNode(
      '11',
      'Karl Sohn',
      'M',
      [makeSpouse(1, '11', 'Maria Partnerin', 'F')],
      [makeNode('111', 'Lena Enkelin', 'F', [], [], 'Karl Sohn [11]')],
      'Johann Ahnherr [1]'
    ),
    makeNode(
      '12',
      'Otto Sohn',
      'M',
      [makeSpouse(1, '12', 'Clara Partnerin', 'F')],
      [makeNode('121', 'Paul Enkel', 'M', [], [], 'Otto Sohn [12]')],
      'Johann Ahnherr [1]'
    ),
  ]
);

// 1. QR URL build & parse round-trip (descendant + partner code)
const baseUrl = 'https://lineagegraph-viewer.web.app/reunion/';
assert.equal(parseQrHenryCode(buildQrTargetUrl(baseUrl, '111')), '111');
assert.equal(parseQrHenryCode(buildQrTargetUrl(baseUrl, '11-1')), '11-1');
assert.equal(parseQrHenryCode(buildQrTargetUrl(baseUrl, '1A.2-2')), '1A.2-2');

// 2. Stage 1: No My Start set yet -> prompt_my_start (descendant & spouse)
{
  const o1 = evaluateQrScanOutcome(rootTree, '111', '', 'de');
  assert.equal(o1.kind, 'prompt_my_start');
  assert.equal(o1.scanned.code, '111');
  assert.equal(o1.scanned.name, 'Lena Enkelin');
  assert.equal(o1.scanned.isSpouse, false);

  const o2 = evaluateQrScanOutcome(rootTree, '11-1', null, 'en');
  assert.equal(o2.kind, 'prompt_my_start');
  assert.equal(o2.scanned.code, '11-1');
  assert.equal(o2.scanned.name, 'Maria Partnerin');
  assert.equal(o2.scanned.isSpouse, true);
}

// 3. Self-scan (descendant & spouse)
{
  const s1 = evaluateQrScanOutcome(rootTree, '111', '111', 'de');
  assert.equal(s1.kind, 'self_scan');
  assert.equal(s1.scanned.code, '111');

  const s2 = evaluateQrScanOutcome(rootTree, '12-1', '12-1', 'fr');
  assert.equal(s2.kind, 'self_scan');
  assert.equal(s2.scanned.code, '12-1');
}

// 4. Stage 2: Instant Kinship Card
// 4a. Descendant <-> Descendant (1st cousins across all 4 languages)
for (const lang of ['de', 'en', 'fr', 'pt']) {
  const k = evaluateQrScanOutcome(rootTree, '121', '111', lang);
  assert.equal(k.kind, 'kinship_card');
  assert.equal(k.me.code, '111');
  assert.equal(k.scanned.code, '121');
  assert.ok(k.relationship, `Expected relationship in ${lang}`);
  assert.ok(k.relationship.label.length > 0, `Expected label in ${lang}`);
  assert.equal(k.relationship.commonAncestorCode, '1');
  assert.equal(k.relationship.commonAncestorName, 'Johann Ahnherr');
  assert.ok(k.relationship.pathCodes.includes('111'));
  assert.ok(k.relationship.pathCodes.includes('121'));
}

// 4b. Descendant <-> Married-in Partner (12 <-> 11-1)
{
  const k = evaluateQrScanOutcome(rootTree, '11-1', '12', 'de');
  assert.equal(k.kind, 'kinship_card');
  assert.equal(k.scanned.isSpouse, true);
  assert.ok(k.relationship, 'Expected kinship between descendant and married-in partner');
  assert.ok(k.relationship.label.length > 0);
}

// 4c. Partner <-> Partner (11-1 <-> 12-1)
{
  const k = evaluateQrScanOutcome(rootTree, '12-1', '11-1', 'en');
  assert.equal(k.kind, 'kinship_card');
  assert.equal(k.me.isSpouse, true);
  assert.equal(k.scanned.isSpouse, true);
  assert.ok(k.relationship, 'Expected kinship between two married-in partners');
  assert.ok(k.relationship.label.length > 0);
}

// 5. Unknown code
{
  const u = evaluateQrScanOutcome(rootTree, '9999', '111', 'de');
  assert.equal(u.kind, 'unknown');
  assert.equal(u.rawCode, '9999');
}

console.log('✓ All WP 2 2-stage QR workflow & partner-code kinship tests passed!');
