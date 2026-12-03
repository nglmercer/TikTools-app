import { describe, expect, test } from 'vitest';
import { readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { applyConditionTemplate, type ConditionTemplate } from '../../../../src/automation/behavior/condition-templates.ts';
import { liveGoalTemplates } from '../../../../src/automation/behavior/live-goal-templates.ts';
import { moderationConditionTemplates } from '../../../../src/automation/behavior/moderation-templates.ts';
import { filterOutcome, matchesAllFilters, recordOutcome } from '../../../../src/automation/behavior/testing/filter-matcher.ts';
import { propertyOf } from '../../support/json.ts';

/**
 * The corpus is shared with the Rust matcher (`filters.rs` `corpus_tests`).
 * Rust is the contract;
 * this suite proves the test-support mirror agrees case by case, and that the template builders still emit the stored
 * filters the production cases evaluate.
 */
interface CorpusCase {
  label: string;
  event: string | Record<string, unknown>;
  matches: boolean;
  filter?: object;
  filters?: unknown;
  matchMode?: 'and' | 'or';
  anyOf?: unknown;
  template?: string;
  answers?: Record<string, string>;
  captures?: Record<string, string>;
}

interface Corpus {
  events: Record<string, Record<string, unknown>>;
  filterCases: CorpusCase[];
  recordCases: CorpusCase[];
  productionCases: CorpusCase[];
}

const corpus: Corpus = JSON.parse(
  readFileSync(resolve(dirname(fileURLToPath(import.meta.url)), '../../../../tests/fixtures/automation-filters/filter-corpus.json'), 'utf8'),
);

function filterOf(entry: CorpusCase): object {
  if (entry.filter === undefined) throw new Error(`corpus case "${entry.label}" has no filter`);
  return entry.filter;
}

function eventOf(entry: CorpusCase): unknown {
  if (typeof entry.event !== 'string') return entry.event;
  const named = corpus.events[entry.event];
  if (!named) throw new Error(`unknown corpus event ${entry.event}`);
  return named;
}

function templateById(id: string): ConditionTemplate {
  const found = [...liveGoalTemplates(), ...moderationConditionTemplates()].find((template) => template.id === id);
  if (!found) throw new Error(`unknown template ${id}`);
  return found;
}

describe('shared filter corpus', () => {
  test('covers every section', () => {
    expect(corpus.filterCases.length).toBeGreaterThan(100);
    expect(corpus.recordCases.length).toBeGreaterThan(0);
    expect(corpus.productionCases.length).toBeGreaterThan(0);
    const operators = new Set(corpus.filterCases.map((entry) => propertyOf(filterOf(entry), 'operator')));
    for (const operator of ['gte', 'gt', 'lte', 'lt', 'eq', 'neq', 'contains', 'starts-with', 'not-starts-with', 'in', 'is-true', 'is-false']) {
      expect(operators.has(operator)).toBe(true);
    }
  });

  test('filter cases agree with the host matcher', () => {
    const failures = corpus.filterCases
      .filter((entry) => filterOutcome(filterOf(entry), eventOf(entry)).matched !== entry.matches)
      .map((entry) => entry.label);
    expect(failures).toEqual([]);
  });

  test('filter captures agree with the host matcher', () => {
    const failures = corpus.filterCases
      .filter((entry) => {
        if (entry.captures === undefined) return false;
        const { captures } = filterOutcome(filterOf(entry), eventOf(entry));
        return JSON.stringify(captures) !== JSON.stringify(entry.captures);
      })
      .map((entry) => entry.label);
    expect(failures).toEqual([]);
  });

  test('record cases combine filters with AND like the host', () => {
    const failures = corpus.recordCases
      .filter((entry) => recordOutcome({ filters: entry.filters, matchMode: entry.matchMode, anyOf: entry.anyOf }, eventOf(entry)).matched !== entry.matches)
      .map((entry) => entry.label);
    expect(failures).toEqual([]);
  });

  test('record captures agree with the host matcher', () => {
    const failures = corpus.recordCases
      .filter((entry) => {
        if (entry.captures === undefined) return false;
        const { captures } = recordOutcome({ filters: entry.filters, matchMode: entry.matchMode, anyOf: entry.anyOf }, eventOf(entry));
        return JSON.stringify(captures) !== JSON.stringify(entry.captures);
      })
      .map((entry) => entry.label);
    expect(failures).toEqual([]);
  });

  test('production cases agree with the host matcher', () => {
    const failures = corpus.productionCases
      .filter((entry) => matchesAllFilters(entry.filters, eventOf(entry)) !== entry.matches)
      .map((entry) => entry.label);
    expect(failures).toEqual([]);
  });

  test('production filters are exactly what the template builders emit', () => {
    const templated = corpus.productionCases.filter((entry) => entry.template !== undefined);
    expect(templated.length).toBeGreaterThan(0);
    for (const entry of templated) {
      expect(applyConditionTemplate(templateById(entry.template ?? ''), entry.answers ?? {})).toEqual(entry.filters);
    }
  });
});
