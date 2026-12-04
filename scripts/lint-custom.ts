#!/usr/bin/env bun
/**
 * Project-specific lint enforcements that oxlint cannot express as of 1.x
 * (no user-defined esquery selectors, no template-AST plugins). These run
 * next to `oxlint-vize` in `frontend-lint` and cost milliseconds.
 *
 * 1. `.vue` templates must not use native `<details>`/`<summary>` — the
 *    styled disclosure primitive is <BaseDisclosure>. Previously enforced
 *    through no-restricted-syntax VElement selectors in eslint.
 * 2. Tests must resolve translated text through testMessage(locale, key),
 *    never a `locale === 'x' ? 'literal'` ternary. Previously a
 *    no-restricted-syntax ConditionalExpression selector in eslint.
 * 3. Unit tests must take RPC methods, topics, event kinds, plugin ids, error codes, account states and
 *    fixture ids from tests/shared instead of retyping them (see scripts/test-literals.ts). E2E specs are
 *    exempt: page-side scripts cannot import, so their literals stay.
 * 4. Tests stay readable for review: lines of at most 160 characters and one statement per line
 *    (a `for (;;)` header is fine). There is no formatter for tests, so this keeps the diffs reviewable.
 * 5. `as unknown as` is a ratchet: the per-file counts below are the documented trust boundaries
 *    that remain after the typed-contract migration (host transport unions, generated literals,
 *    payloads validated downstream). Counts may shrink but never grow; a new boundary needs the
 *    same justification — validate the value or construct it instead of asserting it.
 *
 * If oxlint gains selector/plugin support for these (or vize grows native
 * template-element rules), this script should retire in their favor; track
 * upstream before extending it further.
 */
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import * as sharedTokens from '../tests/shared/index.ts';

const root = process.cwd();
const problems: string[] = [];

function* walk(dir: string): Generator<string> {
  for (const entry of readdirSync(dir)) {
    if (entry === 'node_modules' || entry === 'dist' || entry.startsWith('.')) continue;
    const path = join(dir, entry);
    if (statSync(path).isDirectory()) yield* walk(path);
    else yield path;
  }
}

const lineOf = (text: string, index: number) => text.slice(0, index).split('\n').length;

// Native disclosure elements are banned in templates; a hit inside a script
// string is rare enough that flagging it is still acceptable (it should use
// the primitive too). Comments in templates with literal examples count as
// documentation, so `<details>` inside an HTML comment is ignored.
const DETAILS = /<(details|summary)[\s>/]/g;
for (const scope of ['src']) {
  for (const file of walk(join(root, scope))) {
    if (!file.endsWith('.vue')) continue;
    // Only the template region is enforced, matching the original template-AST
    // rule: mentions in script comments or documentation strings are fine.
    const source = readFileSync(file, 'utf8');
    const at = source.search(/<template[\s>]/);
    const template = source.match(/<template[\s\S]*?<\/template>/)?.[0] ?? '';
    const text = template.replace(/<!--[\s\S]*?-->/g, '');
    for (const match of text.matchAll(DETAILS)) {
      const line = at < 0 ? 1 : lineOf(source, at + match.index);
      problems.push(`${file}:${line} use <BaseDisclosure> instead of <${match[1]}>`);
    }
  }
}

// Hardcoded translated literals behind locale ternaries in tests.
const LOCALE_TERNARY = /\blocale\s*===?\s*['"][^'"]+['"]\s*\?\s*['"]/g;
for (const scope of ['tests', 'src']) {
  for (const file of walk(join(root, scope))) {
    if (!(file.includes('tests/') || file.endsWith('.test.ts'))) continue;
    if (!file.endsWith('.ts')) continue;
    const text = readFileSync(file, 'utf8');
    for (const match of text.matchAll(LOCALE_TERNARY)) {
      problems.push(`${file}:${lineOf(text, match.index)} use testMessage(locale, key) instead of a hardcoded translated string`);
    }
  }
}

const withoutLiterals = (line: string) => line
  .replace(/'(?:[^'\\]|\\.)*'|"(?:[^"\\]|\\.)*"|`(?:[^`\\]|\\.)*`/g, "''")
  .replace(/\/\/.*$/, '');

