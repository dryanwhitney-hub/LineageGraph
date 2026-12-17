export type AstNode =
  | { type: 'text'; value: string }
  | { type: 'var'; name: string }
  | { type: 'shorthand'; prefix: string; name: string; suffix: string }
  | { type: 'if'; branches: Array<{ condition: string | null; body: AstNode[] }> };

export const KNOWN_LATEX_VAR_NAMES = new Set<string>([
  'henry_id',
  'kekule_id',
  'ordnungs_id',
  'zweig_id',
  'nachname',
  'vorname',
  'vollname',
  'name_formatiert',
  'rufname',
  'genannt_name',
  'adelszusatz',
  'ehenamen_zusatz',
  'sohn_tochter',
  'geschlecht',
  'generation',
  'generation_roemisch',
  'generation_badge',
  'rolle',
  'xref',
  'implex',
  'stamm_verweis',
  'stamm_kuerzel',
  'stamm_name',
  'lebensdaten',
  'geburtsdatum',
  'geburtsjahr',
  'geburtsort',
  'taufdatum',
  'taufort',
  'taufe',
  'sterbedatum',
  'sterbejahr',
  'sterbeort',
  'beerdigungsdatum',
  'beerdigungsort',
  'beerdigung',
  'hochzeitsdatum',
  'hochzeitsort',
  'hochzeit',
  'scheidung',
  'scheidungsdatum',
  'scheidungsort',
  'trennung',
  'trennungsdatum',
  'partner_nichtehelich',
  'verbindung_symbol',
  'ehepartner',
  'beruf',
  'religion',
  'wohnort',
  'notizen',
  'kinder_anzahl',
  'eltern_hinweis',
  'eltern_namen',
  'vater_name',
  'mutter_name',
  'aus_mehrfachehe',
  'eltern_unverheiratet',
  'unbekannter_elternteil',
  'ehe_nummer',
  'partner_name',
  'partner_name_formatiert',
  'partner_namenszusatz',
  'partner_vorname',
  'partner_nachname',
  'partner_lebensdaten',
  'partner_geburtsdatum',
  'partner_geburtsort',
  'partner_sterbedatum',
  'partner_sterbeort',
  'partner_beruf',
  'partner_verweis',
  'ist_unbekannt',
  'ist_stamm_anker',
  'hat_kinder',
]);

const LATEX_ESCAPE_MAP: Record<string, string> = {
  '\\': '\\textbackslash{}',
  '{': '\\{',
  '}': '\\}',
  '$': '\\$',
  '&': '\\&',
  '#': '\\#',
  '^': '\\textasciicircum{}',
  _: '\\_',
  '~': '\\textasciitilde{}',
  '%': '\\%',
  '"': '\\lgDblQuote{}',
  '\u26AD': '\\genEheSym{}',
  '\u26AE': '\\genScheidSym{}',
  '\u26AF': '\\genPartnerSym{}',
  '\u2192': '\\textrightarrow{}',
  '\u2248': '\\ensuremath{\\approx}',
  '\u2020': '\\textdagger{}',
  '\u25AD': '{\\fboxsep0pt\\fbox{\\rule{0pt}{0.55em}\\hspace{0.38em}}}',
  '\u2014': '---',
  '\u2013': '--',
};

