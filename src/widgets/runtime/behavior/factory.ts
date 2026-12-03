/**
 * Behavior engine factory: document behavior config → running controller +
 * unified reactive state for the renderer.
 *
 * The state machines themselves are the existing rendering-agnostic
 * controllers from src/widgets/shared/ — they are the tested specification
 * of alert queueing, gift streak aggregation, chat eviction, snapshot
 * validation and reveal semantics. This layer only makes them declarative:
 * the document chooses which machine runs and with which parameters, and
 * normalizes their output into one renderer-facing state shape.
 */

import { shallowRef, type ShallowRef } from 'vue';
import type {
  OverlayBehavior,
  OverlayItemState,
} from '../document.ts';
import type { WidgetClock } from '../../shared/clock.ts';
import { AlertController } from '../../shared/alert-controller.ts';
import { GiftController } from '../../shared/gift-controller.ts';
import { ChatController } from '../../shared/chat-controller.ts';
import { NativeLikesController } from '../../shared/native-likes-controller.ts';
import { RankingController, type RankingSnapshot } from '../../shared/ranking-controller.ts';
import { RevealController, type RevealResult } from '../../shared/reveal-controller.ts';
import { liveFieldsFrom } from '../../shared/cloud-overlay-fields.ts';
import {
  DEFAULT_FOLLOW_VISIBLE_MS,
  DEFAULT_GIFT_COMBO_TIMEOUT_MS,
  DEFAULT_GIFT_MINIMUM_DIAMONDS,
  DEFAULT_GIFT_VISIBLE_MS,
  DEFAULT_SHARE_VISIBLE_MS,
  DEFAULT_SUBSCRIBE_VISIBLE_MS,
} from '../../shared/config.ts';
import type { WidgetController } from '../../sdk/template.ts';

/** Unified renderer-facing state. The shape depends on the behavior family:
 * - `alerts`: zero or one visible item (alert queue and gift combos share it)
 * - `list`: bounded append-only rows (chat)
 * - `board`: ranked rows plus integrity flag (likes leaderboard)
 * - `ranking`/`reveal`: validated host snapshots for the closed chart renderers
 * - `static`: sticky latest-event field values (cloud-overlay v1 semantics) */
export type BehaviorState =
  | { type: 'alerts'; current: OverlayItemState | null }
  | { type: 'list'; items: OverlayItemState[] }
  | { type: 'board'; items: OverlayItemState[]; degraded: boolean }
  | { type: 'ranking'; snapshot: RankingSnapshot | null }
  | { type: 'reveal'; result: RevealResult | null }
  | { type: 'static'; values: Record<string, string>; avatarUrl: string | null; avatarName: string };

export interface BehaviorInstance {
  controller: WidgetController;
  state: ShallowRef<BehaviorState>;
}

const ALERT_DEFAULTS: Record<'follow' | 'share' | 'subscribe', { visibleMs: number; logScope: string }> = {
  follow: { visibleMs: DEFAULT_FOLLOW_VISIBLE_MS, logScope: 'follow' },
  share: { visibleMs: DEFAULT_SHARE_VISIBLE_MS, logScope: 'share' },
  subscribe: { visibleMs: DEFAULT_SUBSCRIBE_VISIBLE_MS, logScope: 'subscribe' },
};

/** Sticky-field tracker for static documents: mirrors the legacy cloud-overlay
 * runtime (no history filtering, no dedupe, values never cleared). */
class StaticFieldController implements WidgetController {
  constructor(private readonly apply: (envelope: import('../../shared/event-types.ts').DomainEventEnvelope) => void) {}
  handleEnvelope(envelope: import('../../shared/event-types.ts').DomainEventEnvelope): void {
    this.apply(envelope);
  }
  clear(): void {}
  dispose(): void {}
}

