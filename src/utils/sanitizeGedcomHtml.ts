/**
 * Strikter Allowlist-Sanitizer für GEDCOM 7.0 `MIME text/html`-Notizen.
 * Erlaubt ausschließlich das sichere Formatierungs-Subset der GEDCOM-7.0-Spezifikation:
 * <b>, <i>, <u>, <s>, <sup>, <sub>, <p>, <br> (ohne jegliche Attribute, Skripte oder Links).
 */
const ALLOWED_TAGS = new Set(['B', 'I', 'U', 'S', 'SUP', 'SUB', 'P', 'BR']);

function escapeHtml(text: string): string {
  return text
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

export function sanitizeGedcomHtml(raw: string): string {
  if (!raw) return '';
  if (typeof DOMParser === 'undefined') {
    return escapeHtml(raw).replace(/\n/g, '<br>');
  }

  const parser = new DOMParser();
  const doc = parser.parseFromString(`<div>${raw}</div>`, 'text/html');
  const root = doc.body.firstElementChild;
  if (!root) return escapeHtml(raw);

  const serializeNode = (node: Node): string => {
    if (node.nodeType === Node.TEXT_NODE) {
      return escapeHtml(node.textContent || '');
    }
    if (node.nodeType !== Node.ELEMENT_NODE) {
      return '';
    }
    const el = node as HTMLElement;
    const tag = el.tagName.toUpperCase();
    // Skript- und Style-Inhalte komplett verwerfen
    if (tag === 'SCRIPT' || tag === 'STYLE' || tag === 'IFRAME' || tag === 'OBJECT') {
      return '';
    }
    const inner = Array.from(el.childNodes).map(serializeNode).join('');
    if (ALLOWED_TAGS.has(tag)) {
      const lower = tag.toLowerCase();
      if (lower === 'br') return '<br>';
      return `<${lower}>${inner}</${lower}>`;
    }
    return inner;
  };

  return Array.from(root.childNodes).map(serializeNode).join('');
}
