/**
 * The seven widget kinds as pure preset data. This module replaces the
 * per-kind code registry (sdk/templates.ts): a kind is now just a name
 * carrying default text templates, default style, default elements and
 * behavior defaults. Everything a preset produces is a plain v2 document.
 */

import type { OverlayBehavior, OverlayDocumentV2, OverlayElement, OverlayKind, TextField, WidgetStyle } from './document.ts';
import { OVERLAY_DOCUMENT_VERSION } from './document.ts';
import {
  DEFAULT_CHAT_MESSAGE_LIMIT,
  DEFAULT_FOLLOW_VISIBLE_MS,
  DEFAULT_GIFT_COMBO_TIMEOUT_MS,
  DEFAULT_GIFT_MINIMUM_DIAMONDS,
  DEFAULT_GIFT_VISIBLE_MS,
  DEFAULT_LIKES_BOARD_LIMIT,
  DEFAULT_SHARE_VISIBLE_MS,
  DEFAULT_SUBSCRIBE_VISIBLE_MS,
} from '../shared/config.ts';

export interface KindPreset {
  /** Default behavior for the kind before URL parameters apply. */
  behavior: OverlayBehavior;
  /** Default style tokens — identical values to the legacy alertDesign(). */
  style: WidgetStyle;
  /** Default elements in flow order — mirrors the legacy defaultLayers,
   * with default interpolation templates baked into each text element. */
  elements: OverlayElement[];
  /** Card mode anchor (chat pins to the bottom of the source). */
  anchor?: 'center' | 'bottom';
}

function alertStyle(accent: string, options: {
  background?: string;
  textColor?: string;
  radius?: number;
  padding?: number;
  gap?: number;
  width?: number;
  avatarSize?: number;
} = {}): WidgetStyle {
  return {
    background: options.background ?? '#16161d',
    textColor: options.textColor ?? '#f5f5f7',
    accent,
    radius: options.radius ?? 16,
    borderColor: '#2a2a33',
    borderWidth: 1,
    opacity: 100,
    padding: options.padding ?? 16,
    gap: options.gap ?? 16,
    width: options.width ?? 440,
    avatar: { size: options.avatarSize ?? 56 },
    badge: { fontSize: 11, fontWeight: 700, letterSpacing: 1.5 },
    motion: { preset: 'slide-up', enterMs: 400, exitMs: 400, easing: 'spring', staggerMs: 35 },
  };
}

/** Text elements are seeded with their default interpolation templates
 * baked in — the document never needs a separate template map. */
function textElement(field: TextField, template: string): OverlayElement {
  return { id: `field:${field}`, type: 'text', text: template, field };
}

function mediaElements(withArt: boolean): OverlayElement[] {
  return [
    ...(withArt ? [{ id: 'art', type: 'art', source: 'gift' } as OverlayElement] : []),
    { id: 'avatar', type: 'avatar' } as OverlayElement,
  ];
}

export const kindPresets: Record<OverlayKind, KindPreset> = {
  follow: {
    behavior: { type: 'alert', event: 'follow', visibleMs: DEFAULT_FOLLOW_VISIBLE_MS },
    style: alertStyle('#22c55e'),
    elements: [
      ...mediaElements(false),
      textElement('name', '{{name}}'),
      textElement('handle', '{{username}}'),
      textElement('message', 'just followed!'),
    ],
  },
  share: {
    behavior: { type: 'alert', event: 'share', visibleMs: DEFAULT_SHARE_VISIBLE_MS },
    style: alertStyle('#22d3ee'),
    elements: [
      ...mediaElements(false),
      textElement('name', '{{name}}'),
      textElement('handle', '{{username}}'),
      textElement('message', 'shared the LIVE!'),
    ],
  },
  subscribe: {
    behavior: { type: 'alert', event: 'subscribe', visibleMs: DEFAULT_SUBSCRIBE_VISIBLE_MS },
    style: alertStyle('#fe2c55'),
    elements: [
      ...mediaElements(false),
      textElement('title', 'New subscriber'),
      textElement('name', '{{name}}'),
      textElement('handle', '{{username}}'),
      textElement('message', 'just subscribed!'),
    ],
  },
  gift: {
    behavior: {
      type: 'gift-combo',
      visibleMs: DEFAULT_GIFT_VISIBLE_MS,
      comboTimeoutMs: DEFAULT_GIFT_COMBO_TIMEOUT_MS,
      minDiamonds: DEFAULT_GIFT_MINIMUM_DIAMONDS,
    },
    style: alertStyle('#f5c518', { padding: 18, width: 500, avatarSize: 34 }),
    elements: [
      ...mediaElements(true),
      textElement('name', '{{name}}'),
      textElement('message', 'sent {{gift}}'),
      textElement('count', '×{{count}}'),
      textElement('diamonds', '{{diamonds}} diamonds'),
    ],
  },
  chat: {
    behavior: { type: 'chat-list', limit: DEFAULT_CHAT_MESSAGE_LIMIT },
    style: alertStyle('#f5f5f7', {
      background: '#16161ddb',
      textColor: '#e8e8ec',
      radius: 12,
      padding: 12,
      gap: 8,
      width: 520,
      avatarSize: 28,
    }),
    elements: [
      ...mediaElements(false),
      textElement('name', '{{name}}'),
      textElement('message', '{{message}}'),
    ],
    anchor: 'bottom',
  },
  likes: {
    behavior: { type: 'leaderboard', limit: DEFAULT_LIKES_BOARD_LIMIT },
    style: alertStyle('#fb7185', { padding: 16, width: 360 }),
    elements: [
      ...mediaElements(false),
      textElement('title', 'Top likes'),
      textElement('name', '{{name}}'),
      textElement('handle', '{{username}}'),
      textElement('count', '×{{count}}'),
    ],
  },
  ranking: {
    behavior: {
      type: 'ranking',
      rankingId: 'preview',
      visualization: 'ranking',
      showLabels: true,
      showPercentages: false,
      showLegend: true,
    },
    style: alertStyle('#fb7185', { padding: 18, width: 420 }),
    elements: [textElement('title', 'Ranking')],
  },
};

/** The factory document for a kind before any user customization. */
export function presetDocument(kind: OverlayKind): OverlayDocumentV2 {
  const preset = kindPresets[kind];
  return {
    version: OVERLAY_DOCUMENT_VERSION,
    kind,
    behavior: { ...preset.behavior },
    layout: { mode: 'card', anchor: preset.anchor ?? 'center' },
    elements: preset.elements.map((element) => ({ ...element })),
    style: JSON.parse(JSON.stringify(preset.style)) as WidgetStyle,
  };
}
