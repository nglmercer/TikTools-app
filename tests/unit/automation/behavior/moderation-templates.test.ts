import { afterEach, describe, expect, test } from 'vitest';

import {
  applyConditionTemplate,
  clearConditionTemplates,
  conditionTemplatesFor,
  type ConditionTemplate,
} from '../../../../src/automation/behavior/condition-templates.ts';
import { matchesFilter } from '../../../../src/automation/behavior/testing/filter-matcher.ts';
import { moderationConditionTemplates, registerModerationTemplates } from '../../../../src/automation/behavior/moderation-templates.ts';
import { EVENT_KIND } from '../../../shared/index.ts';
import { automationEvent, commentIntel } from '../../support/automation-event.ts';

afterEach(() => {
  clearConditionTemplates();
});

describe('moderation condition templates', () => {
  test('low/medium/high target chat with descending thresholds', () => {
    registerModerationTemplates();
    registerModerationTemplates();
    const found = conditionTemplatesFor(EVENT_KIND.tiktokChat);
    expect(found.map((template) => template.id)).toEqual([
      'moderation-low',
      'moderation-medium',
      'moderation-high',
    ]);
    expect(conditionTemplatesFor(EVENT_KIND.tiktokGift)).toEqual([]);
    expect(found.map((template) => template.params?.[0]?.default)).toEqual([undefined, undefined, '0.7']);
    for (const template of found) {
      // Every row references a declared param or a literal: the config
      // modal can always resolve what it shows.
      const keys = new Set((template.params ?? []).map((param) => param.key));
      for (const row of template.rows) {
        if (typeof row.value !== 'string') expect(keys.has(row.value.param)).toBe(true);
      }
    }
  });

  test('high bundles a configurable confidence threshold', () => {
    const high = moderationConditionTemplates().find((template) => template.id === 'moderation-high');
    expect(high?.rows).toHaveLength(2);
    expect(high?.rows[1]).toEqual({
      path: 'event.intel.providers.moderation.comment.moderation.confidence',
      operator: 'gte',
      value: { param: 'confidence' },
    });
  });

  test('applied templates match through the real filter engine', () => {
    const intelFor = (severity: string, confidence: number) => ({
      ...commentIntel(),
      providers: { moderation: { comment: { moderation: { severity, confidence } } } },
    });
    const withSeverity = (severity: string, confidence: number) =>
      automationEvent({ type: EVENT_KIND.tiktokChat, data: {}, intel: intelFor(severity, confidence) });
    const mustFind = (id: string): ConditionTemplate => {
      const found = moderationConditionTemplates().find((template) => template.id === id);
      if (!found) throw new Error(`missing template ${id}`);
      return found;
    };
    const matches = (id: string, answers: Record<string, string>, severity: string, confidence: number): boolean =>
      applyConditionTemplate(mustFind(id), answers).every((filter) => matchesFilter(filter, withSeverity(severity, confidence)));
    // Lenient passes everything except high-severity verdicts.
    expect(matches('moderation-low', {}, 'low', 0.5)).toBe(true);
    expect(matches('moderation-low', {}, 'medium', 0.5)).toBe(true);
    expect(matches('moderation-low', {}, 'high', 0.99)).toBe(false);
    // Balanced passes only clean verdicts.
    expect(matches('moderation-medium', {}, 'low', 0.1)).toBe(true);
    expect(matches('moderation-medium', {}, 'medium', 0.9)).toBe(false);
    // Strict additionally demands a confident classifier, tunable per answer.
    expect(matches('moderation-high', {}, 'low', 0.7)).toBe(true);
    expect(matches('moderation-high', {}, 'low', 0.4)).toBe(false);
    expect(matches('moderation-high', { confidence: '0.3' }, 'low', 0.4)).toBe(true);
    expect(matches('moderation-high', {}, 'medium', 0.99)).toBe(false);
  });
});
