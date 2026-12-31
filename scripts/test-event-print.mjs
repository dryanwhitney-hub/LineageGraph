import assert from 'node:assert/strict';
import jsQR from 'jsqr';
import {
  createQrMatrix,
  generateQrSvg,
  extractEventBadgeCandidates,
  matchGuestListCsv,
  generateBadgesCsv,
  generateBadgesPrintHtml,
  generateTableTentsPrintHtml,
  generateCorrectionCardsPrintHtml,
  generateResearchPosterPrintHtml,
  escapeHtml,
} from '../src/utils/eventPrintExport.ts';

// 1. Offline QR Matrix + jsQR round-trip decode check
const qrUrl = 'https://lineagegraph-viewer.web.app/treffen/#rel=11-1';
const matrix = createQrMatrix(qrUrl, 'M');
assert.ok(matrix.size >= 21, 'QR matrix should be at least version 1 (21x21)');

// Rasterize with 4-module quiet zone and 4px scale for jsQR
const quiet = 4;
const scale = 4;
const dim = (matrix.size + quiet * 2) * scale;
const rgba = new Uint8ClampedArray(dim * dim * 4);
for (let py = 0; py < dim; py++) {
  const my = Math.floor(py / scale) - quiet;
  for (let px = 0; px < dim; px++) {
    const mx = Math.floor(px / scale) - quiet;
    const isDark =
      mx >= 0 && my >= 0 && mx < matrix.size && my < matrix.size
        ? matrix.data[my * matrix.size + mx] === 1
        : false;
    const val = isDark ? 0 : 255;
    const idx = (py * dim + px) * 4;
    rgba[idx] = val;
    rgba[idx + 1] = val;
    rgba[idx + 2] = val;
    rgba[idx + 3] = 255;
  }
}
const decoded = jsQR(rgba, dim, dim);
assert.ok(decoded, 'jsQR must decode the generated offline QR matrix');
assert.equal(decoded.data, qrUrl, 'Decoded QR URL must match input exactly');

const svg = generateQrSvg(qrUrl, { margin: 2, ariaLabel: '11-1' });
assert.ok(svg.startsWith('<svg xmlns="http://www.w3.org/2000/svg"'), 'SVG should be valid root element');
assert.ok(svg.includes('<path d="M'), 'SVG should contain compact single-path dark modules');
assert.ok(svg.includes('shape-rendering="crispEdges"'), 'SVG should render crisp edges for print');

