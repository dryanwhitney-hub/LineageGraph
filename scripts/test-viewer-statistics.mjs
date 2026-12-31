import assert from 'node:assert/strict';
import { applyPrivacyFilter } from '../src/viewer/shared/privacyFilter.ts';
import { computeViewerStatistics } from '../src/viewer/shared/viewerStatistics.ts';
import {
  encryptLgviewPayload,
  serializeLgviewEnvelope,
  parseLgviewEnvelope,
  decryptLgviewEnvelope,
} from '../src/viewer/shared/lgviewFormat.ts';

function makeTree() {
  return {
    id: '@I1@',
    henry_code: '1',
    name: 'Heinrich Ahnherr',
    first_name: 'Heinrich',
    last_name: 'Ahnherr',
    sex: 'M',
    branch: 'Stammvater',
    generation: 1,
    birth_date: '1850',
    birth_place: 'Münster',
    baptism_date: '',
    baptism_place: '',
    death_date: '1942', // age 92
    death_place: 'Münster',
    occupation: '',
    religion: '',
    residence: '',
    notes: '',
    father: '',
    mother: '',
    spouses: [
      {
        order: 1,
        partner_code: '1-1',
        person_id: '@I2@',
        sex: 'F',
        name: 'Maria Ehefrau',
        first_name: 'Maria',
        last_name: 'Becker',
        is_unmarried: false,
        is_separated: false,
        separation_date: '',
        marriage_date: '1875',
        marriage_place: 'Osnabrück',
        divorce_date: '',
        birth_date: '1855',
        birth_place: 'Osnabrück',
        death_date: '1930', // age 75
        death_place: 'Münster',
        father: '',
        mother: '',
        implex_code: '',
        implex_name: '',
      },
    ],
    path_stopped: false,
    continued_code: '',
    continued_name: '',
    children: [
      {
        id: '@I3@',
        henry_code: '11',
        name: 'Johann Ahnherr',
        first_name: 'Johann',
        last_name: 'Ahnherr',
        sex: 'M',
        branch: 1,
        generation: 2,
        birth_date: '1880',
        birth_place: 'Münster',
        baptism_date: '',
        baptism_place: '',
        death_date: '1965', // age 85
        death_place: 'Köln',
        occupation: '',
        religion: '',
        residence: '',
        notes: '',
        father: 'Heinrich Ahnherr [1]',
        mother: '',
        spouses: [],
        path_stopped: false,
        continued_code: '',
        continued_name: '',
        children: [
          {
            id: '@I4@',
            henry_code: '111',
            name: 'Anna Lebend',
            first_name: 'Anna',
            last_name: 'Ahnherr',
            sex: 'F',
            branch: 1,
            generation: 3,
            birth_date: '1985', // living in 2026
            birth_place: 'SecretLivingCity',
            baptism_date: '',
            baptism_place: '',
            death_date: '',
            death_place: '',
            occupation: '',
            religion: '',
            residence: 'SecretResidence',
            notes: '',
            father: 'Johann Ahnherr [11]',
            mother: '',
            spouses: [],
            path_stopped: false,
            continued_code: '',
            continued_name: '',
            children: [],
          },
        ],
      },
      {
        id: '@I5@',
        henry_code: '12',
        name: 'Klara Ahnherr',
        first_name: 'Klara',
        last_name: 'Ahnherr',
        sex: 'F',
        branch: 2,
        generation: 2,
        birth_date: '1882',
        birth_place: 'Münster',
        baptism_date: '',
        baptism_place: '',
        death_date: '1960', // age 78
        death_place: 'Münster',
        occupation: '',
        religion: '',
        residence: '',
        notes: '',
        father: 'Heinrich Ahnherr [1]',
        mother: '',
        spouses: [],
        path_stopped: false,
        continued_code: '',
        continued_name: '',
        children: [],
      },
    ],
  };
}

const branches = [
  {
    id: 'b1',
    anchor_person_id: '@I3@',
    anchor_henry_code: '11',
    name: 'Linie Johann',
    short_code: 'J',
    color: '#2563eb',
    depth: 0,
    parent_branch_id: null,
    ancestor_branch_ids: [],
    total_count: 2,
  },
  {
    id: 'b2',
    anchor_person_id: '@I5@',
    anchor_henry_code: '12',
    name: 'Linie Klara',
    short_code: 'K',
    color: '#059669',
    depth: 0,
    parent_branch_id: null,
    ancestor_branch_ids: [],
    total_count: 1,
  },
];

