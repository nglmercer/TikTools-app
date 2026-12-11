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
      // Script bodies are code, not template: the tags tokenize as
      // usual, the body gets the small JS/TS scanner below so `<`/`{{`
      // inside code cannot create bogus tag or interpolation tokens.
      index = tokenizeTag(source, index, emit);
      const close = source.indexOf('</script', index);
      const stop = close < 0 ? source.length : close;
      tokenizeScriptBody(source, index, stop, emit);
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
  const merged = mergeAdjacentTokens(tokens);
  return errorRange
    ? markError(merged, errorRange)
    : merged.map((token) => ({ kind: token.kind, text: token.text }));
}

/**
 * Coalesces adjacent same-class tokens without changing the highlighted
 * text. Script scanning intentionally emits punctuation and whitespace one
 * character at a time; rendering that directly creates tens of thousands of
 * Vue nodes for a maximum-size document and can freeze the editor while
 * typing. Merging is lossless because token concatenation and classes are
 * unchanged.
 */
function mergeAdjacentTokens(tokens: OffsetToken[]): OffsetToken[] {
  const merged: OffsetToken[] = [];
  for (const token of tokens) {
    const previous = merged.at(-1);
    if (previous && previous.kind === token.kind && previous.end === token.start) {
      previous.text += token.text;
      previous.end = token.end;
    } else {
      merged.push({ ...token });
    }
  }
  return merged;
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

const SCRIPT_KEYWORDS = new Set([
  'as', 'async', 'await', 'break', 'case', 'catch', 'class', 'const', 'continue',
  'default', 'delete', 'do', 'else', 'enum', 'export', 'extends', 'false', 'finally',
  'for', 'from', 'function', 'get', 'if', 'implements', 'import', 'in', 'instanceof',
  'interface', 'let', 'new', 'null', 'of', 'readonly', 'return', 'set', 'static',
  'super', 'switch', 'this', 'throw', 'true', 'try', 'type', 'typeof', 'undefined',
  'var', 'void', 'while', 'yield',
]);

const SCRIPT_TYPES = new Set([
  'any', 'bigint', 'boolean', 'never', 'number', 'object', 'string', 'symbol', 'unknown',
]);

/**
 * Minimal JS/TS scanner for `<script setup>` bodies: comments, strings
 * (template literals consumed whole), numbers, keywords and types are
 * classified; everything else stays plain. Hand-rolled on purpose —
 * the editor's token/offset invariants (lossless concatenation, error
 * ranges) are what a library highlighter (HTML-string output, extra
 * bundle weight) cannot preserve here.
 */
function tokenizeScriptBody(source: string, start: number, stop: number, emit: Emit): void {
  let index = start;
  while (index < stop) {
    const char = source[index] ?? '';
    if (char === '/' && source[index + 1] === '/') {
      const end = source.indexOf('\n', index + 2);
      const tokenStop = end < 0 || end > stop ? stop : end;
      emit('tk-comment', index, tokenStop);
      index = tokenStop;
      continue;
    }
    if (char === '/' && source[index + 1] === '*') {
      const end = source.indexOf('*/', index + 2);
      const tokenStop = end < 0 ? stop : Math.min(end + 2, stop);
      emit('tk-comment', index, tokenStop);
      index = tokenStop;
      continue;
    }
    if (char === "'" || char === '"' || char === '`') {
      let cursor = index + 1;
      while (cursor < stop) {
        const inside = source[cursor] ?? '';
        if (inside === '\\') {
          cursor += 2;
          continue;
        }
        cursor += 1;
        if (inside === char) break;
      }
      emit('tk-string', index, Math.min(cursor, stop));
      index = Math.min(cursor, stop);
      continue;
    }
    if (/[0-9]/.test(char)) {
      let cursor = index;
      while (cursor < stop && /[0-9a-fA-FxXoObBeE._]/.test(source[cursor] ?? '')) cursor += 1;
      emit('tk-number', index, cursor);
      index = cursor;
      continue;
    }
    if (/[A-Za-z_$]/.test(char)) {
      let cursor = index;
      while (cursor < stop && /[A-Za-z0-9_$]/.test(source[cursor] ?? '')) cursor += 1;
      const word = source.slice(index, cursor);
      const kind = SCRIPT_KEYWORDS.has(word)
        ? 'tk-keyword'
        : SCRIPT_TYPES.has(word) || /^[A-Z]/.test(word)
          ? 'tk-type'
          : null;
      emit(kind, index, cursor);
      index = cursor;
      continue;
    }
    emit(null, index, index + 1);
    index += 1;
  }
}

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
    if (char === '/') {
      // A stray slash inside a malformed tag is not a self-close marker.
      // Consume it explicitly: attribute scanning stops at '/', so without
      // this branch an intermediate edit such as `<p</template>` loops forever.
      emit(null, index, index + 1);
      index += 1;
      continue;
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
