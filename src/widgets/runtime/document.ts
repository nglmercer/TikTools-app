/**
 * Overlay document v2 — the single declarative contract for every OBS widget.
 *
 * One document unifies what used to be three separate systems:
 *   - the seven legacy alert widgets (follow/gift/chat/share/subscribe/likes/ranking),
 *     whose input space was (kind, URL query params, WidgetStyle design fragment);
 *   - the cloud overlay v1 static canvas (absolute positioned elements);
 *   - ranking visualizations and the competition reveal wheel.
 *
 * A document is pure JSON-serializable data. It never contains functions,
 * HTML, or expressions: text is interpolated with a closed token set and
 * rendered as plain text only. Validation lives in validate.ts; compilation
 * of legacy inputs (kind + query params + design) lives in compile-legacy.ts.
 *
 * Runtime input contract (backwards compatible):
 *   - new style:   /widgets/<kind>/#token=…&overlay=<base64url document json>
 *   - legacy style: /widgets/follow/?duration=4000#token=…&design=<json>
 *     compiled into an equivalent v2 document at boot, so OBS sources that
 *     were copied before the migration keep rendering identically.
 */

import type { WidgetStyle, WidgetLayer } from '../sdk/template.ts';
import type { ElementStyle } from '../../shared/element-style.ts';
import type { TextField } from '../sdk/text.ts';

export const OVERLAY_DOCUMENT_VERSION = 2;

export const overlayKinds = ['follow', 'gift', 'chat', 'share', 'subscribe', 'likes', 'ranking'] as const;
export type OverlayKind = (typeof overlayKinds)[number];

/* ------------------------------------------------------------------------ */
/* Behavior: the closed set of state machines a document can drive.          */
/* Each behavior type implies its gateway topics, its event routing and      */
/* whether state resets on disconnect (snapshot-driven behaviors do).        */
/* ------------------------------------------------------------------------ */

/** One-alert-at-a-time queue: follow, share and subscribe alerts. */
export interface AlertBehavior {
  type: 'alert';
  /** Which routed event kind feeds the queue. */
  event: 'follow' | 'share' | 'subscribe';
  /** How long one alert stays visible once shown, ms. */
  visibleMs: number;
}

/** Gift streak aggregation: live combo counting, then a completed alert queue. */
export interface GiftComboBehavior {
  type: 'gift-combo';
  visibleMs: number;
  /** Stale-streak finalization fallback when no repeatEnd arrives, ms. */
  comboTimeoutMs: number;
  /** Completed gifts below this total diamond value never display. */
  minDiamonds: number;
}

/** Bounded append-only chat message list. */
export interface ChatListBehavior {
  type: 'chat-list';
  /** Maximum retained messages; older ones are evicted. */
  limit: number;
}

/** Host-snapshot leaderboard (likes). Never aggregates events locally. */
export interface LeaderboardBehavior {
  type: 'leaderboard';
  /** Maximum rows rendered from the host snapshot. */
  limit: number;
}

export const rankingVisualizations = ['ranking', 'bar', 'pie', 'donut', 'poll'] as const;
export type RankingVisualization = (typeof rankingVisualizations)[number];

/** Host-snapshot ranking chart. Rows mode composes document elements; the
 * chart modes are closed visualizations rendered by the runtime. */
export interface RankingBehavior {
  type: 'ranking';
  rankingId: string;
  visualization: RankingVisualization;
  showLabels: boolean;
  showPercentages: boolean;
  showLegend: boolean;
}

/** Competition result reveal wheel (roulette). */
export interface RevealBehavior {
  type: 'reveal';
  rankingId: string;
  competitionId?: string;
}

/** Always-on surface: elements render persistently and field tokens track
 * the latest event values in place (the cloud-overlay v1 semantics). */
export interface StaticBehavior {
  type: 'static';
}

export type OverlayBehavior =
  | AlertBehavior
  | GiftComboBehavior
  | ChatListBehavior
  | LeaderboardBehavior
  | RankingBehavior
  | RevealBehavior
  | StaticBehavior;

export type OverlayBehaviorType = OverlayBehavior['type'];