// 1. Full stats accuracy
{
  const fullStats = computeViewerStatistics(makeTree(), branches, 'full', 2026);
  assert.equal(fullStats.totalPersons, 5); // 4 descendants + 1 spouse
  assert.equal(fullStats.descendantCount, 4);
  assert.equal(fullStats.totalFamilies, 2); // (1 + 1-1), (11 single parent)
  assert.equal(fullStats.maxGenerations, 3);
  assert.equal(fullStats.branchSizes[0].name, 'Linie Johann');
  assert.equal(fullStats.branchSizes[0].count, 2);
  assert.equal(fullStats.oldestPersons[0].name, 'Heinrich Ahnherr');
  assert.equal(fullStats.oldestPersons[0].age, 92);
  assert.equal(fullStats.largestFamilies[0].label, 'Heinrich Ahnherr');
  assert.equal(fullStats.largestFamilies[0].childCount, 2);
  assert.ok(fullStats.topPlaces.some(p => p.label === 'SecretLivingCity'));
  assert.ok(fullStats.livingTimeline.length > 5);
  assert.ok(fullStats.livingTimelinePeak && fullStats.livingTimelinePeak.count >= 3);
}

// 2. GDPR privacy isolation: living_minimal MUST strip living dates, ages & places
{
  const filtered = applyPrivacyFilter(makeTree(), 'living_minimal', 'de', 2026);
  const stats = computeViewerStatistics(filtered.rootNode, branches, 'living_minimal', 2026);
  assert.equal(stats.privacyLevel, 'living_minimal');
  assert.equal(stats.oldestPersons.some(p => p.name === 'Anna Lebend'), false);
  assert.equal(stats.topPlaces.some(p => p.label === 'SecretLivingCity'), false);
  assert.equal(stats.topPlaces.some(p => p.label === 'SecretResidence'), false);
  // In 2026, nobody deceased is alive and living Anna's birth year was stripped
  const pt2026 = stats.livingTimeline.find(p => p.year === 2026);
  assert.equal(pt2026?.count ?? 0, 0);
}

// 3. GDPR privacy isolation: living_redacted MUST also strip living names
{
  const filtered = applyPrivacyFilter(makeTree(), 'living_redacted', 'de', 2026);
  const stats = computeViewerStatistics(filtered.rootNode, branches, 'living_redacted', 2026);
  assert.equal(stats.topGivenNames.some(n => n.label.toLowerCase().includes('lebende')), false);
  assert.equal(stats.topPlaces.some(p => p.label === 'SecretLivingCity'), false);
}

// 4. Encrypted WebCrypto round-trip preserves statistics inside ciphertext
{
  const stats = computeViewerStatistics(makeTree(), branches, 'full', 2026);
  const payload = {
    meta: {
      treeId: 'lg_stats_test',
      titleDe: 'Statistik Test',
      titleEn: 'Stats Test',
      defaultLang: 'de',
      exportDateIso: '2026-09-01',
      appVersion: '0.3.5',
      privacyLevel: 'full',
      filteredLivingCount: 0,
      creatorName: 'Test',
      creatorEmail: '',
      creatorPhone: '',
      enableFeedbackForm: true,
      viewerBaseUrl: 'https://example.com/viewer/',
    },
    rootNode: makeTree(),
    branches,
    statistics: stats,
  };
  const env = await encryptLgviewPayload(payload, 'Solar-Pearl-512');
  const raw = serializeLgviewEnvelope(env);
  const envText = new TextDecoder().decode(raw);
  assert.equal(envText.includes('SecretLivingCity'), false);

  const { payload: decrypted } = await decryptLgviewEnvelope(parseLgviewEnvelope(raw), 'Solar-Pearl-512');
  assert.ok(decrypted.statistics);
  assert.equal(decrypted.statistics.totalPersons, 5);
  assert.equal(decrypted.statistics.oldestPersons[0].age, 92);
  assert.equal(decrypted.statistics.branchSizes.length, 2);
}

console.log('✓ All WP 3 viewer statistics, GDPR isolation & encrypted round-trip tests passed!');
