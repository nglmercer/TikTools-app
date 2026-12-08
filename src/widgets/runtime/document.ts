/**
 * Widget document manifest — the only input the OBS runtime accepts.
 *
 * The host serves `/widgets/cloud-overlay/documents/{id}.json` next to this
 * bundle (written when the document was saved locally). The manifest names
 * the behavior machine and the compiled artifacts (JS component + CSS)
 * produced by the Rust template pipeline (vize + utilitycss). There are no
 * legacy URL formats anymore: no document id, no widget.
 */

export interface AlertBehavior {
  type: 'alert';
  event: 'follow' | 'share' | 'subscribe';
  visibleMs: number;
}

export interface GiftComboBehavior {
  type: 'gift-combo';
  visibleMs: number;
  comboTimeoutMs: number;
  minDiamonds: number;
}

export interface ChatListBehavior {
  type: 'chat-list';
  limit: number;
}

export interface LeaderboardBehavior {
  type: 'leaderboard';
  limit: number;
}

export interface RankingBehavior {
  type: 'ranking';
  rankingId: string;
}

export interface RevealBehavior {
  type: 'reveal';
  rankingId: string;
  competitionId?: string;
}

export type OverlayBehavior =
  | AlertBehavior
  | GiftComboBehavior
  | ChatListBehavior
  | LeaderboardBehavior
  | RankingBehavior
  | RevealBehavior;

/** Topics each behavior subscribes to on the gateway. */
export function behaviorTopics(behavior: OverlayBehavior): string[] {
  switch (behavior.type) {
    case 'leaderboard':
      return ['live.likes-ranking-full', 'live.disconnected', 'event.gap'];
    case 'ranking':
    case 'reveal':
      return ['ranking.updated', 'competition.result', 'event.gap'];
    default:
      return ['live.event', 'event.gap'];
  }
}

/** Snapshot-driven behaviors clear on gap/reconnect because the host
 * republishes authoritative snapshots; alert behaviors keep their queues. */
export function behaviorResetsOnDisconnect(behavior: OverlayBehavior): boolean {
  return behavior.type === 'leaderboard' || behavior.type === 'ranking' || behavior.type === 'reveal';
}

export interface WidgetManifest {
  id: string;
  behavior: OverlayBehavior;
  /** Compiled component module file name inside `documents/`. */
  js: string;
  /** Compiled stylesheet file name inside `documents/`. */
  css: string;
}

/** Item state the behavior machines surface; the host maps it to template
 * props (`name`, `gift`, `count`, …) before rendering. */
export interface OverlayItemState {
  key: string;
  displayName: string;
  uniqueId: string;
  avatarUrl: string | null;
  giftName?: string;
  count?: number;
  totalDiamonds?: number;
  giftIconUrl?: string | null;
  streaking?: boolean;
  text?: string;
  emotes?: unknown[];
  emoteOnly?: boolean;
  rank?: number;
  score?: number;
}
