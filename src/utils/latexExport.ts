import type { Person } from '../composables/usePersons';
import {
  resolveGenealogyTree,
  readPersonOccupation,
  type ResolvedLineageResult,
} from '../domain/design/lineageResolver';
import {
  createDefaultPlacementSettings,
  type DesignDocumentModel,
  type LineagePolicy,
} from '../domain/design/sceneTypes';
import { getLocaleDefinition, type SupportedLocale } from '../locales/registry';
import type { ExportPersonInput } from './htmlExport';
import {
  formatBranchHeadingTitle,
  formatBranchRefLabel,
  type BranchHeadingStyle,
  type LineageBranch,
} from '../domain/lineage/branchHierarchy';
import {
  formatDisplayDate,
  type DateFormatOption,
} from '../composables/useDateFormat';
import {
  buildDin5007PersonIndexCommands,
  formatMainPersonName,
  formatParentNameForHint,
  formatSpousePartnerName,
} from '../domain/lineage/nameNormalization';
import {
  cleanupRenderedMaskOutput,
  escapeHtmlText,
  escapeLatexText,
  escapeMakeIndexArg,
  evaluateMaskAst,
  parseMaskAst,
  type AstNode,
} from './latexAst';

export type LatexEditorMode = 'standard' | 'expert';
export type LatexCodeStyle = 'brackets' | 'dot' | 'none';
export type LatexNameStyle = 'surname_first' | 'given_first' | 'surname_smallcaps';
export type LatexParentHintMode = 'none' | 'disambiguate' | 'all';
export type LatexStarterEngine = 'pdflatex' | 'lualatex';
export type LatexIntroBreakStyle = 'flow' | 'page_break';

export interface LatexStandardStyleOptions {
  codeStyle: LatexCodeStyle;
  nameStyle: LatexNameStyle;
  showParentHint: boolean;
  parentHintMode: LatexParentHintMode;
  showAlternateNames: boolean;
  explicitNameMode: boolean;
  useDivorceLeadingSymbol: boolean;
  showLifeDates: boolean;
  showBaptism: boolean;
  showBurial: boolean;
  showOccupation: boolean;
  showResidence: boolean;
  showReligion: boolean;
  showChildrenCount: boolean;
  showNotes: boolean;
  showXref: boolean;
  showImplex: boolean;
  showBranchContinuation: boolean;
  showBranchShortCode: boolean;
  showSpouseLifeDates: boolean;
  showSpouseOccupation: boolean;
  showMarriageDetails: boolean;
  showDivorceDetails: boolean;
  showSeparationDetails: boolean;
  showSpouseCrossRef: boolean;
}

export interface LatexTemplateConfig {
  id: string;
  name: string;
  description?: string;
  editorMode: LatexEditorMode;
  standardOptions: LatexStandardStyleOptions;
  codeMask: string;
  nameMask: string;
  entryMask: string;
  spouseMask: string;
  entrySpacingEm: number;
  indentStepEm: number;
  showGenerationBadge: boolean;
  enableIndexGeneration: boolean;
  enableBranchOverviewTable: boolean;
  branchHeadingStyle?: BranchHeadingStyle;
  introBreakStyle?: LatexIntroBreakStyle;
  templateVersion?: number;
}

export interface LatexTemplateEntry {
  id: string;
  name: string;
  created_at: string;
  config_data: string;
}

export interface LatexRootAncestorInput {
  person_id: string;
  starting_code: string;
  given_name: string | null;
  surname: string | null;
  name?: string;
  short_code?: string;
  color?: string;
  notes?: string;
}

export interface LatexIntroAnchorInfo {
  rel_path: string;
  anchor_person_id: string;
}

export interface LatexExportOptions {
  rootPersonId: string;
  startCode: string;
  lineagePolicy: LineagePolicy;
  rootAncestors?: LatexRootAncestorInput[];
  designSubtreeAnchorIds?: string[];
  maxGenerations: number;
  includeAncestorsBlock: boolean;
  selectedBranchIds: string[];
  definedBranches?: LineageBranch[];
  excludedBranchIds?: string[];
  useManualBranchSelection?: boolean;
  branchSplitGeneration?: number;
  existingIntroFiles?: string[];
  existingIntroAnchors?: LatexIntroAnchorInfo[];
  template: LatexTemplateConfig;
  locale: SupportedLocale;
  dateFormat?: DateFormatOption;
}

export interface LatexStarterProjectOptions {
  engine: LatexStarterEngine;
  documentClass: 'scrbook' | 'scrartcl' | 'article';
  paperSize: 'a4paper' | 'a5paper' | 'letterpaper';
  fontSize: '10pt' | '11pt' | '12pt';
  marginMm: number;
  title: string;
  subtitle: string;
  locale: SupportedLocale;
  enableIndexGeneration: boolean;
  masterFileName?: string;
}

export interface DetectedBranchInfo {
  personId: string;
  safePersonId: string;
  code: string;
  safeFileCode: string;
  name: string;
  surname: string;
  givenName: string;
  birthDate: string;
  deathDate: string;
  generation: number;
  treeDepth: number;
  parentCandidateId: string | null;
  totalDescendantCount: number;
  directEntryCount: number;
  headingLevel: number; // 2 = direkt unter Hauptkapitel (Ebene 1), 3 = Unterstamm, ...
  parentBranchId: string | null;
  fileName: string; // export/stammbaum/stamm_<code_slug>.tex
  introRelPath: string; // texte/intros/intro_<stamm-name>.tex (Fallback: intro_<henry>_<name>.tex)
  introExists: boolean;
  isDesignSubtree: boolean;
  customName: string;
  shortCode: string;
  color: string;
  notes: string;
  centralBranchId?: string;
}

export interface GenerationSummary {
  generation: number;
  count: number;
  branchesWithChildrenCount: number;
}

export type LatexFileRole = 'format' | 'structure' | 'data';

export interface GeneratedLatexFile {
  fileName: string; // immer unter export/...
  label: string;
  role: LatexFileRole;
  isMainFile: boolean;
  headingLevel?: number;
  branchCode?: string;
  branchPersonId?: string;
  branchPersonName?: string;
  introRelPath?: string;
  introExists?: boolean;
  entryCount: number;
  maxGeneration: number;
  texContent: string;
  previewHtml: string;
}

export interface LatexExportResult {
  rootPersonId: string;
  rootFullName: string;
  rootCode: string;
  rootCustomName: string;
  rootShortCode: string;
  rootColor: string;
  rootNotes: string;
  rootIntroRelPath: string;
  rootIntroExists: boolean;
  hasKnownAncestors: boolean;
  ancestorsEntryCount: number;
  files: GeneratedLatexFile[];
  totalEntries: number;
  maxGenerationReached: number;
  detectedGenerations: GenerationSummary[];
  allAvailableBranches: DetectedBranchInfo[];
  activeSplitBranches: DetectedBranchInfo[];
}

export interface LatexVariableDefinition {
  token: string;
  shorthandExample?: string;
  labelKey: string;
  labelDe: string;
  labelEn: string;
  example: string;
  category: 'identity' | 'vital' | 'family' | 'extra';
}

export const LATEX_VARIABLE_DEFINITIONS: LatexVariableDefinition[] = [
  {
    token: '{ordnungs_id}',
    labelKey: 'var_ordnungs_id',
    labelDe: 'Ordnungs-Code (Henry / Kekulé)',
    labelEn: 'Order Code (Henry / Kekulé)',
    example: '121',
    category: 'identity',
  },
  {
    token: '{henry_id}',
    labelKey: 'var_henry_id',
    labelDe: 'Henry-Code (Stammahn)',
    labelEn: 'Henry Code (Root Ancestor)',
    example: '121',
    category: 'identity',
  },
  {
    token: '{kekule_id}',
    labelKey: 'var_kekule_id',
    labelDe: 'Kekulé-Nr. (Vorfahren)',
    labelEn: 'Kekulé No. (Ancestors)',
    example: '4',
    category: 'identity',
  },
  {
    token: '{nachname}',
    labelKey: 'var_nachname',
    labelDe: 'Nachname',
    labelEn: 'Surname',
    example: 'Froning',
    category: 'identity',
  },
  {
    token: '{vorname}',
    shorthandExample: '{, ?vorname}',
    labelKey: 'var_vorname',
    labelDe: 'Vorname',
    labelEn: 'Given Name',
    example: 'Johann Henrich',
    category: 'identity',
  },
  {
    token: '{vollname}',
    labelKey: 'var_vollname',
    labelDe: 'Vor- & Nachname',
    labelEn: 'Full Name',
    example: 'Johann Henrich Froning',
    category: 'identity',
  },
  {
    token: '{name_formatiert}',
    labelKey: 'var_name_formatiert',
    labelDe: 'Formatierter Name (inkl. Rufname, SPFX, Hof-/Ehename)',
    labelEn: 'Formatted Name (incl. call name, SPFX, farm/married name)',
    example: 'von SCHARFFENSTEIN, Johann Henrich',
    category: 'identity',
  },
  {
    token: '{rufname}',
    labelKey: 'var_rufname',
    labelDe: 'Rufname / Spitzname (NICK)',
    labelEn: 'Call name / Nickname (NICK)',
    example: 'Henrich',
    category: 'identity',
  },
  {
    token: '{genannt_name}',
    labelKey: 'var_genannt_name',
    labelDe: 'Hofname / Genanntname (AKA / Hofname)',
    labelEn: 'Farm name / AKA',
    example: 'Schulte',
    category: 'identity',
  },
  {
    token: '{adelszusatz}',
    labelKey: 'var_adelszusatz',
    labelDe: 'Namensvorsatz / Adelsprädikat (SPFX)',
    labelEn: 'Surname Prefix (SPFX)',
    example: 'von',
    category: 'identity',
  },
  {
    token: '{ehenamen_zusatz}',
    labelKey: 'var_ehenamen_zusatz',
    labelDe: 'Ehenamen-Zusatz der Stammperson',
    labelEn: 'Married name suffix of main person',
    example: '(Ehename: Froning)',
    category: 'identity',
  },
  {
    token: '{generation}',
    labelKey: 'var_generation',
    labelDe: 'Generation (z.B. Gen. 3)',
    labelEn: 'Generation (e.g. Gen. 3)',
    example: 'Gen. 3',
    category: 'identity',
  },
  {
    token: '{generation_badge}',
    labelKey: 'var_generation_badge',
    labelDe: 'Generations-Badge (falls aktiv)',
    labelEn: 'Generation Badge (if enabled)',
    example: '[Gen. 3]',
    category: 'identity',
  },
  {
    token: '{sohn_tochter}',
    labelKey: 'var_sohn_tochter',
    labelDe: 'Sohn / Tochter',
    labelEn: 'Son / Daughter',
    example: 'Sohn',
    category: 'identity',
  },
  {
    token: '{rolle}',
    labelKey: 'var_rolle',
    labelDe: 'Verwandtschaftsrolle',
    labelEn: 'Relationship Role',
    example: 'Vater',
    category: 'identity',
  },
  {
    token: '{xref}',
    labelKey: 'var_xref',
    labelDe: 'GEDCOM-ID',
    labelEn: 'GEDCOM ID',
    example: '@I12@',
    category: 'identity',
  },
  {
    token: '{implex}',
    labelKey: 'var_implex',
    labelDe: 'Implex-Hinweis (mit Seitenzahl)',
    labelEn: 'Implex Notice (with page ref)',
    example: '[Implex → 112, S. 14]',
    category: 'identity',
  },
  {
    token: '{stamm_verweis}',
    labelKey: 'var_stamm_verweis',
    labelDe: 'Stamm-Fortführungsverweis',
    labelEn: 'Branch Continuation Cross-Reference',
    example: '→ Stamm [12], S. 24',
    category: 'identity',
  },
  {
    token: '{stamm_kuerzel}',
    labelKey: 'var_stamm_kuerzel',
    labelDe: 'Stamm-Kürzel (aus Stammdaten)',
    labelEn: 'Branch Short Code (from lineage metadata)',
    example: 'HF',
    category: 'identity',
  },
  {
    token: '{stamm_name}',
    labelKey: 'var_stamm_name',
    labelDe: 'Stammname (aus Stammdaten)',
    labelEn: 'Branch Name (from lineage metadata)',
    example: 'Hauptstamm Froning',
    category: 'identity',
  },
  {
    token: '{lebensdaten}',
    labelKey: 'var_lebensdaten',
    labelDe: 'Lebensdaten komplett (* / †)',
    labelEn: 'Vital Dates (* / †)',
    example: '* 12.04.1820 in Coesfeld, † 03.11.1891 in Münster',
    category: 'vital',
  },
  {
    token: '{geburtsdatum}',
    labelKey: 'var_geburtsdatum',
    labelDe: 'Geburtsdatum',
    labelEn: 'Birth Date',
    example: '12.04.1820',
    category: 'vital',
  },
  {
    token: '{geburtsort}',
    labelKey: 'var_geburtsort',
    labelDe: 'Geburtsort',
    labelEn: 'Birth Place',
    example: 'Coesfeld',
    category: 'vital',
  },
  {
    token: '{taufe}',
    labelKey: 'var_taufe',
    labelDe: 'Taufe komplett',
    labelEn: 'Baptism Block',
    example: '~ 14.04.1820 in St. Lamberti',
    category: 'vital',
  },
  {
    token: '{sterbedatum}',
    labelKey: 'var_sterbedatum',
    labelDe: 'Sterbedatum',
    labelEn: 'Death Date',
    example: '03.11.1891',
    category: 'vital',
  },
  {
    token: '{sterbeort}',
    labelKey: 'var_sterbeort',
    labelDe: 'Sterbeort',
    labelEn: 'Death Place',
    example: 'Münster',
    category: 'vital',
  },
  {
    token: '{beerdigung}',
    labelKey: 'var_beerdigung',
    labelDe: 'Beerdigung komplett',
    labelEn: 'Burial Block',
    example: '▭ 06.11.1891 in Münster',
    category: 'vital',
  },
  {
    token: '{ehepartner}',
    labelKey: 'var_ehepartner',
    labelDe: 'Ehepartner inline (falls im Slot #5 gewünscht)',
    labelEn: 'Spouses inline (optional in Slot #5)',
    example: '⚭ Anna Maria Meyer',
    category: 'family',
  },
  {
    token: '{hochzeit}',
    labelKey: 'var_hochzeit',
    labelDe: 'Hochzeit komplett (⚭)',
    labelEn: 'Marriage Block (⚭)',
    example: '⚭ 18.05.1845 in Coesfeld',
    category: 'family',
  },
  {
    token: '{scheidung}',
    labelKey: 'var_scheidung',
    labelDe: 'Scheidung komplett (⚮)',
    labelEn: 'Divorce Block (⚮)',
    example: '⚮ 15.06.1985 in Münster',
    category: 'family',
  },
  {
    token: '{trennung}',
    labelKey: 'var_trennung',
    labelDe: 'Trennung bei nicht-ehelicher Verbindung (getr. …)',
    labelEn: 'Separation notice for unmarried partnership (sep. …)',
    example: 'getr. 1889',
    category: 'family',
  },
  {
    token: '{trennungsdatum}',
    labelKey: 'var_trennungsdatum',
    labelDe: 'Trennungsdatum (bei nicht-ehelicher Verbindung)',
    labelEn: 'Separation Date (for unmarried partnership)',
    example: '1889',
    category: 'family',
  },
  {
    token: '{partner_nichtehelich}',
    labelKey: 'var_partner_nichtehelich',
    labelDe: 'Flag: Nicht-eheliche Verbindung (1 oder leer)',
    labelEn: 'Flag: Unmarried partnership (1 or empty)',
    example: '1',
    category: 'family',
  },
  {
    token: '{verbindung_symbol}',
    labelKey: 'var_verbindung_symbol',
    labelDe: 'Verbindungssymbol (⚭ bei Ehe / ⚯ nicht-ehelich)',
    labelEn: 'Partnership symbol (⚭ married / ⚯ unmarried)',
    example: '⚯',
    category: 'family',
  },
  {
    token: '{kinder_anzahl}',
    labelKey: 'var_kinder_anzahl',
    labelDe: 'Anzahl Kinder',
    labelEn: 'Children Count',
    example: '4',
    category: 'family',
  },
  {
    token: '{eltern_hinweis}',
    labelKey: 'var_eltern_hinweis',
    labelDe: 'Eltern-Hinweis (bei Mehrfachehe / unverheirateten Eltern)',
    labelEn: 'Parent Hint (multi-marriage / unmarried parents)',
    example: 'Sohn von Johann Henrich Froning und Anna Maria Meyer',
    category: 'family',
  },
  {
    token: '{eltern_unverheiratet}',
    labelKey: 'var_eltern_unverheiratet',
    labelDe: 'Flag: Unverheiratete Eltern (1 oder leer)',
    labelEn: 'Flag: Unmarried parents (1 or empty)',
    example: '1',
    category: 'family',
  },
  {
    token: '{eltern_namen}',
    labelKey: 'var_eltern_namen',
    labelDe: 'Namen beider Eltern (Vater und Mutter)',
    labelEn: 'Names of both parents (father and mother)',
    example: 'Johann Henrich Froning und Anna Maria Meyer',
    category: 'family',
  },
  {
    token: '{vater_name}',
    labelKey: 'var_vater_name',
    labelDe: 'Name des Vaters',
    labelEn: 'Father’s Name',
    example: 'Johann Henrich Froning',
    category: 'family',
  },
  {
    token: '{mutter_name}',
    labelKey: 'var_mutter_name',
    labelDe: 'Name der Mutter',
    labelEn: 'Mother’s Name',
    example: 'Anna Maria Meyer',
    category: 'family',
  },
  {
    token: '{beruf}',
    shorthandExample: '{, ?beruf}',
    labelKey: 'var_beruf',
    labelDe: 'Beruf / Stand (Rohwert)',
    labelEn: 'Occupation (Raw)',
    example: 'Ackersmann',
    category: 'extra',
  },
  {
    token: '{religion}',
    shorthandExample: '{ [?religion]}',
    labelKey: 'var_religion',
    labelDe: 'Konfession (Rohwert)',
    labelEn: 'Religion (Raw)',
    example: 'kath.',
    category: 'extra',
  },
  {
    token: '{wohnort}',
    shorthandExample: '{ (wh. ?wohnort)}',
    labelKey: 'var_wohnort',
    labelDe: 'Wohnort (Rohwert)',
    labelEn: 'Residence (Raw)',
    example: 'Münster',
    category: 'extra',
  },
  {
    token: '{notizen}',
    labelKey: 'var_notizen',
    labelDe: 'Notizen / Anmerkungen (Rohwert)',
    labelEn: 'Notes (Raw)',
    example: 'Pächter auf Hof Schulze',
    category: 'extra',
  },
];

