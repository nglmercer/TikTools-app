import { describe, expect, test } from 'vitest';

import { routeLiveEvent } from '../../../../src/widgets/shared/event-router.ts';
import {
  makeTestChatEnvelope,
  makeTestFollowEnvelope,
  makeTestGapEnvelope,
  makeTestGiftEnvelope,
  makeTestLikeEnvelope,
  makeTestShareEnvelope,
  makeTestSubscribeEnvelope,
} from '../../../../src/widgets/shared/test-events.ts';
import { EVENT_KIND, TOPIC } from '../../../shared/index.ts';

describe('event router', () => {
  test('routes follow and gift envelopes to typed events', () => {
    const follow = routeLiveEvent(makeTestFollowEnvelope());
    expect(follow?.kind).toBe('follow');
    if (follow?.kind === 'follow') {
      expect(follow.event.type).toBe(EVENT_KIND.tiktokFollow);
      expect(follow.event.data.action).toBe(1);
    }
    const gift = routeLiveEvent(makeTestGiftEnvelope());
    expect(gift?.kind).toBe('gift');
    if (gift?.kind === 'gift') {
      expect(gift.event.type).toBe(EVENT_KIND.tiktokGift);
      expect(gift.event.data.streakable).toBe(false);
    }
  });

  test('routes chat, share, and subscribe envelopes to typed events', () => {
    const chat = routeLiveEvent(makeTestChatEnvelope({ comment: 'hello' }));
    expect(chat?.kind).toBe('chat');
    if (chat?.kind === 'chat') {
      expect(chat.event.type).toBe(EVENT_KIND.tiktokChat);
      if (chat.event.type === EVENT_KIND.tiktokChat) {
        expect(chat.event.data.comment).toBe('hello');
      }
    }
    const share = routeLiveEvent(makeTestShareEnvelope());
    expect(share?.kind).toBe('share');
    if (share?.kind === 'share') {
      expect(share.event.type).toBe(EVENT_KIND.tiktokShare);
    }
    const subscribe = routeLiveEvent(makeTestSubscribeEnvelope());
    expect(subscribe?.kind).toBe('subscribe');
    if (subscribe?.kind === 'subscribe') {
      expect(subscribe.event.type).toBe('tiktok.join');
      expect(subscribe.event.data.action).toBe(3);
    }
  });

  test('routes like envelopes to typed events', () => {
    const like = routeLiveEvent(makeTestLikeEnvelope({ count: 7 }));
    expect(like?.kind).toBe('like');
    if (like?.kind === 'like') {
      expect(like.event.type).toBe(EVENT_KIND.tiktokLike);
      expect(like.event.data.count).toBe(7);
    }
  });

  test('plain joins stay unrouted', () => {
    expect(routeLiveEvent(makeTestSubscribeEnvelope({ action: 1 }))).toBeNull();
    expect(routeLiveEvent(makeTestSubscribeEnvelope({ action: 0 }))).toBeNull();
  });

  test('ignores gaps, unknown types, and malformed frames', () => {
    expect(routeLiveEvent(makeTestGapEnvelope())).toBeNull();
    expect(routeLiveEvent({ topic: TOPIC.liveEvent, data: { eventType: EVENT_KIND.tiktokChat, event: null } })).toBeNull();
    expect(routeLiveEvent({ topic: TOPIC.liveEvent, data: {} })).toBeNull();
    expect(routeLiveEvent(null)).toBeNull();
    expect(routeLiveEvent({ type: 'pong' })).toBeNull();
  });
});
