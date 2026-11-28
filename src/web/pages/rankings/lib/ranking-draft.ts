import type { RankingDefinition, RankingSource } from '@/entities/ranking/types.ts';

/** Largest values the host accepts; mirrored here so the form fails before a round trip. */
export const RANKING_LIMITS = {
  entries: 100_000,
  users: 100_000,
  weight: 1_000_000_000,
  multiplier: 1_000_000_000,
  windowMs: 86_400_000_000,
  windowEvents: 100_000,
  utcOffsetMinutes: 840,
  giftRules: 512,
  giftIdLength: 128,
} as const;

/** Sources a competition vote may be counted from. */
export const VOTE_COMPATIBLE_SOURCES: readonly string[] = ['competition.vote', 'tiktok.like', 'tiktok.share', 'tiktok.gift'];
export const GROUPS_FROM_EXTERNAL_SOURCES: readonly string[] = ['team', 'custom_key'];

export interface GiftRule { giftId: string; multiplier: number }

/** Everything the ranking form edits, as plain values. */
export interface RankingDraft {
  id: string;
  creator: string;
  room: string;
  group: RankingDefinition['groupBy'];
  limit: number;
  windowType: 'session' | 'rolling' | 'daily';
  /** Seconds, for the rolling window. */
  duration: number;
  maxEvents: number;
  utcOffset: number;
  sources: RankingSource[];
  /** Gift multiplier rules per `sourceKey`, only used by `tiktok.gift` sources. */
  giftOverrides: Record<string, GiftRule[]>;
  limitUsers: boolean;
  maxContributions: number;
  cooldownMs: number;
  maxUsers: number;
}

export type RankingProblem = 'invalid' | 'invalidGift' | 'invalidGroup';

export function sourceKey(source: Pick<RankingSource, 'source' | 'metric'>): string {
  return JSON.stringify([source.source, source.metric]);
}

const isExternal = (source: RankingSource): boolean => /^(plugin|custom)\./.test(source.source);

function validInteger(value: number, max: number): boolean {
  return Number.isSafeInteger(value) && value > 0 && value <= max;
}

function validCount(value: number, max: number): boolean {
  return Number.isSafeInteger(value) && value >= 0 && value <= max;
}

function basicsAreValid(draft: RankingDraft): boolean {
  return !!draft.id.trim() && !!draft.creator.trim() && !!draft.room.trim() && draft.sources.length > 0
    && validInteger(draft.limit, RANKING_LIMITS.entries)
    && draft.sources.every((source) => validCount(source.weight, RANKING_LIMITS.weight));
}

function userLimitsAreValid(draft: RankingDraft): boolean {
  if (!draft.limitUsers) return true;
  return validInteger(draft.maxUsers, RANKING_LIMITS.users)
    && validCount(draft.maxContributions, Number.MAX_SAFE_INTEGER)
    && validCount(draft.cooldownMs, Number.MAX_SAFE_INTEGER)
    && !(draft.maxContributions === 0 && draft.cooldownMs === 0);
}

function windowIsValid(draft: RankingDraft): boolean {
  if (draft.windowType === 'rolling') {
    return validInteger(draft.duration * 1000, RANKING_LIMITS.windowMs) && validInteger(draft.maxEvents, RANKING_LIMITS.windowEvents);
  }
  if (draft.windowType === 'daily') {
    return Number.isSafeInteger(draft.utcOffset) && Math.abs(draft.utcOffset) <= RANKING_LIMITS.utcOffsetMinutes;
  }
  return true;
}

function giftRulesAreValid(draft: RankingDraft): boolean {
  return draft.sources.filter((source) => source.source === 'tiktok.gift').every((source) => {
    const rules = draft.giftOverrides[sourceKey(source)] ?? [];
    const ids = rules.map((rule) => rule.giftId.trim());
    return rules.length <= RANKING_LIMITS.giftRules
      && ids.every((value) => value && value.length <= RANKING_LIMITS.giftIdLength)
      && new Set(ids).size === ids.length
      && rules.every((rule) => validCount(rule.multiplier, RANKING_LIMITS.multiplier));
  });
}

function groupingIsValid(draft: RankingDraft): boolean {
  const { sources, group } = draft;
  const voteSource = sources.some((source) => source.source === 'competition.vote');
  if (voteSource) {
    return group === 'option' && draft.windowType === 'session' && !draft.limitUsers
      && sources.every((source) => VOTE_COMPATIBLE_SOURCES.includes(source.source));
  }
  if (group === 'option' && !sources.every(isExternal)) return false;
  if (GROUPS_FROM_EXTERNAL_SOURCES.includes(group) && !sources.every(isExternal)) return false;
  return group !== 'gift' || sources.every((source) => source.source === 'tiktok.gift');
}

/** The first problem with the draft, or null when it can be sent to the host. */
export function validateRanking(draft: RankingDraft): RankingProblem | null {
  if (!basicsAreValid(draft) || !userLimitsAreValid(draft) || !windowIsValid(draft)) return 'invalid';
  if (!giftRulesAreValid(draft)) return 'invalidGift';
  return groupingIsValid(draft) ? null : 'invalidGroup';
}

/** Builds the definition the host stores; `initial` keeps fields the form does not edit. */
export function toRankingDefinition(draft: RankingDraft, initial: RankingDefinition | null): RankingDefinition {
  const window: RankingDefinition['window'] = draft.windowType === 'session'
    ? { type: 'session' }
    : draft.windowType === 'daily'
      ? { type: 'daily', utcOffsetMinutes: draft.utcOffset }
      : { type: 'rolling', durationMs: draft.duration * 1000, maxEvents: draft.maxEvents };
  const definition: RankingDefinition = {
    ...initial,
    schemaVersion: 1,
    id: draft.id.trim(),
    creatorId: draft.creator.trim(),
    roomId: draft.room.trim(),
    groupBy: draft.group,
    window,
    sources: draft.sources.map((source) => {
      const result = { ...source };
      const rules = source.source === 'tiktok.gift' ? draft.giftOverrides[sourceKey(source)] ?? [] : [];
      if (rules.length) result.giftMultipliers = Object.fromEntries(rules.map((rule) => [rule.giftId.trim(), rule.multiplier]));
      else delete result.giftMultipliers;
      return result;
    }),
    limit: draft.limit,
    capacity: initial?.capacity ?? 100000,
  };
  if (draft.limitUsers) {
    definition.userLimits = { maxContributions: draft.maxContributions || null, cooldownMs: draft.cooldownMs || null, maxUsers: draft.maxUsers };
  } else {
    delete definition.userLimits;
  }
  return definition;
}
