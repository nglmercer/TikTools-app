import { describe, expect, it } from 'vitest';
import { MAX_PRESETS, parsePresets } from '../../../../../../src/web/entities/overlay/model/presets-store.ts';

describe('overlay presets', () => {
  it('keeps well-formed presets and drops malformed ones', () => {
    const stored = {
      items: [
        { id: 'a', name: 'Gift', kind: 'gift', design: { radius: 8 } },
        { id: '', name: 'No id', kind: 'gift', design: {} },
        { id: 'b', name: 'Unknown kind', kind: 'nope', design: {} },
        { id: 'c', name: '', kind: 'chat', design: {} },
      ],
    };
    expect(parsePresets(JSON.stringify(stored))).toEqual([{ id: 'a', name: 'Gift', kind: 'gift', design: { radius: 8 } }]);
    expect(parsePresets('not json')).toEqual([]);
    expect(parsePresets(null)).toEqual([]);
  });

  it('caps the stored list', () => {
    const items = Array.from({ length: MAX_PRESETS + 5 }, (_, index) => ({
      id: `p${index}`,
      name: `Preset ${index}`,
      kind: 'gift',
      design: {},
    }));
    expect(parsePresets(JSON.stringify({ items }))).toHaveLength(MAX_PRESETS);
  });
});