// 2. Participant extraction (descendants + married-in partner + implex dedup + branch color)
const mockTree = {
  id: 'I1',
  henry_code: '1',
  name: 'Heinrich Ahnherr',
  first_name: 'Heinrich',
  last_name: 'Ahnherr',
  sex: 'M',
  branch: 1,
  lineage_branch_id: 'root',
  lineage_branch_name: 'Stammhaus',
  lineage_branch_short_code: 'S',
  lineage_branch_color: '#1d4ed8',
  generation: 1,
  birth_date: '1850',
  birth_place: 'Bocholt',
  baptism_date: '',
  baptism_place: '',
  death_date: '1920',
  death_place: 'Bocholt',
  occupation: '',
  religion: '',
  residence: '',
  notes: '',
  father: '',
  mother: '',
  spouses: [],
  path_stopped: false,
  continued_code: '',
  continued_name: '',
  children: [
    {
      id: 'I2',
      henry_code: '11',
      name: 'Anna Müller',
      first_name: 'Anna',
      last_name: 'Müller',
      sex: 'F',
      branch: 1,
      lineage_branch_id: 'b_nord',
      lineage_branch_name: 'Nordzweig',
      lineage_branch_short_code: 'N',
      lineage_branch_color: '#059669',
      generation: 2,
      birth_date: '1975-03-10',
      birth_place: 'Münster',
      baptism_date: '',
      baptism_place: '',
      death_date: '',
      death_place: '',
      occupation: '',
      religion: '',
      residence: '',
      notes: '',
      father: 'Heinrich Ahnherr',
      mother: '',
      spouses: [
        {
          order: 1,
          partner_code: '11-1',
          person_id: 'I3',
          sex: 'M',
          name: 'Peter Schäfer',
          first_name: 'Peter',
          last_name: 'Schäfer',
          is_unmarried: false,
          is_separated: false,
          separation_date: '',
          marriage_date: '2000',
          marriage_place: 'Münster',
          divorce_date: '',
          birth_date: '1974',
          birth_place: 'Rhede',
          death_date: '',
          death_place: '',
          father: '',
          mother: '',
          implex_code: '',
          implex_name: '',
        },
        {
          order: 2,
          partner_code: '11-2',
          person_id: 'I99',
          sex: 'M',
          name: 'Cousin Implex',
          is_unmarried: false,
          is_separated: false,
          separation_date: '',
          marriage_date: '',
          marriage_place: '',
          divorce_date: '',
          birth_date: '1976',
          birth_place: '',
          death_date: '',
          death_place: '',
          father: '',
          mother: '',
          implex_code: '12',
          implex_name: 'Cousin Implex',
        },
      ],
      path_stopped: false,
      continued_code: '',
      continued_name: '',
      children: [
        {
          id: 'I4',
          henry_code: '111',
          name: 'Max Müller',
          first_name: 'Max',
          last_name: 'Müller',
          sex: 'M',
          branch: 1,
          lineage_branch_id: 'b_nord',
          lineage_branch_name: 'Nordzweig',
          lineage_branch_short_code: 'N',
          lineage_branch_color: '#059669',
          generation: 3,
          birth_date: '2002',
          birth_place: '',
          baptism_date: '',
          baptism_place: '',
          death_date: '',
          death_place: '',
          occupation: '',
          religion: '',
          residence: '',
          notes: '',
          father: 'Peter Schäfer',
          mother: 'Anna Müller',
          spouses: [],
          path_stopped: false,
          continued_code: '',
          continued_name: '',
          children: [],
        },
        {
          id: 'I5',
          henry_code: '112',
          name: 'Max Müller',
          first_name: 'Max',
          last_name: 'Müller',
          sex: 'M',
          branch: 1,
          lineage_branch_id: 'b_nord',
          lineage_branch_name: 'Nordzweig',
          lineage_branch_short_code: 'N',
          lineage_branch_color: '#059669',
          generation: 3,
          birth_date: '2005',
          birth_place: '',
          baptism_date: '',
          baptism_place: '',
          death_date: '',
          death_place: '',
          occupation: '',
          religion: '',
          residence: '',
          notes: '',
          father: 'Peter Schäfer',
          mother: 'Anna Müller',
          spouses: [],
          path_stopped: false,
          continued_code: '',
          continued_name: '',
          children: [],
        },
      ],
    },
  ],
};

const candidates = extractEventBadgeCandidates(
  mockTree,
  'https://lineagegraph-viewer.web.app/treffen/',
  { includePartners: true, referenceYear: 2026 }
);

assert.equal(candidates.length, 5, 'Should include root + Anna + Peter + 2 Max, skipping implex partner');
const peter = candidates.find(c => c.henryCode === '11-1');
assert.ok(peter, 'Married-in partner should have partner code 11-1');
assert.equal(peter.isPartner, true);
assert.equal(peter.branchColorHex, '#059669', 'Partner should inherit descendant branch color');
assert.equal(peter.qrUrl, 'https://lineagegraph-viewer.web.app/treffen/#rel=11-1');
const heinrich = candidates.find(c => c.personId === 'I1');
assert.equal(heinrich.isPotentiallyLiving, false, 'Deceased root must not be marked living');

// 3. Guest Registration CSV matching (BOM, umlaut normalization, birth year disambiguation, Henry code, ambiguous, unmatched)
const guestCsv = `\uFEFFVorname;Nachname;Geburtsjahr;Code
Anna;Mueller;;
Peter;Schaefer;1974;
Max;Müller;2002;
Max;Müller;;
;; ;1
Unknown;Guest;;`;

const match = matchGuestListCsv(guestCsv, candidates);
assert.equal(match.totalInputRows, 6);
assert.equal(match.matchedCount, 4, 'Anna, Peter, Max(2002), and Heinrich(code=1) should match');
assert.equal(match.ambiguousRows.length, 1, 'Second Max Müller without year should be ambiguous');
assert.equal(match.unmatchedRows.length, 1, 'Unknown Guest should be unmatched');