export const DEFAULT_STANDARD_STYLE_OPTIONS: LatexStandardStyleOptions = {
  codeStyle: 'brackets',
  nameStyle: 'surname_first',
  showParentHint: true,
  parentHintMode: 'disambiguate',
  showAlternateNames: false,
  explicitNameMode: false,
  useDivorceLeadingSymbol: false,
  showLifeDates: true,
  showBaptism: false,
  showBurial: false,
  showOccupation: true,
  showResidence: true,
  showReligion: true,
  showChildrenCount: false,
  showNotes: true,
  showXref: false,
  showImplex: true,
  showBranchContinuation: true,
  showBranchShortCode: false,
  showSpouseLifeDates: true,
  showSpouseOccupation: true,
  showMarriageDetails: true,
  showDivorceDetails: true,
  showSeparationDetails: true,
  showSpouseCrossRef: true,
};

/**
 * Kompiliert die Feld-Toggles des Standard-Modus deterministisch in die 4 AST-Masken.
 */
export function compileStandardOptionsToMasks(
  opts: LatexStandardStyleOptions,
  showGenerationBadge: boolean
): {
  codeMask: string;
  nameMask: string;
  entryMask: string;
  spouseMask: string;
} {
  let codeMask = '';
  if (opts.codeStyle === 'brackets') {
    codeMask = '{if ordnungs_id}[{ordnungs_id}]{endif}';
  } else if (opts.codeStyle === 'dot') {
    codeMask = '{if ordnungs_id}{ordnungs_id}.{endif}';
  }
  if (opts.showXref) {
    codeMask += '{if xref} \\texttt{\\tiny {xref}}{endif}';
  }
  codeMask = codeMask.trim();

  let nameMask = '{nachname}{, ?vorname}';
  if (opts.showAlternateNames) {
    nameMask = '{name_formatiert}';
  } else if (opts.nameStyle === 'given_first') {
    nameMask = '{vollname}';
  } else if (opts.nameStyle === 'surname_smallcaps') {
    nameMask = '\\textmd{\\textsc{{nachname}}}{, ?vorname}';
  }

  const entryParts: string[] = [];
  if (showGenerationBadge) {
    entryParts.push('{if generation_badge}\\textsf{\\footnotesize {generation_badge}} {endif}');
  }
  if (opts.showBranchShortCode) {
    entryParts.push('{if stamm_kuerzel}\\textsf{\\footnotesize [{stamm_kuerzel}]} {endif}');
  }
  const effectiveParentMode: LatexParentHintMode =
    opts.parentHintMode || (opts.showParentHint ? 'disambiguate' : 'none');
  if (effectiveParentMode !== 'none') {
    if (opts.showLifeDates) {
      entryParts.push('{if eltern_hinweis}({eltern_hinweis}){if lebensdaten}, {endif}{endif}');
    } else {
      entryParts.push('{if eltern_hinweis}({eltern_hinweis}){endif}');
    }
  }
  if (opts.showLifeDates) {
    entryParts.push('{?lebensdaten}');
  }
  if (opts.showBaptism) {
    entryParts.push('{, ?taufe}');
  }
  if (opts.showBurial) {
    entryParts.push('{, ?beerdigung}');
  }
  if (opts.showOccupation) {
    entryParts.push('{, ?beruf}');
  }
  if (opts.showResidence) {
    entryParts.push('{ (wh. ?wohnort)}');
  }
  if (opts.showReligion) {
    entryParts.push('{ [?religion]}');
  }
  if (opts.showChildrenCount) {
    entryParts.push('{if kinder_anzahl > 0} ({kinder_anzahl} Kinder){endif}');
  }
  if (opts.showImplex) {
    entryParts.push('{if implex} \\emph{\\footnotesize{implex}}{endif}');
  }
  if (opts.showBranchContinuation) {
    entryParts.push('{if stamm_verweis}\\newline\\emph{\\footnotesize{stamm_verweis}}{endif}');
  }
  if (opts.showNotes) {
    entryParts.push('{if notizen}\\newline\\footnotesize{Anm.: {notizen}}{endif}');
  }

  const spouseParts: string[] = [
    opts.showAlternateNames ? '{partner_name_formatiert}' : '\\textbf{{partner_name}}',
  ];
  if (opts.showSpouseLifeDates) {
    spouseParts.push('{ ?partner_lebensdaten}');
  }
  if (opts.showSpouseOccupation) {
    spouseParts.push('{, ?partner_beruf}');
  }
  if (opts.useDivorceLeadingSymbol) {
    const sharedSep = opts.showSpouseLifeDates || opts.showSpouseOccupation ? '; ' : ', ';
    if (opts.showMarriageDetails) {
      spouseParts.push(`{${sharedSep}?hochzeit}`);
    }
    if (opts.showDivorceDetails) {
      if (opts.showMarriageDetails) {
        spouseParts.push(`{if scheidung}{if hochzeit}, {else}${sharedSep}{endif}{scheidung}{endif}`);
      } else {
        spouseParts.push(`{${sharedSep}?scheidung}`);
      }
    }
    if (opts.showSeparationDetails) {
      spouseParts.push(`{${sharedSep}?trennung}`);
    }
  } else {
    if (opts.showMarriageDetails) {
      spouseParts.push('{, ?hochzeit}');
    }
    if (opts.showDivorceDetails) {
      spouseParts.push('{, ?scheidung}');
    }
    if (opts.showSeparationDetails) {
      spouseParts.push('{, ?trennung}');
    }
  }
  if (opts.showSpouseCrossRef) {
    spouseParts.push('{ ?partner_verweis}');
  }

  return {
    codeMask,
    nameMask,
    entryMask: entryParts.join(''),
    spouseMask: spouseParts.join(''),
  };
}

function makeBuiltinTemplate(
  base: Omit<
    LatexTemplateConfig,
    'editorMode' | 'codeMask' | 'nameMask' | 'entryMask' | 'spouseMask' | 'branchHeadingStyle' | 'introBreakStyle'
  > & {
    branchHeadingStyle?: BranchHeadingStyle;
    introBreakStyle?: LatexIntroBreakStyle;
    overrides?: Partial<Pick<LatexTemplateConfig, 'codeMask' | 'nameMask' | 'entryMask' | 'spouseMask'>>;
  }
): LatexTemplateConfig {
  const compiled = compileStandardOptionsToMasks(base.standardOptions, base.showGenerationBadge);
  return {
    id: base.id,
    name: base.name,
    description: base.description,
    editorMode: 'standard',
    standardOptions: base.standardOptions,
    codeMask: base.overrides?.codeMask ?? compiled.codeMask,
    nameMask: base.overrides?.nameMask ?? compiled.nameMask,
    entryMask: base.overrides?.entryMask ?? compiled.entryMask,
    spouseMask: base.overrides?.spouseMask ?? compiled.spouseMask,
    entrySpacingEm: base.entrySpacingEm,
    indentStepEm: base.indentStepEm,
    showGenerationBadge: base.showGenerationBadge,
    enableIndexGeneration: base.enableIndexGeneration,
    enableBranchOverviewTable: base.enableBranchOverviewTable,
    branchHeadingStyle: base.branchHeadingStyle || 'name_only',
    introBreakStyle: base.introBreakStyle || 'page_break',
    templateVersion: 2,
  };
}

export const DEFAULT_LATEX_TEMPLATES: LatexTemplateConfig[] = [
  makeBuiltinTemplate({
    id: 'builtin_book_classic',
    name: 'Klassischer Buchdruck (Kompakt)',
    description: 'Sauberes 3-Slot-Satzbild für Familienchroniken mit Register und Stamm-Übersicht.',
    standardOptions: { ...DEFAULT_STANDARD_STYLE_OPTIONS },
    entrySpacingEm: 0.45,
    indentStepEm: 1.15,
    showGenerationBadge: true,
    enableIndexGeneration: true,
    enableBranchOverviewTable: true,
  }),
  makeBuiltinTemplate({
    id: 'builtin_genealogy_book_din',
    name: 'Familienbuch (Alternativnamen & DIN-Register)',
    description: 'Genealogischer Buchsatz mit Kapitälchen, Hof-/Ehenamen, Rufnamen-Kursivierung, Elternhinweisen und DIN-5007-Personenregister.',
    standardOptions: {
      ...DEFAULT_STANDARD_STYLE_OPTIONS,
      nameStyle: 'surname_smallcaps',
      showParentHint: true,
      parentHintMode: 'all',
      showAlternateNames: true,
      explicitNameMode: false,
      useDivorceLeadingSymbol: true,
    },
    entrySpacingEm: 0.45,
    indentStepEm: 1.15,
    showGenerationBadge: true,
    enableIndexGeneration: true,
    enableBranchOverviewTable: true,
  }),
  makeBuiltinTemplate({
    id: 'builtin_chronicle_narrative',
    name: 'Chronik & Familienbuch (Ausführlich)',
    description: 'Vollständige Lebensläufe inkl. Taufe, Beerdigung, Wohnort und abgesetzten Anmerkungen.',
    standardOptions: {
      ...DEFAULT_STANDARD_STYLE_OPTIONS,
      codeStyle: 'dot',
      nameStyle: 'given_first',
      showBaptism: true,
      showBurial: true,
      showChildrenCount: true,
    },
    entrySpacingEm: 0.55,
    indentStepEm: 1.25,
    showGenerationBadge: false,
    enableIndexGeneration: true,
    enableBranchOverviewTable: true,
  }),
  makeBuiltinTemplate({
    id: 'builtin_register_tabular',
    name: 'Register-Stil (Nachname hervorgehoben)',
    description: 'Kapitälchen-Nachnamen und knappe Eckdaten für große Nachkommenverzeichnisse.',
    standardOptions: {
      ...DEFAULT_STANDARD_STYLE_OPTIONS,
      nameStyle: 'surname_smallcaps',
      showResidence: false,
      showReligion: false,
      showNotes: false,
      showSpouseOccupation: false,
      showDivorceDetails: false,
      showSeparationDetails: false,
    },
    entrySpacingEm: 0.35,
    indentStepEm: 1.0,
    showGenerationBadge: false,
    enableIndexGeneration: true,
    enableBranchOverviewTable: true,
  }),
  makeBuiltinTemplate({
    id: 'builtin_research_dossier',
    name: 'Forschungsbericht (Alle Details & GEDCOM-ID)',
    description: 'Enthält GEDCOM-XREF, vollständige Ereignisse, Kinderanzahl, Notizen und Konfession.',
    standardOptions: {
      ...DEFAULT_STANDARD_STYLE_OPTIONS,
      showBaptism: true,
      showBurial: true,
      showChildrenCount: true,
      showXref: true,
    },
    entrySpacingEm: 0.45,
    indentStepEm: 1.1,
    showGenerationBadge: true,
    enableIndexGeneration: true,
    enableBranchOverviewTable: true,
  }),
  makeBuiltinTemplate({
    id: 'builtin_minimal_tree',
    name: 'Minimalistisch (Strukturbaum)',
    description: 'Knappe Namen und Lebensdaten für maximale Übersicht auf wenigen Seiten.',
    standardOptions: {
      ...DEFAULT_STANDARD_STYLE_OPTIONS,
      codeStyle: 'dot',
      nameStyle: 'given_first',
      showParentHint: false,
      parentHintMode: 'none',
      showOccupation: false,
      showResidence: false,
      showReligion: false,
      showNotes: false,
      showImplex: false,
      showSpouseLifeDates: false,
      showSpouseOccupation: false,
      showDivorceDetails: false,
      showSeparationDetails: false,
      showSpouseCrossRef: false,
    },
    entrySpacingEm: 0.25,
    indentStepEm: 0.95,
    showGenerationBadge: false,
    enableIndexGeneration: false,
    enableBranchOverviewTable: false,
  }),
];

export function normalizeLatexTemplateConfig(
  raw: Partial<LatexTemplateConfig> & { id?: string; name?: string }
): LatexTemplateConfig {
  const fallback = DEFAULT_LATEX_TEMPLATES[0];
  const resolvedParentHintMode: LatexParentHintMode =
    raw.standardOptions?.parentHintMode === 'none' ||
    raw.standardOptions?.parentHintMode === 'disambiguate' ||
    raw.standardOptions?.parentHintMode === 'all'
      ? raw.standardOptions.parentHintMode
      : typeof raw.standardOptions?.showParentHint === 'boolean'
        ? raw.standardOptions.showParentHint
          ? 'disambiguate'
          : 'none'
        : DEFAULT_STANDARD_STYLE_OPTIONS.parentHintMode;

  const mergedStandard: LatexStandardStyleOptions = {
    ...DEFAULT_STANDARD_STYLE_OPTIONS,
    ...(raw.standardOptions || {}),
    parentHintMode: resolvedParentHintMode,
    showParentHint: resolvedParentHintMode !== 'none',
    showAlternateNames:
      typeof raw.standardOptions?.showAlternateNames === 'boolean'
        ? raw.standardOptions.showAlternateNames
        : DEFAULT_STANDARD_STYLE_OPTIONS.showAlternateNames,
    explicitNameMode:
      typeof raw.standardOptions?.explicitNameMode === 'boolean'
        ? raw.standardOptions.explicitNameMode
        : DEFAULT_STANDARD_STYLE_OPTIONS.explicitNameMode,
    useDivorceLeadingSymbol:
      typeof raw.standardOptions?.useDivorceLeadingSymbol === 'boolean'
        ? raw.standardOptions.useDivorceLeadingSymbol
        : DEFAULT_STANDARD_STYLE_OPTIONS.useDivorceLeadingSymbol,
    showBranchShortCode:
      typeof raw.standardOptions?.showBranchShortCode === 'boolean'
        ? raw.standardOptions.showBranchShortCode
        : DEFAULT_STANDARD_STYLE_OPTIONS.showBranchShortCode,
    showSeparationDetails:
      typeof raw.standardOptions?.showSeparationDetails === 'boolean'
        ? raw.standardOptions.showSeparationDetails
        : typeof raw.standardOptions?.showDivorceDetails === 'boolean'
          ? raw.standardOptions.showDivorceDetails
          : DEFAULT_STANDARD_STYLE_OPTIONS.showSeparationDetails,
  };

  const hasExplicitEditorMode = raw.editorMode === 'standard' || raw.editorMode === 'expert';
  const hasCustomLegacyMasks =
    !hasExplicitEditorMode &&
    (typeof raw.entryMask === 'string' || typeof raw.codeMask === 'string' || typeof raw.nameMask === 'string');

  const editorMode: LatexEditorMode = hasExplicitEditorMode
    ? raw.editorMode!
    : hasCustomLegacyMasks
      ? 'expert'
      : 'standard';

  const showGenerationBadge =
    typeof raw.showGenerationBadge === 'boolean'
      ? raw.showGenerationBadge
      : fallback.showGenerationBadge;

  const compiledFallback = compileStandardOptionsToMasks(mergedStandard, showGenerationBadge);
  const entryMask = typeof raw.entryMask === 'string' ? raw.entryMask : compiledFallback.entryMask;
  const legacyHadNameInEntry =
    typeof raw.nameMask !== 'string' &&
    (entryMask.includes('{nachname}') || entryMask.includes('{vollname}'));

  const migratedHeadingStyle: BranchHeadingStyle =
    typeof raw.templateVersion === 'number' &&
    raw.templateVersion >= 2 &&
    (raw.branchHeadingStyle === 'name_only' || raw.branchHeadingStyle === 'name_with_progenitor')
      ? raw.branchHeadingStyle
      : 'name_only';

  return {
    id: raw.id || `tpl_${Date.now()}`,
    name: raw.name || fallback.name,
    description: raw.description,
    editorMode,
    standardOptions: mergedStandard,
    codeMask:
      typeof raw.codeMask === 'string'
        ? raw.codeMask
        : legacyHadNameInEntry
          ? '{if ordnungs_id}[{ordnungs_id}]{endif}'
          : compiledFallback.codeMask,
    nameMask:
      typeof raw.nameMask === 'string'
        ? raw.nameMask
        : legacyHadNameInEntry
          ? ''
          : compiledFallback.nameMask,
    entryMask,
    spouseMask: typeof raw.spouseMask === 'string' ? raw.spouseMask : compiledFallback.spouseMask,
    entrySpacingEm:
      typeof raw.entrySpacingEm === 'number' ? raw.entrySpacingEm : fallback.entrySpacingEm,
    indentStepEm: typeof raw.indentStepEm === 'number' ? raw.indentStepEm : fallback.indentStepEm,
    showGenerationBadge,
    enableIndexGeneration:
      typeof raw.enableIndexGeneration === 'boolean'
        ? raw.enableIndexGeneration
        : fallback.enableIndexGeneration,
    enableBranchOverviewTable:
      typeof raw.enableBranchOverviewTable === 'boolean'
        ? raw.enableBranchOverviewTable
        : fallback.enableBranchOverviewTable,
    branchHeadingStyle: migratedHeadingStyle,
    introBreakStyle:
      raw.introBreakStyle === 'flow' || raw.introBreakStyle === 'page_break'
        ? raw.introBreakStyle
        : 'page_break',
    templateVersion: 2,
  };
}

