import QRCode from 'qrcode';
import type { ExportTreeNode } from './exportTreeBuilder.ts';
import type { ResearchTaskDto } from '../types/research.ts';
import { isPotentiallyLiving } from '../viewer/shared/privacyFilter.ts';
import { buildQrTargetUrl } from '../viewer/qrScanner.ts';

export type EventPrintLocale = 'de' | 'en' | 'fr' | 'pt';
export type EventPrintDocType = 'badges' | 'table_tents' | 'correction_cards' | 'research_poster';
export type BadgeCardPreset = '90x54' | '85x55' | '105x74';
export type TableTentFormat = 'a5_fold' | 'a6_fold';
export type ResearchPosterPaper = 'A3' | 'A4';

export interface EventBadgeCandidate {
  key: string;
  personId: string;
  henryCode: string;
  fullName: string;
  givenName: string;
  surname: string;
  birthYear: number | null;
  deathYear: number | null;
  isPotentiallyLiving: boolean;
  isPartner: boolean;
  partnerOfName: string;
  generation: number;
  branchId: string;
  branchName: string;
  branchShortCode: string;
  branchColorHex: string;
  qrUrl: string;
}

export interface GuestCsvAmbiguousRow {
  rawLine: string;
  candidates: EventBadgeCandidate[];
}

export interface GuestCsvMatchResult {
  matchedKeys: string[];
  matchedCount: number;
  ambiguousRows: GuestCsvAmbiguousRow[];
  unmatchedRows: string[];
  totalInputRows: number;
}

export interface BadgePrintOptions {
  eventTitle: string;
  viewerBaseUrl: string;
  preset: BadgeCardPreset;
  blankBadgeCount?: number;
  showGeneration?: boolean;
  showHenryCode?: boolean;
  showCutMarks?: boolean;
  locale?: EventPrintLocale;
}

export interface TableTentPrintOptions {
  eventTitle: string;
  subtitle?: string;
  viewerBaseUrl: string;
  eventPassword?: string;
  format: TableTentFormat;
  copies?: number;
  locale?: EventPrintLocale;
}

export interface CorrectionCardPrintOptions {
  eventTitle: string;
  sheetCount?: number;
  dropboxHint?: string;
  locale?: EventPrintLocale;
}

export interface ResearchPosterOptions {
  eventTitle: string;
  viewerBaseUrl?: string;
  paper: ResearchPosterPaper;
  maxItems?: number;
  gapTypes?: string[];
  locale?: EventPrintLocale;
}

export interface QrMatrixResult {
  size: number;
  data: Uint8Array;
}

const DEFAULT_BRANCH_COLOR = '#2563eb';
const CSV_COLUMNS = [
  'person_id',
  'henry_code',
  'full_name',
  'given_name',
  'surname',
  'branch_name',
  'branch_short_code',
  'branch_color_hex',
  'generation',
  'is_partner',
  'qr_url',
] as const;

interface PrintCopy {
  printBtn: string;
  sheetInfo: (sheets: number, items: number) => string;
  scanOwnBadge: string;
  blankGuestLabel: string;
  blankNameLine: string;
  blankBranchLine: string;
  blankScanHint: string;
  genShort: string;
  partnerTag: string;
  foldHere: string;
  cutHere: string;
  tentDefaultSubtitle: string;
  tentScanHeading: string;
  tentPasswordLabel: string;
  tentStep1: string;
  tentStep2: string;
  tentStep3: string;
  tentNoPasswordHint: string;
  corrTitle: string;
  corrSubtitle: string;
  corrTypeLabel: string;
  corrTypes: [string, string, string, string, string];
  corrPersonLabel: string;
  corrHenryLabel: string;
  corrDetailLabel: string;
  corrSenderLabel: string;
  corrDropboxDefault: string;
  posterTitle: string;
  posterSubtitle: string;
  posterEmpty: string;
  posterNoteHint: string;
  posterScanCta: string;
  gapLabels: Record<string, string>;
  gapPrompts: Record<string, string>;
  bornShort: string;
  diedShort: string;
}

