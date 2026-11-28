import { describe, expect, it } from 'vitest';
import { EVENT_KIND, FIXTURE_ID } from '../../../../../shared/index.ts';
import {
  sourceKey,
  toRankingDefinition,
  validateRanking,
  type RankingDraft,
} from '../../../../../../src/web/pages/rankings/lib/ranking-draft.ts';

const like = { source: EVENT_KIND.tiktokLike, metric: 'like.count', weight: 1, enabled: true };
const gift = { source: EVENT_KIND.tiktokGift, metric: 'coins', weight: 1, enabled: true };

function draft(overrides: Partial<RankingDraft> = {}): RankingDraft {
  return {
    id: 'top-likers',
    creator: 'creator',
    room: FIXTURE_ID.room1,
    group: 'user',
    limit: 10,
    windowType: 'session',
    duration: 60,
    maxEvents: 10000,
    utcOffset: 0,
    sources: [like],
    giftOverrides: {},
    limitUsers: false,
    maxContributions: 0,
    cooldownMs: 0,
    maxUsers: 10000,
    ...overrides,
  };
}

describe('validateRanking', () => {
  it('accepts a complete session ranking', () => {
    expect(validateRanking(draft())).toBeNull();
  });

  it('rejects a ranking without sources or with a blank id', () => {
    expect(validateRanking(draft({ sources: [] }))).toBe('invalid');
    expect(validateRanking(draft({ id: '  ' }))).toBe('invalid');
  });

  it('rejects user limits that set neither a contribution cap nor a cooldown', () => {
    expect(validateRanking(draft({ limitUsers: true }))).toBe('invalid');
    expect(validateRanking(draft({ limitUsers: true, cooldownMs: 500 }))).toBeNull();
  });

  it('bounds the daily offset and the rolling window', () => {
    expect(validateRanking(draft({ windowType: 'daily', utcOffset: 841 }))).toBe('invalid');
    expect(validateRanking(draft({ windowType: 'daily', utcOffset: -300 }))).toBeNull();
    expect(validateRanking(draft({ windowType: 'rolling', duration: 0 }))).toBe('invalid');
  });

  it('reports duplicate gift ids as a gift problem', () => {
    const rules = [{ giftId: 'rose', multiplier: 1 }, { giftId: ' rose ', multiplier: 2 }];
    expect(validateRanking(draft({ sources: [gift], giftOverrides: { [sourceKey(gift)]: rules } }))).toBe('invalidGift');
  });

  it('requires option grouping and a session window for vote sources', () => {
    const vote = { source: 'competition.vote', metric: 'vote.count', weight: 1, enabled: true };
    expect(validateRanking(draft({ sources: [vote] }))).toBe('invalidGroup');
    expect(validateRanking(draft({ sources: [vote], group: 'option' }))).toBeNull();
    expect(validateRanking(draft({ sources: [vote], group: 'option', windowType: 'daily' }))).toBe('invalidGroup');
  });

  it('allows team grouping only from plugin or custom sources', () => {
    expect(validateRanking(draft({ group: 'team' }))).toBe('invalidGroup');
    const custom = { source: 'plugin.demo.score', metric: 'value', weight: 1, enabled: true };
    expect(validateRanking(draft({ group: 'team', sources: [custom] }))).toBeNull();
  });
});

describe('toRankingDefinition', () => {
  it('trims identifiers, converts the rolling window to milliseconds and keeps untouched fields', () => {
    const definition = toRankingDefinition(draft({ id: ' x ', windowType: 'rolling', duration: 30 }), null);

    expect(definition.id).toBe('x');
    expect(definition.window).toEqual({ type: 'rolling', durationMs: 30_000, maxEvents: 10000 });
    expect(definition.capacity).toBe(100000);
    expect(definition.userLimits).toBeUndefined();
  });

  it('writes gift multipliers only for gift sources and nulls unset user limits', () => {
    const rules = [{ giftId: ' rose ', multiplier: 3 }];
    const definition = toRankingDefinition(
      draft({ sources: [like, gift], giftOverrides: { [sourceKey(gift)]: rules }, limitUsers: true, cooldownMs: 250 }),
      null,
    );

    expect(definition.sources[0]).not.toHaveProperty('giftMultipliers');
    expect(definition.sources[1]?.giftMultipliers).toEqual({ rose: 3 });
    expect(definition.userLimits).toEqual({ maxContributions: null, cooldownMs: 250, maxUsers: 10000 });
  });
});