export function compareHenryCodes(a: string, b: string): number {
  if (a === b) return 0;
  if (!a) return -1;
  if (!b) return 1;

  if (a.includes('.') || b.includes('.')) {
    const segsA = a.split('.');
    const segsB = b.split('.');
    const len = Math.max(segsA.length, segsB.length);
    for (let i = 0; i < len; i++) {
      if (i >= segsA.length) return -1;
      if (i >= segsB.length) return 1;
      const numA = parseInt(segsA[i], 10);
      const numB = parseInt(segsB[i], 10);
      if (!Number.isNaN(numA) && !Number.isNaN(numB)) {
        if (numA !== numB) return numA - numB;
      } else {
        const cmp = segsA[i].localeCompare(segsB[i]);
        if (cmp !== 0) return cmp;
      }
    }
    return 0;
  }

  const parseTokens = (s: string): number[] => {
    const tokens: number[] = [];
    let i = 0;
    while (i < s.length) {
      const ch = s[i];
      if (ch >= '1' && ch <= '9') {
        tokens.push(parseInt(ch, 10));
        i++;
      } else if (ch >= 'A' && ch <= 'Z' && ch !== 'X') {
        tokens.push(ch.charCodeAt(0) - 'A'.charCodeAt(0) + 10);
        i++;
      } else if (ch === 'X') {
        i++;
        let numStr = '';
        while (i < s.length && s[i] >= '0' && s[i] <= '9') {
          numStr += s[i];
          i++;
        }
        tokens.push(numStr ? parseInt(numStr, 10) : 100);
      } else {
        tokens.push(ch.charCodeAt(0));
        i++;
      }
    }
    return tokens;
  };

  const tokA = parseTokens(a);
  const tokB = parseTokens(b);
  const minLen = Math.min(tokA.length, tokB.length);
  for (let i = 0; i < minLen; i++) {
    if (tokA[i] !== tokB[i]) return tokA[i] - tokB[i];
  }
  return tokA.length - tokB.length;
}

export function sanitizeLatexFileSlug(raw: string): string {
  return (
    (raw || 'Stamm')
      .replace(/ä/g, 'ae')
      .replace(/ö/g, 'oe')
      .replace(/ü/g, 'ue')
      .replace(/Ä/g, 'Ae')
      .replace(/Ö/g, 'Oe')
      .replace(/Ü/g, 'Ue')
      .replace(/ß/g, 'ss')
      .replace(/[^a-zA-Z0-9_-]/g, '_')
      .replace(/_+/g, '_')
      .replace(/^_|_$/g, '') || 'Stamm'
  );
}

export function sanitizeLatexLabel(raw: string): string {
  return (
    (raw || 'node')
      .replace(/[^a-zA-Z0-9_-]/g, '_')
      .replace(/_+/g, '_')
      .replace(/^_|_$/g, '') || 'node'
  );
}

function toRoman(num: number): string {
  if (num <= 0) return '';
  const map: Array<[number, string]> = [
    [100, 'C'],
    [90, 'XC'],
    [50, 'L'],
    [40, 'XL'],
    [10, 'X'],
    [9, 'IX'],
    [5, 'V'],
    [4, 'IV'],
    [1, 'I'],
  ];
  let rem = num;
  let out = '';
  for (const [val, sym] of map) {
    while (rem >= val) {
      out += sym;
      rem -= val;
    }
  }
  return out;
}

function extractYear(dateStr?: string | null): string {
  if (!dateStr) return '';
  const m = /\b(\d{4})\b/.exec(dateStr);
  return m ? m[1] : '';
}

function readGedcomTagValue(
  person: ExportPersonInput | Person | undefined,
  tag: string
): { date: string; place: string; text: string } {
  if (!person?.gedcom_extra) return { date: '', place: '', text: '' };
  const entry = person.gedcom_extra[tag];
  if (!entry) return { date: '', place: '', text: '' };
  if (typeof entry === 'string') return { date: '', place: '', text: entry.trim() };
  if (typeof entry === 'object' && entry !== null) {
    const obj = entry as Record<string, unknown>;
    return {
      date: typeof obj.DATE === 'string' ? obj.DATE.trim() : '',
      place: typeof obj.PLAC === 'string' ? obj.PLAC.trim() : '',
      text:
        typeof obj._val === 'string'
          ? obj._val.trim()
          : typeof obj.value === 'string'
            ? obj.value.trim()
            : '',
    };
  }
  return { date: '', place: '', text: '' };
}

function readPersonNotes(person: ExportPersonInput | Person | undefined): string {
  if (!person?.gedcom_extra) return '';
  const note = person.gedcom_extra.NOTE;
  if (typeof note === 'string') return note.trim();
  if (Array.isArray(note)) {
    return note
      .map(n => (typeof n === 'string' ? n.trim() : typeof n?._val === 'string' ? n._val.trim() : ''))
      .filter(Boolean)
      .join(' ');
  }
  if (typeof note === 'object' && note !== null) {
    const val = (note as Record<string, unknown>)._val || (note as Record<string, unknown>).value;
    return typeof val === 'string' ? val.trim() : '';
  }
  return '';
}

function getInWord(locale: SupportedLocale): string {
  if (locale === 'fr') return 'à';
  if (locale === 'pt') return 'em';
  return 'in';
}

function fmtExportDate(
  raw: string | null | undefined,
  locale: SupportedLocale,
  dateFormat?: DateFormatOption
): string {
  const trimmed = (raw || '').trim();
  if (!trimmed) return '';
  return formatDisplayDate(trimmed, dateFormat, locale);
}

function formatLifeDatesText(
  birthDate?: string | null,
  birthPlace?: string | null,
  deathDate?: string | null,
  deathPlace?: string | null,
  locale: SupportedLocale = 'de',
  dateFormat?: DateFormatOption
): string {
  const inWord = getInWord(locale);
  const fmtBirth = fmtExportDate(birthDate, locale, dateFormat);
  const fmtDeath = fmtExportDate(deathDate, locale, dateFormat);
  const parts: string[] = [];
  if (fmtBirth || birthPlace) {
    let b = '*';
    if (fmtBirth) b += ` ${fmtBirth}`;
    if (birthPlace) b += ` ${inWord} ${birthPlace}`;
    parts.push(b);
  }
  if (fmtDeath || deathPlace) {
    let d = '†';
    if (fmtDeath) d += ` ${fmtDeath}`;
    if (deathPlace) d += ` ${inWord} ${deathPlace}`;
    parts.push(d);
  }
  return parts.join(', ');
}

function toDomainPersons(persons: ExportPersonInput[]): Person[] {
  const childrenByParent = new Map<string, string[]>();
  for (const p of persons) {
    for (const pid of p.parent_ids || []) {
      const arr = childrenByParent.get(pid) || [];
      if (!arr.includes(p.id)) arr.push(p.id);
      childrenByParent.set(pid, arr);
    }
  }
  return persons.map(p => ({
    id: p.id,
    given_name: p.given_name,
    surname: p.surname,
    sex: p.sex,
    birth_date: p.birth_date,
    birth_place: p.birth_place,
    death_date: p.death_date,
    death_place: p.death_place,
    gedcom_extra: p.gedcom_extra || {},
    spouses: p.spouses || [],
    parent_ids: p.parent_ids || [],
    alt_names: p.alt_names || [],
    children_ids: (p as unknown as Person).children_ids || childrenByParent.get(p.id) || [],
    proband_data: (p as unknown as Person).proband_data || {},
  }));
}

function createSyntheticDoc(rootPersonId: string, lineagePolicy: LineagePolicy): DesignDocumentModel {
  const now = new Date().toISOString();
  return {
    id: `latex_synth_${rootPersonId}`,
    name: 'LaTeX Export',
    rootPersonId,
    documentKind: 'master',
    growthDirection: 'top_down',
    lineagePolicy,
    routingStyle: 'orthogonal_bus',
    enableLineBridges: true,
    cardDensityProfile: 'standard',
    cardConfig: {} as DesignDocumentModel['cardConfig'],
    bgAssetId: null,
    bgConfig: {} as DesignDocumentModel['bgConfig'],
    placementSettings: createDefaultPlacementSettings(),
    knownPersonIds: [],
    targetZones: [],
    createdAt: now,
    updatedAt: now,
    personRules: {},
    groupRules: {},
    subtreeMounts: {},
    edgeWaypoints: {},
  };
}

function adjustStartCode(code: string | null | undefined, startCode: string | null | undefined): string {
  const safeCode = typeof code === 'string' ? code : String(code ?? '');
  const trimmed = (typeof startCode === 'string' ? startCode : String(startCode ?? '1')).trim();
  if (!trimmed || trimmed === '1') return safeCode;
  if (safeCode.startsWith('1')) {
    return trimmed + safeCode.slice(1);
  }
  return safeCode;
}

/**
 * Löst den Intro-Pfad nach folgendem Muster auf:
 *   - Primär (wenn Stammname gesetzt): `texte/intros/intro_<stamm-name>.tex`
 *   - Fallback (ohne Stammname): `texte/intros/intro_<henry_code>_<name>.tex`
 * Suchpriorität für bestehende Dateien:
 *   1. Exakter Pfad-Treffer unter `primaryRel`
 *   2. Stabiler `% lg-anchor: <person_id>`-Header-Treffer (auch nach Stamm-Umbenennung!)
 *   3. Fallback-Pfad (`intro_<henry_code>_<name>.tex`) oder Legacy-Muster (`intro_<safePersonId>_*.tex`)
 */
export function resolveIntroPathForPerson(
  personId: string,
  henryCode: string,
  progenitorFullName: string,
  customBranchName = '',
  existingIntroFiles: string[] = [],
  usedIntroPaths?: Set<string>,
  existingIntroAnchors: LatexIntroAnchorInfo[] = []
): { relPath: string; exists: boolean; safePersonId: string } {
  const safePersonId = sanitizeLatexLabel(personId);
  const safeCode = sanitizeLatexLabel(henryCode || '1');
  const trimmedCustom = (customBranchName || '').trim();
  const cleanProgenitor = (progenitorFullName || '').trim() || 'Stammahn';

  const fallbackRel = `texte/intros/intro_${safeCode}_${sanitizeLatexFileSlug(cleanProgenitor)}.tex`;
  const primaryRel = trimmedCustom
    ? `texte/intros/intro_${sanitizeLatexFileSlug(trimmedCustom)}.tex`
    : fallbackRel;

  const pickUnique = (candidateRel: string): string => {
    if (!usedIntroPaths || !usedIntroPaths.has(candidateRel)) {
      usedIntroPaths?.add(candidateRel);
      return candidateRel;
    }
    const disambiguated = candidateRel.replace(/\.tex$/, `_${safeCode}.tex`);
    if (!usedIntroPaths.has(disambiguated)) {
      usedIntroPaths.add(disambiguated);
      return disambiguated;
    }
    const fallbackUnique = `texte/intros/intro_${safeCode}_${safePersonId}.tex`;
    usedIntroPaths.add(fallbackUnique);
    return fallbackUnique;
  };

  if (existingIntroFiles.includes(primaryRel) && !usedIntroPaths?.has(primaryRel)) {
    usedIntroPaths?.add(primaryRel);
    return { relPath: primaryRel, exists: true, safePersonId };
  }

  // Priorität 2: Stabiler Anchor-Header (% lg-anchor: <person_id>) — überlebt Umbenennungen des Stamms
  const anchorMatch = existingIntroAnchors.find(a => {
    const anchorId = (a.anchor_person_id || '').trim();
    if (!anchorId || usedIntroPaths?.has(a.rel_path)) return false;
    if (existingIntroFiles.length > 0 && !existingIntroFiles.includes(a.rel_path)) return false;
    return (
      anchorId === personId ||
      anchorId === safePersonId ||
      sanitizeLatexLabel(anchorId) === safePersonId
    );
  });
  if (anchorMatch) {
    usedIntroPaths?.add(anchorMatch.rel_path);
    return { relPath: anchorMatch.rel_path, exists: true, safePersonId };
  }

  // Priorität 3: Ältere Datei unter Fallback- oder Legacy-ID-Muster
  if (trimmedCustom && existingIntroFiles.includes(fallbackRel) && !usedIntroPaths?.has(fallbackRel)) {
    usedIntroPaths?.add(fallbackRel);
    return { relPath: fallbackRel, exists: true, safePersonId };
  }
  const legacyPrefix = `texte/intros/intro_${safePersonId}_`;
  const legacyMatched = existingIntroFiles.find(
    f => f.startsWith(legacyPrefix) && f.endsWith('.tex') && !usedIntroPaths?.has(f)
  );
  if (legacyMatched) {
    usedIntroPaths?.add(legacyMatched);
    return { relPath: legacyMatched, exists: true, safePersonId };
  }

  const resolvedRel = pickUnique(primaryRel);
  return {
    relPath: resolvedRel,
    exists: existingIntroFiles.includes(resolvedRel),
    safePersonId,
  };
}

interface ResolvedExportNode {
  person: Person;
  henryCode: string;
  kekuleCode: string;
  orderCode: string;
  zweigCode: string;
  generation: number;
  parentId: string | null;
  childrenIds: string[];
  labelKey: string;
  implexNoticeLatex: string;
  implexNoticeHtml: string;
  roleLabel?: string;
}

function buildDescendantTree(
  domainPersons: Person[],
  options: LatexExportOptions
): {
  nodesById: Map<string, ResolvedExportNode>;
  orderedRootId: string;
} {
  const personMap = new Map(domainPersons.map(p => [p.id, p]));
  const nodesById = new Map<string, ResolvedExportNode>();
  const doc = createSyntheticDoc(options.rootPersonId, options.lineagePolicy);
  const resolved: ResolvedLineageResult = resolveGenealogyTree(
    doc,
    domainPersons,
    options.locale,
    options.rootPersonId,
    doc
  );

  const rootId = resolved.rootPersonId;
  const pendingImplexById = new Map<
    string,
    { partnerId: string; partnerName: string; partnerCode: string }
  >();
  const visitedInTree = new Set<string>();

  const visit = (personId: string, parentId: string | null, zweigPath: string) => {
    if (visitedInTree.has(personId)) return;
    const meta = resolved.resolvedMeta.get(personId);
    const person = personMap.get(personId);
    if (!meta || !person) return;
    if (meta.generation > options.maxGenerations) return;
    visitedInTree.add(personId);

    const realHenry = adjustStartCode(meta.henryCode, options.startCode);
    const labelKey = `pers:${sanitizeLatexLabel(realHenry || personId)}`;

    const implexBadges = meta.implexBadges || [];
    const activeImplex = implexBadges.find(b => !b.isBranchAttachedHere);
    if (activeImplex) {
      pendingImplexById.set(personId, {
        partnerId: activeImplex.partnerId,
        partnerName: activeImplex.partnerName,
        partnerCode: activeImplex.partnerCode,
      });
    }

    const validChildren = meta.childrenIds.filter(cid => {
      const cm = resolved.resolvedMeta.get(cid);
      return cm && cm.generation <= options.maxGenerations;
    });

    nodesById.set(personId, {
      person,
      henryCode: realHenry,
      kekuleCode: '',
      orderCode: realHenry,
      zweigCode: zweigPath,
      generation: meta.generation,
      parentId,
      childrenIds: validChildren,
      labelKey,
      implexNoticeLatex: '',
      implexNoticeHtml: '',
    });

    validChildren.forEach((cid, idx) => {
      visit(cid, personId, `${zweigPath}.${idx + 1}`);
    });
  };

  visit(rootId, null, '1');

  for (const [pid, imp] of pendingImplexById.entries()) {
    const node = nodesById.get(pid);
    if (!node) continue;
    const targetNode = nodesById.get(imp.partnerId);
    const displayCode = targetNode?.henryCode || adjustStartCode(imp.partnerCode, options.startCode);
    const targetLabel =
      targetNode?.labelKey || `pers:${sanitizeLatexLabel(displayCode || imp.partnerId)}`;

    node.implexNoticeLatex = `[Implex: Weiterführung unter [${escapeLatexText(displayCode)}] ${escapeLatexText(imp.partnerName)}, S.~\\pageref{${targetLabel}}]`;
    node.implexNoticeHtml = `[Implex: → [${escapeHtmlText(displayCode)}] ${escapeHtmlText(imp.partnerName)}]`;
  }

  return { nodesById, orderedRootId: rootId };
}

