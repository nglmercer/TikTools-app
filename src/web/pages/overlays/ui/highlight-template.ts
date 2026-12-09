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

export interface HighlightErrorRange {
  start: number;
  end: number;
}

interface OffsetToken extends HighlightToken {
  start: number;
  end: number;
}

function isTagStart(source: string, index: number): boolean {
  const next = source[index + 1];
  return next !== undefined && (next === '/' || next === '!' || /[A-Za-z]/.test(next));
}

export function tokenizeTemplate(source: string, errorRange?: HighlightErrorRange): HighlightToken[] {
  const tokens: OffsetToken[] = [];
  const emit = (kind: string | null, start: number, stop: number) => {
    if (stop > start) tokens.push({ kind, text: source.slice(start, stop), start, end: stop });
  };
  let index = 0;
  while (index < source.length) {
    if (source.startsWith('<!--', index)) {
      const end = source.indexOf('-->', index + 4);
      const stop = end < 0 ? source.length : end + 3;
      emit('tk-comment', index, stop);
      index = stop;
      continue;
    }
    if (source.startsWith('{{', index)) {
      const end = source.indexOf('}}', index + 2);
      const stop = end < 0 ? source.length : end + 2;
      emit('tk-interp', index, stop);
      index = stop;
      continue;
    }
    if (source.startsWith('<script', index) && /[\s/>]/.test(source[index + 7] ?? '')) {
      // Script bodies are code, not template: highlight only the tags
      // and leave the body plain so `<`/`{{` inside JS cannot create
      // bogus tag or interpolation tokens.
      index = tokenizeTag(source, index, emit);
      const close = source.indexOf('</script', index);
      const stop = close < 0 ? source.length : close;
      emit(null, index, stop);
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
    emit(null, index, stop);
    index = stop;
  }
  return errorRange
    ? markError(tokens, errorRange)
    : tokens.map((token) => ({ kind: token.kind, text: token.text }));
}

function markError(tokens: OffsetToken[], range: HighlightErrorRange): HighlightToken[] {
  const marked: HighlightToken[] = [];
  for (const token of tokens) {
    if (token.end <= range.start || token.start >= range.end) {
      marked.push({ kind: token.kind, text: token.text });
      continue;
    }
    const pieces: Array<{ kind: string | null; from: number; to: number }> = [];
    if (token.start < range.start) pieces.push({ kind: token.kind, from: token.start, to: range.start });
    pieces.push({ kind: 'tk-error', from: Math.max(token.start, range.start), to: Math.min(token.end, range.end) });
    if (token.end > range.end) pieces.push({ kind: token.kind, from: range.end, to: token.end });
    for (const piece of pieces) {
      marked.push({ kind: piece.kind, text: token.text.slice(piece.from - token.start, piece.to - token.start) });
    }
  }
  return marked;
}

type Emit = (kind: string | null, start: number, stop: number) => void;

function tokenizeTag(source: string, start: number, emit: Emit): number {
  let index = start;
  emit('tk-tag', index, index + 1);
  index += 1;
  if (source[index] === '/') {
    emit('tk-tag', index, index + 1);
    index += 1;
  }
  const nameStart = index;
  while (index < source.length && /[A-Za-z0-9-]/.test(source[index] ?? '')) index += 1;
  emit('tk-tag', nameStart, index);
  while (index < source.length) {
    const char = source[index] ?? '';
    if (char === '>') {
      emit('tk-tag', index, index + 1);
      return index + 1;
    }
    if (char === '/' && source[index + 1] === '>') {
      emit('tk-tag', index, index + 2);
      return index + 2;
    }
    if (/\s/.test(char)) {
      emit(null, index, index + 1);
      index += 1;
      continue;
    }
    const attrStart = index;
    while (index < source.length && !/[\s=/>]/.test(source[index] ?? '')) index += 1;
    const attrName = source.slice(attrStart, index);
    const directive = attrName.startsWith('@') || attrName.startsWith(':') || attrName.startsWith('v-');
    emit(directive ? 'tk-dir' : 'tk-attr', attrStart, index);
    let lookahead = index;
    while (lookahead < source.length && /\s/.test(source[lookahead] ?? '')) lookahead += 1;
    if (source[lookahead] !== '=') continue;
    emit(null, index, lookahead + 1);
    index = lookahead + 1;
    while (index < source.length && /\s/.test(source[index] ?? '')) {
      emit(null, index, index + 1);
      index += 1;
    }
    const quote = source[index];
    if (quote === '"' || quote === "'") {
      const valueStart = index;
      index += 1;
      while (index < source.length && source[index] !== quote) index += 1;
      index = Math.min(index + 1, source.length);
      emit('tk-string', valueStart, index);
    }
  }
  return index;
}