const LATEX_ESCAPE_RE = /[\\{}$&#^_~%"\u26AD\u26AE\u26AF\u2192\u2248\u2020\u25AD\u2014\u2013]/g;

const MASK_UNICODE_MAP: Record<string, string> = {
  '\u26AD': '\\genEheSym{}',
  '\u26AE': '\\genScheidSym{}',
  '\u26AF': '\\genPartnerSym{}',
  '\u2192': '\\textrightarrow{}',
  '\u2248': '\\ensuremath{\\approx}',
  '\u2020': '\\textdagger{}',
  '\u25AD': '{\\fboxsep0pt\\fbox{\\rule{0pt}{0.55em}\\hspace{0.38em}}}',
  '\u2014': '---',
  '\u2013': '--',
};

const MASK_UNICODE_RE = /[\u26AD\u26AE\u26AF\u2192\u2248\u2020\u25AD\u2014\u2013]/g;

export function escapeLatexText(input: string): string {
  if (!input) return '';
  return input.replace(LATEX_ESCAPE_RE, (ch) => LATEX_ESCAPE_MAP[ch]);
}

export function sanitizeMaskStaticLatex(input: string): string {
  if (!input) return '';
  return input.replace(MASK_UNICODE_RE, (ch) => MASK_UNICODE_MAP[ch]);
}

export function escapeMakeIndexArg(input: string): string {
  if (!input) return '';
  return escapeLatexText(input).replace(/([!@|"])/g, '"$1');
}

export function escapeHtmlText(input: string): string {
  if (!input) return '';
  return input
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

type CondToken =
  | { type: 'lparen' }
  | { type: 'rparen' }
  | { type: 'not' }
  | { type: 'and' }
  | { type: 'or' }
  | { type: 'op'; value: '==' | '!=' | '>=' | '<=' | '>' | '<' }
  | { type: 'str'; value: string }
  | { type: 'ident'; value: string };

function tokenizeCondition(expr: string): CondToken[] {
  const tokens: CondToken[] = [];
  let i = 0;
  while (i < expr.length) {
    const ch = expr[i];
    if (/\s/.test(ch)) {
      i++;
      continue;
    }
    if (ch === '(') {
      tokens.push({ type: 'lparen' });
      i++;
      continue;
    }
    if (ch === ')') {
      tokens.push({ type: 'rparen' });
      i++;
      continue;
    }
    if (expr.startsWith('&&', i)) {
      tokens.push({ type: 'and' });
      i += 2;
      continue;
    }
    if (expr.startsWith('||', i)) {
      tokens.push({ type: 'or' });
      i += 2;
      continue;
    }
    if (expr.startsWith('==', i) || expr.startsWith('!=', i) || expr.startsWith('>=', i) || expr.startsWith('<=', i)) {
      tokens.push({ type: 'op', value: expr.slice(i, i + 2) as '==' | '!=' | '>=' | '<=' });
      i += 2;
      continue;
    }
    if (ch === '>' || ch === '<') {
      tokens.push({ type: 'op', value: ch });
      i++;
      continue;
    }
    if (ch === '!') {
      tokens.push({ type: 'not' });
      i++;
      continue;
    }
    if (ch === '"' || ch === "'") {
      const quote = ch;
      i++;
      let val = '';
      while (i < expr.length && expr[i] !== quote) {
        if (expr[i] === '\\' && i + 1 < expr.length) {
          i++;
        }
        val += expr[i];
        i++;
      }
      if (i < expr.length && expr[i] === quote) i++;
      tokens.push({ type: 'str', value: val });
      continue;
    }
    const identMatch = /^[a-zA-Z0-9_.-]+/.exec(expr.slice(i));
    if (identMatch) {
      const word = identMatch[0];
      const lower = word.toLowerCase();
      if (lower === 'and' || lower === 'und') tokens.push({ type: 'and' });
      else if (lower === 'or' || lower === 'oder') tokens.push({ type: 'or' });
      else if (lower === 'not' || lower === 'nicht') tokens.push({ type: 'not' });
      else tokens.push({ type: 'ident', value: word });
      i += word.length;
      continue;
    }
    i++;
  }
  return tokens;
}

export function evaluateConditionExpr(expr: string, rawVars: Record<string, string>): boolean {
  const tokens = tokenizeCondition(expr);
  if (tokens.length === 0) return false;
  let pos = 0;

  const peek = () => tokens[pos];
  const consume = () => tokens[pos++];

  function resolveOperand(tok: CondToken): string {
    if (tok.type === 'str') return tok.value;
    if (tok.type === 'ident') {
      if (/^-?\d+(\.\d+)?$/.test(tok.value)) return tok.value;
      if (tok.value.toLowerCase() === 'true') return '1';
      if (tok.value.toLowerCase() === 'false') return '';
      return rawVars[tok.value] ?? '';
    }
    return '';
  }

  function parseOr(): boolean {
    let left = parseAnd();
    while (peek()?.type === 'or') {
      consume();
      const right = parseAnd();
      left = left || right;
    }
    return left;
  }

  function parseAnd(): boolean {
    let left = parseUnary();
    while (peek()?.type === 'and') {
      consume();
      const right = parseUnary();
      left = left && right;
    }
    return left;
  }

  function parseUnary(): boolean {
    if (peek()?.type === 'not') {
      consume();
      return !parseUnary();
    }
    return parsePrimary();
  }

  function parsePrimary(): boolean {
    const tok = peek();
    if (!tok) return false;
    if (tok.type === 'lparen') {
      consume();
      const val = parseOr();
      if (peek()?.type === 'rparen') consume();
      return val;
    }
    if (tok.type === 'ident' || tok.type === 'str') {
      const leftTok = consume();
      const next = peek();
      if (next && next.type === 'op') {
        consume();
        const rightTok = consume();
        const leftVal = resolveOperand(leftTok).trim();
        const rightVal = rightTok ? resolveOperand(rightTok).trim() : '';
        const leftNum = Number(leftVal);
        const rightNum = Number(rightVal);
        const bothNumeric =
          leftVal !== '' && rightVal !== '' && Number.isFinite(leftNum) && Number.isFinite(rightNum);

        switch (next.value) {
          case '==':
            return bothNumeric ? leftNum === rightNum : leftVal.toLowerCase() === rightVal.toLowerCase();
          case '!=':
            return bothNumeric ? leftNum !== rightNum : leftVal.toLowerCase() !== rightVal.toLowerCase();
          case '>':
            return bothNumeric ? leftNum > rightNum : leftVal > rightVal;
          case '<':
            return bothNumeric ? leftNum < rightNum : leftVal < rightVal;
          case '>=':
            return bothNumeric ? leftNum >= rightNum : leftVal >= rightVal;
          case '<=':
            return bothNumeric ? leftNum <= rightNum : leftVal <= rightVal;
        }
      }
      const val = resolveOperand(leftTok).trim();
      return val.length > 0;
    }
    consume();
    return false;
  }

  return parseOr();
}

interface RawToken {
  kind: 'text' | 'if' | 'elseif' | 'else' | 'endif' | 'var' | 'shorthand';
  value: string;
  prefix?: string;
  suffix?: string;
}

function tokenizeMask(template: string): RawToken[] {
  const tokens: RawToken[] = [];
  let i = 0;
  let textBuf = '';

  const flushText = () => {
    if (textBuf) {
      tokens.push({ kind: 'text', value: textBuf });
      textBuf = '';
    }
  };

  while (i < template.length) {
    const ch = template[i];
    if (ch === '{') {
      const closeIdx = template.indexOf('}', i + 1);
      if (closeIdx !== -1) {
        const inner = template.slice(i + 1, closeIdx);
        // Must not contain another '{' inside our template tag
        if (!inner.includes('{')) {
          const trimmed = inner.trim();

          // 1. Control directives
          const ifMatch = /^(?:if|wenn)\s+(.+)$/i.exec(trimmed);
          if (ifMatch) {
            flushText();
            tokens.push({ kind: 'if', value: ifMatch[1].trim() });
            i = closeIdx + 1;
            continue;
          }
          const elseifMatch = /^(?:else\s*if|elseif|sonst\s*wenn)\s+(.+)$/i.exec(trimmed);
          if (elseifMatch) {
            flushText();
            tokens.push({ kind: 'elseif', value: elseifMatch[1].trim() });
            i = closeIdx + 1;
            continue;
          }
          if (/^(?:else|sonst)$/i.test(trimmed)) {
            flushText();
            tokens.push({ kind: 'else', value: '' });
            i = closeIdx + 1;
            continue;
          }
          if (/^(?:endif|endwenn)$/i.test(trimmed)) {
            flushText();
            tokens.push({ kind: 'endif', value: '' });
            i = closeIdx + 1;
            continue;
          }

          // 2. Shorthand optional token: {prefix?varnameSuffix} e.g. {, ?beruf} or { (wh. ?wohnort)}
          const shorthandMatch = /^([^?]*)\?([a-zA-Z0-9_]+)(.*)$/.exec(inner);
          if (shorthandMatch && KNOWN_LATEX_VAR_NAMES.has(shorthandMatch[2])) {
            flushText();
            tokens.push({
              kind: 'shorthand',
              prefix: shorthandMatch[1],
              value: shorthandMatch[2],
              suffix: shorthandMatch[3],
            });
            i = closeIdx + 1;
            continue;
          }

          // 3. Direct variable token: {varname}
          if (/^[a-zA-Z0-9_]+$/.test(trimmed) && KNOWN_LATEX_VAR_NAMES.has(trimmed)) {
            flushText();
            tokens.push({ kind: 'var', value: trimmed });
            i = closeIdx + 1;
            continue;
          }
        }
      }
    }
    textBuf += ch;
    i++;
  }

  flushText();
  return tokens;
}

export function parseMaskAst(template: string): AstNode[] {
  const tokens = tokenizeMask(template);
  let pos = 0;

  function parseBlock(stopKinds: Set<RawToken['kind']>): AstNode[] {
    const nodes: AstNode[] = [];
    while (pos < tokens.length) {
      const tok = tokens[pos];
      if (stopKinds.has(tok.kind)) {
        return nodes;
      }
      pos++;
      if (tok.kind === 'text') {
        nodes.push({ type: 'text', value: tok.value });
      } else if (tok.kind === 'var') {
        nodes.push({ type: 'var', name: tok.value });
      } else if (tok.kind === 'shorthand') {
        nodes.push({
          type: 'shorthand',
          prefix: tok.prefix || '',
          name: tok.value,
          suffix: tok.suffix || '',
        });
      } else if (tok.kind === 'if') {
        const branches: Array<{ condition: string | null; body: AstNode[] }> = [];
        const stopSet = new Set<RawToken['kind']>(['elseif', 'else', 'endif']);
        branches.push({ condition: tok.value, body: parseBlock(stopSet) });

        while (pos < tokens.length && tokens[pos].kind === 'elseif') {
          const cond = tokens[pos].value;
          pos++;
          branches.push({ condition: cond, body: parseBlock(stopSet) });
        }
        if (pos < tokens.length && tokens[pos].kind === 'else') {
          pos++;
          branches.push({ condition: null, body: parseBlock(new Set(['endif'])) });
        }
        if (pos < tokens.length && tokens[pos].kind === 'endif') {
          pos++;
        }
        nodes.push({ type: 'if', branches });
      }
    }
    return nodes;
  }

  return parseBlock(new Set());
}

const PREVIEW_CMD_TAGS: Record<string, [string, string]> = {
  textbf: ['<strong>', '</strong>'],
  textit: ['<em>', '</em>'],
  emph: ['<em>', '</em>'],
  textsc: ['<span class="preview-sc">', '</span>'],
  underline: ['<u>', '</u>'],
  texttt: ['<code>', '</code>'],
  textsf: ['<span class="preview-sf">', '</span>'],
  textmd: ['<span class="preview-md">', '</span>'],
  textnormal: ['<span class="preview-md">', '</span>'],
  footnotesize: ['<span class="preview-small">', '</span>'],
  small: ['<span class="preview-small">', '</span>'],
  tiny: ['<span class="preview-small">', '</span>'],
};

function transformBalancedLatexCommands(input: string): string {
  let out = '';
  let i = 0;

  while (i < input.length) {
    if (input[i] === '\\') {
      const rest = input.slice(i + 1);
      const cmdMatch = /^(textbf|textit|emph|textsc|underline|texttt|textsf|textmd|textnormal|footnotesize|small|tiny)\{/.exec(
        rest
      );
      if (cmdMatch) {
        const cmd = cmdMatch[1];
        const contentStart = i + 1 + cmd.length + 1;
        let depth = 1;
        let j = contentStart;
        while (j < input.length && depth > 0) {
          if (input[j] === '{') depth++;
          else if (input[j] === '}') depth--;
          j++;
        }
        if (depth === 0) {
          const inner = input.slice(contentStart, j - 1);
          const [openTag, closeTag] = PREVIEW_CMD_TAGS[cmd];
          out += openTag + transformBalancedLatexCommands(inner) + closeTag;
          i = j;
          continue;
        }
      }
    }
    out += input[i];
    i++;
  }

  return out;
}

/**
 * Konvertiert einfache LaTeX-Formatierung im ausgewerteten Masken-Puffer in sicheres Preview-HTML.
 * Variablen-Inhalte stehen hinter Platzhaltern (\uE000...\uE001) und bleiben dadurch unberührt.
 */
function latexMarkupToPreviewHtml(rawBuffer: string, varSlots: string[]): string {
  if (!rawBuffer) return '';
  let out = rawBuffer;

  // Normalize explicit line breaks
  out = out.replace(/\\newline\b\s*/g, '<br/>');
  out = out.replace(/\\\\\s*/g, '<br/>');
  out = out.replace(/\\par\b\s*/g, '<br/>');

  // Protect escaped braces so they don't disturb balanced command parsing
  out = out.replace(/\\\{/g, '\uE002').replace(/\\\}/g, '\uE003');
  out = out.replace(/\\([&%$#_])/g, '$1');

  // Strip bare declaration commands not immediately followed by '{'
  out = out.replace(
    /\\(?:footnotesize|small|tiny|normalsize|noindent|space|mdseries|bfseries|upshape|rmfamily|sffamily|ttfamily)\b(?!\s*\{)\s*/g,
    ''
  );
  out = out.replace(/\\(?:enspace|quad|qquad)\b/g, ' ');
  out = out.replace(/~/g, ' ');

  // Convert balanced LaTeX formatting commands (including wrapped variables)
  out = transformBalancedLatexCommands(out);

  // Restore literal escaped braces and variable slots
  out = out.replace(/\uE002/g, '{').replace(/\uE003/g, '}');
  out = out.replace(/\uE000(\d+)\uE001/g, (_m, idxStr) => varSlots[Number(idxStr)] ?? '');

  return out;
}

export interface EvaluateAstContext {
  rawVars: Record<string, string>;
  latexVars: Record<string, string>;
  previewVars: Record<string, string>;
}

export function evaluateMaskAst(
  nodes: AstNode[],
  ctx: EvaluateAstContext
): { latex: string; html: string } {
  const varSlots: string[] = [];

  const evalToBuffers = (branchNodes: AstNode[]): { latex: string; htmlBuf: string } => {
    let latex = '';
    let htmlBuf = '';

    for (const node of branchNodes) {
      if (node.type === 'text') {
        latex += sanitizeMaskStaticLatex(node.value);
        htmlBuf += escapeHtmlText(node.value);
      } else if (node.type === 'var') {
        latex += ctx.latexVars[node.name] ?? '';
        const slotIdx = varSlots.length;
        varSlots.push(ctx.previewVars[node.name] ?? '');
        htmlBuf += `\uE000${slotIdx}\uE001`;
      } else if (node.type === 'shorthand') {
        const rawVal = (ctx.rawVars[node.name] ?? '').trim();
        if (rawVal.length > 0) {
          latex +=
            sanitizeMaskStaticLatex(node.prefix) +
            (ctx.latexVars[node.name] ?? '') +
            sanitizeMaskStaticLatex(node.suffix);
          const slotIdx = varSlots.length;
          varSlots.push(ctx.previewVars[node.name] ?? '');
          htmlBuf +=
            escapeHtmlText(node.prefix) + `\uE000${slotIdx}\uE001` + escapeHtmlText(node.suffix);
        }
      } else if (node.type === 'if') {
        for (const branch of node.branches) {
          if (branch.condition === null || evaluateConditionExpr(branch.condition, ctx.rawVars)) {
            const sub = evalToBuffers(branch.body);
            latex += sub.latex;
            htmlBuf += sub.htmlBuf;
            break;
          }
        }
      }
    }

    return { latex, htmlBuf };
  };

  const { latex, htmlBuf } = evalToBuffers(nodes);
  return {
    latex,
    html: latexMarkupToPreviewHtml(htmlBuf, varSlots),
  };
}

export function cleanupRenderedMaskOutput(latex: string, html: string): { latex: string; html: string } {
  const cleanLatex = latex
    .replace(/[ \t]{2,}/g, ' ')
    .replace(/\s+([,;:.!])/g, '$1')
    .replace(/^\s*[,;]\s*/, '')
    .trim();

  const cleanHtml = html
    .replace(/[ \t]{2,}/g, ' ')
    .replace(/\s+([,;:.!])/g, '$1')
    .replace(/^\s*[,;]\s*/, '')
    .replace(/(<br\/>\s*){3,}/g, '<br/><br/>')
    .trim();

  return { latex: cleanLatex, html: cleanHtml };
}
