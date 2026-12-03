import { afterEach, describe, expect, test } from 'vitest';

import {
  applySnapshotContributions,
  resetAutocompleteRegistry,
  syncAutocompletePluginStates,
} from '../../../../src/automation/autocomplete-registry.ts';
import type { PluginAutocompleteContribution } from '../../../../src/automation/behavior/types.ts';
import { fieldsForTrigger, findField, operatorsFor, operatorsForPath } from '../../../../src/automation/behavior/fields.ts';
import { matchesFilter } from '../../../../src/automation/behavior/testing/filter-matcher.ts';
import { sampleEventForType } from '../../../../src/automation/event-registry.ts';
import { EVENT_KIND } from '../../../shared/index.ts';

describe('condition fields', () => {
  test('every field a trigger offers resolves against that trigger sample event', () => {
    const sample = sampleEventForType(EVENT_KIND.tiktokGift);
    const paths = fieldsForTrigger(EVENT_KIND.tiktokGift).map((field) => field.path);

    expect(paths).toContain('event.data.giftName');
    expect(paths).toContain('event.user.uniqueId');
    // The gift sample carries every gift field, so an `eq` against its own
    // value must pass — that is what proves the paths are not typos.
    expect(matchesFilter({ path: 'event.data.giftName', operator: 'eq', value: 'Rose' }, sample)).toBe(true);
    expect(matchesFilter({ path: 'event.data.diamondCount', operator: 'gte', value: '1' }, sample)).toBe(true);
  });

  test('the operators on offer match the kind of value the field holds', () => {
    expect(operatorsFor('number')).toContain('gte');
    expect(operatorsFor('number')).not.toContain('contains');
    expect(operatorsFor('boolean')).toEqual(['is-true', 'is-false']);
    expect(operatorsFor('gift')).toEqual(['eq', 'neq', 'in']);
    expect(operatorsFor('text')).toContain('starts-with');
  });

  test('a gift field asks for the gift picker and a viewer field for the viewer picker', () => {
    expect(findField(EVENT_KIND.tiktokGift, 'event.data.giftName')?.kind).toBe('gift');
    expect(findField(EVENT_KIND.tiktokGift, 'event.user.uniqueId')?.kind).toBe('user');
    expect(findField(EVENT_KIND.tiktokGift, 'event.data.repeatEnd')?.kind).toBe('boolean');
  });

  test('a hand-written path is unknown, which is what makes the editor fall back to free text', () => {
    expect(findField(EVENT_KIND.tiktokGift, 'event.data.whatever')).toBeUndefined();
  });

  test('every trigger offers at least one field', () => {
    for (const trigger of [EVENT_KIND.tiktokGift, EVENT_KIND.tiktokChat, EVENT_KIND.tiktokLike, 'points.awarded', EVENT_KIND.tiktokFollow] as const) {
      expect(fieldsForTrigger(trigger).length).toBeGreaterThan(0);
    }
  });
});

describe('operatorsForPath', () => {
  test('registry paths keep their kind operators', () => {
    expect(findField(EVENT_KIND.tiktokChat, 'event.data.comment')?.kind).toBe('text');
    expect(operatorsForPath(EVENT_KIND.tiktokChat, 'event.data.comment')).toEqual([
      'eq',
      'neq',
      'in',
      'contains',
      'starts-with',
      'not-starts-with',
    ]);
    expect(findField(EVENT_KIND.tiktokGift, 'event.data.repeatEnd')?.kind).toBe('boolean');
    expect(operatorsForPath(EVENT_KIND.tiktokGift, 'event.data.repeatEnd')).toEqual([
      'is-true',
      'is-false',
    ]);
  });

  test('custom paths offer text operators plus boolean assertions', () => {
    // Provider-namespaced enrichment is deliberately absent from the
    // registry; the advanced custom path still needs `is-true` so the
    // calibrated spam evidence stays filterable and editable.
    const path = 'event.intel.providers.textintel.comment.spam.calibrated';
    expect(findField(EVENT_KIND.tiktokChat, path)).toBeUndefined();
    expect(operatorsForPath(EVENT_KIND.tiktokChat, path)).toEqual([
      'eq',
      'neq',
      'in',
      'contains',
      'starts-with',
      'not-starts-with',
      'is-true',
      'is-false',
    ]);
  });
});

describe('plugin availability gating', () => {
  afterEach(() => {
    resetAutocompleteRegistry();
  });

  /** Host-stamped shape of the TextIntel manifest `autocomplete` section. */
  function seedTextintel(): void {
    const entries: PluginAutocompleteContribution[] = [
      {
        id: 'textintel/stable-views',
        pluginId: 'textintel',
        prefixes: ['event.intel.comment.', 'event.intel.user.'],
        source: { kind: 'plugin', pluginId: 'textintel' },
      },
    ];
    applySnapshotContributions(entries);
  }

  test('condition fields hide textintel enrichment while it is disabled', () => {
    seedTextintel();
    syncAutocompletePluginStates([{ id: 'textintel', installed: true, enabled: false }]);
    const paths = fieldsForTrigger(EVENT_KIND.tiktokChat).map((field) => field.path);
    expect(paths.some((path) => path.startsWith('event.intel.comment.'))).toBe(false);
    expect(paths.some((path) => path.startsWith('event.intel.user.'))).toBe(false);
    // Core data fields and the host-stamped processing status survive.
    expect(paths).toContain('event.data.comment');
    expect(paths).toContain('event.intel.processing.status');
  });

  test('condition fields offer textintel enrichment while it is available', () => {
    seedTextintel();
    const paths = fieldsForTrigger(EVENT_KIND.tiktokChat).map((field) => field.path);
    expect(paths).toContain('event.intel.comment.tts.text');
    syncAutocompletePluginStates([{ id: 'textintel', installed: true, enabled: true }]);
    expect(fieldsForTrigger(EVENT_KIND.tiktokChat).map((field) => field.path))
      .toContain('event.intel.comment.tts.text');
  });
});
