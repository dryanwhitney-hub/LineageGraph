import type { Person, PersonNameDto } from '../../composables/usePersons';
import type { SupportedLocale } from '../../locales/registry';
import { escapeHtmlText, escapeLatexText, escapeMakeIndexArg } from '../../utils/latexAst';

export type NameStyleMode = 'surname_first' | 'given_first' | 'surname_smallcaps';

export interface NormalizedMarriedName {
  surname: string;
  surnamePrefix: string | null;
  displayPlain: string;
}

export interface NormalizedPersonNames {
  birthGiven: string | null;
  birthSurname: string | null;
  surnamePrefix: string | null;
  nickname: string | null;
  genanntName: string | null;
  marriedNames: NormalizedMarriedName[];
  hasExplicitBirthName: boolean;
}

export interface FormattedNamePair {
  latex: string;
  html: string;
  plain: string;
}

const UNKNOWN_NAME_RE = /^(?:n\.?\s*n\.?|\?+|unbekannt|unknown|inconnu|desconhecido)$/i;

/**
 * Normalizes empty strings and N.N./NN/? placeholders to null.
 */
export function normalizeNameToken(raw?: string | null): string | null {
  if (!raw) return null;
  const trimmed = raw.trim().replace(/\s+/g, ' ');
  if (!trimmed || UNKNOWN_NAME_RE.test(trimmed)) return null;
  return trimmed;
}

function parseGedcomFullValue(fullValue?: string | null): { given: string | null; surname: string | null } {
  if (!fullValue) return { given: null, surname: null };
  const trimmed = fullValue.trim();
  if (!trimmed) return { given: null, surname: null };
  if (trimmed.includes('/')) {
    const parts = trimmed.split('/');
    return {
      given: normalizeNameToken(parts[0]),
      surname: normalizeNameToken(parts[1]),
    };
  }
  return { given: null, surname: normalizeNameToken(trimmed) };
}

function stripLeadingSpfx(surname: string | null, spfx: string | null): string | null {
  if (!surname || !spfx) return surname;
  const prefixWithSpace = `${spfx.toLowerCase()} `;
  if (surname.toLowerCase().startsWith(prefixWithSpace)) {
    const rest = surname.slice(spfx.length).trim();
    return rest ? rest : surname;
  }
  return surname;
}

function combineSpfxSurnamePlain(spfx: string | null, surname: string | null): string | null {
  if (!surname) return null;
  return spfx ? `${spfx} ${surname}` : surname;
}

function extractAltParts(dto: PersonNameDto): {
  type: string;
  phrase: string;
  given: string | null;
  surname: string | null;
  spfx: string | null;
  nick: string | null;
} {
  const type = (dto.name_type || '').trim().toUpperCase();
  const phrase = (dto.type_phrase || '').trim();
  const spfx = normalizeNameToken(dto.surname_prefix);
  const parsed = parseGedcomFullValue(dto.full_value);
  const given = normalizeNameToken(dto.given_name) ?? parsed.given;
  const rawSurname = normalizeNameToken(dto.surname) ?? parsed.surname;
  const surname = stripLeadingSpfx(rawSurname, spfx);
  const nick = normalizeNameToken(dto.nickname);
  return { type, phrase, given, surname, spfx, nick };
}

/**
 * Normalizes a person's primary fields and alt_names (person_names rows) into a canonical
 * genealogical name structure: birthName (anchor), marriedNames (deduplicated), genanntName, SPFX, NICK.
 */