function getParentRefs(person: Person | undefined, personMap: Map<string, Person>): {
  father?: Person;
  mother?: Person;
} {
  if (!person) return {};
  const parents = (person.parent_ids || [])
    .map(id => personMap.get(id))
    .filter((p): p is Person => Boolean(p));
  const father =
    parents.find(x => x.sex === 'M') || (person.father_id ? personMap.get(person.father_id) : undefined);
  const mother =
    parents.find(x => x.sex === 'F') || (person.mother_id ? personMap.get(person.mother_id) : undefined);
  return { father, mother };
}

function buildAncestorsNodes(
  rootPerson: Person,
  personMap: Map<string, Person>,
  locale: SupportedLocale,
  maxAncestorGenerations = 6
): ResolvedExportNode[] {
  const results: ResolvedExportNode[] = [];
  const { father: rootFather, mother: rootMother } = getParentRefs(rootPerson, personMap);
  if (!rootFather && !rootMother) return results;

  const queue: Array<{ personId: string; kekule: number; gen: number; role: string }> = [];
  if (rootFather) {
    queue.push({
      personId: rootFather.id,
      kekule: 2,
      gen: 1,
      role: locale === 'en' ? 'Father' : locale === 'fr' ? 'Père' : locale === 'pt' ? 'Pai' : 'Vater',
    });
  }
  if (rootMother) {
    queue.push({
      personId: rootMother.id,
      kekule: 3,
      gen: 1,
      role: locale === 'en' ? 'Mother' : locale === 'fr' ? 'Mère' : locale === 'pt' ? 'Mãe' : 'Mutter',
    });
  }

  const firstSeen = new Map<string, { kekule: string; labelKey: string }>();

  while (queue.length > 0) {
    const cur = queue.shift()!;
    if (cur.gen > maxAncestorGenerations) continue;
    const p = personMap.get(cur.personId);
    if (!p) continue;

    const kekStr = String(cur.kekule);
    const labelKey = `pers:anc_k${kekStr}_${sanitizeLatexLabel(p.id)}`;
    const prev = firstSeen.get(p.id);
    if (!prev) {
      firstSeen.set(p.id, { kekule: kekStr, labelKey });
    }

    results.push({
      person: p,
      henryCode: '',
      kekuleCode: kekStr,
      orderCode: kekStr,
      zweigCode: kekStr,
      generation: cur.gen,
      parentId: null,
      childrenIds: [],
      labelKey,
      implexNoticeLatex: prev
        ? `[Implex: bereits unter Kekulé ${escapeLatexText(prev.kekule)}, S.~\\pageref{${prev.labelKey}}]`
        : '',
      implexNoticeHtml: prev ? `[Implex: → Kekulé ${escapeHtmlText(prev.kekule)}]` : '',
      roleLabel: cur.role,
    });

    if (!prev && cur.gen < maxAncestorGenerations) {
      const { father, mother } = getParentRefs(p, personMap);
      if (father) {
        queue.push({
          personId: father.id,
          kekule: cur.kekule * 2,
          gen: cur.gen + 1,
          role:
            locale === 'en' ? 'Father' : locale === 'fr' ? 'Père' : locale === 'pt' ? 'Pai' : 'Vater',
        });
      }
      if (mother) {
        queue.push({
          personId: mother.id,
          kekule: cur.kekule * 2 + 1,
          gen: cur.gen + 1,
          role:
            locale === 'en' ? 'Mother' : locale === 'fr' ? 'Mère' : locale === 'pt' ? 'Mãe' : 'Mutter',
        });
      }
    }
  }

  results.sort((a, b) => Number(a.kekuleCode) - Number(b.kekuleCode));
  return results;
}

function resolveInheritedBranchMeta(
  node: ResolvedExportNode,
  nodesById: Map<string, ResolvedExportNode>,
  options: LatexExportOptions
): { branchShortCode: string; branchName: string } {
  if (!nodesById.has(node.person.id)) {
    return { branchShortCode: '', branchName: '' };
  }
  const definedBranchByAnchor = new Map<string, LineageBranch>();
  for (const br of options.definedBranches || []) {
    if (!br.root_person_id || br.root_person_id === options.rootPersonId) {
      definedBranchByAnchor.set(br.anchor_person_id, br);
    }
  }
  const rootMetaByPersonId = new Map<string, LatexRootAncestorInput>();
  for (const r of options.rootAncestors || []) {
    rootMetaByPersonId.set(r.person_id, r);
  }

  let cursor: string | null = node.person.id;
  const seen = new Set<string>();
  while (cursor && !seen.has(cursor)) {
    seen.add(cursor);
    const branch = definedBranchByAnchor.get(cursor);
    if (branch) {
      return {
        branchShortCode: (branch.short_code || '').trim(),
        branchName: (branch.name || '').trim(),
      };
    }
    const rootMeta = rootMetaByPersonId.get(cursor);
    if (rootMeta) {
      return {
        branchShortCode: (rootMeta.short_code || '').trim(),
        branchName: (rootMeta.name || '').trim(),
      };
    }
    cursor = nodesById.get(cursor)?.parentId || null;
  }
  return { branchShortCode: '', branchName: '' };
}

