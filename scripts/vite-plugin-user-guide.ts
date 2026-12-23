import fs from 'node:fs';
import path from 'node:path';
import { Marked, type Tokens } from 'marked';
import type { Plugin } from 'vite';

const VIRTUAL_MODULE_ID = 'virtual:user-guide';
const RESOLVED_VIRTUAL_MODULE_ID = '\0' + VIRTUAL_MODULE_ID;
const LOCALE_MODULE_PREFIX = 'virtual:user-guide:';
const RESOLVED_LOCALE_MODULE_PREFIX = '\0' + LOCALE_MODULE_PREFIX;

const GUIDE_FILENAME_RE = /^USER_GUIDE\.([a-zA-Z-]+)\.md$/;

export interface UserGuideTocItem {
  id: string;
  text: string;
  level: number;
}

const ALERT_LABELS: Record<string, Record<string, string>> = {
  de: {
    note: 'Hinweis',
    tip: 'Tipp',
    important: 'Wichtig',
    warning: 'Warnung',
    caution: 'Achtung',
  },
  en: {
    note: 'Note',
    tip: 'Tip',
    important: 'Important',
    warning: 'Warning',
    caution: 'Caution',
  },
  fr: {
    note: 'Remarque',
    tip: 'Astuce',
    important: 'Important',
    warning: 'Avertissement',
    caution: 'Attention',
  },
  pt: {
    note: 'Nota',
    tip: 'Dica',
    important: 'Importante',
    warning: 'Aviso',
    caution: 'Atenção',
  },
};

const HTML_UNESCAPE_MAP: Record<string, string> = {
  '&amp;': '&',
  '&lt;': '<',
  '&gt;': '>',
  '&quot;': '"',
  '&#39;': "'",
};

function stripHtmlTags(text: string): string {
  let current = text;
  let previous: string;
  do {
    previous = current;
    current = current.replace(/<[^>]*>/g, '');
  } while (current !== previous);
  return current;
}

