/**
 * Minimal syntax highlighting for widget templates.
 *
 * Hand-made on purpose: the template grammar is a restricted subset (tags,
 * static/bound attributes, directives, `{{ }}`, comments), so a small
 * scanner is exact for what can appear and costs nothing at runtime —
 * no highlight.js/Prism/Shiki weight in the desktop bundle, and directive
 * vs attribute coloring that generic HTML highlighters do not offer.
 * The scanner emits plain tokens; the editor renders them as text nodes,
 * so template source can never become live markup.
 */

export interface HighlightToken {
  /** CSS class for the token kind, or null for plain text. */
  kind: string | null;
  text: string;
}

function isTagStart(source: string, index: number): boolean {
  const next = source[index + 1];
  return next !== undefined && (next === '/' || next === '!' || /[A-Za-z]/.test(next));
}

export function tokenizeTemplate(source: string): HighlightToken[] {
  const tokens: HighlightToken[] = [];
  const emit = (kind: string | null, text: string) => {
    if (text) tokens.push({ kind, text });
  };
  let index = 0;
  while (index < source.length) {
    if (source.startsWith('<!--', index)) {
      const end = source.indexOf('-->', index + 4);
      const stop = end < 0 ? source.length : end + 3;
      emit('tk-comment', source.slice(index, stop));
      index = stop;
      continue;
    }
    if (source.startsWith('{{', index)) {
      const end = source.indexOf('}}', index + 2);
      const stop = end < 0 ? source.length : end + 2;
      emit('tk-interp', source.slice(index, stop));
      index = stop;
      continue;
    }
    if (source[index] === '<' && isTagStart(source, index)) {
      index = tokenizeTag(source, index, emit);
      continue;
    }
    const nextTag = source.indexOf('<', index + 1);
    const nextInterp = source.indexOf('{{', index + 1);
    const stops = [nextTag, nextInterp].filter((value) => value >= 0);
    const stop = stops.length > 0 ? Math.min(...stops) : source.length;
    emit(null, source.slice(index, stop));
    index = stop;
  }
  return tokens;
}

function tokenizeTag(
  source: string,
  start: number,
  emit: (kind: string | null, text: string) => void,
): number {
  let index = start;
  emit('tk-tag', '<');
  index += 1;
  if (source[index] === '/') {
    emit('tk-tag', '/');
    index += 1;
  }
  const nameStart = index;
  while (index < source.length && /[A-Za-z0-9-]/.test(source[index] ?? '')) index += 1;
  emit('tk-tag', source.slice(nameStart, index));
  while (index < source.length) {
    const char = source[index] ?? '';
    if (char === '>') {
      emit('tk-tag', '>');
      return index + 1;
    }
    if (char === '/' && source[index + 1] === '>') {
      emit('tk-tag', '/>');
      return index + 2;
    }
    if (/\s/.test(char)) {
      emit(null, char);
      index += 1;
      continue;
    }
    const attrStart = index;
    while (index < source.length && !/[\s=/>]/.test(source[index] ?? '')) index += 1;
    const attrName = source.slice(attrStart, index);
    const directive = attrName.startsWith('@') || attrName.startsWith(':') || attrName.startsWith('v-');
    emit(directive ? 'tk-dir' : 'tk-attr', attrName);
    let lookahead = index;
    while (lookahead < source.length && /\s/.test(source[lookahead] ?? '')) lookahead += 1;
    if (source[lookahead] !== '=') continue;
    emit(null, source.slice(index, lookahead + 1));
    index = lookahead + 1;
    while (index < source.length && /\s/.test(source[index] ?? '')) {
      emit(null, source[index] ?? '');
      index += 1;
    }
    const quote = source[index];
    if (quote === '"' || quote === "'") {
      const valueStart = index;
      index += 1;
      while (index < source.length && source[index] !== quote) index += 1;
      index = Math.min(index + 1, source.length);
      emit('tk-string', source.slice(valueStart, index));
    }
  }
  return index;
}
