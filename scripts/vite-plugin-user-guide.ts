import fs from 'node:fs';
import path from 'node:path';
import { Marked, type Tokens } from 'marked';
import type { Plugin } from 'vite';

const VIRTUAL_MODULE_ID = 'virtual:user-guide';
const RESOLVED_VIRTUAL_MODULE_ID = '\0' + VIRTUAL_MODULE_ID;

export interface UserGuideTocItem {
  id: string;
  text: string;
  level: number;
}

/**
 * GitHub-kompatible Slug-Erzeugung (entspricht github-slugger):
 * - entfernt HTML-Tags (z. B. <a id="glossar-..."></a>)
 * - erhält Unicode-Buchstaben (inkl. äöüß), Ziffern, Leerzeichen und Bindestriche
 * - ersetzt jedes Leerzeichen durch '-' (behält '--' bei z. B. " & ")
 */
function githubSlug(rawText: string, seen: Map<string, number>): string {
  const plain = rawText
    .replace(/<[^>]*>/g, '')
    .replace(/&amp;/g, '&')
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&quot;/g, '"')
    .replace(/&#39;/g, "'")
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
 * Entfernt den statischen "## Inhaltsverzeichnis"-Block bis zur nächsten Trennlinie,
 * da das Hilfefenster ein interaktives Inhaltsverzeichnis in der Sidebar anzeigt.
 */
function stripStaticTocSection(markdown: string): string {
  return markdown.replace(
    /^## Inhaltsverzeichnis\r?\n[\s\S]*?\r?\n---\r?\n/m,
    ''
  );
}

/**
 * Wandelt GitHub-Alerts (> [!NOTE], > [!TIP], > [!IMPORTANT], > [!WARNING], > [!CAUTION])
 * in semantische Callout-Container um.
 */
function transformGitHubAlerts(html: string): string {
  return html.replace(
    /<blockquote>\s*<p>\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\s*([\s\S]*?)<\/p>([\s\S]*?)<\/blockquote>/gi,
    (_match, rawType: string, firstPara: string, rest: string) => {
      const type = rawType.toLowerCase();
      const lines = firstPara.split(/<br\s*\/?>|\r?\n/);
      const firstLine = lines[0]?.trim() ?? '';
      const remainingFirst = lines.slice(1).join('\n').trim();
      const labels: Record<string, string> = {
        note: 'Hinweis',
        tip: 'Tipp',
        important: 'Wichtig',
        warning: 'Warnung',
        caution: 'Achtung',
      };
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

function compileUserGuide(markdownPath: string): { html: string; toc: UserGuideTocItem[] } {
  const rawMarkdown = fs.readFileSync(markdownPath, 'utf8');
  const markdown = stripStaticTocSection(rawMarkdown);
  const toc: UserGuideTocItem[] = [];
  const seenSlugs = new Map<string, number>();

  const marked = new Marked({
    gfm: true,
    breaks: false,
  });

  marked.use({
    renderer: {
      heading({ tokens, depth }: Tokens.Heading): string {
        const renderedInline = this.parser.parseInline(tokens);
        const cleanText = renderedInline.replace(/<[^>]*>/g, '').trim();
        const id = githubSlug(cleanText, seenSlugs);

        // Nur Haupt- und Unterkapitel (H1–H3) in die Navigations-Sidebar aufnehmen,
        // aber nicht den Dokument-Haupttitel (erstes H1) wenn er der App-Titel ist.
        if (depth >= 1 && depth <= 3 && !cleanText.startsWith('Anwenderhandbuch:')) {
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
    throw new Error('Unexpected async marked output while compiling USER_GUIDE.md');
  }

  const html = transformGitHubAlerts(rendered);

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
      `[vite-plugin-user-guide] Ungültige interne Ankerlinks in USER_GUIDE.md gefunden: ${missingAnchors.join(', ')}`
    );
  }

  return { html, toc };
}

export function userGuidePlugin(rootDir: string): Plugin {
  const guidePath = path.resolve(rootDir, 'USER_GUIDE.md');

  return {
    name: 'lineagegraph-user-guide',
    resolveId(id) {
      if (id === VIRTUAL_MODULE_ID) {
        return RESOLVED_VIRTUAL_MODULE_ID;
      }
      return null;
    },
    load(id) {
      if (id !== RESOLVED_VIRTUAL_MODULE_ID) {
        return null;
      }
      this.addWatchFile(guidePath);
      const data = compileUserGuide(guidePath);
      return `export const userGuideHtml = ${JSON.stringify(data.html)};\nexport const userGuideToc = ${JSON.stringify(data.toc)};\nexport default { html: userGuideHtml, toc: userGuideToc };\n`;
    },
    handleHotUpdate(ctx) {
      if (path.resolve(ctx.file) === guidePath) {
        const mod = ctx.server.moduleGraph.getModuleById(RESOLVED_VIRTUAL_MODULE_ID);
        if (mod) {
          ctx.server.moduleGraph.invalidateModule(mod);
          return [mod];
        }
      }
      return undefined;
    },
  };
}