function buildPersonEvalContext(
  node: ResolvedExportNode,
  nodesById: Map<string, ResolvedExportNode>,
  options: LatexExportOptions,
  branchContinuationTarget: DetectedBranchInfo | undefined,
  spouseMaskAst: AstNode[],
  allPersonMap: Map<string, Person>,
  emitIndex: boolean
): {
  rawVars: Record<string, string>;
  latexVars: Record<string, string>;
  previewVars: Record<string, string>;
  renderedSpousesLatex: string[];
  renderedSpousesHtml: string[];
  renderedSpousesUnmarried: boolean[];
  renderedSpousesDivorced: boolean[];
  indexCommandsLatex: string;
} {
  const p = node.person;
  const stdOpts = options.template.standardOptions || DEFAULT_STANDARD_STYLE_OPTIONS;
  const mainNameFmt = formatMainPersonName(p, {
    nameStyle: stdOpts.nameStyle,
    showAlternateNames: Boolean(stdOpts.showAlternateNames),
    locale: options.locale,
  });
  const surname = mainNameFmt.normalized.birthSurname || '';
  const givenName = mainNameFmt.normalized.birthGiven || '';
  const fullName = [givenName, mainNameFmt.normalized.surnamePrefix, surname].filter(Boolean).join(' ') || '?';
  const inWord = getInWord(options.locale);

  const birthDateRaw = (p.birth_date || '').trim();
  const birthPlace = (p.birth_place || '').trim();
  const deathDateRaw = (p.death_date || '').trim();
  const deathPlace = (p.death_place || '').trim();
  const birthYear = extractYear(birthDateRaw);
  const deathYear = extractYear(deathDateRaw);
  const birthDate = fmtExportDate(birthDateRaw, options.locale, options.dateFormat);
  const deathDate = fmtExportDate(deathDateRaw, options.locale, options.dateFormat);
  const lifeDates = formatLifeDatesText(
    birthDateRaw,
    birthPlace,
    deathDateRaw,
    deathPlace,
    options.locale,
    options.dateFormat
  );

  const bap = readGedcomTagValue(p, 'BAPM');
  const chr = readGedcomTagValue(p, 'CHR');
  const bapDate = fmtExportDate(bap.date || chr.date, options.locale, options.dateFormat);
  const bapPlace = bap.place || chr.place;
  const baptismBlock =
    bapDate || bapPlace
      ? `~ ${[bapDate, bapPlace ? `${inWord} ${bapPlace}` : ''].filter(Boolean).join(' ')}`
      : '';

  const bur = readGedcomTagValue(p, 'BURI');
  const burDate = fmtExportDate(bur.date, options.locale, options.dateFormat);
  const burialBlock =
    burDate || bur.place
      ? `▭ ${[burDate, bur.place ? `${inWord} ${bur.place}` : ''].filter(Boolean).join(' ')}`
      : '';

  const occu = readPersonOccupation(p);
  const reli = readGedcomTagValue(p, 'RELI').text;
  const resi = readGedcomTagValue(p, 'RESI');
  const residence = [resi.place, resi.text].filter(Boolean).join(', ');
  const notes = readPersonNotes(p);

  const genLabel = `Gen. ${node.generation}`;
  const genRoman = toRoman(node.generation);
  const genBadge = options.template.showGenerationBadge ? `[${genLabel}]` : '';
  const sonDaughter =
    p.sex === 'M'
      ? options.locale === 'en'
        ? 'Son'
        : options.locale === 'fr'
          ? 'Fils'
          : options.locale === 'pt'
            ? 'Filho'
            : 'Sohn'
      : p.sex === 'F'
        ? options.locale === 'en'
          ? 'Daughter'
          : options.locale === 'fr'
            ? 'Fille'
            : options.locale === 'pt'
              ? 'Filha'
              : 'Tochter'
        : '';

  let stammVerweisLatex = '';
  let stammVerweisHtml = '';
  if (branchContinuationTarget) {
    const secRef = `stamm:${branchContinuationTarget.safeFileCode}`;
    const headingStyle = options.template.branchHeadingStyle || 'name_only';
    const branchRefText = formatBranchRefLabel(
      branchContinuationTarget.code,
      branchContinuationTarget.customName,
      options.locale,
      headingStyle
    );
    const labelText =
      options.locale === 'en'
        ? `Branch continues in section “${escapeLatexText(branchRefText)}”, p.~\\pageref{${secRef}}`
        : options.locale === 'fr'
          ? `Lignée poursuivie dans la section «~${escapeLatexText(branchRefText)}~», p.~\\pageref{${secRef}}`
          : options.locale === 'pt'
            ? `Ramo continua na seção “${escapeLatexText(branchRefText)}”, p.~\\pageref{${secRef}}`
            : `Stamm wird fortgeführt in Abschnitt „${escapeLatexText(branchRefText)}“, S.~\\pageref{${secRef}}`;
    stammVerweisLatex = `\\textrightarrow~${labelText}`;
    stammVerweisHtml = `<span class="preview-branch-link" data-target-branch="${escapeHtmlText(branchContinuationTarget.fileName)}">→ ${escapeHtmlText(branchRefText)} (${escapeHtmlText(branchContinuationTarget.fileName)})</span>`;
  }

  const renderedSpousesLatex: string[] = [];
  const renderedSpousesHtml: string[] = [];
  const renderedSpousesUnmarried: boolean[] = [];
  const renderedSpousesDivorced: boolean[] = [];
  const spouseIndexPlaces = new Set<string>();
  const spouseIndexPersons: Person[] = [];

  const sepAbbr =
    options.locale === 'en'
      ? 'sep.'
      : options.locale === 'fr'
        ? 'sép.'
        : options.locale === 'pt'
          ? 'sep.'
          : 'getr.';

  const useDivorceLeadingSym = Boolean(stdOpts.useDivorceLeadingSymbol);

  const resolveSpouseEventFields = (sp: Person['spouses'][number]) => {
    const isUnmarried = Boolean(sp.is_unmarried);
    const isDivorced = !isUnmarried && Boolean(sp.is_divorced || (sp.divorce_date || '').trim());
    const mDate = isUnmarried ? '' : fmtExportDate(sp.date, options.locale, options.dateFormat);
    const mPlace = isUnmarried ? '' : (sp.place || '').trim();
    const hochzeit = isUnmarried
      ? ''
      : mDate || mPlace
        ? `⚭ ${[mDate, mPlace ? `${inWord} ${mPlace}` : ''].filter(Boolean).join(' ')}`
        : '';
    const dDate = isUnmarried ? '' : fmtExportDate(sp.divorce_date, options.locale, options.dateFormat);
    const scheidung = !isUnmarried
      ? dDate
        ? `⚮ ${dDate}`
        : sp.is_divorced && !useDivorceLeadingSym
          ? '⚮'
          : ''
      : '';
    const sDate = isUnmarried ? fmtExportDate(sp.separation_date, options.locale, options.dateFormat) : '';
    const trennung = isUnmarried
      ? sDate
        ? `${sepAbbr} ${sDate}`
        : sp.is_separated
          ? sepAbbr
          : ''
      : '';
    const verbindungSymbol = isUnmarried
      ? '⚯'
      : useDivorceLeadingSym && isDivorced
        ? '⚮'
        : '⚭';
    return {
      isUnmarried,
      isDivorced,
      mDate,
      mPlace,
      hochzeit,
      dDate,
      scheidung,
      sDate,
      trennung,
      partnerNichtehelich: isUnmarried ? '1' : '',
      verbindungSymbol,
    };
  };

  const spouses = p.spouses || [];
  spouses.forEach((sp, idx) => {
    const spPerson = allPersonMap.get(sp.id);
    const spNameFmt = formatSpousePartnerName(spPerson, p, sp, allPersonMap, {
      nameStyle: stdOpts.nameStyle,
      showAlternateNames: Boolean(stdOpts.showAlternateNames),
      explicitNameMode: Boolean(stdOpts.explicitNameMode),
      locale: options.locale,
    });
    const spSurname = spNameFmt.normalized?.birthSurname || '';
    const spGiven = spNameFmt.normalized?.birthGiven || '';
    const spName =
      [spGiven, spNameFmt.normalized?.surnamePrefix, spSurname].filter(Boolean).join(' ') || '?';
    const spLife = formatLifeDatesText(
      spPerson?.birth_date,
      spPerson?.birth_place,
      spPerson?.death_date,
      spPerson?.death_place,
      options.locale,
      options.dateFormat
    );
    const spOccu = spPerson ? readPersonOccupation(spPerson) : '';
    const spEvents = resolveSpouseEventFields(sp);

    if (spPerson) spouseIndexPersons.push(spPerson);
    if (spEvents.mPlace) spouseIndexPlaces.add(spEvents.mPlace);
    if (spPerson?.birth_place) spouseIndexPlaces.add(spPerson.birth_place);
    if (spPerson?.death_place) spouseIndexPlaces.add(spPerson.death_place);

    const spInTree = nodesById.get(sp.id);
    let partnerVerweisLatex = '';
    let partnerVerweisHtml = '';
    if (spInTree && spInTree.henryCode) {
      partnerVerweisLatex = `[\\textrightarrow\\ [${escapeLatexText(spInTree.henryCode)}], S.~\\pageref{${spInTree.labelKey}}]`;
      partnerVerweisHtml = `[→ ${escapeHtmlText(spInTree.henryCode)}]`;
    }

    const spRaw: Record<string, string> = {
      ehe_nummer: spouses.length > 1 ? `${idx + 1}.` : '',
      partner_name: spName,
      partner_name_formatiert: spNameFmt.full.plain,
      partner_namenszusatz: spNameFmt.altNote.plain,
      partner_vorname: spGiven,
      partner_nachname: spSurname,
      partner_lebensdaten: spLife,
      partner_geburtsdatum: fmtExportDate(spPerson?.birth_date, options.locale, options.dateFormat),
      partner_geburtsort: spPerson?.birth_place || '',
      partner_sterbedatum: fmtExportDate(spPerson?.death_date, options.locale, options.dateFormat),
      partner_sterbeort: spPerson?.death_place || '',
      partner_beruf: spOccu,
      hochzeit: spEvents.hochzeit,
      hochzeitsdatum: spEvents.mDate,
      hochzeitsort: spEvents.mPlace,
      scheidung: spEvents.scheidung,
      scheidungsdatum: spEvents.dDate,
      scheidungsort: '',
      trennung: spEvents.trennung,
      trennungsdatum: spEvents.sDate,
      partner_nichtehelich: spEvents.partnerNichtehelich,
      verbindung_symbol: spEvents.verbindungSymbol,
      partner_verweis: partnerVerweisLatex ? '1' : '',
    };
    const spLatex: Record<string, string> = {};
    const spHtml: Record<string, string> = {};
    for (const [k, v] of Object.entries(spRaw)) {
      spLatex[k] = escapeLatexText(v);
      spHtml[k] = escapeHtmlText(v);
    }
    spLatex.partner_name_formatiert = spNameFmt.full.latex;
    spHtml.partner_name_formatiert = spNameFmt.full.html;
    spLatex.partner_namenszusatz = spNameFmt.altNote.latex;
    spHtml.partner_namenszusatz = spNameFmt.altNote.html;
    spLatex.partner_verweis = partnerVerweisLatex;
    spHtml.partner_verweis = partnerVerweisHtml;

    const evalSp = evaluateMaskAst(spouseMaskAst, {
      rawVars: spRaw,
      latexVars: spLatex,
      previewVars: spHtml,
    });
    const cleaned = cleanupRenderedMaskOutput(evalSp.latex, evalSp.html);
    if (cleaned.latex) {
      renderedSpousesLatex.push(cleaned.latex);
      renderedSpousesHtml.push(cleaned.html);
      renderedSpousesUnmarried.push(spEvents.isUnmarried);
      renderedSpousesDivorced.push(spEvents.isDivorced);
    }
  });

  // Eltern-Hinweis (Kontext C: immer Geburtsnamen, keine Ehenamen, keine Index-Tags)
  const { father: parentFather, mother: parentMother } = getParentRefs(p, allPersonMap);
  const formatParentFullName = (personObj: Person | undefined): string =>
    personObj ? formatParentNameForHint(personObj) : '';

  const fatherName = formatParentFullName(parentFather);
  const motherName = formatParentFullName(parentMother);

  const parentPersons: Person[] = [];
  const seenParentIds = new Set<string>();
  const addParentCandidate = (cand?: Person) => {
    if (cand && !seenParentIds.has(cand.id)) {
      seenParentIds.add(cand.id);
      parentPersons.push(cand);
    }
  };
  for (const pid of p.parent_ids || []) {
    addParentCandidate(allPersonMap.get(pid));
  }
  addParentCandidate(parentFather);
  addParentCandidate(parentMother);

  const andWord =
    options.locale === 'en'
      ? ' and '
      : options.locale === 'fr'
        ? ' et '
        : options.locale === 'pt'
          ? ' e '
          : ' und ';

  let orderedParentNames: string[] = [];
  if (parentFather && parentMother) {
    orderedParentNames = [fatherName, motherName].filter(Boolean);
  } else if (parentPersons.length > 0) {
    const sortedParents = [...parentPersons].sort((a, b) => {
      if (node.parentId && a.id === node.parentId) return -1;
      if (node.parentId && b.id === node.parentId) return 1;
      return 0;
    });
    orderedParentNames = sortedParents.map(formatParentFullName).filter(Boolean);
  }
  const elternNamen = orderedParentNames.join(andWord);

  let isMultiMarriage = false;
  let isUnmarriedParents = false;
  let parentHint = '';

  const effectiveParentHintMode: LatexParentHintMode =
    stdOpts.parentHintMode || (stdOpts.showParentHint ? 'disambiguate' : 'none');

  if (node.parentId) {
    const lineageParent = allPersonMap.get(node.parentId);
    const lineageSpouses = lineageParent?.spouses || [];
    isMultiMarriage = lineageSpouses.length > 1;

    const otherParent = parentPersons.find(par => par.id !== node.parentId);
    const otherParentSpouseEntry = otherParent
      ? lineageSpouses.find(sp => sp.id === otherParent.id)
      : undefined;
    const otherParentInSpouses = Boolean(otherParentSpouseEntry);

    isUnmarriedParents =
      Boolean(lineageParent) &&
      ((Boolean(otherParent) && (!otherParentInSpouses || Boolean(otherParentSpouseEntry?.is_unmarried))) ||
        (lineageSpouses.length >= 1 && !otherParent));

    const shouldEmitParentHint =
      Boolean(elternNamen) &&
      (effectiveParentHintMode === 'all' ||
        (effectiveParentHintMode === 'disambiguate' && (isMultiMarriage || isUnmarriedParents)));

    if (shouldEmitParentHint) {
      if (p.sex === 'M') {
        parentHint =
          options.locale === 'en'
            ? `Son of ${elternNamen}`
            : options.locale === 'fr'
              ? `Fils de ${elternNamen}`
              : options.locale === 'pt'
                ? `Filho de ${elternNamen}`
                : `Sohn von ${elternNamen}`;
      } else if (p.sex === 'F') {
        parentHint =
          options.locale === 'en'
            ? `Daughter of ${elternNamen}`
            : options.locale === 'fr'
              ? `Fille de ${elternNamen}`
              : options.locale === 'pt'
                ? `Filha de ${elternNamen}`
                : `Tochter von ${elternNamen}`;
      } else {
        parentHint =
          options.locale === 'en'
            ? `Child of ${elternNamen}`
            : options.locale === 'fr'
              ? `Enfant de ${elternNamen}`
              : options.locale === 'pt'
                ? `Filho(a) de ${elternNamen}`
                : `Kind von ${elternNamen}`;
      }
    }
  }

  const { branchShortCode, branchName } = resolveInheritedBranchMeta(node, nodesById, options);

  const primarySpEvents = spouses[0] ? resolveSpouseEventFields(spouses[0]) : null;
  const spouseMaskHasExplicitSym = options.template.spouseMask.includes('{verbindung_symbol}');
  const inlineSpousesLatex = renderedSpousesLatex.map((spTex, sIdx) => {
    if (spouseMaskHasExplicitSym) return spTex;
    const baseSym = renderedSpousesUnmarried[sIdx]
      ? '\\genPartnerSym{}'
      : useDivorceLeadingSym && renderedSpousesDivorced[sIdx]
        ? '\\genScheidSym{}'
        : '\\genEheSym{}';
    const prefix = renderedSpousesLatex.length > 1 ? `${baseSym}~${sIdx + 1}. ` : `${baseSym} `;
    return `${prefix}${spTex}`;
  });
  const inlineSpousesHtml = renderedSpousesHtml.map((spHtml, sIdx) => {
    if (spouseMaskHasExplicitSym) return spHtml;
    const baseSym = renderedSpousesUnmarried[sIdx]
      ? '⚯'
      : useDivorceLeadingSym && renderedSpousesDivorced[sIdx]
        ? '⚮'
        : '⚭';
    const prefix = renderedSpousesHtml.length > 1 ? `${baseSym} ${sIdx + 1}. ` : `${baseSym} `;
    return `${prefix}${spHtml}`;
  });

  const rawVars: Record<string, string> = {
    henry_id: node.henryCode,
    kekule_id: node.kekuleCode,
    ordnungs_id: node.orderCode,
    zweig_id: node.zweigCode,
    nachname: surname || '?',
    vorname: givenName,
    vollname: fullName,
    name_formatiert: mainNameFmt.full.plain,
    rufname: mainNameFmt.normalized.nickname || '',
    genannt_name: mainNameFmt.normalized.genanntName || '',
    adelszusatz: mainNameFmt.normalized.surnamePrefix || '',
    ehenamen_zusatz: mainNameFmt.marriedNote.plain,
    sohn_tochter: sonDaughter,
    geschlecht: p.sex || '',
    generation: genLabel,
    generation_roemisch: genRoman,
    generation_badge: genBadge,
    rolle: node.roleLabel || '',
    xref: p.id,
    implex: node.implexNoticeLatex ? '1' : '',
    stamm_verweis: stammVerweisLatex ? '1' : '',
    stamm_kuerzel: branchShortCode,
    stamm_name: branchName,
    lebensdaten: lifeDates,
    geburtsdatum: birthDate,
    geburtsjahr: birthYear,
    geburtsort: birthPlace,
    taufdatum: bapDate,
    taufort: bapPlace,
    taufe: baptismBlock,
    sterbedatum: deathDate,
    sterbejahr: deathYear,
    sterbeort: deathPlace,
    beerdigungsdatum: burDate,
    beerdigungsort: bur.place,
    beerdigung: burialBlock,
    hochzeit: primarySpEvents?.hochzeit || '',
    hochzeitsdatum: primarySpEvents?.mDate || '',
    hochzeitsort: primarySpEvents?.mPlace || '',
    scheidung: primarySpEvents?.scheidung || '',
    scheidungsdatum: primarySpEvents?.dDate || '',
    scheidungsort: '',
    trennung: primarySpEvents?.trennung || '',
    trennungsdatum: primarySpEvents?.sDate || '',
    partner_nichtehelich: primarySpEvents?.partnerNichtehelich || '',
    verbindung_symbol: primarySpEvents?.verbindungSymbol || '',
    ehepartner: inlineSpousesLatex.join('; '),
    beruf: occu,
    religion: reli,
    wohnort: residence,
    notizen: notes,
    kinder_anzahl: String(node.childrenIds.length),
    eltern_hinweis: parentHint,
    eltern_namen: elternNamen,
    vater_name: fatherName,
    mutter_name: motherName,
    aus_mehrfachehe: isMultiMarriage ? '1' : '',
    eltern_unverheiratet: isUnmarriedParents ? '1' : '',
    ist_stamm_anker: branchContinuationTarget ? '1' : '',
    hat_kinder: node.childrenIds.length > 0 ? '1' : '',
  };

  const latexVars: Record<string, string> = {};
  const previewVars: Record<string, string> = {};
  for (const [k, v] of Object.entries(rawVars)) {
    latexVars[k] = escapeLatexText(v);
    previewVars[k] = escapeHtmlText(v);
  }
  latexVars.name_formatiert = mainNameFmt.full.latex;
  previewVars.name_formatiert = mainNameFmt.full.html;
  latexVars.ehenamen_zusatz = mainNameFmt.marriedNote.latex;
  previewVars.ehenamen_zusatz = mainNameFmt.marriedNote.html;
  latexVars.implex = node.implexNoticeLatex;
  previewVars.implex = node.implexNoticeHtml;
  latexVars.stamm_verweis = stammVerweisLatex;
  previewVars.stamm_verweis = stammVerweisHtml;
  latexVars.ehepartner = inlineSpousesLatex.join('; ');
  previewVars.ehepartner = inlineSpousesHtml.join('; ');

  let indexCommandsLatex = '';
  if (emitIndex) {
    const idxCmds: string[] = [];
    const seenPersonIdx = new Set<string>();
    const pushPersonIdx = (cmd: string) => {
      if (!seenPersonIdx.has(cmd)) {
        seenPersonIdx.add(cmd);
        idxCmds.push(cmd);
      }
    };
    for (const cmd of buildDin5007PersonIndexCommands(p, options.locale)) {
      pushPersonIdx(cmd);
    }
    for (const spP of spouseIndexPersons) {
      for (const cmd of buildDin5007PersonIndexCommands(spP, options.locale)) {
        pushPersonIdx(cmd);
      }
    }
    const places = new Set<string>([
      birthPlace,
      bapPlace,
      deathPlace,
      bur.place,
      residence,
      ...spouseIndexPlaces,
    ]);
    for (const pl of places) {
      const cleanPl = pl.trim();
      if (cleanPl) {
        idxCmds.push(`\\lgIndexPlace{${escapeMakeIndexArg(cleanPl)}}`);
      }
    }
    indexCommandsLatex = idxCmds.join('');
  }

  return {
    rawVars,
    latexVars,
    previewVars,
    renderedSpousesLatex,
    renderedSpousesHtml,
    renderedSpousesUnmarried,
    renderedSpousesDivorced,
    indexCommandsLatex,
  };
}

/**
 * Erzeugt export/lineagegraph-format.tex:
 * Reine, konfliktfreie Genealogie-Makros & Abstände via \providecommand — KEINE globalen \usepackage-Pakete.
 */