// 4. UTF-8-BOM CSV export
const csvOut = generateBadgesCsv(candidates, ';');
assert.ok(csvOut.startsWith('\uFEFF'), 'CSV must start with UTF-8 BOM');
const lines = csvOut.slice(1).trim().split('\r\n');
assert.equal(
  lines[0],
  'person_id;henry_code;full_name;given_name;surname;branch_name;branch_short_code;branch_color_hex;generation;is_partner;qr_url'
);
assert.equal(lines.length, 6, 'Header + 5 candidate rows');

// 5. All 4 print HTML generators + XSS escaping
const hostile = '<script>alert("xss")</script>';
assert.ok(!escapeHtml(hostile).includes('<script>'));

const badgesHtml = generateBadgesPrintHtml(candidates, {
  eventTitle: `Reunion ${hostile}`,
  viewerBaseUrl: 'https://lineagegraph-viewer.web.app/treffen/',
  preset: '90x54',
  blankBadgeCount: 2,
  locale: 'de',
});
assert.ok(!badgesHtml.includes(hostile), 'Badges HTML must escape hostile input');
assert.ok(badgesHtml.includes('badge-blank'), 'Badges HTML should include blank cards');
assert.ok(badgesHtml.includes('90mm'), 'Badges HTML should use 90mm preset width');

const tentsHtml = generateTableTentsPrintHtml({
  eventTitle: `Tents ${hostile}`,
  viewerBaseUrl: 'https://lineagegraph-viewer.web.app/treffen/',
  eventPassword: 'Alpha<Beta>',
  format: 'a6_fold',
  copies: 3,
  locale: 'en',
});
assert.ok(!tentsHtml.includes(hostile), 'Table tents HTML must escape hostile title');
assert.ok(tentsHtml.includes('Alpha&lt;Beta&gt;'), 'Password must be escaped inside HTML');
assert.ok(tentsHtml.includes('A4 landscape'), 'A6 fold uses A4 landscape 2-up');

const cardsHtml = generateCorrectionCardsPrintHtml({
  eventTitle: 'Familientreffen 2026',
  sheetCount: 2,
  locale: 'fr',
});
assert.equal((cardsHtml.match(/class="corr-card"/g) || []).length, 8, '2 sheets * 4 cards = 8');

const posterHtml = generateResearchPosterPrintHtml(
  [
    {
      id: 't1',
      person_id: 'I1',
      person_name: `Heinrich ${hostile}`,
      person_birth_date: '1850',
      person_birth_place: 'Bocholt',
      person_death_date: null,
      person_death_place: null,
      person_sex: 'M',
      proband_code: '1',
      generation: 1,
      gap_type: 'MISSING_PARENTS',
      title: 'Missing parents',
      description: 'Need parents',
      advice: 'Check parish book',
      archive_hint: null,
      links: { matricula_url: null, archion_url: null, familysearch_url: null, meyers_url: null },
      priority_score: 90,
      priority_label: 'urgent',
      status: 'open',
      notes: null,
      context_json: '{}',
      created_at: '',
      updated_at: '',
    },
    {
      id: 't2',
      person_id: 'I2',
      person_name: 'Completed Task',
      person_birth_date: null,
      person_birth_place: null,
      person_death_date: null,
      person_death_place: null,
      person_sex: 'F',
      proband_code: '11',
      generation: 2,
      gap_type: 'MISSING_PLACE',
      title: 'Done',
      description: '',
      advice: '',
      archive_hint: null,
      links: { matricula_url: null, archion_url: null, familysearch_url: null, meyers_url: null },
      priority_score: 50,
      priority_label: 'medium',
      status: 'completed',
      notes: null,
      context_json: '{}',
      created_at: '',
      updated_at: '',
    },
  ],
  {
    eventTitle: 'Familientreffen 2026',
    viewerBaseUrl: 'https://lineagegraph-viewer.web.app/treffen/',
    paper: 'A3',
    locale: 'pt',
  }
);
assert.ok(!posterHtml.includes(hostile), 'Research poster must escape hostile names');
assert.ok(!posterHtml.includes('Completed Task'), 'Completed tasks must be excluded from poster');
assert.ok(posterHtml.includes('A3 portrait'), 'A3 poster should declare A3 @page size');

console.log('test-event-print.mjs PASSED (QR jsQR round-trip, matching, BOM CSV, 4 print HTMLs, XSS escape)');