const PRINT_COPY: Record<EventPrintLocale, PrintCopy> = {
  de: {
    printBtn: 'Drucken / Als PDF speichern',
    sheetInfo: (s, i) => `${i} Einträge · ${s} Seite(n)`,
    scanOwnBadge: 'Scannen für Verwandtschaft',
    blankGuestLabel: 'Gast-Namensschild',
    blankNameLine: 'Vorname / Nachname',
    blankBranchLine: 'Familienzweig / Ort',
    blankScanHint: 'QR öffnet den Familienstammbaum',
    genShort: 'Gen.',
    partnerTag: 'Partner/in',
    foldHere: '— Hier falten —',
    cutHere: '✂ Hier schneiden',
    tentDefaultSubtitle: 'Interaktiver Stammbaum auf dem Smartphone',
    tentScanHeading: 'So funktioniert der QR-Stammbaum',
    tentPasswordLabel: 'Event-Passwort',
    tentStep1: 'Eigenes Namensschild scannen & als „Mein Einstieg“ speichern.',
    tentStep2: 'Namensschilder anderer Gäste scannen → sofort Verwandtschaft sehen!',
    tentStep3: 'Änderungen direkt in der App melden oder Korrekturkarte einwerfen.',
    tentNoPasswordHint: 'QR-Code mit der Handy-Kamera scannen',
    corrTitle: 'Korrektur- & Ergänzungskarte',
    corrSubtitle: 'Bitte deutlich in Druckbuchstaben ausfüllen',
    corrTypeLabel: 'Art der Rückmeldung (bitte ankreuzen)',
    corrTypes: ['Personendaten', 'Partner/in', 'Kind ergänzen', 'Eltern / Lücke', 'Hinweis'],
    corrPersonLabel: 'Betroffene Person (Name)',
    corrHenryLabel: 'Henry-Code (falls bekannt)',
    corrDetailLabel: 'Korrektur / Ergänzung (Daten, Orte, Namen, Quelle)',
    corrSenderLabel: 'Gemeldet von (Name & Kontakt für Rückfragen)',
    corrDropboxDefault: 'Bitte in die Sammelbox beim Chronisten-Tisch einwerfen.',
    posterTitle: 'Gesucht: Offene Forschungslücken',
    posterSubtitle: 'Wer kann bei diesen Daten, Orten oder Eltern weiterhelfen?',
    posterEmpty: 'Aktuell liegen keine offenen Forschungslücken für die gewählte Filterung vor.',
    posterNoteHint: 'Hinweis / Name / Kontakt:',
    posterScanCta: 'Im Handy-Stammbaum öffnen',
    gapLabels: {
      MISSING_PARENTS: 'Unbekannte Eltern',
      MISSING_DEATH: 'Sterbedatum fehlt',
      MISSING_PLACE: 'Ort fehlt',
      CHILD_GAP: 'Mögliches weiteres Kind',
    },
    gapPrompts: {
      MISSING_PARENTS: 'Wer waren Vater und Mutter dieser Person?',
      MISSING_DEATH: 'Wann und wo ist diese Person verstorben?',
      MISSING_PLACE: 'Welcher Geburts- oder Sterbeort ist bekannt?',
      CHILD_GAP: 'Gab es zwischen den Kindern noch ein weiteres Kind?',
    },
    bornShort: '*',
    diedShort: '†',
  },
  en: {
    printBtn: 'Print / Save as PDF',
    sheetInfo: (s, i) => `${i} item(s) · ${s} page(s)`,
    scanOwnBadge: 'Scan for kinship',
    blankGuestLabel: 'Guest Name Badge',
    blankNameLine: 'First / Last name',
    blankBranchLine: 'Branch / Place',
    blankScanHint: 'QR opens the family tree',
    genShort: 'Gen.',
    partnerTag: 'Partner',
    foldHere: '— Fold here —',
    cutHere: '✂ Cut here',
    tentDefaultSubtitle: 'Interactive Family Tree on Your Phone',
    tentScanHeading: 'How to use the QR family tree',
    tentPasswordLabel: 'Event Password',
    tentStep1: 'Scan your own badge & tap “Save as My Start”.',
    tentStep2: 'Scan other guests’ badges → see how you are related!',
    tentStep3: 'Submit updates inside the app or drop a correction card.',
    tentNoPasswordHint: 'Scan this QR code with your phone camera',
    corrTitle: 'Correction & Addition Card',
    corrSubtitle: 'Please write clearly in block letters',
    corrTypeLabel: 'Update type (tick all that apply)',
    corrTypes: ['Person data', 'Spouse / Partner', 'Add child', 'Parents / Gap', 'Note'],
    corrPersonLabel: 'Affected person (name)',
    corrHenryLabel: 'Henry code (if known)',
    corrDetailLabel: 'Correction / Addition (dates, places, names, source)',
    corrSenderLabel: 'Submitted by (name & contact for follow-up)',
    corrDropboxDefault: 'Please drop this card in the collection box at the host table.',
    posterTitle: 'Wanted: Open Research Gaps',
    posterSubtitle: 'Can anyone help complete these dates, places, or parents?',
    posterEmpty: 'There are currently no open research gaps for the selected filter.',
    posterNoteHint: 'Clue / Name / Contact:',
    posterScanCta: 'Open in mobile tree',
    gapLabels: {
      MISSING_PARENTS: 'Missing Parents',
      MISSING_DEATH: 'Missing Death Date',
      MISSING_PLACE: 'Missing Place',
      CHILD_GAP: 'Possible Missing Child',
    },
    gapPrompts: {
      MISSING_PARENTS: 'Who were this person’s father and mother?',
      MISSING_DEATH: 'When and where did this person pass away?',
      MISSING_PLACE: 'Which birth or death place is known?',
      CHILD_GAP: 'Was there another child between these siblings?',
    },
    bornShort: 'b.',
    diedShort: 'd.',
  },
  fr: {
    printBtn: 'Imprimer / Enregistrer en PDF',
    sheetInfo: (s, i) => `${i} élément(s) · ${s} page(s)`,
    scanOwnBadge: 'Scanner pour la parenté',
    blankGuestLabel: 'Badge invité',
    blankNameLine: 'Prénom / Nom',
    blankBranchLine: 'Branche / Lieu',
    blankScanHint: 'Le QR ouvre l’arbre familial',
    genShort: 'Gén.',
    partnerTag: 'Conjoint(e)',
    foldHere: '— Plier ici —',
    cutHere: '✂ Couper ici',
    tentDefaultSubtitle: 'Arbre généalogique interactif sur smartphone',
    tentScanHeading: 'Comment utiliser l’arbre QR',
    tentPasswordLabel: 'Mot de passe événement',
    tentStep1: 'Scannez votre badge et enregistrez-le comme « Mon départ ».',
    tentStep2: 'Scannez le badge d’un autre invité → parenté instantanée !',
    tentStep3: 'Envoyez vos corrections dans l’app ou via la boîte de dépôt.',
    tentNoPasswordHint: 'Scannez ce QR code avec la caméra du téléphone',
    corrTitle: 'Fiche de correction & d’ajout',
    corrSubtitle: 'Merci d’écrire lisiblement en lettres capitales',
    corrTypeLabel: 'Type de modification',
    corrTypes: ['Données pers.', 'Conjoint(e)', 'Ajouter enfant', 'Parents / Lacune', 'Remarque'],
    corrPersonLabel: 'Personne concernée (nom)',
    corrHenryLabel: 'Code Henry (si connu)',
    corrDetailLabel: 'Correction / Ajout (dates, lieux, noms, source)',
    corrSenderLabel: 'Transmis par (nom & contact)',
    corrDropboxDefault: 'Merci de déposer cette fiche dans la boîte prévue à cet effet.',
    posterTitle: 'Recherchés : lacunes généalogiques',
    posterSubtitle: 'Qui peut compléter ces dates, lieux ou parents ?',
    posterEmpty: 'Aucune lacune ouverte pour le filtre sélectionné.',
    posterNoteHint: 'Indice / Nom / Contact :',
    posterScanCta: 'Ouvrir l’arbre mobile',
    gapLabels: {
      MISSING_PARENTS: 'Parents inconnus',
      MISSING_DEATH: 'Date de décès manquante',
      MISSING_PLACE: 'Lieu manquant',
      CHILD_GAP: 'Enfant possiblement manquant',
    },
    gapPrompts: {
      MISSING_PARENTS: 'Qui étaient le père et la mère de cette personne ?',
      MISSING_DEATH: 'Quand et où cette personne est-elle décédée ?',
      MISSING_PLACE: 'Quel lieu de naissance ou de décès est connu ?',
      CHILD_GAP: 'Y avait-il un autre enfant entre ces frères et sœurs ?',
    },
    bornShort: '°',
    diedShort: '†',
  },
  pt: {
    printBtn: 'Imprimir / Salvar em PDF',
    sheetInfo: (s, i) => `${i} item(ns) · ${s} página(s)`,
    scanOwnBadge: 'Ler para parentesco',
    blankGuestLabel: 'Crachá de convidado',
    blankNameLine: 'Nome / Sobrenome',
    blankBranchLine: 'Ramo / Local',
    blankScanHint: 'O QR abre a árvore da família',
    genShort: 'Ger.',
    partnerTag: 'Cônjuge',
    foldHere: '— Dobrar aqui —',
    cutHere: '✂ Cortar aqui',
    tentDefaultSubtitle: 'Árvore genealógica interativa no celular',
    tentScanHeading: 'Como usar a árvore QR',
    tentPasswordLabel: 'Senha do evento',
    tentStep1: 'Escaneie seu crachá e salve como “Meu início”.',
    tentStep2: 'Escaneie o crachá de outro convidado → veja o parentesco!',
    tentStep3: 'Envie correções pelo app ou deposite um cartão na caixa.',
    tentNoPasswordHint: 'Escaneie este QR code com a câmera do celular',
    corrTitle: 'Cartão de correção e inclusão',
    corrSubtitle: 'Preencha claramente em letra de forma',
    corrTypeLabel: 'Tipo de atualização',
    corrTypes: ['Dados pessoais', 'Cônjuge', 'Adicionar filho', 'Pais / Lacuna', 'Observação'],
    corrPersonLabel: 'Pessoa afetada (nome)',
    corrHenryLabel: 'Código Henry (se souber)',
    corrDetailLabel: 'Correção / Inclusão (datas, locais, nomes, fonte)',
    corrSenderLabel: 'Enviado por (nome e contato)',
    corrDropboxDefault: 'Deposite este cartão na caixa coletora na mesa dos organizadores.',
    posterTitle: 'Procuram-se: lacunas de pesquisa',
    posterSubtitle: 'Quem pode ajudar a completar estas datas, locais ou pais?',
    posterEmpty: 'Não há lacunas abertas para o filtro selecionado.',
    posterNoteHint: 'Pista / Nome / Contato:',
    posterScanCta: 'Abrir árvore móvel',
    gapLabels: {
      MISSING_PARENTS: 'Pais desconhecidos',
      MISSING_DEATH: 'Data de óbito ausente',
      MISSING_PLACE: 'Local ausente',
      CHILD_GAP: 'Possível filho ausente',
    },
    gapPrompts: {
      MISSING_PARENTS: 'Quem foram o pai e a mãe desta pessoa?',
      MISSING_DEATH: 'Quando e onde esta pessoa faleceu?',
      MISSING_PLACE: 'Qual local de nascimento ou óbito é conhecido?',
      CHILD_GAP: 'Houve outro filho entre estes irmãos?',
    },
    bornShort: 'n.',
    diedShort: 'f.',
  },
};