export function normalizePersonNames(person: Pick<Person, 'given_name' | 'surname' | 'alt_names'>): NormalizedPersonNames {
  const altList = Array.isArray(person.alt_names) ? person.alt_names : [];
  const parsedAlts = altList.map(dto => ({ dto, ...extractAltParts(dto) }));

  const primaryAlt = parsedAlts.find(a => a.dto.is_primary) || null;
  const birthAlt = parsedAlts.find(a => a.type === 'BIRTH') || null;
  const maidenAlt = parsedAlts.find(a => a.type === 'MAIDEN') || null;
  const anchorAlt = birthAlt || maidenAlt || primaryAlt;

  const hasExplicitBirthName = Boolean(birthAlt || maidenAlt);

  const primarySpfx = primaryAlt?.spfx ?? null;
  const spfx = anchorAlt?.spfx ?? primarySpfx ?? null;

  const primaryGiven = normalizeNameToken(person.given_name) ?? primaryAlt?.given ?? null;
  const primarySurnameRaw = normalizeNameToken(person.surname) ?? primaryAlt?.surname ?? null;
  const primarySurname = stripLeadingSpfx(primarySurnameRaw, primarySpfx ?? spfx);

  const birthGiven = anchorAlt?.given ?? primaryGiven;
  const birthSurname = anchorAlt?.surname ?? primarySurname;

  const nickname =
    anchorAlt?.nick ??
    primaryAlt?.nick ??
    parsedAlts.find(a => Boolean(a.nick))?.nick ??
    null;

  // Genanntname / Hofname: TYPE OTHER + PHRASE Hofname/Genanntname, or TYPE AKA
  const genanntEntry =
    parsedAlts.find(
      a =>
        (a.type === 'OTHER' && /(?:hofname|genannt)/i.test(a.phrase)) ||
        a.type === 'AKA'
    ) || null;
  let genanntName: string | null = null;
  if (genanntEntry) {
    const rawGenannt =
      genanntEntry.surname ||
      normalizeNameToken((genanntEntry.dto.full_value || '').replace(/\//g, '')) ||
      genanntEntry.given;
    if (rawGenannt) {
      genanntName = rawGenannt.replace(/^(?:gen\.?|genannt|hofname:?)\s+/i, '').trim() || rawGenannt;
    }
  }

  // Married names (deduplicated, excluding birth surname)
  const birthKey = (combineSpfxSurnamePlain(spfx, birthSurname) || '').toLowerCase();
  const seenMarried = new Set<string>();
  const marriedNames: NormalizedMarriedName[] = [];

  const addMarriedCandidate = (mSurname: string | null, mSpfx: string | null) => {
    const cleanSurn = stripLeadingSpfx(mSurname, mSpfx);
    if (!cleanSurn) return;
    const displayPlain = combineSpfxSurnamePlain(mSpfx, cleanSurn)!;
    const key = displayPlain.toLowerCase();
    if (!key || key === birthKey || seenMarried.has(key)) return;
    seenMarried.add(key);
    marriedNames.push({
      surname: cleanSurn,
      surnamePrefix: mSpfx,
      displayPlain,
    });
  };

  for (const a of parsedAlts) {
    if (a.type === 'MARRIED') {
      addMarriedCandidate(a.surname, a.spfx);
    }
  }

  // If birth name came from explicit BIRTH/MAIDEN and primary surname differs, primary surname is also a married name
  if (hasExplicitBirthName && primarySurname) {
    const primaryIsAkaOrOther = primaryAlt && (primaryAlt.type === 'AKA' || primaryAlt.type === 'OTHER');
    if (!primaryIsAkaOrOther) {
      addMarriedCandidate(primarySurname, primarySpfx);
    }
  }

  return {
    birthGiven,
    birthSurname,
    surnamePrefix: spfx,
    nickname,
    genanntName,
    marriedNames,
    hasExplicitBirthName,
  };
}

function escapeRegExp(s: string): string {
  return s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

function formatQuotedNickLatex(nick: string, locale: SupportedLocale): string {
  const esc = escapeLatexText(nick);
  if (locale === 'fr') return `\\textmd{(\\guillemotleft~${esc}~\\guillemotright)}`;
  if (locale === 'en' || locale === 'pt') return `\\textmd{(\\textquotedblleft ${esc}\\textquotedblright)}`;
  return `\\textmd{(\\quotedblbase ${esc}\\textquotedblleft)}`;
}

function formatQuotedNickHtml(nick: string, locale: SupportedLocale): string {
  const esc = escapeHtmlText(nick);
  const inner =
    locale === 'fr' ? `(« ${esc} »)` : locale === 'en' || locale === 'pt' ? `(“${esc}”)` : `(„${esc}“)`;
  return `<span class="preview-alt-name">${inner}</span>`;
}

/**
 * Formats given name + optional NICK:
 * - If NICK is a word-boundary match inside GIVN: italicizes the call name (\textit{...} / <em>...</em>)
 * - Otherwise: appends standalone nickname in localized quotes (e.g. („Lisbeth“))
 */
export function formatGivenWithNick(
  given: string | null,
  nick: string | null,
  locale: SupportedLocale,
  boldWrapper: boolean
): FormattedNamePair {
  if (!given && !nick) {
    return { latex: '?', html: '?', plain: '?' };
  }
  if (!given && nick) {
    const qLatex = formatQuotedNickLatex(nick, locale);
    const qHtml = formatQuotedNickHtml(nick, locale);
    return {
      latex: `? ${qLatex}`,
      html: `? ${qHtml}`,
      plain: `? (${nick})`,
    };
  }

  const g = given!;
  if (nick) {
    // Unicode-aware word boundary check around nick inside given name
    const rx = new RegExp(`(^|[^\\p{L}\\p{N}])(${escapeRegExp(nick)})(?=$|[^\\p{L}\\p{N}])`, 'iu');
    const match = rx.exec(g);
    if (match) {
      const startIdx = match.index + match[1].length;
      const matchedText = match[2];
      const before = g.slice(0, startIdx);
      const after = g.slice(startIdx + matchedText.length);
      const innerLatex = `${escapeLatexText(before)}\\textit{${escapeLatexText(matchedText)}}${escapeLatexText(after)}`;
      const innerHtml = `${escapeHtmlText(before)}<em>${escapeHtmlText(matchedText)}</em>${escapeHtmlText(after)}`;
      return {
        latex: boldWrapper ? `\\textbf{${innerLatex}}` : innerLatex,
        html: boldWrapper ? `<strong>${innerHtml}</strong>` : innerHtml,
        plain: g,
      };
    }

    // Standalone nickname -> append in quotes outside bold wrapper
    const baseLatex = boldWrapper ? `\\textbf{${escapeLatexText(g)}}` : escapeLatexText(g);
    const baseHtml = boldWrapper ? `<strong>${escapeHtmlText(g)}</strong>` : escapeHtmlText(g);
    return {
      latex: `${baseLatex} ${formatQuotedNickLatex(nick, locale)}`,
      html: `${baseHtml} ${formatQuotedNickHtml(nick, locale)}`,
      plain: `${g} (${nick})`,
    };
  }

  return {
    latex: boldWrapper ? `\\textbf{${escapeLatexText(g)}}` : escapeLatexText(g),
    html: boldWrapper ? `<strong>${escapeHtmlText(g)}</strong>` : escapeHtmlText(g),
    plain: g,
  };
}

function formatSurnamePart(
  surname: string | null,
  spfx: string | null,
  genanntName: string | null,
  smallCaps: boolean,
  locale: SupportedLocale
): FormattedNamePair {
  const genAbbr =
    locale === 'en' ? 'aka' : locale === 'fr' ? 'dit' : locale === 'pt' ? 'alc.' : 'gen.';

  if (!surname && !genanntName) {
    return { latex: '?', html: '?', plain: '?' };
  }

  const formatCore = (surn: string): { latex: string; html: string } => {
    const escL = escapeLatexText(surn);
    const escH = escapeHtmlText(surn);
    if (smallCaps) {
      return {
        latex: `\\textmd{\\textsc{${escL}}}`,
        html: `<span class="preview-smallcaps">${escH}</span>`,
      };
    }
    return { latex: escL, html: escH };
  };

  let latexParts: string[] = [];
  let htmlParts: string[] = [];
  let plainParts: string[] = [];

  if (surname) {
    const core = formatCore(surname);
    if (spfx) {
      const spfxL = smallCaps ? `\\textmd{${escapeLatexText(spfx)}}` : escapeLatexText(spfx);
      const spfxH = `<span class="preview-spfx">${escapeHtmlText(spfx)}</span>`;
      latexParts.push(`${spfxL} ${core.latex}`);
      htmlParts.push(`${spfxH} ${core.html}`);
      plainParts.push(`${spfx} ${surname}`);
    } else {
      latexParts.push(core.latex);
      htmlParts.push(core.html);
      plainParts.push(surname);
    }
  } else {
    latexParts.push('?');
    htmlParts.push('?');
    plainParts.push('?');
  }

  if (genanntName) {
    const gCore = formatCore(genanntName);
    const genPrefixL = smallCaps ? `\\textmd{${escapeLatexText(genAbbr)}}` : escapeLatexText(genAbbr);
    const genPrefixH = smallCaps
      ? `<span class="preview-spfx">${escapeHtmlText(genAbbr)}</span>`
      : escapeHtmlText(genAbbr);
    latexParts.push(`${genPrefixL} ${gCore.latex}`);
    htmlParts.push(`${genPrefixH} ${gCore.html}`);
    plainParts.push(`${genAbbr} ${genanntName}`);
  }

  return {
    latex: latexParts.join(' '),
    html: htmlParts.join(' '),
    plain: plainParts.join(' '),
  };
}

function getLocaleNameLabels(locale: SupportedLocale) {
  if (locale === 'en') {
    return {
      marriedNamePrefix: 'married name:',
      marriedShort: 'm.',
      divorcedShort: 'div.',
      widowedShort: 'wid.',
      keepsBirthName: 'keeps birth name',
      unknownIndex: 'Unknown',
      bornShort: 'née',
    };
  }
  if (locale === 'fr') {
    return {
      marriedNamePrefix: 'nom d’épouse :',
      marriedShort: 'ép.',
      divorcedShort: 'div.',
      widowedShort: 'veuf/veuve',
      keepsBirthName: 'conserve son nom de naissance',
      unknownIndex: 'Inconnu',
      bornShort: 'né(e)',
    };
  }
  if (locale === 'pt') {
    return {
      marriedNamePrefix: 'nome de casada:',
      marriedShort: 'cas.',
      divorcedShort: 'div.',
      widowedShort: 'viúv.',
      keepsBirthName: 'mantém nome de nascimento',
      unknownIndex: 'Desconhecido',
      bornShort: 'nasc.',
    };
  }
  return {
    marriedNamePrefix: 'Ehename:',
    marriedShort: 'verh.',
    divorcedShort: 'gesch.',
    widowedShort: 'verw.',
    keepsBirthName: 'behält Geburtsnamen',
    unknownIndex: 'Unbekannt',
    bornShort: 'geb.',
  };
}

/**
 * Context A: Main person entry name formatting (birth name + SPFX + NICK + genanntName + A1/A2/A3 married name suffix).
 */
export function formatMainPersonName(
  person: Pick<Person, 'given_name' | 'surname' | 'alt_names'>,
  options: {
    nameStyle: NameStyleMode;
    showAlternateNames: boolean;
    locale: SupportedLocale;
  }
): {
  full: FormattedNamePair;
  surnameDisplay: FormattedNamePair;
  givenDisplay: FormattedNamePair;
  marriedNote: FormattedNamePair;
  normalized: NormalizedPersonNames;
} {
  const norm = normalizePersonNames(person);
  const smallCaps = options.nameStyle === 'surname_smallcaps';
  const labels = getLocaleNameLabels(options.locale);

  const surnameDisplay = formatSurnamePart(
    norm.birthSurname,
    norm.surnamePrefix,
    options.showAlternateNames ? norm.genanntName : null,
    smallCaps,
    options.locale
  );

  // In main entry, \genealogieEintrag wraps slot #4 in \textbf{#4}, so we don't nest \textbf around given
  const givenDisplay = formatGivenWithNick(
    norm.birthGiven,
    options.showAlternateNames ? norm.nickname : null,
    options.locale,
    false
  );

  let marriedNote: FormattedNamePair = { latex: '', html: '', plain: '' };
  if (options.showAlternateNames && norm.marriedNames.length > 0) {
    if (norm.marriedNames.length === 1) {
      const m = norm.marriedNames[0];
      const mFmt = formatSurnamePart(m.surname, m.surnamePrefix, null, smallCaps, options.locale);
      marriedNote = {
        latex: `\\textmd{(${escapeLatexText(labels.marriedNamePrefix)} ${mFmt.latex})}`,
        html: `<span class="preview-alt-name">(${escapeHtmlText(labels.marriedNamePrefix)} ${mFmt.html})</span>`,
        plain: `(${labels.marriedNamePrefix} ${mFmt.plain})`,
      };
    } else {
      const partsL = norm.marriedNames.map(m => {
        const mFmt = formatSurnamePart(m.surname, m.surnamePrefix, null, smallCaps, options.locale);
        return `${escapeLatexText(labels.marriedShort)} ${mFmt.latex}`;
      });
      const partsH = norm.marriedNames.map(m => {
        const mFmt = formatSurnamePart(m.surname, m.surnamePrefix, null, smallCaps, options.locale);
        return `${escapeHtmlText(labels.marriedShort)} ${mFmt.html}`;
      });
      const partsP = norm.marriedNames.map(m => `${labels.marriedShort} ${m.displayPlain}`);
      marriedNote = {
        latex: `\\textmd{(${partsL.join(', ')})}`,
        html: `<span class="preview-alt-name">(${partsH.join(', ')})</span>`,
        plain: `(${partsP.join(', ')})`,
      };
    }
  }

  let fullLatex = '';
  let fullHtml = '';
  let fullPlain = '';

  if (options.nameStyle === 'given_first') {
    if (norm.birthGiven || norm.nickname) {
      fullLatex = `${givenDisplay.latex} ${surnameDisplay.latex}`;
      fullHtml = `${givenDisplay.html} ${surnameDisplay.html}`;
      fullPlain = `${givenDisplay.plain} ${surnameDisplay.plain}`;
    } else {
      fullLatex = surnameDisplay.latex;
      fullHtml = surnameDisplay.html;
      fullPlain = surnameDisplay.plain;
    }
  } else {
    if (norm.birthGiven || norm.nickname) {
      fullLatex = `${surnameDisplay.latex}, ${givenDisplay.latex}`;
      fullHtml = `${surnameDisplay.html}, ${givenDisplay.html}`;
      fullPlain = `${surnameDisplay.plain}, ${givenDisplay.plain}`;
    } else {
      fullLatex = surnameDisplay.latex;
      fullHtml = surnameDisplay.html;
      fullPlain = surnameDisplay.plain;
    }
  }

  if (marriedNote.latex) {
    fullLatex = `${fullLatex} ${marriedNote.latex}`;
    fullHtml = `${fullHtml} ${marriedNote.html}`;
    fullPlain = `${fullPlain} ${marriedNote.plain}`;
  }

  return {
    full: { latex: fullLatex, html: fullHtml, plain: fullPlain },
    surnameDisplay,
    givenDisplay,
    marriedNote,
    normalized: norm,
  };
}

function extractYearNumber(dateStr?: string | null): number | null {
  if (!dateStr) return null;
  const m = String(dateStr).match(/\b(1\d{3}|20\d{2})\b/);
  return m ? parseInt(m[1], 10) : null;
}

/**
 * Context B: Spouse partner name formatting (always birth name + bundled B1–B4 parenthetical notes).
 */
export function formatSpousePartnerName(
  spPerson: Person | undefined,
  mainPerson: Person,
  currentLink: Person['spouses'][number],
  allPersonMap: Map<string, Person>,
  options: {
    nameStyle: NameStyleMode;
    showAlternateNames: boolean;
    explicitNameMode: boolean;
    locale: SupportedLocale;
  }
): {
  full: FormattedNamePair;
  givenDisplay: FormattedNamePair;
  surnameDisplay: FormattedNamePair;
  altNote: FormattedNamePair;
  normalized: NormalizedPersonNames | null;
} {
  if (!spPerson) {
    return {
      full: { latex: '?', html: '?', plain: '?' },
      givenDisplay: { latex: '?', html: '?', plain: '?' },
      surnameDisplay: { latex: '?', html: '?', plain: '?' },
      altNote: { latex: '', html: '', plain: '' },
      normalized: null,
    };
  }

  const norm = normalizePersonNames(spPerson);
  const mainNorm = normalizePersonNames(mainPerson);
  const smallCaps = options.nameStyle === 'surname_smallcaps';
  const labels = getLocaleNameLabels(options.locale);

  const givenDisplay = formatGivenWithNick(
    norm.birthGiven,
    options.showAlternateNames ? norm.nickname : null,
    options.locale,
    true
  );
  const surnameDisplay = formatSurnamePart(
    norm.birthSurname,
    norm.surnamePrefix,
    options.showAlternateNames ? norm.genanntName : null,
    smallCaps,
    options.locale
  );

  const notePartsLatex: string[] = [];
  const notePartsHtml: string[] = [];
  const notePartsPlain: string[] = [];

  if (options.showAlternateNames) {
    const mainSurnamePlain = combineSpfxSurnamePlain(mainNorm.surnamePrefix, mainNorm.birthSurname);
    const mainSurnameKey = (mainSurnamePlain || '').toLowerCase();
    const birthSurnameKey = (combineSpfxSurnamePlain(norm.surnamePrefix, norm.birthSurname) || '').toLowerCase();
    const coveredKeys = new Set<string>();

    // B1: Prior marriage from earlier FAM on spPerson.spouses
    const spSpouses = spPerson.spouses || [];
    const currentYear = extractYearNumber(currentLink.date);
    const currentIdxInSp = spSpouses.findIndex(s => s.id === mainPerson.id);

    for (let i = 0; i < spSpouses.length; i++) {
      const otherLink = spSpouses[i];
      if (otherLink.id === mainPerson.id || otherLink.is_unmarried) continue;
      const otherYear = extractYearNumber(otherLink.date);
      const isPrior =
        (otherYear !== null && currentYear !== null && otherYear < currentYear) ||
        (otherYear !== null && currentYear === null && (currentIdxInSp === -1 || i < currentIdxInSp)) ||
        (otherYear === null && currentIdxInSp > 0 && i < currentIdxInSp);
      if (!isPrior) continue;

      const priorPartner = allPersonMap.get(otherLink.id);
      const priorNorm = priorPartner ? normalizePersonNames(priorPartner) : null;
      const priorSurn = priorNorm?.birthSurname || null;
      const priorSpfx = priorNorm?.surnamePrefix || null;
      if (!priorSurn) continue;

      const priorPlain = combineSpfxSurnamePlain(priorSpfx, priorSurn)!;
      const priorKey = priorPlain.toLowerCase();
      if (priorKey === birthSurnameKey || coveredKeys.has(priorKey)) continue;
      coveredKeys.add(priorKey);

      const priorLabel = otherLink.is_divorced ? labels.divorcedShort : labels.widowedShort;
      const priorFmt = formatSurnamePart(priorSurn, priorSpfx, null, smallCaps, options.locale);
      notePartsLatex.push(`${escapeLatexText(priorLabel)} ${priorFmt.latex}`);
      notePartsHtml.push(`${escapeHtmlText(priorLabel)} ${priorFmt.html}`);
      notePartsPlain.push(`${priorLabel} ${priorFmt.plain}`);
    }

    // B2 & B3: Married names of spPerson
    let hasMainSurnameAsMarried = false;
    for (const m of norm.marriedNames) {
      const mKey = m.displayPlain.toLowerCase();
      if (coveredKeys.has(mKey)) continue;
      if (mainSurnameKey && mKey === mainSurnameKey) {
        hasMainSurnameAsMarried = true;
        // B2: Classic adoption of main person's surname -> only in explicitNameMode
        if (options.explicitNameMode) {
          const mFmt = formatSurnamePart(m.surname, m.surnamePrefix, null, smallCaps, options.locale);
          notePartsLatex.push(`${escapeLatexText(labels.marriedShort)} ${mFmt.latex}`);
          notePartsHtml.push(`${escapeHtmlText(labels.marriedShort)} ${mFmt.html}`);
          notePartsPlain.push(`${labels.marriedShort} ${mFmt.plain}`);
        }
      } else {
        // B3: Double name or deviating married name -> ALWAYS show
        const mFmt = formatSurnamePart(m.surname, m.surnamePrefix, null, smallCaps, options.locale);
        notePartsLatex.push(`${escapeLatexText(labels.marriedNamePrefix)} ${mFmt.latex}`);
        notePartsHtml.push(`${escapeHtmlText(labels.marriedNamePrefix)} ${mFmt.html}`);
        notePartsPlain.push(`${labels.marriedNamePrefix} ${mFmt.plain}`);
      }
    }

    // B4: Modern kept birth name from 1976 onward -> only in explicitNameMode with explicit BIRTH/MAIDEN
    if (
      options.explicitNameMode &&
      !currentLink.is_unmarried &&
      currentYear !== null &&
      currentYear >= 1976 &&
      norm.hasExplicitBirthName &&
      !hasMainSurnameAsMarried &&
      norm.marriedNames.length === 0 &&
      birthSurnameKey &&
      birthSurnameKey !== mainSurnameKey
    ) {
      notePartsLatex.push(escapeLatexText(labels.keepsBirthName));
      notePartsHtml.push(escapeHtmlText(labels.keepsBirthName));
      notePartsPlain.push(labels.keepsBirthName);
    }
  }

  const altNote: FormattedNamePair =
    notePartsLatex.length > 0
      ? {
          latex: `\\textmd{(${notePartsLatex.join(', ')})}`,
          html: `<span class="preview-alt-name">(${notePartsHtml.join(', ')})</span>`,
          plain: `(${notePartsPlain.join(', ')})`,
        }
      : { latex: '', html: '', plain: '' };

  let fullLatex = '';
  let fullHtml = '';
  let fullPlain = '';

  if (norm.birthGiven || norm.nickname) {
    const surnBoldL = smallCaps ? surnameDisplay.latex : `\\textbf{${surnameDisplay.latex}}`;
    const surnBoldH = smallCaps ? surnameDisplay.html : `<strong>${surnameDisplay.html}</strong>`;
    fullLatex = `${givenDisplay.latex} ${surnBoldL}`;
    fullHtml = `${givenDisplay.html} ${surnBoldH}`;
    fullPlain = `${givenDisplay.plain} ${surnameDisplay.plain}`;
  } else {
    fullLatex = smallCaps ? surnameDisplay.latex : `\\textbf{${surnameDisplay.latex}}`;
    fullHtml = smallCaps ? surnameDisplay.html : `<strong>${surnameDisplay.html}</strong>`;
    fullPlain = surnameDisplay.plain;
  }

  if (altNote.latex) {
    fullLatex = `${fullLatex} ${altNote.latex}`;
    fullHtml = `${fullHtml} ${altNote.html}`;
    fullPlain = `${fullPlain} ${altNote.plain}`;
  }

  return {
    full: { latex: fullLatex, html: fullHtml, plain: fullPlain },
    givenDisplay,
    surnameDisplay,
    altNote,
    normalized: norm,
  };
}

/**
 * Context C: Parent hint name formatting (always birth name, no married names, no index tags).
 */
export function formatParentNameForHint(person: Person | undefined): string {
  if (!person) return '?';
  const norm = normalizePersonNames(person);
  const surnamePart = combineSpfxSurnamePlain(norm.surnamePrefix, norm.birthSurname);
  const parts = [norm.birthGiven, surnamePart].filter(Boolean) as string[];
  return parts.length > 0 ? parts.join(' ') : '?';
}

/**
 * DIN 5007 Variant 2 sort key normalization (ä→ae, ö→oe, ü→ue, ß→ss, diacritics stripped).
 */
export function toDin5007SortKey(input: string): string {
  return input
    .trim()
    .toLowerCase()
    .replace(/ä/g, 'ae')
    .replace(/ö/g, 'oe')
    .replace(/ü/g, 'ue')
    .replace(/ß/g, 'ss')
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/[@!"|]/g, '')
    .replace(/\s+/g, ' ')
    .trim();
}

function readEarliestTagYear(person: Person, tags: string[]): number | null {
  const extra = person.gedcom_extra || {};
  for (const tag of tags) {
    const val = extra[tag];
    if (!val) continue;
    const raw = typeof val === 'string' ? val : typeof val === 'object' ? val.DATE || val.value || '' : '';
    const yr = extractYearNumber(raw);
    if (yr !== null) return yr;
  }
  return null;
}

/**
 * Resolves a 4-digit DIN-5007 index year: birth -> baptism -> earliest marriage - 25 -> 9999.
 */
export function resolvePersonIndexYear(person: Person): { sortYear: string; displayYear: string } {
  const birthYr = extractYearNumber(person.birth_date);
  if (birthYr !== null) {
    const s = String(birthYr).padStart(4, '0');
    return { sortYear: s, displayYear: `(* ${birthYr})` };
  }
  const bapYr = readEarliestTagYear(person, ['BAPM', 'CHR']);
  if (bapYr !== null) {
    const s = String(bapYr).padStart(4, '0');
    return { sortYear: s, displayYear: `(~ ${bapYr})` };
  }
  let earliestMarr: number | null = null;
  for (const sp of person.spouses || []) {
    if (sp.is_unmarried) continue;
    const my = extractYearNumber(sp.date);
    if (my !== null && (earliestMarr === null || my < earliestMarr)) {
      earliestMarr = my;
    }
  }
  if (earliestMarr !== null) {
    const est = Math.max(0, earliestMarr - 25);
    return { sortYear: String(est).padStart(4, '0'), displayYear: '' };
  }
  return { sortYear: '9999', displayYear: '' };
}

function buildSingleDinIndexEntry(
  surname: string | null,
  spfx: string | null,
  given: string | null,
  sortYear: string,
  displayYear: string,
  extraDisplayNote: string,
  locale: SupportedLocale
): string {
  const labels = getLocaleNameLabels(locale);

  const surnameSort = surname ? toDin5007SortKey(surname) : 'zzz_unknown';
  const surnameDisp = surname ? escapeMakeIndexArg(surname) : escapeMakeIndexArg(labels.unknownIndex);

  const givenBase = given || '?';
  const givenWithSpfxPlain = spfx ? `${givenBase} ${spfx}` : givenBase;
  const givenSortBase = given ? toDin5007SortKey(givenWithSpfxPlain) : 'zzz_unknown';
  const givenSort = `${givenSortBase} ${sortYear}`.trim();

  const dispParts = [escapeMakeIndexArg(givenWithSpfxPlain)];
  if (extraDisplayNote) {
    dispParts.push(escapeMakeIndexArg(extraDisplayNote));
  }
  if (displayYear) {
    dispParts.push(escapeMakeIndexArg(displayYear));
  }
  const givenDisp = dispParts.join(' ');

  return `\\lgIndexPerson{${surnameSort}@${surnameDisp}!${givenSort}@${givenDisp}}`;
}

/**
 * Generates DIN 5007 Variant 2 hierarchical \lgIndexPerson{...} commands for a person:
 * - Primary entry under birth surname (SPFX placed after given name, unknown -> zzz_unknown / Unbekannt)
 * - Double indexing under each deviating married surname
 */
export function buildDin5007PersonIndexCommands(
  person: Person,
  locale: SupportedLocale
): string[] {
  const norm = normalizePersonNames(person);
  const { sortYear, displayYear } = resolvePersonIndexYear(person);
  const labels = getLocaleNameLabels(locale);

  const cmds: string[] = [];
  const seen = new Set<string>();
  const pushUnique = (cmd: string) => {
    if (!seen.has(cmd)) {
      seen.add(cmd);
      cmds.push(cmd);
    }
  };

  // 1. Primary entry under birth name
  pushUnique(
    buildSingleDinIndexEntry(
      norm.birthSurname,
      norm.surnamePrefix,
      norm.birthGiven,
      sortYear,
      displayYear,
      '',
      locale
    )
  );

  // 2. Double indexing under each deviating married surname
  const birthRefPlain = combineSpfxSurnamePlain(norm.surnamePrefix, norm.birthSurname);
  const birthNote = birthRefPlain ? `(${labels.bornShort} ${birthRefPlain})` : '';
  for (const m of norm.marriedNames) {
    pushUnique(
      buildSingleDinIndexEntry(
        m.surname,
        m.surnamePrefix,
        norm.birthGiven,
        sortYear,
        displayYear,
        birthNote,
        locale
      )
    );
  }

  return cmds;
}