export function createBehavior(behavior: OverlayBehavior, clock?: WidgetClock): BehaviorInstance {
  switch (behavior.type) {
    case 'alert': {
      const state = shallowRef<BehaviorState>({ type: 'alerts', current: null });
      const defaults = ALERT_DEFAULTS[behavior.event];
      const controller = new AlertController(
        { kind: behavior.event, logScope: defaults.logScope, defaultVisibleMs: defaults.visibleMs },
        {
          onShow: (alert) => {
            state.value = {
              type: 'alerts',
              current: {
                key: alert.id,
                displayName: alert.displayName,
                uniqueId: alert.uniqueId,
                avatarUrl: alert.avatarUrl,
              },
            };
          },
          onHide: () => { state.value = { type: 'alerts', current: null }; },
        },
        { visibleMs: behavior.visibleMs, clock },
      );
      return { controller, state };
    }
    case 'gift-combo': {
      const state = shallowRef<BehaviorState>({ type: 'alerts', current: null });
      const toItem = (alert: import('../../shared/gift-controller.ts').GiftAlertView): OverlayItemState => ({
        key: alert.key,
        displayName: alert.displayName,
        uniqueId: alert.uniqueId,
        avatarUrl: alert.avatarUrl,
        giftName: alert.giftName,
        count: alert.count,
        totalDiamonds: alert.totalDiamonds,
        giftIconUrl: alert.giftIconUrl,
        streaking: alert.streaking,
      });
      const controller = new GiftController(
        {
          onShow: (alert) => { state.value = { type: 'alerts', current: toItem(alert) }; },
          onUpdate: (alert) => {
            if (state.value.type === 'alerts' && state.value.current?.key === alert.key) {
              state.value = { type: 'alerts', current: toItem(alert) };
            }
          },
          onHide: () => { state.value = { type: 'alerts', current: null }; },
        },
        {
          visibleMs: behavior.visibleMs ?? DEFAULT_GIFT_VISIBLE_MS,
          comboTimeoutMs: behavior.comboTimeoutMs ?? DEFAULT_GIFT_COMBO_TIMEOUT_MS,
          minimumDiamonds: behavior.minDiamonds ?? DEFAULT_GIFT_MINIMUM_DIAMONDS,
          clock,
        },
      );
      return { controller, state };
    }
    case 'chat-list': {
      const state = shallowRef<BehaviorState>({ type: 'list', items: [] });
      const controller = new ChatController(
        {
          onMessages: (messages) => {
            state.value = {
              type: 'list',
              items: messages.map((message) => ({
                key: message.id,
                displayName: message.displayName,
                uniqueId: message.uniqueId,
                avatarUrl: message.avatarUrl,
                text: message.text,
                ...(message.emotes ? { emotes: message.emotes as unknown[] } : {}),
                ...(message.emoteOnly ? { emoteOnly: true } : {}),
              })),
            };
          },
        },
        { limit: behavior.limit },
      );
      return { controller, state };
    }
    case 'leaderboard': {
      const state = shallowRef<BehaviorState>({ type: 'board', items: [], degraded: false });
      const controller = new NativeLikesController(
        {
          onBoard: (entries) => {
            const current = state.value;
            state.value = {
              type: 'board',
              items: entries.map((entry, index) => ({
                key: entry.userId || entry.uniqueId || String(index),
                displayName: entry.displayName,
                uniqueId: entry.uniqueId,
                avatarUrl: entry.avatarUrl,
                rank: index + 1,
                count: entry.total,
                score: entry.total,
              })),
              degraded: current.type === 'board' ? current.degraded : false,
            };
          },
        },
        behavior.limit,
        (degraded) => {
          const current = state.value;
          if (current.type === 'board') state.value = { ...current, degraded };
        },
      );
      return { controller, state };
    }
    case 'ranking': {
      const state = shallowRef<BehaviorState>({ type: 'ranking', snapshot: null });
      const controller = new RankingController(behavior.rankingId, (snapshot) => {
        state.value = { type: 'ranking', snapshot };
      });
      return { controller, state };
    }
    case 'reveal': {
      const state = shallowRef<BehaviorState>({ type: 'reveal', result: null });
      const controller = new RevealController(behavior.rankingId, (result: RevealResult | null) => {
        state.value = { type: 'reveal', result };
      }, behavior.competitionId);
      return { controller, state };
    }
    case 'static': {
      const state = shallowRef<BehaviorState>({ type: 'static', values: {}, avatarUrl: null, avatarName: '' });
      const controller = new StaticFieldController((envelope) => {
        const fields = liveFieldsFrom(envelope);
        if (!fields) return;
        const current = state.value;
        if (current.type !== 'static') return;
        state.value = {
          ...current,
          values: { ...current.values, ...fields },
        };
      });
      return { controller, state };
    }
  }
}
