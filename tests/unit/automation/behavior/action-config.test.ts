import { describe, expect, test } from 'vitest';

import {
  defaultActionConfig,
  normalizeActionConfig,
  schemaForActionType,
  uiHintsForActionType,
} from '../../../../src/automation/behavior/action-config.ts';
import type { ActionTypeDefinition } from '../../../../src/automation/behavior/types.ts';
import { propertyOf } from '../../support/json.ts';

function rangeAction(): ActionTypeDefinition {
  return {
    id: 'audio.play.process',
    title: { default: 'Play a sound', i18key: 'x' },
    description: { default: 'Play', i18key: 'x' },
    tag: 'audio',
    source: { kind: 'builtin' },
    requiredCapabilities: [],
    fields: [
      {
        key: 'volume',
        label: { default: 'Volume', i18key: 'x' },
        kind: 'range',
        value: '1',
        min: 0,
        max: 1,
        step: 0.05,
      },
    ],
  };
}

function schemaDecisionAction(): ActionTypeDefinition {
  return {
    id: 'core.decision',
    title: { default: 'Decision', i18key: 'x' },
    description: { default: 'Decide', i18key: 'x' },
    tag: 'moderation',
    source: { kind: 'builtin' },
    requiredCapabilities: [],
    configSchema: {
      type: 'object',
      properties: {
        action: { type: 'string', default: 'suppress', enum: ['allow', 'review', 'redact', 'suppress', 'drop'] },
        targets: {
          type: 'array',
          default: ['feed', 'automation', 'tts', 'points'],
          uniqueItems: true,
          items: { type: 'string', enum: ['feed', 'automation', 'tts', 'points'] },
        },
        confidence: { type: 'number', default: 1, minimum: 0, maximum: 1 },
      },
    },
  };
}

describe('range action fields', () => {
  test('schema carries the number type with bounds', () => {
    const schema = propertyOf(schemaForActionType(rangeAction()), 'properties');
    expect(propertyOf(schema, 'volume')).toMatchObject({ type: 'number', minimum: 0, maximum: 1, multipleOf: 0.05 });
  });

  test('ui hints keep the range kind for the renderer', () => {
    const hints = propertyOf(uiHintsForActionType(rangeAction()), 'fields');
    expect(propertyOf(propertyOf(hints, 'volume'), 'kind')).toBe('range');
  });

  test('defaults and normalization stay numeric', () => {
    expect(defaultActionConfig(rangeAction())).toMatchObject({ volume: 1 });
    expect(normalizeActionConfig(rangeAction(), { volume: 0.5 })).toMatchObject({ volume: 0.5 });
    expect(normalizeActionConfig(rangeAction(), { volume: 'garbage' })).toMatchObject({ volume: 1 });
    expect(normalizeActionConfig(rangeAction(), {})).toMatchObject({ volume: 1 });
  });
});

describe('schema-backed decision actions', () => {
  test('manual creation starts with editable array targets', () => {
    expect(defaultActionConfig(schemaDecisionAction())).toMatchObject({
      action: 'suppress',
      targets: ['feed', 'automation', 'tts', 'points'],
      confidence: 1,
    });
  });

  test('schema validation keeps canonical array targets and rejects malformed values', () => {
    expect(normalizeActionConfig(schemaDecisionAction(), { targets: ['feed', 'tts'], confidence: 0.5 })).toMatchObject({
      targets: ['feed', 'tts'],
      confidence: 0.5,
    });
    expect(() => normalizeActionConfig(schemaDecisionAction(), { targets: 'feed,tts' })).toThrow('must be an array');
    expect(() => normalizeActionConfig(schemaDecisionAction(), { targets: ['feed', 'feed'] })).toThrow('must not repeat');
    expect(() => normalizeActionConfig(schemaDecisionAction(), { targets: ['feed', 'everywhere'] })).toThrow('invalid option');
    expect(() => normalizeActionConfig(schemaDecisionAction(), { action: 'everywhere' })).toThrow('invalid option');
    expect(() => normalizeActionConfig(schemaDecisionAction(), { confidence: 2 })).toThrow('above the maximum');
  });
});