function generateFormatFile(options: LatexExportOptions): GeneratedLatexFile {
  const tpl = options.template;
  const afterIntroSepTex = tpl.introBreakStyle === 'flow' ? '\\par\\medskip' : '\\clearpage';
  const lines: string[] = [
    `% ============================================================================`,
    `% LineageGraph Genealogie-Makros (export/lineagegraph-format.tex — AUTO-SYNC)`,
    `% ============================================================================`,
    `% HINWEIS: Diese Datei wird bei jedem Export-Sync automatisch neu erzeugt.`,
    `% Enthält KEINE globalen Pakete (geometry, babel, hyperref, scrlayer-scrpage).`,
    `% Alle Makros nutzen \\providecommand und können dauerhaft in Ihrer main.tex`,
    `% angepasst werden:`,
    `%   - Faktoren, Symbole & Makros VOR \\input{export/lineagegraph-format}`,
    `%     via \\newcommand{...}{...} setzen (oder danach per \\renewcommand).`,
    `%   - Berechnete Längen (z. B. \\genSepDeeper) NACH \\input per \\setlength{...}.`,
    `% ============================================================================`,
    `\\makeatletter`,
    ``,
    `% ============================================================================`,
    `% 1. EINRÜCKUNG & VERTIKALE ZEILENABSTÄNDE`,
    `% ============================================================================`,
    `% --- Horizontale Einrückung pro Generationsstufe (UI: Einrückung je Stufe) ---`,
    `\\@ifundefined{genIndentBase}{\\newlength{\\genIndentBase}}{}`,
    `\\setlength{\\genIndentBase}{${tpl.indentStepEm}em}`,
    `% --- Basis-Eintragsabstand (UI: Eintrags-Abstand; skaliert alle Faktoren unten) ---`,
    `\\@ifundefined{genEntrySep}{\\newlength{\\genEntrySep}}{}`,
    `\\setlength{\\genEntrySep}{${tpl.entrySpacingEm}em}`,
    ``,
    `% --- Multiplikatoren für vertikale Abstände je Generationsübergang ---`,
    `% Beispiel für main.tex (VOR \\input): \\newcommand{\\lgSepShallowerFactor}{2.6}`,
    `\\providecommand{\\lgSepDeeperFactor}{1.2}%    Eltern -> Kind (Einrückung wird tiefer)`,
    `\\providecommand{\\lgSepSameFactor}{0.7}%      Gleiche Generation / erster Eintrag`,
    `\\providecommand{\\lgSepShallowerFactor}{2.2}% Kind -> frühere Generation (Rücksprung)`,
    `\\providecommand{\\lgSepMarriageFactor}{0.3}%  Abstand Person -> zugehörige Ehe-Zeile`,
    ``,
    `% --- Konkrete LaTeX-Abstandslängen (alternativ NACH \\input per \\setlength änderbar) ---`,
    `% Beispiel für main.tex (NACH \\input): \\setlength{\\genSepShallower}{1.1em}`,
    `\\@ifundefined{genSepDeeper}{\\newlength{\\genSepDeeper}}{}`,
    `\\setlength{\\genSepDeeper}{\\lgSepDeeperFactor\\genEntrySep}%       Eltern -> Kind`,
    `\\@ifundefined{genSepSame}{\\newlength{\\genSepSame}}{}`,
    `\\setlength{\\genSepSame}{\\lgSepSameFactor\\genEntrySep}%           Gleiche Generation`,
    `\\@ifundefined{genSepShallower}{\\newlength{\\genSepShallower}}{}`,
    `\\setlength{\\genSepShallower}{\\lgSepShallowerFactor\\genEntrySep}% Kind -> frühere Generation`,
    `\\@ifundefined{genSepMarriage}{\\newlength{\\genSepMarriage}}{}`,
    `\\setlength{\\genSepMarriage}{\\lgSepMarriageFactor\\genEntrySep}%   Person -> Ehe-Zeile`,
    ``,
    `% --- Interne Zustandsvariablen & Einrückungslimit ---`,
    `\\@ifundefined{lgPrevGen}{\\newcount\\lgPrevGen}{}%             Merkt letzte Einrückungsstufe`,
    `\\lgPrevGen=-1`,
    `\\@ifundefined{lgMaxIndentLevel}{\\newcount\\lgMaxIndentLevel}{}% Maximale Einrückungstiefe`,
    `\\lgMaxIndentLevel=10`,
    `\\@ifundefined{lgIndentTmp}{\\newcount\\lgIndentTmp}{}%       Temporärer Zähler (schont \\count0/Seitenzahl!)`,
    ``,
    `% ============================================================================`,
    `% 2. GENEALOGISCHE SYMBOLE & SONDERZEICHEN`,
    `% ============================================================================`,
    `% Heiratssymbol (Standard: zwei verknüpfte Ringe; z. B. überschreibbar per \\newcommand{\\genEheSym}{oo})`,
    `\\providecommand{\\genEheSym}{\\ensuremath{\\circ\\mkern-4mu\\circ}}`,
    `% Scheidungssymbol (Standard: getrennte Ringe mit Trennstrich)`,
    `\\providecommand{\\genScheidSym}{\\ensuremath{\\circ\\mkern-1.5mu\\vert\\mkern-1.5mu\\circ}}`,
    `% Nicht-eheliche Partnerschaft (Standard: zwei Ringe mit Bindestrich; kompatibel mit pdflatex & lualatex)`,
    `\\providecommand{\\genPartnerSym}{\\ensuremath{\\circ\\mkern-2mu{-}\\mkern-2mu\\circ}}`,
    `% Sicheres Anführungszeichen (verhindert Konflikte mit [ngerman]{babel} und OT1-Fonts)`,
    `\\def\\lg@enc@ot@{OT1}%`,
    `\\providecommand{\\lgDblQuote}{%`,
    `  \\ifx\\f@encoding\\lg@enc@ot@''\\else\\textquotedbl\\fi`,
    `}`,
    `\\@ifpackageloaded{hyperref}{\\pdfstringdefDisableCommands{\\def\\lgDblQuote{\\string"}}}{}`,
    ``,
    `% ============================================================================`,
    `% 3. REGISTER-HELFER (imakeidx / makeidx; ohne Paket automatisch inaktiv)`,
    `% ============================================================================`,
    `% #1 = Sortier-/Eintragstext für Personen- bzw. Ortsregister`,
    `\\providecommand{\\lgIndexPerson}[1]{%`,
    `  \\@ifpackageloaded{imakeidx}{\\index[personen]{#1}}{\\@ifundefined{index}{}{\\index{#1}}}%`,
    `}`,
    `\\providecommand{\\lgIndexPlace}[1]{%`,
    `  \\@ifpackageloaded{imakeidx}{\\index[orte]{#1}}{}%`,
    `}`,
    ``,
    `% ============================================================================`,
    `% 4. KAPITEL- & STAMMÜBERSCHRIFTEN (ohne Nummern, mit Seitenumbruch)`,
    `% ============================================================================`,
    `% #1 = Gliederungsebene (1 = Hauptstamm/Vorfahren, 2 = Stamm, 3+ = Unterstamm)`,
    `% #2 = Sprungmarke/Label (z. B. stamm:hauptstamm, stamm:11)`,
    `% #3 = Überschriftentext (Stammname bzw. Fallback)`,
    `\\providecommand{\\lgBranchHeading}[3]{%`,
    `  \\global\\lgPrevGen=-1\\relax`,
    `  \\@ifundefined{chapter}{%`,
    `    \\clearpage`,
    `    \\@ifundefined{phantomsection}{}{\\phantomsection}%`,
    `    \\ifcase#1\\or\\section*{#3}\\addcontentsline{toc}{section}{#3}\\or\\subsection*{#3}\\addcontentsline{toc}{subsection}{#3}\\else\\subsubsection*{#3}\\addcontentsline{toc}{subsubsection}{#3}\\fi`,
    `  }{%`,
    `    \\@ifundefined{addchap}{%`,
    `      \\clearpage`,
    `      \\@ifundefined{phantomsection}{}{\\phantomsection}%`,
    `      \\ifcase#1\\or\\chapter*{#3}\\addcontentsline{toc}{chapter}{#3}\\markboth{#3}{#3}\\or\\section*{#3}\\addcontentsline{toc}{section}{#3}\\markright{#3}\\or\\subsection*{#3}\\addcontentsline{toc}{subsection}{#3}\\else\\subsubsection*{#3}\\addcontentsline{toc}{subsubsection}{#3}\\fi`,
    `    }{%`,
    `      \\ifcase#1\\or\\addchap{#3}\\or\\clearpage\\addsec{#3}\\or\\clearpage\\@ifundefined{phantomsection}{}{\\phantomsection}\\subsection*{#3}\\addcontentsline{toc}{subsection}{#3}\\else\\clearpage\\@ifundefined{phantomsection}{}{\\phantomsection}\\subsubsection*{#3}\\addcontentsline{toc}{subsubsection}{#3}\\fi`,
    `    }%`,
    `  }%`,
    `  \\if\\relax\\detokenize{#2}\\relax\\else\\label{#2}\\fi`,
    `}`,
    ``,
    `% ============================================================================`,
    `% 5. INTRO-FRAGMENTE & ÜBERGANG ZU DEN PERSONENEINTRÄGEN`,
    `% ============================================================================`,
    `% Trennung nach einer nicht-leeren Intro-Datei (texte/intros/...):`,
    `% Konfigurierbar im Vorlagen-Dialog (introBreakStyle: page_break | flow).`,
    `% Kann in main.tex VOR \\input überschrieben werden (z. B. \\newcommand{\\lgAfterIntroSep}{\\par\\medskip}).`,
    `\\providecommand{\\lgAfterIntroSep}{${afterIntroSepTex}}`,
    `\\@ifundefined{lgIntroStartPage}{\\newcount\\lgIntroStartPage}{}`,
    `\\@ifundefined{lgIntroStartTotal}{\\newdimen\\lgIntroStartTotal}{}`,
    `% Umgebung stammEinleitung: löst \\lgAfterIntroSep nur aus, falls Inhalt > 2pt oder Seitenwechsel`,
    `\\@ifundefined{stammEinleitung}{%`,
    `  \\newenvironment{stammEinleitung}{%`,
    `    \\par`,
    `    \\global\\lgPrevGen=-1\\relax`,
    `    \\lgIntroStartPage=\\value{page}%`,
    `    \\lgIntroStartTotal=\\pagetotal`,
    `  }{%`,
    `    \\par`,
    `    \\ifnum\\value{page}>\\lgIntroStartPage`,
    `      \\lgAfterIntroSep`,
    `    \\else`,
    `      \\ifdim\\dimexpr\\pagetotal-\\lgIntroStartTotal\\relax>2pt`,
    `        \\lgAfterIntroSep`,
    `      \\fi`,
    `    \\fi`,
    `  }%`,
    `}{}`,
    `% Lädt eine Intro-Datei nur dann, wenn sie auf der Festplatte existiert`,
    `\\providecommand{\\lgLoadIntroIfExists}[1]{%`,
    `  \\IfFileExists{#1}{%`,
    `    \\begin{stammEinleitung}\\input{#1}\\end{stammEinleitung}%`,
    `  }{}%`,
    `}`,
    ``,
    `% ============================================================================`,
    `% 6. STAMM-ÜBERSICHTSTABELLE (nutzt optional longtable, array, booktabs)`,
    `% ============================================================================`,
    `% #1 = Titel | #2 = Spalte Stamm | #3 = Spalte Bezeichnung/Oberhaupt | #4 = Spalte Einträge`,
    `\\providecommand{\\lgBranchOverviewStart}[4]{%`,
    `  \\@ifundefined{addchap}{%`,
    `    \\@ifundefined{chapter}{\\section*{#1}}{\\chapter*{#1}}%`,
    `  }{%`,
    `    \\addchap{#1}%`,
    `  }%`,
    `  \\@ifpackageloaded{longtable}{%`,
    `    \\@ifpackageloaded{array}{%`,
    `      \\begin{longtable}{@{}l>{\\raggedright\\arraybackslash}p{7.8cm}rr@{}}%`,
    `    }{%`,
    `      \\begin{longtable}{@{}lp{7.8cm}rr@{}}%`,
    `    }%`,
    `    \\@ifpackageloaded{booktabs}{\\toprule}{\\hline}%`,
    `    \\textbf{#2} & \\textbf{#3} & \\textbf{#4} & \\textbf{S.} \\\\`,
    `    \\@ifpackageloaded{booktabs}{\\midrule}{\\hline}%`,
    `    \\endhead`,
    `    \\@ifpackageloaded{booktabs}{\\bottomrule}{\\hline}%`,
    `    \\endfoot`,
    `  }{%`,
    `    \\par\\noindent\\begin{tabular}{@{}lp{7.8cm}rr@{}}`,
    `    \\hline`,
    `    \\textbf{#2} & \\textbf{#3} & \\textbf{#4} & \\textbf{S.} \\\\`,
    `    \\hline`,
    `  }%`,
    `}`,
    `% #1 = Hierarchiestufe | #2 = Code | #3 = Bezeichnung/Oberhaupt | #4 = Eintragszahl | #5 = Label`,
    `\\providecommand{\\lgBranchOverviewRow}[5]{%`,
    `  \\hspace*{\\dimexpr 1.0em*\\numexpr#1-1\\relax\\relax}{[}#2{]} & #3 & #4 & S.~\\pageref{#5} \\\\`,
    `}`,
    `\\providecommand{\\lgBranchOverviewEnd}{%`,
    `  \\@ifpackageloaded{longtable}{\\end{longtable}}{\\hline\\end{tabular}\\par\\medskip}%`,
    `}`,
    ``,
    `% ============================================================================`,
    `% 7. SCHRIFTSTIL FÜR ORDNUNGS-CODE & PERSONENNAME`,
    `% ============================================================================`,
    `% Beispiel für main.tex: \\newcommand{\\lgCodeFmt}[1]{\\textsf{\\small #1}}`,
    `\\providecommand{\\lgCodeFmt}[1]{\\textbf{#1}}`,
    `\\providecommand{\\lgNameFmt}[1]{\\textbf{#1}}`,
    ``,
    `% ============================================================================`,
    `% 8. PERSONEN- UND EHEEINTRÄGE (minipage-frei mit \\hangindent)`,
    `% ============================================================================`,
    `% \\genealogieEintrag:`,
    `%   #1 = Einrückungsstufe (0, 1, 2, ...) | #2 = Label-Key`,
    `%   #3 = Code-Slot | #4 = Name-Slot (+ Index-Befehle) | #5 = Details-Slot`,
    `% Wählt automatisch den Zeilenabstand (\\genSepDeeper / \\genSepSame / \\genSepShallower).`,
    `\\providecommand{\\genealogieEintrag}[5]{%`,
    `  \\par`,
    `  \\ifnum\\lgPrevGen<0`,
    `    \\vspace{\\genSepSame}%`,
    `  \\else`,
    `    \\ifnum#1>\\lgPrevGen`,
    `      \\vspace{\\genSepDeeper}%`,
    `    \\else`,
    `      \\ifnum#1<\\lgPrevGen`,
    `        \\vspace{\\genSepShallower}%`,
    `      \\else`,
    `        \\vspace{\\genSepSame}%`,
    `      \\fi`,
    `    \\fi`,
    `  \\fi`,
    `  \\global\\lgPrevGen=#1\\relax`,
    `  \\begingroup`,
    `  \\lgIndentTmp=#1\\relax`,
    `  \\ifnum\\lgIndentTmp>\\lgMaxIndentLevel\\lgIndentTmp=\\lgMaxIndentLevel\\fi`,
    `  \\edef\\currentIndent{\\the\\dimexpr \\lgIndentTmp\\genIndentBase\\relax}%`,
    `  \\edef\\currentHang{\\the\\dimexpr \\lgIndentTmp\\genIndentBase + 1.5em\\relax}%`,
    `  \\emergencystretch=1.5em\\relax`,
    `  \\noindent\\hangindent=\\currentHang\\hangafter=1\\hspace*{\\currentIndent}%`,
    `  \\if\\relax\\detokenize{#2}\\relax\\else\\@ifundefined{phantomsection}{}{\\phantomsection}\\label{#2}\\fi%`,
    `  \\if\\relax\\detokenize{#3}\\relax\\else\\lgCodeFmt{#3}\\space\\fi%`,
    `  \\if\\relax\\detokenize{#4}\\relax\\else\\lgNameFmt{#4}\\space\\fi%`,
    `  #5\\par%`,
    `  \\endgroup`,
    `}`,
    ``,
    `% \\genealogieEhe:`,
    `%   #1 = Einrückungsstufe der zugehörigen Person | #2 = Ehesymbol/Nr. | #3 = Partner-Details`,
    `\\providecommand{\\genealogieEhe}[3]{%`,
    `  \\par\\nopagebreak\\vspace{\\genSepMarriage}%`,
    `  \\begingroup`,
    `  \\lgIndentTmp=#1\\relax`,
    `  \\ifnum\\lgIndentTmp>\\lgMaxIndentLevel\\lgIndentTmp=\\lgMaxIndentLevel\\fi`,
    `  \\edef\\currentIndent{\\the\\dimexpr \\lgIndentTmp\\genIndentBase + 1.5em\\relax}%`,
    `  \\edef\\currentHang{\\the\\dimexpr \\lgIndentTmp\\genIndentBase + 2.8em\\relax}%`,
    `  \\emergencystretch=1.5em\\relax`,
    `  \\noindent\\hangindent=\\currentHang\\hangafter=1\\hspace*{\\currentIndent}%`,
    `  \\textbf{#2}\\space #3\\par%`,
    `  \\endgroup`,
    `}`,
    ``,
    `\\makeatother`,
    ``,
  ];

  const texContent = lines.join('\n');
  const previewHtml = `
    <div class="master-doc-preview">
      <h3>🎨 Konfliktfreies Makro-Paket: <code>export/lineagegraph-format.tex</code></h3>
      <p class="preview-meta-note">Reine <code>\\providecommand</code>-Makros &amp; Längen ohne globale Dokument-Pakete. Frei einbindbar in jede eigene <code>main.tex</code> via <code>\\input{export/lineagegraph-format}</code>.</p>
      <div class="preview-info-grid">
        <div><strong>Einrückung / Abstand:</strong> ${tpl.indentStepEm} em / ${tpl.entrySpacingEm} em</div>
        <div><strong>Gliederung:</strong> <code>\\lgBranchHeading{1..n}{label}{titel}</code></div>
        <div><strong>Intros:</strong> <code>\\lgLoadIntroIfExists{texte/intros/...}</code></div>
        <div><strong>Register-Helfer:</strong> ${tpl.enableIndexGeneration ? '<code>\\lgIndexPerson</code> &amp; <code>\\lgIndexPlace</code> aktiv' : 'Deaktiviert'}</div>
      </div>
      <pre class="preview-code-snippet">${escapeHtmlText(lines.slice(0, 44).join('\n'))}\n...</pre>
    </div>
  `;

  return {
    fileName: 'export/lineagegraph-format.tex',
    label: 'Format (lineagegraph-format.tex)',
    role: 'format',
    isMainFile: false,
    entryCount: 0,
    maxGeneration: 0,
    texContent,
    previewHtml,
  };
}

export function sanitizeStarterMasterFileName(raw?: string): string {
  const trimmed = (raw || '').trim();
  if (!trimmed) return 'main.tex';
  const baseOnly = trimmed.replace(/[\\/]+/g, '_');
  if (!baseOnly || baseOnly === '.' || baseOnly === '..') return 'main.tex';
  return /\.tex$/i.test(baseOnly) ? baseOnly : `${baseOnly}.tex`;
}

/**
 * Erzeugt die einmalige Starter-Datei (Standard: main.tex) für den Starter-Dialog und den Einmal-Export.
 */
export function generateStarterMainTex(options: LatexStarterProjectOptions): string {
  const locDef = getLocaleDefinition(options.locale);
  const isBook = options.documentClass === 'scrbook';
  const isKoma = options.documentClass === 'scrbook' || options.documentClass === 'scrartcl';
  const title = options.title.trim() || 'Familienchronik';
  const subtitle = options.subtitle.trim() || 'Genealogisches Familienbuch';
  const masterName = sanitizeStarterMasterFileName(options.masterFileName);
  const docOpts = isBook
    ? `${options.fontSize},${options.paperSize},twoside=true,open=right`
    : `${options.fontSize},${options.paperSize}`;

  const lines: string[] = [
    `% lg-master`,
    `% ============================================================================`,
    `% Familienbuch Master-Dokument (${masterName} — Ihr Eigentum, nie durch Sync überschrieben)`,
    `% Kompiliert mit: ${options.engine === 'lualatex' ? 'LuaLaTeX' : 'pdfLaTeX'} (2–3 Läufe für Verweise & Register)`,
    `% ============================================================================`,
    `\\documentclass[${docOpts}]{${options.documentClass}}`,
    ``,
  ];

  if (options.engine === 'lualatex') {
    lines.push(
      `\\usepackage{fontspec}`,
      `% Optional eigene Buchschrift aktivieren:`,
      `% \\setmainfont{Libertinus Serif}`
    );
  } else {
    lines.push(
      `\\usepackage[utf8]{inputenc}`,
      `\\usepackage[T1]{fontenc}`,
      `\\usepackage{lmodern}`,
      `\\usepackage{textcomp}`
    );
  }

  lines.push(
    `\\usepackage[${locDef.latexBabel || 'ngerman'}]{babel}`,
    `\\usepackage[left=${options.marginMm}mm,right=${options.marginMm}mm,top=${options.marginMm}mm,bottom=${options.marginMm}mm${isBook ? ',bindingoffset=8mm' : ''}]{geometry}`,
    `\\usepackage{microtype}`,
    `\\usepackage{graphicx}`,
    `\\graphicspath{{bilder/}{texte/bilder/}}`,
    `\\usepackage{longtable,booktabs,array}`,
    `\\usepackage[hidelinks]{hyperref}`
  );

  if (isKoma) {
    lines.push(
      `\\usepackage[automark]{scrlayer-scrpage}`,
      `\\pagestyle{scrheadings}`,
      `\\clearpairofpagestyles`,
      `\\ohead{\\headmark}`,
      `\\ofoot*{\\pagemark}`
    );
  }

  if (options.enableIndexGeneration) {
    const persTitle = options.locale === 'en' ? 'Index of Persons' : 'Personenregister';
    const placeTitle = options.locale === 'en' ? 'Index of Places' : 'Ortsregister';
    lines.push(
      `\\usepackage{imakeidx}`,
      `\\makeindex[name=personen,title={${persTitle}},columns=2,intoc]`,
      `\\makeindex[name=orte,title={${placeTitle}},columns=2,intoc]`
    );
  }

  lines.push(
    ``,
    `% --- LineageGraph Genealogie-Makros (konfliktfrei via \\providecommand) ---`,
    `% Tipp: Eigene Überschreibungen (z. B. \\newcommand{\\lgBranchHeading}[3]{...}) VOR dieser Zeile definieren.`,
    `\\input{export/lineagegraph-format}`,
    ``,
    `\\title{${escapeLatexText(title)}}`,
    ...(isKoma ? [`\\subtitle{${escapeLatexText(subtitle)}}`] : []),
    `\\author{}`,
    `\\date{\\today}`,
    ``,
    `\\begin{document}`
  );

  if (isBook) {
    lines.push(
      `\\frontmatter`,
      `\\maketitle`,
      `\\tableofcontents`,
      `% Eigene Vorspann-Kapitel:`,
      `% \\input{texte/vorwort}`,
      ``,
      `\\mainmatter`,
      `% Eigene Kapitel vor der Stammfolge:`,
      `% \\input{texte/familiengeschichte}`,
      ``,
      `% --- 100 % generierte Stammfolge (inkl. optionaler Intros aus texte/intros/) ---`,
      `\\input{export/stammfolge}`,
      ``,
      `% Eigene Kapitel nach der Stammfolge:`,
      `% \\input{texte/anhang}`
    );
    if (options.enableIndexGeneration) {
      lines.push(``, `\\backmatter`, `\\printindex[personen]`, `\\printindex[orte]`);
    }
  } else {
    lines.push(
      `\\maketitle`,
      `\\tableofcontents`,
      `\\newpage`,
      `% Eigene Abschnitte vor der Stammfolge:`,
      `% \\input{texte/vorwort}`,
      ``,
      `% --- 100 % generierte Stammfolge ---`,
      `\\input{export/stammfolge}`,
      ``,
      `% Eigene Abschnitte nach der Stammfolge:`,
      `% \\input{texte/anhang}`
    );
    if (options.enableIndexGeneration) {
      lines.push(``, `\\clearpage`, `\\printindex[personen]`, `\\printindex[orte]`);
    }
  }

  lines.push(``, `\\end{document}`, ``);
  return lines.join('\n');
}