function sanitizeHexColor(raw?: string | null): string {
  const trimmed = (raw || '').trim();
  if (/^#[0-9a-fA-F]{6}$/.test(trimmed)) return trimmed;
  if (/^#[0-9a-fA-F]{3}$/.test(trimmed)) {
    return `#${trimmed[1]}${trimmed[1]}${trimmed[2]}${trimmed[2]}${trimmed[3]}${trimmed[3]}`;
  }
  return DEFAULT_BRANCH_COLOR;
}

export function escapeHtml(raw: string | null | undefined): string {
  return String(raw ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

function extractYear(dateStr: string | null | undefined): number | null {
  if (!dateStr) return null;
  const m = String(dateStr).match(/\b(1\d{3}|20\d{2})\b/);
  return m ? Number(m[1]) : null;
}

function splitFullName(full: string, first?: string, last?: string): { givenName: string; surname: string } {
  const g = (first || '').trim();
  const s = (last || '').trim();
  if (g || s) return { givenName: g, surname: s };
  const parts = (full || '').trim().split(/\s+/).filter(Boolean);
  if (parts.length === 0) return { givenName: '', surname: '' };
  if (parts.length === 1) return { givenName: parts[0], surname: '' };
  return { givenName: parts.slice(0, -1).join(' '), surname: parts[parts.length - 1] };
}

/**
 * Generates a raw QR module matrix synchronously using `qrcode` (offline, zero DOM required).
 */
export function createQrMatrix(
  data: string,
  ecLevel: 'L' | 'M' | 'Q' | 'H' = 'M'
): QrMatrixResult {
  const text = (data || '').trim() || 'https://lineagegraph-viewer.web.app/';
  const qr = QRCode.create(text, { errorCorrectionLevel: ecLevel });
  const size = qr.modules.size;
  const out = new Uint8Array(size * size);
  for (let i = 0; i < out.length; i++) {
    out[i] = qr.modules.data[i] ? 1 : 0;
  }
  return { size, data: out };
}

/**
 * Generates a crisp, self-contained single-`<path>` inline SVG QR code suitable for high-DPI print.
 */
export function generateQrSvg(
  data: string,
  opts?: {
    margin?: number;
    darkColor?: string;
    lightColor?: string;
    ecLevel?: 'L' | 'M' | 'Q' | 'H';
    ariaLabel?: string;
  }
): string {
  const margin = Math.max(0, opts?.margin ?? 2);
  const dark = opts?.darkColor || '#0f172a';
  const light = opts?.lightColor || '#ffffff';
  const { size, data: matrix } = createQrMatrix(data, opts?.ecLevel ?? 'M');
  const total = size + margin * 2;

  const segments: string[] = [];
  for (let y = 0; y < size; y++) {
    let x = 0;
    while (x < size) {
      if (matrix[y * size + x]) {
        const startX = x;
        while (x < size && matrix[y * size + x]) {
          x++;
        }
        const runLen = x - startX;
        segments.push(`M${startX + margin},${y + margin}h${runLen}v1h-${runLen}z`);
      } else {
        x++;
      }
    }
  }

  const labelAttr = opts?.ariaLabel ? ` aria-label="${escapeHtml(opts.ariaLabel)}"` : '';
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${total} ${total}" shape-rendering="crispEdges" role="img"${labelAttr}><rect width="${total}" height="${total}" fill="${escapeHtml(light)}"/><path d="${segments.join('')}" fill="${escapeHtml(dark)}"/></svg>`;
}

/**
 * Traverses an ExportTreeNode tree and produces deduplicated badge candidates for descendants
 * and optionally married-in partners (inheriting their partner's lineage branch and color).
 */
export function extractEventBadgeCandidates(
  rootNode: ExportTreeNode | null | undefined,
  viewerBaseUrl: string,
  options?: {
    includePartners?: boolean;
    referenceYear?: number;
    cutoffYears?: number;
  }
): EventBadgeCandidate[] {
  if (!rootNode) return [];
  const includePartners = options?.includePartners !== false;
  const referenceYear = options?.referenceYear ?? new Date().getFullYear();
  const cutoffYears = options?.cutoffYears ?? 100;

  const seenPersonIds = new Set<string>();
  const seenKeys = new Set<string>();
  const results: EventBadgeCandidate[] = [];

  function walk(node: ExportTreeNode, parentEstimatedBirthYear: number | null) {
    const birthYear = extractYear(node.birth_date) ?? extractYear(node.baptism_date);
    const deathYear = extractYear(node.death_date);
    const estBirthYear =
      birthYear ?? (parentEstimatedBirthYear !== null ? parentEstimatedBirthYear + 28 : null);

    const branchId = node.lineage_branch_id || String(node.branch || 'root');
    const branchName = (node.lineage_branch_name || '').trim();
    const branchShortCode = (node.lineage_branch_short_code || '').trim();
    const branchColorHex = sanitizeHexColor(node.lineage_branch_color);

    if (!node.path_stopped && node.id && !seenPersonIds.has(node.id)) {
      seenPersonIds.add(node.id);
      const henryCode = (node.henry_code || '1').trim();
      const { givenName, surname } = splitFullName(node.name, node.first_name, node.last_name);
      const living = isPotentiallyLiving(
        node.birth_date,
        node.baptism_date,
        node.death_date,
        node.death_place,
        referenceYear,
        cutoffYears,
        estBirthYear
      );
      const key = `p:${node.id}`;
      if (!seenKeys.has(key)) {
        seenKeys.add(key);
        results.push({
          key,
          personId: node.id,
          henryCode,
          fullName: (node.name || `${givenName} ${surname}`).trim() || henryCode,
          givenName,
          surname,
          birthYear,
          deathYear,
          isPotentiallyLiving: living,
          isPartner: false,
          partnerOfName: '',
          generation: node.generation || 1,
          branchId,
          branchName,
          branchShortCode,
          branchColorHex,
          qrUrl: buildQrTargetUrl(viewerBaseUrl, henryCode),
        });
      }

      if (includePartners && Array.isArray(node.spouses)) {
        for (const sp of node.spouses) {
          // Married cousins / implex partners already have their own descendant badge
          if (sp.implex_code && sp.implex_code.trim()) continue;
          const spPersonId = (sp.person_id || '').trim();
          if (spPersonId && seenPersonIds.has(spPersonId)) continue;
          const partnerCode = (sp.partner_code || `${henryCode}-${sp.order || 1}`).trim();
          const spKey = spPersonId ? `s:${spPersonId}` : `sc:${partnerCode}`;
          if (seenKeys.has(spKey)) continue;
          seenKeys.add(spKey);
          if (spPersonId) seenPersonIds.add(spPersonId);

          const marriageYear = extractYear(sp.marriage_date);
          const spFallbackBirth = marriageYear ? marriageYear - 25 : estBirthYear;
          const spBirthYear = extractYear(sp.birth_date) ?? extractYear(sp.baptism_date);
          const spDeathYear = extractYear(sp.death_date);
          const spLiving = isPotentiallyLiving(
            sp.birth_date,
            sp.baptism_date,
            sp.death_date,
            sp.death_place,
            referenceYear,
            cutoffYears,
            spFallbackBirth
          );
          const spNames = splitFullName(sp.name, sp.first_name, sp.last_name);
          results.push({
            key: spKey,
            personId: spPersonId || partnerCode,
            henryCode: partnerCode,
            fullName: (sp.name || `${spNames.givenName} ${spNames.surname}`).trim() || partnerCode,
            givenName: spNames.givenName,
            surname: spNames.surname,
            birthYear: spBirthYear,
            deathYear: spDeathYear,
            isPotentiallyLiving: spLiving,
            isPartner: true,
            partnerOfName: (node.name || '').trim(),
            generation: node.generation || 1,
            branchId,
            branchName,
            branchShortCode,
            branchColorHex,
            qrUrl: buildQrTargetUrl(viewerBaseUrl, partnerCode),
          });
        }
      }
    }

    for (const child of node.children || []) {
      walk(child, estBirthYear);
    }
  }

  walk(rootNode, null);

  return results.sort((a, b) => {
    const bCmp = (a.branchShortCode || a.branchName).localeCompare(
      b.branchShortCode || b.branchName,
      'de'
    );
    if (bCmp !== 0) return bCmp;
    if (a.generation !== b.generation) return a.generation - b.generation;
    const hCmp = a.henryCode.localeCompare(b.henryCode, 'de', { numeric: true });
    if (hCmp !== 0) return hCmp;
    return a.fullName.localeCompare(b.fullName, 'de');
  });
}

function normalizeMatchText(raw: string): string {
  return (raw || '')
    .toLowerCase()
    .replace(/ß/g, 'ss')
    .replace(/ä/g, 'ae')
    .replace(/ö/g, 'oe')
    .replace(/ü/g, 'ue')
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/[^a-z0-9\s.-]/g, ' ')
    .replace(/\s+/g, ' ')
    .trim();
}

function splitDelimitedLine(line: string, delimiter: string): string[] {
  const out: string[] = [];
  let cur = '';
  let inQuotes = false;
  for (let i = 0; i < line.length; i++) {
    const ch = line[i];
    if (ch === '"') {
      if (inQuotes && line[i + 1] === '"') {
        cur += '"';
        i++;
      } else {
        inQuotes = !inQuotes;
      }
    } else if (ch === delimiter && !inQuotes) {
      out.push(cur.trim());
      cur = '';
    } else {
      cur += ch;
    }
  }
  out.push(cur.trim());
  return out;
}

function detectDelimiter(sampleLine: string): string {
  const counts: Array<[string, number]> = [
    [';', (sampleLine.match(/;/g) || []).length],
    [',', (sampleLine.match(/,/g) || []).length],
    ['\t', (sampleLine.match(/\t/g) || []).length],
  ];
  counts.sort((a, b) => b[1] - a[1]);
  return counts[0][1] > 0 ? counts[0][0] : ';';
}

function isLikelyHeaderLine(fields: string[]): boolean {
  const joined = fields.map(f => normalizeMatchText(f)).join(' ');
  return /\b(vorname|nachname|firstname|lastname|first name|last name|full name|henry|henry code|geburtsjahr|birth year|code|person id)\b/.test(
    joined
  );
}

/**
 * Matches a registration list CSV (`Vorname, Nachname[, Geburtsjahr/Henry-Code]`)
 * against the available EventBadgeCandidate pool.
 */
export function matchGuestListCsv(
  csvText: string,
  candidates: EventBadgeCandidate[]
): GuestCsvMatchResult {
  const cleaned = (csvText || '').replace(/^\uFEFF/, '');
  const lines = cleaned
    .split(/\r?\n/)
    .map(l => l.trim())
    .filter(l => l.length > 0);

  if (lines.length === 0) {
    return {
      matchedKeys: [],
      matchedCount: 0,
      ambiguousRows: [],
      unmatchedRows: [],
      totalInputRows: 0,
    };
  }

  const delimiter = detectDelimiter(lines[0]);
  const firstFields = splitDelimitedLine(lines[0], delimiter);
  const dataLines = isLikelyHeaderLine(firstFields) ? lines.slice(1) : lines;

  const byHenry = new Map<string, EventBadgeCandidate>();
  const indexed = candidates.map(c => {
    const codeKey = c.henryCode.trim().toLowerCase();
    byHenry.set(codeKey, c);
    const fullNorm = normalizeMatchText(c.fullName);
    const revNorm = normalizeMatchText(`${c.surname} ${c.givenName}`);
    const tokens = new Set(fullNorm.split(' ').filter(Boolean));
    return { candidate: c, fullNorm, revNorm, tokens };
  });

  const matchedKeySet = new Set<string>();
  const ambiguousRows: GuestCsvAmbiguousRow[] = [];
  const unmatchedRows: string[] = [];

  for (const rawLine of dataLines) {
    const fields = splitDelimitedLine(rawLine, delimiter).filter(f => f.length > 0);
    if (fields.length === 0) continue;

    // 1. Direct Henry/partner code match
    let codeHit: EventBadgeCandidate | null = null;
    for (const f of fields) {
      const hit = byHenry.get(f.trim().toLowerCase());
      if (hit && /^[0-9A-Za-z]+(?:[.-][0-9A-Za-z]+)*$/.test(f.trim()) && /[0-9]/.test(f)) {
        codeHit = hit;
        break;
      }
    }
    if (codeHit) {
      matchedKeySet.add(codeHit.key);
      continue;
    }

    // Extract optional 4-digit birth year hint
    let yearHint: number | null = null;
    const textFields: string[] = [];
    for (const f of fields) {
      const ym = f.match(/^(1\d{3}|20\d{2})$/);
      if (ym && yearHint === null) {
        yearHint = Number(ym[1]);
      } else {
        textFields.push(f);
      }
    }

    const queryNorm = normalizeMatchText(textFields.join(' '));
    const queryTokens = queryNorm.split(' ').filter(t => t.length >= 2);
    if (!queryNorm || queryTokens.length === 0) {
      unmatchedRows.push(rawLine);
      continue;
    }

    // 2. Exact full name (or reversed Surname Given)
    let matches = indexed
      .filter(it => it.fullNorm === queryNorm || it.revNorm === queryNorm)
      .map(it => it.candidate);

    // 3. Token subset match (all query tokens present in candidate full name)
    if (matches.length === 0 && queryTokens.length >= 2) {
      matches = indexed
        .filter(it => queryTokens.every(qt => it.tokens.has(qt)))
        .map(it => it.candidate);
    }

    // Disambiguate with birth year hint when provided
    if (matches.length > 1 && yearHint !== null) {
      const byYear = matches.filter(m => m.birthYear === yearHint);
      if (byYear.length > 0) matches = byYear;
    }

    if (matches.length === 1) {
      matchedKeySet.add(matches[0].key);
    } else if (matches.length > 1) {
      ambiguousRows.push({ rawLine, candidates: matches });
    } else {
      unmatchedRows.push(rawLine);
    }
  }

  const matchedKeys = Array.from(matchedKeySet);
  return {
    matchedKeys,
    matchedCount: matchedKeys.length,
    ambiguousRows,
    unmatchedRows,
    totalInputRows: dataLines.length,
  };
}

function csvEscape(val: string | number | boolean, delimiter: string): string {
  const s = String(val ?? '');
  if (s.includes('"') || s.includes(delimiter) || s.includes('\n') || s.includes('\r')) {
    return `"${s.replace(/"/g, '""')}"`;
  }
  return s;
}

/**
 * Produces a UTF-8-BOM CSV suitable for Excel, Canva, or label printers.
 */
export function generateBadgesCsv(
  candidates: EventBadgeCandidate[],
  delimiter: string = ';'
): string {
  const header = CSV_COLUMNS.join(delimiter);
  const rows = candidates.map(c =>
    [
      c.personId,
      c.henryCode,
      c.fullName,
      c.givenName,
      c.surname,
      c.branchName,
      c.branchShortCode,
      c.branchColorHex,
      c.generation,
      c.isPartner ? 'true' : 'false',
      c.qrUrl,
    ]
      .map(v => csvEscape(v, delimiter))
      .join(delimiter)
  );
  return '\uFEFF' + [header, ...rows].join('\r\n') + '\r\n';
}

function wrapPrintDocument(
  title: string,
  pageCss: string,
  bodyCss: string,
  toolbarText: string,
  printBtnLabel: string,
  contentHtml: string
): string {
  return `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>${escapeHtml(title)}</title>
<style>
  ${pageCss}
  * { box-sizing: border-box; }
  html, body {
    margin: 0;
    padding: 0;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
    color: #0f172a;
    background: #e2e8f0;
    print-color-adjust: exact;
    -webkit-print-color-adjust: exact;
  }
  .print-toolbar {
    position: sticky;
    top: 0;
    z-index: 100;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 10px 18px;
    background: #0f172a;
    color: #f8fafc;
    font-size: 13px;
    box-shadow: 0 2px 8px rgba(15, 23, 42, 0.25);
  }
  .print-toolbar button {
    border: none;
    border-radius: 6px;
    padding: 7px 14px;
    background: #2563eb;
    color: #fff;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
  }
  .print-toolbar button:hover { background: #1d4ed8; }
  .sheet-wrap {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 18px;
    padding: 18px;
  }
  .sheet {
    background: #ffffff;
    box-shadow: 0 6px 24px rgba(15, 23, 42, 0.14);
    page-break-after: always;
    break-after: page;
  }
  .sheet:last-child {
    page-break-after: auto;
    break-after: auto;
  }
  @media print {
    html, body { background: #ffffff; }
    .no-print { display: none !important; }
    .sheet-wrap { display: block; padding: 0; gap: 0; }
    .sheet { box-shadow: none; margin: 0 !important; }
  }
  ${bodyCss}
</style>
</head>
<body>
  <div class="print-toolbar no-print">
    <span><strong>${escapeHtml(title)}</strong> · ${escapeHtml(toolbarText)}</span>
    <button type="button" onclick="window.print()">${escapeHtml(printBtnLabel)}</button>
  </div>
  <div class="sheet-wrap">
    ${contentHtml}
  </div>
</body>
</html>`;
}

const BADGE_PRESETS: Record<
  BadgeCardPreset,
  { widthMm: number; heightMm: number; cols: number; rows: number; qrMm: number; namePt: number }
> = {
  '90x54': { widthMm: 90, heightMm: 54, cols: 2, rows: 5, qrMm: 27, namePt: 13 },
  '85x55': { widthMm: 85, heightMm: 55, cols: 2, rows: 4, qrMm: 27, namePt: 12.5 },
  '105x74': { widthMm: 105, heightMm: 74, cols: 2, rows: 3, qrMm: 34, namePt: 15 },
};

/**
 * Print-ready A4 HTML sheet generator for personalized QR name badges (+ optional blank guest badges).
 */
export function generateBadgesPrintHtml(
  candidates: EventBadgeCandidate[],
  options: BadgePrintOptions
): string {
  const loc = options.locale ?? 'de';
  const copy = PRINT_COPY[loc] || PRINT_COPY.de;
  const preset = BADGE_PRESETS[options.preset] || BADGE_PRESETS['90x54'];
  const perPage = preset.cols * preset.rows;
  const blankCount = Math.max(0, Math.min(100, Math.floor(options.blankBadgeCount ?? 0)));
  const showGen = options.showGeneration !== false;
  const showCode = options.showHenryCode !== false;
  const showCut = options.showCutMarks !== false;

  const generalQrSvg =
    blankCount > 0
      ? generateQrSvg(options.viewerBaseUrl || 'https://lineagegraph-viewer.web.app/', {
          margin: 2,
          ariaLabel: 'Event QR',
        })
      : '';

  const cardsHtml: string[] = candidates.map(c => {
    const color = sanitizeHexColor(c.branchColorHex);
    const branchLabel = [c.branchShortCode, c.branchName].filter(Boolean).join(' · ');
    const qrSvg = generateQrSvg(c.qrUrl, { margin: 2, ariaLabel: c.henryCode });
    const metaParts: string[] = [];
    if (showGen) metaParts.push(`${copy.genShort} ${c.generation}`);
    if (c.isPartner) metaParts.push(copy.partnerTag);
    if (showCode) metaParts.push(c.henryCode);

    return `<div class="badge ${showCut ? 'cut-marks' : ''}" style="--branch:${color}">
      <div class="badge-bar"></div>
      <div class="badge-body">
        <div class="badge-info">
          <div class="badge-top">
            <span class="badge-event">${escapeHtml(options.eventTitle)}</span>
            ${branchLabel ? `<span class="badge-branch">${escapeHtml(branchLabel)}</span>` : ''}
          </div>
          <div class="badge-name">
            ${c.givenName ? `<div class="badge-given">${escapeHtml(c.givenName)}</div>` : ''}
            ${c.surname ? `<div class="badge-surname">${escapeHtml(c.surname)}</div>` : ''}
            ${!c.givenName && !c.surname ? `<div class="badge-given">${escapeHtml(c.fullName)}</div>` : ''}
          </div>
          <div class="badge-meta">${metaParts.map(p => `<span>${escapeHtml(p)}</span>`).join(' · ')}</div>
        </div>
        <div class="badge-qr">
          ${qrSvg}
          <div class="badge-qr-hint">${escapeHtml(copy.scanOwnBadge)}</div>
        </div>
      </div>
    </div>`;
  });

  for (let i = 0; i < blankCount; i++) {
    cardsHtml.push(`<div class="badge badge-blank ${showCut ? 'cut-marks' : ''}" style="--branch:#64748b">
      <div class="badge-bar"></div>
      <div class="badge-body">
        <div class="badge-info">
          <div class="badge-top">
            <span class="badge-event">${escapeHtml(options.eventTitle)}</span>
            <span class="badge-branch">${escapeHtml(copy.blankGuestLabel)}</span>
          </div>
          <div class="write-lines">
            <div class="write-line"><span>${escapeHtml(copy.blankNameLine)}</span></div>
            <div class="write-line"><span>${escapeHtml(copy.blankBranchLine)}</span></div>
          </div>
        </div>
        <div class="badge-qr">
          ${generalQrSvg}
          <div class="badge-qr-hint">${escapeHtml(copy.blankScanHint)}</div>
        </div>
      </div>
    </div>`);
  }

  const sheets: string[] = [];
  for (let i = 0; i < cardsHtml.length; i += perPage) {
    const slice = cardsHtml.slice(i, i + perPage);
    sheets.push(`<section class="sheet badge-sheet">${slice.join('')}</section>`);
  }

  if (sheets.length === 0) {
    sheets.push(
      `<section class="sheet badge-sheet"><div class="empty-msg">${escapeHtml(copy.blankGuestLabel)}: 0</div></section>`
    );
  }

  const pageCss = `@page { size: A4 portrait; margin: 10mm; }`;
  const bodyCss = `
    .badge-sheet {
      width: 190mm;
      min-height: 277mm;
      padding: 0;
      display: grid;
      grid-template-columns: repeat(${preset.cols}, ${preset.widthMm}mm);
      grid-auto-rows: ${preset.heightMm}mm;
      gap: 4mm;
      justify-content: center;
      align-content: start;
    }
    @media screen {
      .badge-sheet {
        width: 210mm;
        min-height: 297mm;
        padding: 10mm;
      }
    }
    .badge {
      position: relative;
      display: flex;
      border: 0.35mm solid #cbd5e1;
      border-radius: 2mm;
      overflow: hidden;
      background: #ffffff;
    }
    .badge.cut-marks {
      border-style: dashed;
      border-color: #94a3b8;
    }
    .badge-bar {
      width: 4.5mm;
      flex: 0 0 4.5mm;
      background: var(--branch, #2563eb);
    }
    .badge-body {
      flex: 1;
      min-width: 0;
      display: flex;
      align-items: stretch;
      justify-content: space-between;
      gap: 2.5mm;
      padding: 3mm 3mm 2.8mm 3.2mm;
    }
    .badge-info {
      flex: 1;
      min-width: 0;
      display: flex;
      flex-direction: column;
      justify-content: space-between;
    }
    .badge-top {
      display: flex;
      flex-direction: column;
      gap: 1.1mm;
    }
    .badge-event {
      font-size: 6.5pt;
      font-weight: 600;
      color: #64748b;
      text-transform: uppercase;
      letter-spacing: 0.04em;
      white-space: nowrap;
      overflow: hidden;
      text-overflow: ellipsis;
    }
    .badge-branch {
      align-self: flex-start;
      max-width: 100%;
      padding: 0.6mm 2mm;
      border-radius: 99px;
      font-size: 6.5pt;
      font-weight: 700;
      color: #ffffff;
      background: var(--branch, #2563eb);
      white-space: nowrap;
      overflow: hidden;
      text-overflow: ellipsis;
    }
    .badge-name {
      margin: 1mm 0;
      line-height: 1.12;
      overflow: hidden;
    }
    .badge-given {
      font-size: ${preset.namePt}pt;
      font-weight: 800;
      color: #0f172a;
      word-break: break-word;
    }
    .badge-surname {
      font-size: ${Math.max(9.5, preset.namePt - 1.5)}pt;
      font-weight: 600;
      color: #334155;
      word-break: break-word;
    }
    .badge-meta {
      font-size: 6.5pt;
      color: #475569;
      font-weight: 600;
      white-space: nowrap;
      overflow: hidden;
      text-overflow: ellipsis;
    }
    .badge-qr {
      flex: 0 0 ${preset.qrMm}mm;
      display: flex;
      flex-direction: column;
      align-items: center;
      justify-content: center;
      gap: 1mm;
    }
    .badge-qr svg {
      width: ${preset.qrMm}mm;
      height: ${preset.qrMm}mm;
      display: block;
      border: 0.25mm solid #e2e8f0;
      border-radius: 1mm;
    }
    .badge-qr-hint {
      font-size: 5.5pt;
      line-height: 1.15;
      text-align: center;
      color: #64748b;
    }
    .write-lines {
      display: flex;
      flex-direction: column;
      gap: 5.5mm;
      margin-bottom: 1.5mm;
    }
    .write-line {
      border-bottom: 0.35mm solid #64748b;
      padding-bottom: 0.8mm;
      min-height: 6mm;
    }
    .write-line span {
      font-size: 6pt;
      color: #94a3b8;
    }
    .empty-msg {
      grid-column: 1 / -1;
      padding: 20mm;
      text-align: center;
      color: #64748b;
    }
  `;

  return wrapPrintDocument(
    options.eventTitle || 'QR Name Badges',
    pageCss,
    bodyCss,
    copy.sheetInfo(sheets.length, cardsHtml.length),
    copy.printBtn,
    sheets.join('\n')
  );
}

/**
 * Print-ready foldable table tent generator (`a5_fold` on A4 portrait, `a6_fold` 2-up on A4 landscape).
 */
export function generateTableTentsPrintHtml(options: TableTentPrintOptions): string {
  const loc = options.locale ?? 'de';
  const copy = PRINT_COPY[loc] || PRINT_COPY.de;
  const copies = Math.max(1, Math.min(30, Math.floor(options.copies ?? 1)));
  const url = (options.viewerBaseUrl || 'https://lineagegraph-viewer.web.app/').trim();
  const qrSvg = generateQrSvg(url, { margin: 2, ecLevel: 'M', ariaLabel: 'Event PWA QR' });
  const subtitle = (options.subtitle || '').trim() || copy.tentDefaultSubtitle;
  const password = (options.eventPassword || '').trim();

  const renderFace = (rotated: boolean) => `<div class="tent-face ${rotated ? 'rotated' : ''}">
    <div class="tent-accent"></div>
    <div class="tent-inner">
      <div class="tent-title">${escapeHtml(options.eventTitle)}</div>
      <div class="tent-sub">${escapeHtml(subtitle)}</div>
      <div class="tent-main">
        <div class="tent-qr-col">
          ${qrSvg}
          <div class="tent-url">${escapeHtml(url)}</div>
          ${
            password
              ? `<div class="tent-pwd"><span>${escapeHtml(copy.tentPasswordLabel)}</span><strong>${escapeHtml(password)}</strong></div>`
              : `<div class="tent-qr-note">${escapeHtml(copy.tentNoPasswordHint)}</div>`
          }
        </div>
        <div class="tent-steps-col">
          <h3>${escapeHtml(copy.tentScanHeading)}</h3>
          <ol>
            <li>${escapeHtml(copy.tentStep1)}</li>
            <li>${escapeHtml(copy.tentStep2)}</li>
            <li>${escapeHtml(copy.tentStep3)}</li>
          </ol>
        </div>
      </div>
    </div>
  </div>`;

  const sheets: string[] = [];
  if (options.format === 'a5_fold') {
    for (let i = 0; i < copies; i++) {
      sheets.push(`<section class="sheet tent-sheet-a5">
        ${renderFace(true)}
        <div class="fold-line"><span>${escapeHtml(copy.foldHere)}</span></div>
        ${renderFace(false)}
      </section>`);
    }
  } else {
    const numSheets = Math.ceil(copies / 2);
    for (let s = 0; s < numSheets; s++) {
      sheets.push(`<section class="sheet tent-sheet-a6">
        <div class="a6-unit">${renderFace(true)}<div class="fold-line"><span>${escapeHtml(copy.foldHere)}</span></div>${renderFace(false)}</div>
        <div class="cut-vert"><span>${escapeHtml(copy.cutHere)}</span></div>
        <div class="a6-unit">${renderFace(true)}<div class="fold-line"><span>${escapeHtml(copy.foldHere)}</span></div>${renderFace(false)}</div>
      </section>`);
    }
  }

  const pageCss =
    options.format === 'a5_fold'
      ? `@page { size: A4 portrait; margin: 0; }`
      : `@page { size: A4 landscape; margin: 0; }`;

  const bodyCss = `
    .tent-sheet-a5 {
      width: 210mm;
      height: 297mm;
      display: flex;
      flex-direction: column;
    }
    .tent-sheet-a6 {
      width: 297mm;
      height: 210mm;
      display: flex;
      align-items: stretch;
    }
    .a6-unit {
      flex: 1;
      display: flex;
      flex-direction: column;
    }
    .cut-vert {
      width: 0;
      border-left: 0.35mm dashed #94a3b8;
      position: relative;
      display: flex;
      align-items: center;
      justify-content: center;
    }
    .cut-vert span {
      writing-mode: vertical-rl;
      background: #fff;
      padding: 2mm 0.5mm;
      font-size: 6.5pt;
      color: #64748b;
    }
    .fold-line {
      height: 0;
      border-top: 0.4mm dashed #64748b;
      display: flex;
      align-items: center;
      justify-content: center;
      position: relative;
      z-index: 2;
    }
    .fold-line span {
      background: #ffffff;
      padding: 0 3mm;
      font-size: 7pt;
      color: #64748b;
      font-weight: 600;
      letter-spacing: 0.04em;
    }
    .tent-face {
      flex: 1;
      display: flex;
      flex-direction: column;
      overflow: hidden;
      padding: ${options.format === 'a5_fold' ? '12mm 16mm' : '8mm 10mm'};
    }
    .tent-face.rotated {
      transform: rotate(180deg);
    }
    .tent-accent {
      height: ${options.format === 'a5_fold' ? '3.5mm' : '2.5mm'};
      border-radius: 99px;
      background: linear-gradient(90deg, #1d4ed8, #0ea5e9, #10b981);
      margin-bottom: ${options.format === 'a5_fold' ? '7mm' : '4mm'};
    }
    .tent-inner {
      flex: 1;
      display: flex;
      flex-direction: column;
      justify-content: center;
      gap: ${options.format === 'a5_fold' ? '5mm' : '3mm'};
    }
    .tent-title {
      font-size: ${options.format === 'a5_fold' ? '24pt' : '16pt'};
      font-weight: 800;
      color: #0f172a;
      line-height: 1.1;
    }
    .tent-sub {
      font-size: ${options.format === 'a5_fold' ? '12pt' : '9pt'};
      color: #475569;
      font-weight: 500;
    }
    .tent-main {
      display: flex;
      align-items: center;
      gap: ${options.format === 'a5_fold' ? '10mm' : '6mm'};
      margin-top: ${options.format === 'a5_fold' ? '3mm' : '2mm'};
    }
    .tent-qr-col {
      flex: 0 0 ${options.format === 'a5_fold' ? '64mm' : '44mm'};
      display: flex;
      flex-direction: column;
      align-items: center;
      gap: 2mm;
    }
    .tent-qr-col svg {
      width: ${options.format === 'a5_fold' ? '58mm' : '40mm'};
      height: ${options.format === 'a5_fold' ? '58mm' : '40mm'};
      border: 0.5mm solid #e2e8f0;
      border-radius: 2mm;
      background: #fff;
    }
    .tent-url {
      font-size: ${options.format === 'a5_fold' ? '7.5pt' : '6pt'};
      color: #334155;
      word-break: break-all;
      text-align: center;
      font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    }
    .tent-qr-note {
      font-size: ${options.format === 'a5_fold' ? '8pt' : '6.5pt'};
      color: #64748b;
      text-align: center;
    }
    .tent-pwd {
      width: 100%;
      border: 0.5mm solid #2563eb;
      background: #eff6ff;
      border-radius: 2mm;
      padding: 2mm 3mm;
      display: flex;
      flex-direction: column;
      align-items: center;
      gap: 0.5mm;
    }
    .tent-pwd span {
      font-size: ${options.format === 'a5_fold' ? '7pt' : '5.5pt'};
      color: #1e40af;
      text-transform: uppercase;
      font-weight: 700;
    }
    .tent-pwd strong {
      font-size: ${options.format === 'a5_fold' ? '12pt' : '9pt'};
      color: #0f172a;
      font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    }
    .tent-steps-col {
      flex: 1;
      min-width: 0;
    }
    .tent-steps-col h3 {
      margin: 0 0 3mm 0;
      font-size: ${options.format === 'a5_fold' ? '13pt' : '10pt'};
      color: #1e3a8a;
    }
    .tent-steps-col ol {
      margin: 0;
      padding-left: 5.5mm;
      display: flex;
      flex-direction: column;
      gap: ${options.format === 'a5_fold' ? '3.5mm' : '2mm'};
      font-size: ${options.format === 'a5_fold' ? '10.5pt' : '8pt'};
      line-height: 1.38;
      color: #1e293b;
    }
  `;

  return wrapPrintDocument(
    options.eventTitle || 'Table Tents',
    pageCss,
    bodyCss,
    copy.sheetInfo(sheets.length, copies),
    copy.printBtn,
    sheets.join('\n')
  );
}

/**
 * Print-ready A4 landscape sheets with 4 foldable-free A6 correction cards per sheet for the dropbox.
 */
export function generateCorrectionCardsPrintHtml(options: CorrectionCardPrintOptions): string {
  const loc = options.locale ?? 'de';
  const copy = PRINT_COPY[loc] || PRINT_COPY.de;
  const sheetCount = Math.max(1, Math.min(30, Math.floor(options.sheetCount ?? 2)));
  const dropboxHint = (options.dropboxHint || '').trim() || copy.corrDropboxDefault;

  const renderCard = () => `<div class="corr-card">
    <div class="corr-header">
      <div>
        <div class="corr-title">${escapeHtml(copy.corrTitle)}</div>
        <div class="corr-sub">${escapeHtml(copy.corrSubtitle)}</div>
      </div>
      <div class="corr-event">${escapeHtml(options.eventTitle)}</div>
    </div>
    <div class="corr-section">
      <div class="corr-label">${escapeHtml(copy.corrTypeLabel)}</div>
      <div class="corr-checks">
        ${copy.corrTypes.map(t => `<span class="chk"><i class="box"></i>${escapeHtml(t)}</span>`).join('')}
      </div>
    </div>
    <div class="corr-row">
      <div class="corr-field wide">
        <div class="corr-label">${escapeHtml(copy.corrPersonLabel)}</div>
        <div class="corr-line"></div>
      </div>
      <div class="corr-field narrow">
        <div class="corr-label">${escapeHtml(copy.corrHenryLabel)}</div>
        <div class="corr-line"></div>
      </div>
    </div>
    <div class="corr-section grow">
      <div class="corr-label">${escapeHtml(copy.corrDetailLabel)}</div>
      <div class="corr-lines">
        <div class="corr-line"></div>
        <div class="corr-line"></div>
        <div class="corr-line"></div>
        <div class="corr-line"></div>
      </div>
    </div>
    <div class="corr-section">
      <div class="corr-label">${escapeHtml(copy.corrSenderLabel)}</div>
      <div class="corr-line"></div>
    </div>
    <div class="corr-footer">${escapeHtml(dropboxHint)}</div>
  </div>`;

  const sheets: string[] = [];
  for (let s = 0; s < sheetCount; s++) {
    sheets.push(`<section class="sheet corr-sheet">
      ${renderCard()}${renderCard()}${renderCard()}${renderCard()}
    </section>`);
  }

  const pageCss = `@page { size: A4 landscape; margin: 8mm; }`;
  const bodyCss = `
    .corr-sheet {
      width: 281mm;
      height: 194mm;
      display: grid;
      grid-template-columns: 1fr 1fr;
      grid-template-rows: 1fr 1fr;
      gap: 6mm;
    }
    @media screen {
      .corr-sheet {
        width: 297mm;
        height: 210mm;
        padding: 8mm;
      }
    }
    .corr-card {
      border: 0.4mm dashed #64748b;
      border-radius: 2mm;
      padding: 5.5mm 6.5mm;
      display: flex;
      flex-direction: column;
      justify-content: space-between;
      gap: 2.8mm;
      background: #ffffff;
    }
    .corr-header {
      display: flex;
      align-items: flex-start;
      justify-content: space-between;
      gap: 3mm;
      border-bottom: 0.6mm solid #2563eb;
      padding-bottom: 2mm;
    }
    .corr-title {
      font-size: 11.5pt;
      font-weight: 800;
      color: #0f172a;
    }
    .corr-sub {
      font-size: 7pt;
      color: #64748b;
    }
    .corr-event {
      font-size: 7.5pt;
      font-weight: 700;
      color: #1d4ed8;
      background: #eff6ff;
      padding: 1mm 2.2mm;
      border-radius: 99px;
      white-space: nowrap;
      max-width: 45mm;
      overflow: hidden;
      text-overflow: ellipsis;
    }
    .corr-section { display: flex; flex-direction: column; gap: 1.2mm; }
    .corr-section.grow { flex: 1; }
    .corr-label {
      font-size: 7pt;
      font-weight: 700;
      color: #334155;
      text-transform: uppercase;
      letter-spacing: 0.03em;
    }
    .corr-checks {
      display: flex;
      flex-wrap: wrap;
      gap: 1.8mm 3.5mm;
      font-size: 8pt;
      color: #0f172a;
    }
    .chk { display: inline-flex; align-items: center; gap: 1.3mm; }
    .box {
      display: inline-block;
      width: 3.4mm;
      height: 3.4mm;
      border: 0.35mm solid #334155;
      border-radius: 0.5mm;
    }
    .corr-row { display: flex; gap: 4mm; }
    .corr-field.wide { flex: 1; }
    .corr-field.narrow { flex: 0 0 38mm; }
    .corr-lines { display: flex; flex-direction: column; gap: 0.5mm; flex: 1; justify-content: space-between; }
    .corr-line {
      height: 6.5mm;
      border-bottom: 0.3mm solid #94a3b8;
    }
    .corr-footer {
      font-size: 6.8pt;
      color: #64748b;
      text-align: center;
      border-top: 0.25mm solid #e2e8f0;
      padding-top: 1.4mm;
    }
  `;

  return wrapPrintDocument(
    copy.corrTitle,
    pageCss,
    bodyCss,
    copy.sheetInfo(sheets.length, sheetCount * 4),
    copy.printBtn,
    sheets.join('\n')
  );
}

/**
 * Print-ready A3/A4 poster summarizing open prioritized research gaps for collaborative gathering.
 */
export function generateResearchPosterPrintHtml(
  tasks: ResearchTaskDto[],
  options: ResearchPosterOptions & {
    branchMetaByPersonId?: Map<string, { shortCode: string; name: string; colorHex: string }>;
  }
): string {
  const loc = options.locale ?? 'de';
  const copy = PRINT_COPY[loc] || PRINT_COPY.de;
  const maxItems = Math.max(4, Math.min(120, Math.floor(options.maxItems ?? 36)));
  const allowedTypes = options.gapTypes && options.gapTypes.length > 0 ? new Set(options.gapTypes) : null;
  const isA3 = options.paper === 'A3';

  const openTasks = tasks
    .filter(t => t.status === 'open' || t.status === 'in_progress')
    .filter(t => !allowedTypes || allowedTypes.has(t.gap_type))
    .sort((a, b) => (b.priority_score || 0) - (a.priority_score || 0))
    .slice(0, maxItems);

  const groupOrder = ['MISSING_PARENTS', 'MISSING_DEATH', 'MISSING_PLACE', 'CHILD_GAP'];
  const grouped = new Map<string, ResearchTaskDto[]>();
  for (const t of openTasks) {
    const list = grouped.get(t.gap_type) || [];
    list.push(t);
    grouped.set(t.gap_type, list);
  }
  const orderedKeys = [
    ...groupOrder.filter(k => grouped.has(k)),
    ...Array.from(grouped.keys()).filter(k => !groupOrder.includes(k)),
  ];

  const qrSvg = options.viewerBaseUrl?.trim()
    ? generateQrSvg(options.viewerBaseUrl.trim(), { margin: 2, ariaLabel: 'Viewer QR' })
    : '';

  const sectionsHtml =
    orderedKeys.length === 0
      ? `<div class="poster-empty">${escapeHtml(copy.posterEmpty)}</div>`
      : orderedKeys
          .map(gapType => {
            const list = grouped.get(gapType) || [];
            const cards = list
              .map(t => {
                const b = options.branchMetaByPersonId?.get(t.person_id);
                const bColor = sanitizeHexColor(b?.colorHex);
                const bLabel = b ? [b.shortCode, b.name].filter(Boolean).join(' · ') : '';
                const vitalParts: string[] = [];
                if (t.person_birth_date || t.person_birth_place) {
                  vitalParts.push(
                    `${copy.bornShort} ${[t.person_birth_date, t.person_birth_place].filter(Boolean).join(' ')}`
                  );
                }
                if (t.person_death_date || t.person_death_place) {
                  vitalParts.push(
                    `${copy.diedShort} ${[t.person_death_date, t.person_death_place].filter(Boolean).join(' ')}`
                  );
                }
                const prompt = copy.gapPrompts[gapType] || t.title;
                return `<article class="gap-card" style="--branch:${bColor}">
                  <div class="gap-top">
                    <span class="gap-name">${escapeHtml(t.person_name)}</span>
                    ${t.proband_code ? `<span class="gap-code">${escapeHtml(t.proband_code)}</span>` : ''}
                  </div>
                  ${bLabel ? `<span class="gap-branch">${escapeHtml(bLabel)}</span>` : ''}
                  ${vitalParts.length > 0 ? `<div class="gap-vital">${escapeHtml(vitalParts.join(' · '))}</div>` : ''}
                  <div class="gap-prompt">${escapeHtml(prompt)}</div>
                  <div class="gap-write"><span>${escapeHtml(copy.posterNoteHint)}</span></div>
                </article>`;
              })
              .join('');

            return `<section class="gap-group">
              <h2>${escapeHtml(copy.gapLabels[gapType] || gapType)} <span class="gap-count">${list.length}</span></h2>
              <div class="gap-grid">${cards}</div>
            </section>`;
          })
          .join('');

  const pageHtml = `<section class="sheet poster-sheet">
    <header class="poster-header">
      <div>
        <div class="poster-kicker">${escapeHtml(options.eventTitle)}</div>
        <h1>${escapeHtml(copy.posterTitle)}</h1>
        <p>${escapeHtml(copy.posterSubtitle)}</p>
      </div>
      ${
        qrSvg
          ? `<div class="poster-qr">${qrSvg}<span>${escapeHtml(copy.posterScanCta)}</span></div>`
          : ''
      }
    </header>
    <div class="poster-body">${sectionsHtml}</div>
  </section>`;

  const pageCss = `@page { size: ${isA3 ? 'A3' : 'A4'} portrait; margin: 12mm; }`;
  const bodyCss = `
    .poster-sheet {
      width: ${isA3 ? '273mm' : '186mm'};
      min-height: ${isA3 ? '396mm' : '273mm'};
      display: flex;
      flex-direction: column;
      gap: 6mm;
    }
    @media screen {
      .poster-sheet {
        width: ${isA3 ? '297mm' : '210mm'};
        min-height: ${isA3 ? '420mm' : '297mm'};
        padding: 12mm;
      }
    }
    .poster-header {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 8mm;
      padding: 6mm 7mm;
      border-radius: 3mm;
      background: linear-gradient(120deg, #0f172a, #1e3a8a);
      color: #f8fafc;
    }
    .poster-kicker {
      font-size: ${isA3 ? '10pt' : '8pt'};
      font-weight: 700;
      text-transform: uppercase;
      letter-spacing: 0.08em;
      color: #93c5fd;
    }
    .poster-header h1 {
      margin: 1.5mm 0;
      font-size: ${isA3 ? '24pt' : '16pt'};
      line-height: 1.1;
    }
    .poster-header p {
      margin: 0;
      font-size: ${isA3 ? '12pt' : '9pt'};
      color: #e2e8f0;
    }
    .poster-qr {
      flex: 0 0 ${isA3 ? '28mm' : '22mm'};
      display: flex;
      flex-direction: column;
      align-items: center;
      gap: 1mm;
      background: #ffffff;
      padding: 2mm;
      border-radius: 2mm;
      color: #0f172a;
      font-size: 6pt;
      font-weight: 700;
      text-align: center;
    }
    .poster-qr svg {
      width: ${isA3 ? '24mm' : '18mm'};
      height: ${isA3 ? '24mm' : '18mm'};
      display: block;
    }
    .poster-body {
      display: flex;
      flex-direction: column;
      gap: 5.5mm;
    }
    .gap-group h2 {
      margin: 0 0 2.5mm 0;
      padding-bottom: 1.2mm;
      border-bottom: 0.6mm solid #cbd5e1;
      font-size: ${isA3 ? '13pt' : '10.5pt'};
      color: #0f172a;
      display: flex;
      align-items: center;
      gap: 2.5mm;
    }
    .gap-count {
      font-size: 8.5pt;
      padding: 0.4mm 2mm;
      border-radius: 99px;
      background: #eff6ff;
      color: #1d4ed8;
    }
    .gap-grid {
      display: grid;
      grid-template-columns: repeat(${isA3 ? 3 : 2}, 1fr);
      gap: 3.5mm;
    }
    .gap-card {
      border: 0.35mm solid #cbd5e1;
      border-left: 1.8mm solid var(--branch, #2563eb);
      border-radius: 1.6mm;
      padding: 2.6mm 3mm;
      display: flex;
      flex-direction: column;
      gap: 1mm;
      break-inside: avoid;
      page-break-inside: avoid;
    }
    .gap-top {
      display: flex;
      align-items: baseline;
      justify-content: space-between;
      gap: 2mm;
    }
    .gap-name {
      font-size: ${isA3 ? '9.5pt' : '8.5pt'};
      font-weight: 800;
      color: #0f172a;
    }
    .gap-code {
      font-size: 7pt;
      font-weight: 700;
      color: #475569;
      font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
      white-space: nowrap;
    }
    .gap-branch {
      align-self: flex-start;
      padding: 0.3mm 1.8mm;
      border-radius: 99px;
      font-size: 6.5pt;
      font-weight: 700;
      color: #fff;
      background: var(--branch, #2563eb);
    }
    .gap-vital {
      font-size: 7.2pt;
      color: #475569;
    }
    .gap-prompt {
      font-size: 7.6pt;
      color: #1e293b;
      font-weight: 600;
      margin-top: 0.5mm;
    }
    .gap-write {
      margin-top: 1.5mm;
      border-top: 0.25mm dashed #94a3b8;
      padding-top: 1mm;
      min-height: 9mm;
      font-size: 6pt;
      color: #94a3b8;
    }
    .poster-empty {
      padding: 18mm;
      text-align: center;
      border: 0.4mm dashed #cbd5e1;
      border-radius: 3mm;
      color: #64748b;
      font-size: 11pt;
    }
  `;

  return wrapPrintDocument(
    copy.posterTitle,
    pageCss,
    bodyCss,
    copy.sheetInfo(1, openTasks.length),
    copy.printBtn,
    pageHtml
  );
}
