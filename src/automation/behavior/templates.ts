import type { AutomationEvent, JsonObject, JsonValue } from '../types.ts';

const PLACEHOLDER = /\{\{\s*([^}]+?)\s*\}\}/g;

export function renderTemplate(template: string, event: AutomationEvent): string {
  return template.replace(PLACEHOLDER, (_match, rawExpression: string) => resolveExpression(event, rawExpression.trim()));
}

/** Resolves one template expression with `||` fallback chaining:
 * `{{ intel.comment.language.top || 'es' }}` tries each segment in order and
 * the first value that is present and not an empty string wins; a quoted
 * segment is a literal default. Detection data is optional — no processor may
 * be installed — so automations always need that tail instead of hoping one
 * provider ran. When nothing resolves the span renders empty, exactly as an
 * unknown path did before. */
export function resolveExpression(event: AutomationEvent, expression: string): string {
  for (const segment of splitFallbacks(expression)) {
    const trimmed = segment.trim();
    if (!trimmed) continue;
    const literal = unquoteLiteral(trimmed);
    if (literal !== undefined) {
      if (literal !== '') return literal;
      continue;
    }
    const value = readEventPath(event, trimmed);
    if (value === undefined || value === null) continue;
    if (typeof value === 'string') {
      if (value !== '') return value;
      continue;
    }
    return readString(value);
  }
  return '';
}

/** Splits an expression on top-level `||` separators. Pipes inside quoted
 * literals stay literal text. */
function splitFallbacks(expression: string): string[] {
  const segments: string[] = [];
  let quote = '';
  let start = 0;
  for (let index = 0; index < expression.length; index += 1) {
    const char = expression[index];
    if (quote) {
      if (char === quote) quote = '';
    } else if (char === "'" || char === '"') {
      quote = char;
    } else if (char === '|' && expression[index + 1] === '|') {
      segments.push(expression.slice(start, index));
      index += 1;
      start = index + 1;
    }
  }
  segments.push(expression.slice(start));
  return segments;
}

function unquoteLiteral(segment: string): string | undefined {
  if (segment.length >= 2) {
    const first = segment[0] ?? '';
    if ((first === "'" || first === '"') && segment[segment.length - 1] === first) {
      return segment.slice(1, -1);
    }
  }
  return undefined;
}

/**
 * Render a JSON template in a single pass. Values that land inside a JSON
 * string literal are escaped, so viewer text containing quotes, backslashes
 * or newlines (or `{{...}}` of its own) cannot break or rewrite the document.
 */
export function renderJsonTemplate(template: string, event: AutomationEvent): JsonValue {
  let rendered = '';
  let last = 0;
  let inString = false;
  let escaped = false;
  for (const match of template.matchAll(PLACEHOLDER)) {
    const literal = template.slice(last, match.index);
    for (const char of literal) {
      if (escaped) escaped = false;
      else if (inString && char === '\\') escaped = true;
      else if (char === '"') inString = !inString;
    }
    const value = resolveExpression(event, (match[1] ?? '').trim());
    rendered += literal + (inString ? JSON.stringify(value).slice(1, -1) : value);
    escaped = false;
    last = match.index + match[0].length;
  }
  rendered += template.slice(last);
  try {
    const parsed = JSON.parse(rendered) as unknown;
    if (!isJsonValue(parsed)) throw new Error('JSON value is not safe.');
    return parsed;
  } catch {
    throw new Error('Template did not produce valid JSON.');
  }
}

export function readEventPath(event: AutomationEvent, path: string): JsonValue | undefined {
  const root: JsonObject = { event: event as JsonValue, data: event.data, user: event.user ?? null };
  let current: JsonValue | undefined = root;
  for (const part of path.split('.').map((entry) => entry.trim()).filter(Boolean)) {
    if (current === null || current === undefined || typeof current !== 'object') return undefined;
    // Own keys only: `constructor`/`__proto__` must not resolve to prototype members.
    if (!Object.hasOwn(current, part)) return undefined;
    current = Array.isArray(current) ? current[Number(part)] : (current as JsonObject)[part];
  }
  return current;
}

function readString(value: JsonValue | undefined): string {
  if (value === undefined || value === null) return '';
  if (typeof value === 'string' || typeof value === 'number' || typeof value === 'boolean') return String(value);
  return JSON.stringify(value);
}

function isJsonValue(value: unknown): value is JsonValue {
  if (value === null || typeof value === 'string' || typeof value === 'number' || typeof value === 'boolean') return true;
  if (Array.isArray(value)) return value.every(isJsonValue);
  return Boolean(value) && typeof value === 'object' && Object.values(value as Record<string, unknown>).every((entry) => entry === undefined || isJsonValue(entry));
}