function generateStructureFile(
  _rootNode: ResolvedExportNode | undefined,
  rootFullName: string,
  rootCode: string,
  rootCustomName: string,
  rootIntroRelPath: string,
  rootIntroExists: boolean,
  mainEntryCount: number,
  ancestorsFile: GeneratedLatexFile | null,
  activeBranches: DetectedBranchInfo[],
  options: LatexExportOptions
): GeneratedLatexFile {
  const isEn = options.locale === 'en';
  const lines: string[] = [
    `% ============================================================================`,
    `% LineageGraph Orchestrierung (export/stammfolge.tex — AUTO-SYNC)`,
    `% Steuert Stamm-Übersicht, hierarchische Kapitel (\\lgBranchHeading{1..n}),`,
    `% optionale Intro-Fragmente (\\lgLoadIntroIfExists) und flache Daten-Dateien.`,
    `% ============================================================================`,
    ``,
  ];

  const htmlParts: string[] = [
    `<div class="structure-preview">`,
    `<h3>📑 Stammfolge-Orchestrierung (<code>export/stammfolge.tex</code>)</h3>`,
  ];

  // 1. Hierarchische Stamm-Übersichtstabelle (ohne Lebensdaten)
  if (options.template.enableBranchOverviewTable && activeBranches.length > 0) {
    const overviewTitle = isEn ? 'Branch Overview' : 'Stamm-Übersicht';
    const colBranch = isEn ? 'Code' : 'Stamm';
    const colHead = isEn ? 'Branch / Progenitor' : 'Bezeichnung / Stamm-Oberhaupt';
    const colCount = isEn ? 'Entries' : 'Einträge';

    lines.push(
      `\\lgBranchOverviewStart{${overviewTitle}}{${colBranch}}{${colHead}}{${colCount}}`
    );

    const rootOverviewHeadCol = rootCustomName.trim()
      ? `${rootCustomName.trim()} (${rootFullName})`
      : rootFullName;
    lines.push(
      `\\lgBranchOverviewRow{1}{${escapeLatexText(rootCode)}}{${escapeLatexText(rootOverviewHeadCol)}}{${mainEntryCount}}{stamm:hauptstamm}`
    );

    htmlParts.push(
      `<table class="preview-overview-table"><thead><tr><th>${colBranch}</th><th>${colHead}</th><th>${colCount}</th><th>Ebene / Datei</th></tr></thead><tbody>`,
      `<tr><td><strong>[${escapeHtmlText(rootCode)}]</strong></td><td>${escapeHtmlText(rootOverviewHeadCol)}</td><td>${mainEntryCount}</td><td><code>E1 · stamm_hauptstamm.tex</code></td></tr>`
    );

    for (const b of activeBranches) {
      const overviewHeadCol = b.customName.trim() ? `${b.customName.trim()} (${b.name})` : b.name;
      lines.push(
        `\\lgBranchOverviewRow{${b.headingLevel}}{${escapeLatexText(b.code)}}{${escapeLatexText(overviewHeadCol)}}{${b.directEntryCount}}{stamm:${b.safeFileCode}}`
      );
      const indentPx = Math.max(0, (b.headingLevel - 1) * 14);
      htmlParts.push(
        `<tr><td style="padding-left:${indentPx}px"><strong>[${escapeHtmlText(b.code)}]</strong></td><td>${escapeHtmlText(overviewHeadCol)}</td><td>${b.directEntryCount}</td><td><span class="preview-branch-link" data-target-branch="${escapeHtmlText(b.fileName)}">E${b.headingLevel} · ${escapeHtmlText(b.fileName.replace('export/stammbaum/', ''))}</span></td></tr>`
      );
    }

    lines.push(`\\lgBranchOverviewEnd`, ``);
    htmlParts.push(`</tbody></table>`);
  }

  // 2. Optionaler Vorfahren-Block oberhalb des Stammahns
  if (ancestorsFile) {
    const ancHeading = isEn
      ? `Ancestors of ${rootFullName}`
      : `Vorfahren von ${rootFullName}`;
    lines.push(
      `% --- Vorfahren oberhalb des Stammahns ---`,
      `\\lgBranchHeading{1}{stamm:vorfahren}{${escapeLatexText(ancHeading)}}`,
      `\\input{export/stammbaum/stamm_vorfahren}`,
      ``
    );
    htmlParts.push(
      `<div class="preview-structure-item"><strong>E1 · ${escapeHtmlText(ancHeading)}</strong> (${ancestorsFile.entryCount} Einträge) → <span class="preview-branch-link" data-target-branch="${escapeHtmlText(ancestorsFile.fileName)}"><code>${escapeHtmlText(ancestorsFile.fileName)}</code></span></div>`
    );
  }

  // 3. Gemeinsames Hauptkapitel (Ebene 1): Stammahn / Vorlauf
  const headingStyle = options.template.branchHeadingStyle || 'name_only';
  const mainFallbackLabel =
    options.locale === 'en'
      ? 'Main Lineage'
      : options.locale === 'fr'
        ? 'Lignée principale'
        : options.locale === 'pt'
          ? 'Ramo principal'
          : 'Hauptstamm';
  const trimmedRootCustom = rootCustomName.trim();
  const mainHeading = trimmedRootCustom
    ? headingStyle === 'name_only'
      ? trimmedRootCustom
      : `${trimmedRootCustom} [${rootCode}] — ${rootFullName}`
    : headingStyle === 'name_only'
      ? mainFallbackLabel
      : `${mainFallbackLabel} [${rootCode}] — ${rootFullName}`;
  lines.push(
    `% --- Gemeinsames Hauptkapitel (Ebene 1): Stammahn / Vorlauf ---`,
    `\\lgBranchHeading{1}{stamm:hauptstamm}{${escapeLatexText(mainHeading)}}`,
    `\\lgLoadIntroIfExists{${rootIntroRelPath}}`,
    `\\input{export/stammbaum/stamm_hauptstamm}`,
    ``
  );

  htmlParts.push(
    `<div class="preview-structure-item"><strong>E1 · ${escapeHtmlText(mainHeading)}</strong> (${mainEntryCount} Einträge)<br/>Intro: <code>${escapeHtmlText(rootIntroRelPath)}</code> ${rootIntroExists ? '✍️' : '(optional)'} → <span class="preview-branch-link" data-target-branch="export/stammbaum/stamm_hauptstamm.tex"><code>export/stammbaum/stamm_hauptstamm.tex</code></span></div>`
  );

  // 4. Hierarchische Stämme (Ebene 2, 3, 4, ...)
  for (const b of activeBranches) {
    const life = [b.birthDate ? `* ${b.birthDate}` : '', b.deathDate ? `† ${b.deathDate}` : '']
      .filter(Boolean)
      .join(', ');
    const branchTitle = formatBranchHeadingTitle(
      b.code,
      b.customName,
      b.name,
      life,
      options.locale,
      headingStyle
    );
    const inputNoExt = b.fileName.replace(/\.tex$/, '');

    lines.push(
      `% --- Ebene ${b.headingLevel}: ${branchTitle} ---`,
      `\\lgBranchHeading{${b.headingLevel}}{stamm:${b.safeFileCode}}{${escapeLatexText(branchTitle)}}`,
      `\\lgLoadIntroIfExists{${b.introRelPath}}`,
      `\\input{${inputNoExt}}`,
      ``
    );

    const indentPx = Math.max(0, (b.headingLevel - 1) * 16);
    htmlParts.push(
      `<div class="preview-structure-item" style="margin-left:${indentPx}px"><strong>E${b.headingLevel} · ${escapeHtmlText(branchTitle)}</strong> (${b.directEntryCount} Einträge)<br/>Intro: <code>${escapeHtmlText(b.introRelPath)}</code> ${b.introExists ? '✍️' : '(optional)'} → <span class="preview-branch-link" data-target-branch="${escapeHtmlText(b.fileName)}"><code>${escapeHtmlText(b.fileName)}</code></span></div>`
    );
  }

  htmlParts.push(`</div>`);

  return {
    fileName: 'export/stammfolge.tex',
    label: 'Gliederung (stammfolge.tex)',
    role: 'structure',
    isMainFile: false,
    entryCount: activeBranches.length + 1 + (ancestorsFile ? 1 : 0),
    maxGeneration: 0,
    texContent: lines.join('\n'),
    previewHtml: htmlParts.join('\n'),
  };
}

function renderBranchDataFile(
  fileName: string,
  label: string,
  isMainFile: boolean,
  headingLevel: number,
  branchInfo: DetectedBranchInfo | undefined,
  introRelPath: string,
  introExists: boolean,
  startPersonId: string,
  nodesById: Map<string, ResolvedExportNode>,
  activeSplitRootSet: Set<string>,
  branchByPersonId: Map<string, DetectedBranchInfo>,
  options: LatexExportOptions,
  allPersonMap: Map<string, Person>
): GeneratedLatexFile {
  const codeAst = parseMaskAst(options.template.codeMask);
  const nameAst = parseMaskAst(options.template.nameMask);
  const entryAst = parseMaskAst(options.template.entryMask);
  const spouseAst = parseMaskAst(options.template.spouseMask);
  const emitInlineSpouses = options.template.entryMask.includes('{ehepartner}');

  const texLines: string[] = [
    `% ============================================================================`,
    `% LineageGraph Reine Daten-Datei (AUTO-SYNC — keine \\input-Ketten)`,
    `% Datei: ${fileName}`,
    `% ============================================================================`,
    ``,
  ];
  const htmlEntries: string[] = [];

  let entryCount = 0;
  let maxGen = 0;
  const renderedIds = new Set<string>();

  const renderNode = (personId: string, indentLevel: number, isBranchStart: boolean) => {
    if (renderedIds.has(personId)) return;
    const node = nodesById.get(personId);
    if (!node) return;
    renderedIds.add(personId);

    entryCount++;
    if (node.generation > maxGen) maxGen = node.generation;

    const isSplitHere = !isBranchStart && activeSplitRootSet.has(personId);
    const continuationTarget = isSplitHere ? branchByPersonId.get(personId) : undefined;
    const entryLabelKey = isSplitHere ? `${node.labelKey}:stub` : node.labelKey;

    const ctx = buildPersonEvalContext(
      node,
      nodesById,
      options,
      continuationTarget,
      spouseAst,
      allPersonMap,
      options.template.enableIndexGeneration && !isSplitHere
    );

    const codeEval = cleanupRenderedMaskOutput(
      ...(() => {
        const r = evaluateMaskAst(codeAst, ctx);
        return [r.latex, r.html] as const;
      })()
    );
    const nameEval = cleanupRenderedMaskOutput(
      ...(() => {
        const r = evaluateMaskAst(nameAst, ctx);
        return [r.latex, r.html] as const;
      })()
    );
    const entryEval = cleanupRenderedMaskOutput(
      ...(() => {
        const r = evaluateMaskAst(entryAst, ctx);
        return [r.latex, r.html] as const;
      })()
    );

    const nameWithIndex = `${nameEval.latex}${ctx.indexCommandsLatex}`;
    texLines.push(
      `\\genealogieEintrag{${indentLevel}}{${entryLabelKey}}{${codeEval.latex}}{${nameWithIndex}}{${entryEval.latex}}`
    );

    const useDivorceLeadingSym = Boolean(options.template.standardOptions?.useDivorceLeadingSymbol);
    if (!emitInlineSpouses && ctx.renderedSpousesLatex.length > 0) {
      ctx.renderedSpousesLatex.forEach((spTex, sIdx) => {
        const baseSym = ctx.renderedSpousesUnmarried[sIdx]
          ? `\\genPartnerSym`
          : useDivorceLeadingSym && ctx.renderedSpousesDivorced[sIdx]
            ? `\\genScheidSym`
            : `\\genEheSym`;
        const marriageSym =
          ctx.renderedSpousesLatex.length > 1 ? `${baseSym}~${sIdx + 1}.` : baseSym;
        texLines.push(`\\genealogieEhe{${indentLevel}}{${marriageSym}}{${spTex}}`);
      });
    }

    const spousesHtmlBlock =
      !emitInlineSpouses && ctx.renderedSpousesHtml.length > 0
        ? ctx.renderedSpousesHtml
            .map((spH, sIdx) => {
              const baseSym = ctx.renderedSpousesUnmarried[sIdx]
                ? `⚯`
                : useDivorceLeadingSym && ctx.renderedSpousesDivorced[sIdx]
                  ? `⚮`
                  : `⚭`;
              const sym = ctx.renderedSpousesHtml.length > 1 ? `${baseSym} ${sIdx + 1}.` : baseSym;
              return `<div class="preview-spouse-row"><span class="preview-marriage-sym">${sym}</span> ${spH}</div>`;
            })
            .join('')
        : '';

    htmlEntries.push(`
      <div class="preview-entry" style="--entry-indent: ${indentLevel};" data-gen="${node.generation}">
        <div class="preview-entry-main">
          ${codeEval.html ? `<span class="preview-code">${codeEval.html}</span>` : ''}
          ${nameEval.html ? `<span class="preview-name">${nameEval.html}</span>` : ''}
          <span class="preview-details">${entryEval.html}</span>
        </div>
        ${spousesHtmlBlock}
      </div>
    `);

    if (!isSplitHere) {
      for (const cid of node.childrenIds) {
        renderNode(cid, indentLevel + 1, false);
      }
    }
  };

  renderNode(startPersonId, 0, true);

  return {
    fileName,
    label,
    role: 'data',
    isMainFile,
    headingLevel,
    branchCode: branchInfo?.code,
    branchPersonId: branchInfo?.personId || startPersonId,
    branchPersonName: branchInfo?.name,
    introRelPath,
    introExists,
    entryCount,
    maxGeneration: maxGen,
    texContent: texLines.join('\n') + '\n',
    previewHtml: `<div class="preview-entries-list">${htmlEntries.join('\n')}</div>`,
  };
}