/** Topics each behavior subscribes to — mirrors the legacy template registry. */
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

/* ------------------------------------------------------------------------ */
/* Layout and elements                                                       */
/* ------------------------------------------------------------------------ */

/** Card mode: elements flow in rows around optional media, exactly the
 * legacy WidgetLayer semantics. Canvas mode: every element carries an
 * absolute integer box inside a fixed canvas, scaled by percentage. */
export type OverlayLayout =
  | { mode: 'card'; anchor?: 'center' | 'bottom' }
  | { mode: 'canvas'; width: number; height: number };

export interface ElementBox {
  x: number;
  y: number;
  width: number;
  height: number;
  opacity?: number;
}

interface ElementBase {
  id: string;
  /** Editor display name; never rendered. */
  name?: string;
  /** Canvas-mode geometry. Required in canvas layout, ignored in card mode. */
  box?: ElementBox;
  /** Closed visual style, shared with Cloud overlay elements. */
  style?: ElementStyle;
}

/**
 * Text element. `text` is a plain template string interpolated with the
 * closed token set ({name} {username} {gift} {count} {diamonds} {message}
 * plus {rank} {score} {percent} {label} for leaderboard/ranking rows).
 * `field` ties the element to a legacy text field for hide/order/typography
 * compatibility. `role` selects canned typography (kicker/badge vs body).
 */
export interface TextElement extends ElementBase {
  type: 'text';
  text: string;
  field?: TextField;
  role?: 'badge' | 'body';
  color?: string;
  fontSize?: number;
  fontWeight?: number;
}

export interface AvatarElement extends ElementBase {
  type: 'avatar';
  size?: number;
  /** Media placement around the text of its row (card mode only). */
  placement?: 'left' | 'right' | 'top' | 'bottom';
}

export interface ArtElement extends ElementBase {
  type: 'art';
  /** 'gift' renders the current gift artwork; otherwise a cloud asset id
   * (assets are not yet served to OBS — renders the fallback glyph). */
  source: 'gift' | { assetId: string };
  size?: number;
  placement?: 'left' | 'right' | 'top' | 'bottom';
}

/** A widget design embedded in a canvas. `document` is the design compiled
 * through the same legacy pipeline the gateway uses, so the OBS runtime draws
 * it with the regular element renderer; `design` keeps the card chrome. */
export interface WidgetElement extends ElementBase {
  type: 'widget';
  document: OverlayDocumentV2;
  design?: WidgetStyle;
}

export type OverlayElement = TextElement | AvatarElement | ArtElement | WidgetElement;

/* ------------------------------------------------------------------------ */
/* The document                                                              */
/* ------------------------------------------------------------------------ */

export interface OverlayDocumentV2 {
  version: typeof OVERLAY_DOCUMENT_VERSION;
  /** Semantic label: picks preset defaults when elements/style omit them and
   * names the overlay in editors. Does not change behavior semantics. */
  kind: OverlayKind;
  behavior: OverlayBehavior;
  layout: OverlayLayout;
  elements: OverlayElement[];
  /** Portable style tokens — exactly the legacy WidgetStyle contract
   * (card chrome, avatar/badge groups, motion presets). Reused verbatim so
   * existing designs validate unchanged. */
  style: WidgetStyle;
}

/** Item state the renderer interpolates into one element instance. This is
 * the union of what any behavior can surface for a single row/alert. */
export interface OverlayItemState {
  /** Stable key for transitions (alert id, combo key, message id, user key). */
  key: string;
  displayName: string;
  uniqueId: string;
  avatarUrl: string | null;
  /** Gift fields. */
  giftName?: string;
  count?: number;
  totalDiamonds?: number;
  giftIconUrl?: string | null;
  /** True while a gift streak is still aggregating. */
  streaking?: boolean;
  /** Chat fields. */
  text?: string;
  emotes?: unknown[];
  emoteOnly?: boolean;
  /** Leaderboard/ranking row fields. */
  rank?: number;
  score?: number;
  /** Fraction 0..1 of the total, for percentage labels and bars. */
  fraction?: number;
  label?: string;
  iconUrl?: string | null;
}

export type { WidgetStyle, WidgetLayer, TextField };