function unescapeHtmlEntities(text: string): string {
  return text.replace(/&(?:amp|lt|gt|quot|#39);/g, (entity) => HTML_UNESCAPE_MAP[entity]);
}

/**
 * GitHub-kompatible Slug-Erzeugung (entspricht github-slugger):
 * - entfernt HTML-Tags (z. B. <a id="glossar-..."></a>)
 * - erhält Unicode-Buchstaben (inkl. äöüß), Ziffern, Leerzeichen und Bindestriche
 * - ersetzt jedes Leerzeichen durch '-' (behält '--' bei z. B. " & ")
 */
function githubSlug(rawText: string, seen: Map<string, number>): string {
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

/**
 * Entfernt den statischen Inhaltsverzeichnis-Block bis zur nächsten Trennlinie,
 * da das Hilfefenster ein interaktives Inhaltsverzeichnis in der Sidebar anzeigt.
 */
function stripStaticTocSection(markdown: string): string {
  const markerPattern = /<!--\s*TOC:START\s*-->[\s\S]*?<!--\s*TOC:END\s*-->\r?\n?/i;
  if (markerPattern.test(markdown)) {
    return markdown.replace(markerPattern, '');
  }
  return markdown.replace(
    /^## (?:Inhaltsverzeichnis|Table of Contents|Sommaire|Índice)\r?\n[\s\S]*?\r?\n---\r?\n/m,
    ''
  );
}

/**
 * Wandelt GitHub-Alerts (> [!NOTE], > [!TIP], > [!IMPORTANT], > [!WARNING], > [!CAUTION])
 * in semantische Callout-Container mit sprachabhängigen Standardtiteln um.
 */
function transformGitHubAlerts(html: string, locale: string): string {
  const labels = ALERT_LABELS[locale] ?? ALERT_LABELS.en;
  return html.replace(
    /<blockquote>\s*<p>\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\s*([\s\S]*?)<\/p>([\s\S]*?)<\/blockquote>/gi,
    (_match, rawType: string, firstPara: string, rest: string) => {
      const type = rawType.toLowerCase();
      const lines = firstPara.split(/<br\s*\/?>|\r?\n/);
      const firstLine = lines[0]?.trim() ?? '';
      const remainingFirst = lines.slice(1).join('\n').trim();
      const title = firstLine || labels[type] || rawType;
      const bodyParts: string[] = [];
      if (remainingFirst) {
        bodyParts.push(`<p>${remainingFirst}</p>`);
      }
      if (rest.trim()) {
        bodyParts.push(rest.trim());
      }
      return `<aside class="guide-callout guide-callout-${type}" role="note"><div class="guide-callout-title">${title}</div><div class="guide-callout-body">${bodyParts.join('\n')}</div></aside>`;
    }
  );
}

function discoverGuideFiles(guideDir: string): Map<string, string> {
  const map = new Map<string, string>();
  if (!fs.existsSync(guideDir)) {
    return map;
  }
  const entries = fs.readdirSync(guideDir).sort();
  for (const entry of entries) {
    const match = entry.match(GUIDE_FILENAME_RE);
    if (match) {
      map.set(match[1].toLowerCase(), path.join(guideDir, entry));
    }
  }
  return map;
}

function compileUserGuide(
  markdownPath: string,
  locale: string
): { locale: string; html: string; toc: UserGuideTocItem[] } {
  const rawMarkdown = fs.readFileSync(markdownPath, 'utf8');
  const markdown = stripStaticTocSection(rawMarkdown);
  const toc: UserGuideTocItem[] = [];
  const seenSlugs = new Map<string, number>();
  let skippedDocumentTitle = false;

  const marked = new Marked({
    gfm: true,
    breaks: false,
  });

  marked.use({
    renderer: {
      heading({ tokens, depth }: Tokens.Heading): string {
        const renderedInline = this.parser.parseInline(tokens);
        const strippedText = stripHtmlTags(renderedInline).trim();
        const cleanText = unescapeHtmlEntities(strippedText);
        const id = githubSlug(strippedText, seenSlugs);

        // Das allererste H1 ist der Dokument-Haupttitel und wird in der Toolbar angezeigt,
        // nicht in der Navigations-Sidebar.
        const isDocumentTitle = depth === 1 && !skippedDocumentTitle;
        if (isDocumentTitle) {
          skippedDocumentTitle = true;
        }

        if (depth >= 1 && depth <= 3 && !isDocumentTitle) {
          toc.push({
            id,
            text: cleanText,
            level: depth,
          });
        }

        return `<h${depth} id="${id}">${renderedInline}</h${depth}>\n`;
      },
    },
  });

  const rendered = marked.parse(markdown);
  if (typeof rendered !== 'string') {
    throw new Error(`Unexpected async marked output while compiling ${path.basename(markdownPath)}`);
  }

  const html = transformGitHubAlerts(rendered, locale);

  // Build-Zeit-Validierung aller internen Ankerlinks (#...)
  const allIds = new Set<string>();
  for (const match of html.matchAll(/\bid="([^"]+)"/g)) {
    allIds.add(match[1]);
  }
  const missingAnchors: string[] = [];
  for (const match of html.matchAll(/href="#([^"]+)"/g)) {
    const target = decodeURIComponent(match[1]);
    if (!allIds.has(target)) {
      missingAnchors.push(target);
    }
  }
  if (missingAnchors.length > 0) {
    throw new Error(
      `[vite-plugin-user-guide] Ungültige interne Ankerlinks in ${path.basename(markdownPath)} gefunden: ${missingAnchors.join(', ')}`
    );
  }

  return { locale, html, toc };
}

export function userGuidePlugin(rootDir: string): Plugin {
  const guideDir = path.resolve(rootDir, 'docs', 'user-guide');

  return {
    name: 'lineagegraph-user-guide',
    resolveId(id) {
      if (id === VIRTUAL_MODULE_ID) {
        return RESOLVED_VIRTUAL_MODULE_ID;
      }
      if (id.startsWith(LOCALE_MODULE_PREFIX)) {
        const locale = id.slice(LOCALE_MODULE_PREFIX.length).toLowerCase();
        return `${RESOLVED_LOCALE_MODULE_PREFIX}${locale}`;
      }
      return null;
    },
    load(id) {
      if (id === RESOLVED_VIRTUAL_MODULE_ID) {
        const files = discoverGuideFiles(guideDir);
        const locales = Array.from(files.keys()).sort();
        if (locales.length === 0) {
          throw new Error(
            `[vite-plugin-user-guide] Keine Handbuch-Dateien (USER_GUIDE.<locale>.md) in ${guideDir} gefunden.`
          );
        }
        for (const filePath of files.values()) {
          this.addWatchFile(filePath);
        }

        const loaderCases = locales
          .map(
            (loc) =>
              `  case ${JSON.stringify(loc)}: return import(${JSON.stringify(`${LOCALE_MODULE_PREFIX}${loc}`)});`
          )
          .join('\n');

        return [
          `export const availableGuideLocales = ${JSON.stringify(locales)};`,
          `export async function loadUserGuide(locale) {`,
          `  const normalized = String(locale || '').toLowerCase();`,
          `  switch (normalized) {`,
          loaderCases,
          `    default:`,
          `      throw new Error('Unsupported user guide locale: ' + normalized);`,
          `  }`,
          `}`,
          `export default { availableGuideLocales, loadUserGuide };`,
        ].join('\n');
      }

      if (id.startsWith(RESOLVED_LOCALE_MODULE_PREFIX)) {
        const locale = id.slice(RESOLVED_LOCALE_MODULE_PREFIX.length).toLowerCase();
        const files = discoverGuideFiles(guideDir);
        const filePath = files.get(locale);
        if (!filePath) {
          throw new Error(
            `[vite-plugin-user-guide] Handbuch-Datei für Sprache '${locale}' nicht gefunden in ${guideDir}.`
          );
        }
        this.addWatchFile(filePath);
        const data = compileUserGuide(filePath, locale);
        return [
          `export const locale = ${JSON.stringify(data.locale)};`,
          `export const html = ${JSON.stringify(data.html)};`,
          `export const toc = ${JSON.stringify(data.toc)};`,
          `export default { locale, html, toc };`,
        ].join('\n');
      }

      return null;
    },
    handleHotUpdate(ctx) {
      const normalized = path.resolve(ctx.file);
      if (normalized.startsWith(guideDir + path.sep) && GUIDE_FILENAME_RE.test(path.basename(normalized))) {
        const match = path.basename(normalized).match(GUIDE_FILENAME_RE);
        const affected = [];
        const manifestMod = ctx.server.moduleGraph.getModuleById(RESOLVED_VIRTUAL_MODULE_ID);
        if (manifestMod) {
          ctx.server.moduleGraph.invalidateModule(manifestMod);
          affected.push(manifestMod);
        }
        if (match) {
          const localeMod = ctx.server.moduleGraph.getModuleById(
            `${RESOLVED_LOCALE_MODULE_PREFIX}${match[1].toLowerCase()}`
          );
          if (localeMod) {
            ctx.server.moduleGraph.invalidateModule(localeMod);
            affected.push(localeMod);
          }
        }
        return affected.length > 0 ? affected : undefined;
      }
      return undefined;
    },
  };
}
