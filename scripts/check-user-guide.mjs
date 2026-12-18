import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { Marked } from 'marked';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const ROOT_DIR = path.resolve(__dirname, '..');
const GUIDE_DIR = path.join(ROOT_DIR, 'docs', 'user-guide');
const REGISTRY_FILE = path.join(ROOT_DIR, 'src', 'locales', 'registry.ts');
const REFERENCE_LOCALE = 'de';
const REQUIRED_LOCALES = ['de', 'en'];
const GUIDE_FILENAME_RE = /^USER_GUIDE\.([a-zA-Z-]+)\.md$/;

function readRegisteredLocales() {
  if (!fs.existsSync(REGISTRY_FILE)) return [];
  const content = fs.readFileSync(REGISTRY_FILE, 'utf8');
  const codes = [];
  const regex = /code:\s*['"]([a-zA-Z-]+)['"]/g;
  let match;
  while ((match = regex.exec(content)) !== null) {
    codes.push(match[1].toLowerCase());
  }
  return codes;
}

const HTML_UNESCAPE_MAP = {
  '&amp;': '&',
  '&lt;': '<',
  '&gt;': '>',
  '&quot;': '"',
  '&#39;': "'",
};

function stripHtmlTags(text) {
  let current = text;
  let previous;
  do {
    previous = current;
    current = current.replace(/<[^>]*>/g, '');
  } while (current !== previous);
  return current;
}

function unescapeHtmlEntities(text) {
  return text.replace(/&(?:amp|lt|gt|quot|#39);/g, (entity) => HTML_UNESCAPE_MAP[entity]);
}

function githubSlug(rawText, seen) {
  const plain = unescapeHtmlEntities(stripHtmlTags(rawText))
    .trim()
    .toLowerCase();

  let slug = plain
    .replace(/[^\p{L}\p{N} -]/gu, '')
    .replace(/ /g, '-');

  if (!slug) {
    slug = 'section';
  }

  const count = seen.get(slug) ?? 0;
  seen.set(slug, count + 1);
  return count === 0 ? slug : `${slug}-${count}`;
}

function analyzeGuideFile(filePath) {
  const raw = fs.readFileSync(filePath, 'utf8');
  const seenSlugs = new Map();
  const headings = [];
  const sectionNumbers = new Set();

  const marked = new Marked({ gfm: true, breaks: false });
  marked.use({
    renderer: {
      heading({ tokens, depth }) {
        const renderedInline = this.parser.parseInline(tokens);
        const cleanText = stripHtmlTags(renderedInline).trim();
        const id = githubSlug(cleanText, seenSlugs);
        headings.push({ depth, text: cleanText, id });

        const secMatch = cleanText.match(/^(?:(\d+(?:\.\d+)*)|([A-Z]\.\d+))\b/);
        if (secMatch) {
          sectionNumbers.add(secMatch[1] || secMatch[2]);
        }

        return `<h${depth} id="${id}">${renderedInline}</h${depth}>\n`;
      },
    },
  });

  const html = marked.parse(raw);
  if (typeof html !== 'string') {
    throw new Error(`Unerwartete asynchrone Ausgabe für ${path.basename(filePath)}`);
  }

  const allIds = new Set();
  const glossaryIds = new Set();
  for (const match of html.matchAll(/\bid="([^"]+)"/g)) {
    allIds.add(match[1]);
    if (match[1].startsWith('glossar-')) {
      glossaryIds.add(match[1]);
    }
  }

  const brokenAnchors = [];
  for (const match of html.matchAll(/href="#([^"]+)"/g)) {
    const target = decodeURIComponent(match[1]);
    if (!allIds.has(target)) {
      brokenAnchors.push(target);
    }
  }

  return {
    headings,
    sectionNumbers,
    glossaryIds,
    brokenAnchors: [...new Set(brokenAnchors)],
  };
}

function main() {
  if (!fs.existsSync(GUIDE_DIR)) {
    console.error(`[check:guide] Verzeichnis nicht gefunden: ${GUIDE_DIR}`);
    process.exit(1);
  }

  const files = new Map();
  for (const entry of fs.readdirSync(GUIDE_DIR).sort()) {
    const match = entry.match(GUIDE_FILENAME_RE);
    if (match) {
      files.set(match[1].toLowerCase(), path.join(GUIDE_DIR, entry));
    }
  }

  let hasErrors = false;
  for (const reqLocale of REQUIRED_LOCALES) {
    if (!files.has(reqLocale)) {
      console.error(`[check:guide] Pflicht-Handbuch fehlt: USER_GUIDE.${reqLocale}.md`);
      hasErrors = true;
    }
  }
  if (hasErrors) {
    process.exit(1);
  }

  const analyses = new Map();
  for (const [locale, filePath] of files.entries()) {
    analyses.set(locale, analyzeGuideFile(filePath));
  }

  const ref = analyses.get(REFERENCE_LOCALE);
  console.log(
    `[check:guide] Referenz: USER_GUIDE.${REFERENCE_LOCALE}.md (${ref.headings.length} Überschriften, ${ref.sectionNumbers.size} Kapitelnummern, ${ref.glossaryIds.size} Glossar-Anker)`
  );

  for (const [locale, data] of analyses.entries()) {
    const missingSections = [...ref.sectionNumbers].filter((s) => !data.sectionNumbers.has(s));
    const extraSections = [...data.sectionNumbers].filter((s) => !ref.sectionNumbers.has(s));
    const missingGlossary = [...ref.glossaryIds].filter((g) => !data.glossaryIds.has(g));

    if (
      data.brokenAnchors.length === 0 &&
      missingSections.length === 0 &&
      extraSections.length === 0 &&
      missingGlossary.length === 0
    ) {
      console.log(
        `  ✓ USER_GUIDE.${locale}.md — ${data.sectionNumbers.size}/${ref.sectionNumbers.size} Kapitel, ${data.glossaryIds.size}/${ref.glossaryIds.size} Glossar-Anker, 0 defekte Links`
      );
      continue;
    }

    hasErrors = true;
    console.log(`  ✗ USER_GUIDE.${locale}.md:`);
    if (data.brokenAnchors.length > 0) {
      console.log(`    - Defekte interne Anker (${data.brokenAnchors.length}): ${data.brokenAnchors.join(', ')}`);
    }
    if (missingSections.length > 0) {
      console.log(`    - Fehlende Kapitelnummern (${missingSections.length}): ${missingSections.join(', ')}`);
    }
    if (extraSections.length > 0) {
      console.log(`    - Überzählige Kapitelnummern (${extraSections.length}): ${extraSections.join(', ')}`);
    }
    if (missingGlossary.length > 0) {
      console.log(`    - Fehlende Glossar-Anker (${missingGlossary.length}): ${missingGlossary.join(', ')}`);
    }
  }

  const registeredLocales = readRegisteredLocales();
  for (const appLocale of registeredLocales) {
    if (!files.has(appLocale)) {
      console.log(`  ℹ App-Locale '${appLocale}' nutzt Fallback auf 'en'`);
    }
  }

  if (hasErrors) {
    console.error('[check:guide] Prüfung fehlgeschlagen.');
    process.exit(1);
  }
}

main();
