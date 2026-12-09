import { describe, expect, it } from 'vitest';
import { createBehavior } from '../../../../src/widgets/runtime/behavior/factory.ts';
import type { OverlayBehavior } from '../../../../src/widgets/runtime/document.ts';
import { samplesForBehavior } from '../../../../src/widgets/runtime/samples.ts';
import { createFakeClock } from '../../../../src/widgets/shared/test-clock.ts';
import {
  makeTestChatEnvelope,
  makeTestFollowEnvelope,
  makeTestGiftCombo,
} from '../../../../src/widgets/shared/test-events.ts';
import type { DomainEventEnvelope } from '../../../../src/widgets/shared/event-types.ts';
import { TOPIC } from '../../../shared/index.ts';

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function feed(instance: ReturnType<typeof createBehavior>, envelopes: DomainEventEnvelope[]): void {
  for (const envelope of envelopes) instance.controller.handleEnvelope(envelope);
}

const behaviors: OverlayBehavior[] = [
  { type: 'alert', event: 'follow', visibleMs: 4000 },
  { type: 'gift-combo', visibleMs: 4000, comboTimeoutMs: 8000, minDiamonds: 1 },
  { type: 'chat-list', limit: 6 },
  { type: 'leaderboard', limit: 5 },
  { type: 'ranking', rankingId: 'preview' },
  { type: 'reveal', rankingId: 'preview' },
];

describe('behavior samples', () => {
  it('provides at least one sample envelope for every behavior', () => {
    for (const behavior of behaviors) {
      expect(samplesForBehavior(behavior).length).toBeGreaterThan(0);
    }
  });

  it('shapes the ranking sample as a ranking.updated snapshot', () => {
    const [sample] = samplesForBehavior({ type: 'ranking', rankingId: 'preview' });
    if (!isRecord(sample) || sample.topic !== TOPIC.rankingUpdated) {
      throw new Error('ranking sample must be a ranking.updated envelope');
    }
    if (!isRecord(sample.data) || !isRecord(sample.data.snapshot)) {
      throw new Error('ranking sample must carry a snapshot payload');
    }
    expect(sample.data.snapshot.rankingId).toBe('preview');
  });
});

describe('behavior factory', () => {
  it('shows a follow sample as the current alert item', () => {
    const instance = createBehavior(
      { type: 'alert', event: 'follow', visibleMs: 4000 },
      createFakeClock().clock,
    );
    feed(instance, [makeTestFollowEnvelope()]);
    const state = instance.state.value;
    if (state.type !== 'alerts') throw new Error('alert behavior must surface alerts state');
    expect(state.current?.displayName).toBe('Viewer Name');
  });

  it('aggregates a gift combo into one current item with the total count', () => {
    const instance = createBehavior(
      { type: 'gift-combo', visibleMs: 4000, comboTimeoutMs: 8000, minDiamonds: 1 },
      createFakeClock().clock,
    );
    feed(instance, makeTestGiftCombo(3));
    const state = instance.state.value;
    if (state.type !== 'alerts') throw new Error('gift behavior must surface alerts state');
    expect(state.current?.count).toBe(3);
  });

  it('keeps chat samples in arrival order', () => {
    const instance = createBehavior({ type: 'chat-list', limit: 6 }, createFakeClock().clock);
    const comments = ['Hello everyone!', 'Love this LIVE!', 'Let’s go!'];
    feed(instance, comments.map((comment) => makeTestChatEnvelope({ comment })));
    const state = instance.state.value;
    if (state.type !== 'list') throw new Error('chat behavior must surface list state');
    expect(state.items.map((item) => item.text)).toEqual([
      'Hello everyone!',
      'Love this LIVE!',
      'Let’s go!',
    ]);
  });
});
