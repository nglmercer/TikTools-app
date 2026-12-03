/**
 * Preview samples per behavior — what the in-app preview and `#demo` mode
 * inject when no gateway is connected. Mirrors the legacy template samples
 * exactly: alert kinds get one synthetic event, gift a five-step combo,
 * chat three staggered messages, likes/ranking host snapshots.
 */

import type { OverlayBehavior } from './document.ts';
import {
  makeTestChatEnvelope,
  makeTestFollowEnvelope,
  makeTestGiftCombo,
  makeTestShareEnvelope,
  makeTestSubscribeEnvelope,
} from '../shared/test-events.ts';

const giftPreviewAvatar = `data:image/svg+xml,${encodeURIComponent(
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect width="64" height="64" rx="32" fill="#534735"/><circle cx="32" cy="25" r="11" fill="#ffe7a0"/><path d="M10 62c2-16 10-24 22-24s20 8 22 24" fill="#ffe7a0"/></svg>',
)}`;

export function samplesForBehavior(behavior: OverlayBehavior): unknown[] {
  switch (behavior.type) {
    case 'alert':
      if (behavior.event === 'follow') return [makeTestFollowEnvelope()];
      if (behavior.event === 'share') return [makeTestShareEnvelope()];
      return [makeTestSubscribeEnvelope()];
    case 'gift-combo':
      return makeTestGiftCombo(5, { user: { avatarUrl: giftPreviewAvatar } });
    case 'chat-list':
      return ['Hello everyone!', 'Love this LIVE!', 'Let’s go!'].map((comment) => makeTestChatEnvelope({ comment }));
    case 'leaderboard':
      return [{
        topic: 'live.likes-ranking-full',
        data: {
          creatorId: 'preview',
          roomId: 'preview',
          leaders: [
            { userId: 'u2', uniqueId: 'ben', nickname: 'Ben', rank: 1, score: 34 },
            { userId: 'u1', uniqueId: 'ana', nickname: 'Ana', rank: 2, score: 12 },
            { userId: 'u3', uniqueId: 'cid', nickname: 'Cid', rank: 3, score: 7 },
          ],
        },
      }];
    case 'ranking':
      return [{
        topic: 'ranking.updated',
        data: {
          snapshot: {
            rankingId: behavior.rankingId,
            schemaVersion: 1,
            creatorId: 'preview',
            roomId: 'preview',
            revision: 1,
            integrityStatus: 'unknown',
            paused: false,
            entries: [
              { key: 'Ana', rank: 1, score: 125 },
              { key: 'Ben', rank: 2, score: 80 },
              { key: 'Cid', rank: 3, score: 45 },
            ],
            totalScore: 250,
            totalParticipants: 3,
          },
        },
      }];
    case 'reveal':
      return [{
        topic: 'competition.result',
        data: {
          result: {
            schemaVersion: 1,
            competitionId: behavior.competitionId ?? 'preview',
            rankingId: behavior.rankingId,
            generation: 1,
            selection: {
              mode: 'weighted_random',
              eligible: [
                { key: 'Ana', weight: 125 },
                { key: 'Ben', weight: 80 },
                { key: 'Cid', weight: 45 },
              ],
              winner: 'Ana',
            },
            eligibleCount: 3,
            otherWeight: 0,
          },
        },
      }];
    case 'static':
      return [makeTestFollowEnvelope()];
  }
}