// Shared test tokens must not be retyped in unit, e2e or site tests.
const SHARED_GROUPS = ['RPC', 'TOPIC', 'EVENT_KIND', 'PLUGIN_ID', 'ACTION_TYPE', 'ACCOUNT_STATE', 'ERROR_CODE', 'FIXTURE_ID', 'STORAGE_KEY'] as const;
const sharedValues = new Map<string, string>();
for (const group of SHARED_GROUPS) for (const [key, value] of Object.entries(sharedTokens[group])) sharedValues.set(value as string, `${group}.${key}`);
const routeValues = new Map<string, string>();
for (const [key, value] of Object.entries(sharedTokens.ROUTE)) routeValues.set(value, `ROUTE.${key}`);
const IMPORT_OR_TYPE = /^\s*(import|export)\b.*\bfrom\b|^\s*(export\s+)?type\s|'\s*\|\s*'|`|vi\.mock\(/;
// Code that runs inside the page (page.evaluate, addInitScript, the fake host and the plugin frame script)
// cannot import tests/shared, so its literals stay. These two files are page code from top to bottom.
const PAGE_SIDE_FILES = ['tests/e2e/fixtures/tiktools-host.ts', 'tests/e2e/fixtures/plugin-frame.ts'];
const PAGE_CALL = /\b(evaluate|evaluateHandle|addInitScript|waitForFunction)\(/;
const parenDelta = (line: string) => {
  const code = withoutLiterals(line);
  return (code.match(/\(/g)?.length ?? 0) - (code.match(/\)/g)?.length ?? 0);
};
for (const scope of ['unit', 'e2e', 'site']) {
  for (const file of walk(join(root, 'tests', scope))) {
    if (!file.endsWith('.ts') || PAGE_SIDE_FILES.some((suffix) => file.endsWith(suffix))) continue;
    let pageDepth = 0;
    let inTemplate = false;
    readFileSync(file, 'utf8').split('\n').forEach((line, index) => {
      // A multi-line template literal in an e2e spec is a script sent to the page (a fake host layer).
      const wasInTemplate = inTemplate;
      if ((line.match(/(?<!\\)`/g)?.length ?? 0) % 2 === 1) inTemplate = !inTemplate;
      if (scope !== 'unit' && (wasInTemplate || inTemplate)) return;
      if (scope !== 'unit' && (pageDepth > 0 || PAGE_CALL.test(line))) {
        pageDepth = Math.max(0, pageDepth + parenDelta(line));
        return;
      }
      if (IMPORT_OR_TYPE.test(line)) return;
      for (const match of line.matchAll(/'([a-z][a-z0-9]*(?:[._:-][a-z0-9]+)+)'/g)) {
        const token = sharedValues.get(match[1]!);
        if (token) problems.push(`${file}:${index + 1} use ${token} from tests/shared instead of '${match[1]}'`);
      }
      for (const match of line.matchAll(/\.goto\(\s*'([^']+)'/g)) {
        const token = routeValues.get(match[1]!);
        if (token) problems.push(`${file}:${index + 1} use ${token} from tests/shared instead of '${match[1]}'`);
      }
    });
  }
}

// Readability: line length and one statement per line in tests.
const MAX_TEST_LINE = 160;
for (const file of walk(join(root, 'tests'))) {
  if (!file.endsWith('.ts') || file.includes('-snapshots')) continue;
  readFileSync(file, 'utf8').split('\n').forEach((line, index) => {
    const where = `${file}:${index + 1}`;
    if (line.length > MAX_TEST_LINE && !line.includes('http') && !/^\s*(import|export)\b/.test(line)) {
      problems.push(`${where} line has ${line.length} characters; split it (max ${MAX_TEST_LINE})`);
    }
    if (/^\s*(\*|\/\*|\/\/)/.test(line)) return;
    const code = withoutLiterals(line);
    if (/;\s+[^\s}/)]/.test(code) && !/\bfor\s*\(/.test(code)) problems.push(`${where} put each statement on its own line`);
  });
}

// `as unknown as` bypasses checking on both sides; it survives only where the
// value crosses a trust boundary the type system cannot express (a generated
// literal, a transport union, a payload re-validated downstream). Baseline is a
// ratchet: shrink it when a boundary disappears, never raise it.
const UNKNOWN_ASSERTION_BASELINE: Record<string, number> = {
  'src/automation/event-registry.ts': 1,
  'src/web/entities/overlay/api/cloud-overlays-api.ts': 1,
  'src/web/entities/plugin-package/lib/install-error.ts': 1,
  'src/web/entities/rule-template/model/library-contracts.ts': 2,
  'src/web/shared/api/control-client.ts': 1,
};
const UNKNOWN_ASSERTION = /as\s+unknown\s+as\b/g;
for (const scope of ['src', 'packages']) {
  for (const file of walk(join(root, scope))) {
    if (!/\.(?:ts|vue|tsx)$/.test(file)) continue;
    const relative = file.slice(root.length + 1);
    const count = [...readFileSync(file, 'utf8').matchAll(UNKNOWN_ASSERTION)].length;
    const allowed = UNKNOWN_ASSERTION_BASELINE[relative] ?? 0;
    if (count > allowed) {
      problems.push(`${relative} has ${count} 'as unknown as' casts (baseline ${allowed}); validate the value or construct it instead`);
    }
  }
}

if (problems.length) {
  console.error(problems.join('\n'));
  process.exit(1);
}
console.log('custom lint checks passed');