function renderAncestorsBlockFile(
  ancestorNodes: ResolvedExportNode[],
  descendantNodesById: Map<string, ResolvedExportNode>,
  options: LatexExportOptions,
  allPersonMap: Map<string, Person>
): GeneratedLatexFile {
  const codeAst = parseMaskAst(options.template.codeMask);
  const nameAst = parseMaskAst(options.template.nameMask);
  const entryAst = parseMaskAst(options.template.entryMask);
  const spouseAst = parseMaskAst(options.template.spouseMask);

  const texLines: string[] = [
    `% ============================================================================`,
    `% LineageGraph Vorfahren-Tafel oberhalb des Stammahns (AUTO-SYNC)`,
    `% Datei: export/stammbaum/stamm_vorfahren.tex`,
    `% ============================================================================`,
    ``,
  ];
  const htmlEntries: string[] = [];
  let maxGen = 0;

  for (const node of ancestorNodes) {
    if (node.generation > maxGen) maxGen = node.generation;
    const ctx = buildPersonEvalContext(
      node,
      descendantNodesById,
      options,
      undefined,
      spouseAst,
      allPersonMap,
      options.template.enableIndexGeneration
    );

    const codeRes = evaluateMaskAst(codeAst, ctx);
    const nameRes = evaluateMaskAst(nameAst, ctx);
    const entryRes = evaluateMaskAst(entryAst, ctx);
    const cClean = cleanupRenderedMaskOutput(codeRes.latex, codeRes.html);
    const nClean = cleanupRenderedMaskOutput(nameRes.latex, nameRes.html);
    const eClean = cleanupRenderedMaskOutput(entryRes.latex, entryRes.html);
    const indent = Math.max(0, node.generation - 1);

    texLines.push(
      `\\genealogieEintrag{${indent}}{${node.labelKey}}{${cClean.latex}}{${nClean.latex}${ctx.indexCommandsLatex}}{${eClean.latex}}`
    );
    htmlEntries.push(`
      <div class="preview-entry" style="--entry-indent: ${indent};" data-gen="${node.generation}">
        <div class="preview-entry-main">
          ${cClean.html ? `<span class="preview-code">${cClean.html}</span>` : ''}
          ${nClean.html ? `<span class="preview-name">${nClean.html}</span>` : ''}
          <span class="preview-details">${eClean.html}</span>
        </div>
      </div>
    `);
  }

  return {
    fileName: 'export/stammbaum/stamm_vorfahren.tex',
    label: 'Vorfahren (stamm_vorfahren.tex)',
    role: 'data',
    isMainFile: false,
    headingLevel: 1,
    entryCount: ancestorNodes.length,
    maxGeneration: maxGen,
    texContent: texLines.join('\n') + '\n',
    previewHtml: `<div class="preview-entries-list">${htmlEntries.join('\n')}</div>`,
  };
}

export function generateLatexExport(
  persons: ExportPersonInput[],
  options: LatexExportOptions
): LatexExportResult {
  const domainPersons = toDomainPersons(persons);
  const allPersonMap = new Map(domainPersons.map(p => [p.id, p]));
  const designSubtreeSet = new Set<string>(options.designSubtreeAnchorIds || []);
  const existingIntroFiles = options.existingIntroFiles || [];
  const existingIntroAnchors = options.existingIntroAnchors || [];

  const tree = buildDescendantTree(domainPersons, options);
  const rootNode = tree.nodesById.get(tree.orderedRootId);
  const rootFullName = rootNode
    ? [rootNode.person.given_name, rootNode.person.surname].filter(Boolean).join(' ') || 'N.N.'
    : 'Stammahn';
  const rootCode = rootNode?.henryCode || options.startCode || '1';
  const rootMeta = (options.rootAncestors || []).find(r => r.person_id === tree.orderedRootId);
  const rootCustomName = (rootMeta?.name || '').trim();
  const rootShortCode = (rootMeta?.short_code || '').trim();
  const rootColor = (rootMeta?.color || '').trim();
  const rootNotes = (rootMeta?.notes || '').trim();
  const usedIntroPaths = new Set<string>();
  const rootIntro = resolveIntroPathForPerson(
    tree.orderedRootId,
    rootCode,
    rootFullName,
    rootCustomName,
    existingIntroFiles,
    usedIntroPaths,
    existingIntroAnchors
  );

  // Prüfen, ob oberhalb des Stammahns Vorfahren existieren
  const ancestorNodes = rootNode
    ? buildAncestorsNodes(rootNode.person, allPersonMap, options.locale, 6)
    : [];
  const hasKnownAncestors = ancestorNodes.length > 0;

  // Generationen-Statistik & Kandidaten-Baum (alle Nachkommen ab Gen. 2 mit Kindern)
  const genStats = new Map<number, { count: number; withChildren: number }>();
  const candidateIdSet = new Set<string>();

  for (const node of tree.nodesById.values()) {
    const st = genStats.get(node.generation) || { count: 0, withChildren: 0 };
    st.count++;
    if (node.childrenIds.length > 0) st.withChildren++;
    genStats.set(node.generation, st);

    if (node.generation >= 2 && node.childrenIds.length > 0) {
      candidateIdSet.add(node.person.id);
    }
  }

  // Zentrale lineage_branches + pro-Buch Ausschlussliste + Rückwärtskompatibilität für direkte Aufrufer
  const definedBranchByAnchor = new Map<string, LineageBranch>();
  for (const br of options.definedBranches || []) {
    if (!br.root_person_id || br.root_person_id === options.rootPersonId) {
      definedBranchByAnchor.set(br.anchor_person_id, br);
    }
  }
  const excludedBranchIdSet = new Set<string>(options.excludedBranchIds || []);

  // Aktive Stamm-Anker bestimmen (ohne deferredSiblingSet!)
  const activeSplitIdSet = new Set<string>();
  if (options.definedBranches !== undefined) {
    for (const anchorId of definedBranchByAnchor.keys()) {
      if (candidateIdSet.has(anchorId) && !excludedBranchIdSet.has(anchorId)) {
        activeSplitIdSet.add(anchorId);
      }
    }
  } else if (options.useManualBranchSelection || options.selectedBranchIds.length > 0) {
    for (const id of options.selectedBranchIds) {
      if (candidateIdSet.has(id) && !excludedBranchIdSet.has(id)) {
        activeSplitIdSet.add(id);
      }
    }
  } else if (options.branchSplitGeneration && options.branchSplitGeneration >= 2) {
    for (const cid of candidateIdSet) {
      const node = tree.nodesById.get(cid);
      if (
        node &&
        (designSubtreeSet.has(cid) || node.generation === options.branchSplitGeneration) &&
        !excludedBranchIdSet.has(cid)
      ) {
        activeSplitIdSet.add(cid);
      }
    }
  }

  // Hilfsfunktion: zählt Einträge im Subtree (vollständig vs. direkt ohne tiefere aktive Splits)
  const countSubtreeEntries = (startId: string, stopAtNestedSplits: boolean): number => {
    let count = 0;
    const seen = new Set<string>();
    const walk = (pid: string, isStart: boolean) => {
      if (seen.has(pid)) return;
      const n = tree.nodesById.get(pid);
      if (!n) return;
      seen.add(pid);
      count++;
      if (!isStart && stopAtNestedSplits && activeSplitIdSet.has(pid)) return;
      for (const c of n.childrenIds) walk(c, false);
    };
    walk(startId, true);
    return count;
  };

  // Kandidaten mit hierarchischer Tiefe und dynamischer Kapitel-Ebene (2 = unter Hauptkapitel, 3 = Unterstamm, ...)
  const allAvailableBranches: DetectedBranchInfo[] = [];

  for (const pid of candidateIdSet) {
    const node = tree.nodesById.get(pid)!;

    // Nächsten Eltern-Kandidaten & Tiefe im Kandidatenbaum bestimmen
    let treeDepth = 0;
    let parentCandidateId: string | null = null;
    let parentBranchId: string | null = null;
    let selectedAncestorCount = 0;

    let cursor = node.parentId;
    const seenAncestors = new Set<string>([pid]);
    while (cursor && !seenAncestors.has(cursor)) {
      seenAncestors.add(cursor);
      if (candidateIdSet.has(cursor)) {
        if (!parentCandidateId) parentCandidateId = cursor;
        treeDepth++;
      }
      if (activeSplitIdSet.has(cursor)) {
        if (!parentBranchId) parentBranchId = cursor;
        selectedAncestorCount++;
      }
      cursor = tree.nodesById.get(cursor)?.parentId || null;
    }

    const code = node.henryCode || node.zweigCode;
    const safeFileCode = sanitizeLatexLabel(code);
    const fullName = [node.person.given_name, node.person.surname].filter(Boolean).join(' ') || 'N.N.';
    const fileSlug = sanitizeLatexFileSlug(node.person.surname || node.person.given_name || safeFileCode);
    const definedBr = definedBranchByAnchor.get(node.person.id);
    const introResolved = resolveIntroPathForPerson(
      node.person.id,
      code,
      fullName,
      definedBr?.name || '',
      existingIntroFiles,
      usedIntroPaths,
      existingIntroAnchors
    );

    allAvailableBranches.push({
      personId: node.person.id,
      safePersonId: introResolved.safePersonId,
      code,
      safeFileCode,
      name: fullName,
      surname: node.person.surname || '',
      givenName: node.person.given_name || '',
      birthDate: node.person.birth_date || '',
      deathDate: node.person.death_date || '',
      generation: node.generation,
      treeDepth,
      parentCandidateId,
      totalDescendantCount: countSubtreeEntries(node.person.id, false),
      directEntryCount: countSubtreeEntries(node.person.id, true),
      // Hauptkapitel (Stammahn) = Ebene 1 -> Stämme direkt darunter = Ebene 2 -> Unterstämme = Ebene 3+
      headingLevel: 2 + selectedAncestorCount,
      parentBranchId,
      fileName: `export/stammbaum/stamm_${safeFileCode}_${fileSlug}.tex`,
      introRelPath: introResolved.relPath,
      introExists: introResolved.exists,
      isDesignSubtree: designSubtreeSet.has(node.person.id),
      customName: definedBr?.name || '',
      shortCode: definedBr?.short_code || '',
      color: definedBr?.color || '',
      notes: definedBr?.notes || '',
      centralBranchId: definedBr?.id,
    });
  }

  allAvailableBranches.sort((a, b) => compareHenryCodes(a.code, b.code));

  const detectedGenerations: GenerationSummary[] = Array.from(genStats.entries())
    .sort((a, b) => a[0] - b[0])
    .map(([generation, s]) => ({
      generation,
      count: s.count,
      branchesWithChildrenCount: s.withChildren,
    }));

  const activeSplitBranches = allAvailableBranches.filter(b => activeSplitIdSet.has(b.personId));
  const branchByPersonId = new Map(activeSplitBranches.map(b => [b.personId, b]));
  const activeSplitRootSet = new Set(activeSplitBranches.map(b => b.personId));

  // Dateien im strikten export/-Ordner generieren
  const files: GeneratedLatexFile[] = [];

  // 1. Konfliktfreies Makro-Paket
  const formatFile = generateFormatFile(options);

  // 2. Optionaler Vorfahren-Block
  const ancestorsFile =
    options.includeAncestorsBlock && hasKnownAncestors
      ? renderAncestorsBlockFile(ancestorNodes, tree.nodesById, options, allPersonMap)
      : null;

  // 3. Hauptkapitel / Vorlauf (Ebene 1)
  const mainDataFile = renderBranchDataFile(
    'export/stammbaum/stamm_hauptstamm.tex',
    activeSplitBranches.length > 0
      ? 'E1 · Hauptstamm / Vorlauf'
      : 'E1 · Hauptstamm (Gesamt)',
    true,
    1,
    undefined,
    rootIntro.relPath,
    rootIntro.exists,
    tree.orderedRootId,
    tree.nodesById,
    activeSplitRootSet,
    branchByPersonId,
    options,
    allPersonMap
  );

  // 4. 100 % generierte Orchestrierung (export/stammfolge.tex)
  const structureFile = generateStructureFile(
    rootNode,
    rootFullName,
    rootCode,
    rootCustomName,
    rootIntro.relPath,
    rootIntro.exists,
    mainDataFile.entryCount,
    ancestorsFile,
    activeSplitBranches,
    options
  );

  files.push(formatFile);
  files.push(structureFile);
  if (ancestorsFile) {
    files.push(ancestorsFile);
  }
  files.push(mainDataFile);

  // 5. Flache Blatt-Dateien für alle gewählten hierarchischen Stämme
  for (const b of activeSplitBranches) {
    const branchFile = renderBranchDataFile(
      b.fileName,
      `E${b.headingLevel} · Stamm [${b.code}] (${b.name})`,
      false,
      b.headingLevel,
      b,
      b.introRelPath,
      b.introExists,
      b.personId,
      tree.nodesById,
      activeSplitRootSet,
      branchByPersonId,
      options,
      allPersonMap
    );
    files.push(branchFile);
  }

  let maxGenerationReached = 0;
  for (const n of tree.nodesById.values()) {
    if (n.generation > maxGenerationReached) {
      maxGenerationReached = n.generation;
    }
  }

  return {
    rootPersonId: tree.orderedRootId,
    rootFullName,
    rootCode,
    rootCustomName,
    rootShortCode,
    rootColor,
    rootNotes,
    rootIntroRelPath: rootIntro.relPath,
    rootIntroExists: rootIntro.exists,
    hasKnownAncestors,
    ancestorsEntryCount: ancestorsFile?.entryCount || 0,
    files,
    totalEntries: tree.nodesById.size,
    maxGenerationReached,
    detectedGenerations,
    allAvailableBranches,
    activeSplitBranches,
  };
}

export const LATEX_SAMPLE_PERSONS: ExportPersonInput[] = [
  {
    id: 'I_SAMPLE_1',
    given_name: 'Johann Henrich',
    surname: 'Froning',
    sex: 'M',
    birth_date: '12.04.1820',
    birth_place: 'Coesfeld',
    death_date: '03.11.1891',
    death_place: 'Münster',
    spouses: [
      {
        id: 'I_SAMPLE_SP1',
        date: '18.05.1845',
        place: 'Coesfeld',
        divorce_date: null,
        is_divorced: false,
      },
      {
        id: 'I_SAMPLE_SP2',
        date: null,
        place: null,
        is_unmarried: true,
        is_separated: true,
        separation_date: '1889',
        divorce_date: null,
        is_divorced: false,
      },
    ],
    parent_ids: [],
    alt_names: [
      {
        id: 'sn1',
        is_primary: true,
        name_type: 'BIRTH',
        given_name: 'Johann Henrich',
        surname: 'Froning',
        nickname: 'Henrich',
      },
      {
        id: 'sn2',
        is_primary: false,
        name_type: 'OTHER',
        type_phrase: 'Hofname',
        surname: 'Schulte',
      },
    ],
    gedcom_extra: {
      OCCU: 'Ackersmann',
      RELI: 'kath.',
      RESI: { PLAC: 'Coesfeld-Stevede' },
      BAPM: { DATE: '14.04.1820', PLAC: 'St. Lamberti' },
      BURI: { DATE: '06.11.1891', PLAC: 'Münster' },
      NOTE: 'Erbte den Hof im Jahr 1848.',
    },
  },
  {
    id: 'I_SAMPLE_SP1',
    given_name: 'Anna Maria',
    surname: 'Meyer',
    sex: 'F',
    birth_date: '02.08.1824',
    birth_place: 'Billerbeck',
    death_date: '19.01.1889',
    death_place: 'Coesfeld',
    spouses: [],
    parent_ids: [],
    alt_names: [
      {
        id: 'sn_sp1_b',
        is_primary: false,
        name_type: 'BIRTH',
        given_name: 'Anna Maria',
        surname: 'Meyer',
      },
      {
        id: 'sn_sp1_m',
        is_primary: false,
        name_type: 'MARRIED',
        given_name: 'Anna Maria',
        surname: 'Froning-Meyer',
      },
    ],
    gedcom_extra: {},
  },
  {
    id: 'I_SAMPLE_SP2',
    given_name: 'Elisabeth',
    surname: 'Becker',
    sex: 'F',
    birth_date: '10.05.1838',
    birth_place: 'Dülmen',
    death_date: '04.03.1905',
    death_place: 'Coesfeld',
    spouses: [],
    parent_ids: [],
    alt_names: [
      {
        id: 'sn_sp2_n',
        is_primary: true,
        given_name: 'Elisabeth',
        surname: 'Becker',
        nickname: 'Lisbeth',
      },
    ],
    gedcom_extra: {},
  },
  {
    id: 'I_SAMPLE_2',
    given_name: 'Bernard Heinrich',
    surname: 'Froning',
    sex: 'M',
    birth_date: '15.03.1846',
    birth_place: 'Coesfeld',
    death_date: '22.09.1912',
    death_place: 'Dülmen',
    spouses: [],
    parent_ids: ['I_SAMPLE_1', 'I_SAMPLE_SP1'],
    gedcom_extra: {
      OCCU: 'Schmiedemeister',
      RELI: 'kath.',
      RESI: { PLAC: 'Dülmen' },
    },
  },
];

export function generateSampleLatexPreview(
  template: LatexTemplateConfig,
  locale: SupportedLocale = 'de',
  dateFormat?: DateFormatOption
): { texContent: string; previewHtml: string } {
  const res = generateLatexExport(LATEX_SAMPLE_PERSONS, {
    rootPersonId: 'I_SAMPLE_1',
    startCode: '1',
    lineagePolicy: 'patrilinear',
    rootAncestors: [
      {
        person_id: 'I_SAMPLE_1',
        starting_code: '1',
        given_name: 'Johann Henrich',
        surname: 'Froning',
        name: 'Hauptstamm Froning',
        short_code: 'HF',
      },
    ],
    maxGenerations: 5,
    includeAncestorsBlock: false,
    selectedBranchIds: [],
    useManualBranchSelection: true,
    template,
    locale,
    dateFormat,
  });

  const mainFile = res.files.find(f => f.isMainFile) || res.files[0];
  return {
    texContent: mainFile?.texContent || '',
    previewHtml: mainFile?.previewHtml || '',
  };
}
