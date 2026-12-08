/**
 * Validation for untrusted v2 overlay documents (the `overlay` fragment
 * param, cloud payloads, future editor output). Fails closed: a document
 * that does not validate wholesale is rejected, never partially rendered.
 *
 * Style tokens delegate to the legacy normalizeDesign rules — the portable
 * contract is identical — while behavior, layout and elements validate
 * against the closed v2 unions here.
 */

import type {
  ElementBox,
  OverlayBehavior,
  OverlayDocumentV2,
  OverlayElement,
  OverlayKind,
  OverlayLayout,
  TextField,
} from './document.ts';
import { OVERLAY_DOCUMENT_VERSION, overlayKinds, rankingVisualizations } from './document.ts';
import { normalizeDesign } from '../sdk/design.ts';
import { textFields } from '../sdk/text.ts';
import { presetDocument } from './presets.ts';
import { readElementStyle } from '../../shared/element-style.ts';

const ELEMENT_ID = /^[a-zA-Z0-9:_-]{1,80}$/;
const COLOR = /^#[\da-f]{6}([\da-f]{2})?$/i;
const MAX_ELEMENTS = 64;
const MAX_WIDGET_DEPTH = 2;
const MAX_TEXT = 300;
const CANVAS_MIN_WIDTH = 320;
const CANVAS_MAX_WIDTH = 3840;
const CANVAS_MIN_HEIGHT = 180;
const CANVAS_MAX_HEIGHT = 2160;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function readInt(value: unknown, min: number, max: number): number | null {
  if (typeof value !== 'number' || !Number.isInteger(value)) return null;
  return value >= min && value <= max ? value : null;
}

function readBox(value: unknown): ElementBox | null {
  if (!isRecord(value)) return null;
  const x = readInt(value.x, 0, CANVAS_MAX_WIDTH);
  const y = readInt(value.y, 0, CANVAS_MAX_HEIGHT);
  const width = readInt(value.width, 1, CANVAS_MAX_WIDTH);
  const height = readInt(value.height, 1, CANVAS_MAX_HEIGHT);
  if (x === null || y === null || width === null || height === null) return null;
  const box: ElementBox = { x, y, width, height };
  if (typeof value.opacity === 'number' && Number.isFinite(value.opacity) && value.opacity >= 0 && value.opacity <= 1) {
    box.opacity = value.opacity;
  }
  return box;
}

function readBehavior(value: unknown): OverlayBehavior | null {
  if (!isRecord(value) || typeof value.type !== 'string') return null;
  const positiveMs = (input: unknown): number | null =>
    typeof input === 'number' && Number.isFinite(input) && input >= 0 && input <= 600_000 ? Math.round(input) : null;
  switch (value.type) {
    case 'alert': {
      if (value.event !== 'follow' && value.event !== 'share' && value.event !== 'subscribe') return null;
      const visibleMs = positiveMs(value.visibleMs);
      if (visibleMs === null) return null;
      return { type: 'alert', event: value.event, visibleMs };
    }
    case 'gift-combo': {
      const visibleMs = positiveMs(value.visibleMs);
      const comboTimeoutMs = positiveMs(value.comboTimeoutMs);
      const minDiamonds = positiveMs(value.minDiamonds);
      if (visibleMs === null || comboTimeoutMs === null || minDiamonds === null) return null;
      return { type: 'gift-combo', visibleMs, comboTimeoutMs, minDiamonds };
    }
    case 'chat-list': {
      const limit = readInt(value.limit, 1, 500);
      return limit === null ? null : { type: 'chat-list', limit };
    }
    case 'leaderboard': {
      const limit = readInt(value.limit, 1, 500);
      return limit === null ? null : { type: 'leaderboard', limit };
    }
    case 'ranking': {
      if (typeof value.rankingId !== 'string' || !value.rankingId.trim()) return null;
      const requested = String(value.visualization);
      const visualization: import('./document.ts').RankingVisualization =
        (rankingVisualizations as readonly string[]).includes(requested)
          ? requested as import('./document.ts').RankingVisualization
          : 'ranking';
      return {
        type: 'ranking',
        rankingId: value.rankingId,
        visualization,
        showLabels: value.showLabels !== false,
        showPercentages: value.showPercentages === true,
        showLegend: value.showLegend !== false,
      };
    }
    case 'reveal': {
      if (typeof value.rankingId !== 'string' || !value.rankingId.trim()) return null;
      return {
        type: 'reveal',
        rankingId: value.rankingId,
        ...(typeof value.competitionId === 'string' && value.competitionId ? { competitionId: value.competitionId } : {}),
      };
    }
    case 'static':
      return { type: 'static' };
    default:
      return null;
  }
}

function readLayout(value: unknown): OverlayLayout | null {
  if (!isRecord(value)) return null;
  if (value.mode === 'card') {
    return { mode: 'card', anchor: value.anchor === 'bottom' ? 'bottom' : 'center' };
  }
  if (value.mode === 'canvas') {
    const width = readInt(value.width, CANVAS_MIN_WIDTH, CANVAS_MAX_WIDTH);
    const height = readInt(value.height, CANVAS_MIN_HEIGHT, CANVAS_MAX_HEIGHT);
    if (width === null || height === null) return null;
    return { mode: 'canvas', width, height };
  }
  return null;
}

function readElement(value: unknown, depth: number): OverlayElement | null {
  if (!isRecord(value) || typeof value.id !== 'string' || !ELEMENT_ID.test(value.id)) return null;
  const id = value.id;
  const name = typeof value.name === 'string' ? value.name.slice(0, 80) : undefined;
  const box = value.box !== undefined ? readBox(value.box) : undefined;
  if (value.box !== undefined && box === null) return null;
  const style = readElementStyle(value.style);
  if (style === null) return null;
  const base = {
    id,
    ...(name ? { name } : {}),
    ...(box ? { box } : {}),
    ...(Object.keys(style).length > 0 ? { style } : {}),
  };
  if (value.type === 'text') {
    if (typeof value.text !== 'string' || value.text.length > MAX_TEXT) return null;
    const field = typeof value.field === 'string' && (textFields as readonly string[]).includes(value.field)
      ? value.field as TextField
      : undefined;
    const fontSize = typeof value.fontSize === 'number' && value.fontSize >= 8 && value.fontSize <= 96 ? value.fontSize : undefined;
    const fontWeight = typeof value.fontWeight === 'number' && value.fontWeight >= 100 && value.fontWeight <= 900
      ? Math.round(value.fontWeight / 100) * 100
      : undefined;
    return {
      ...base,
      type: 'text',
      text: value.text,
      ...(field ? { field } : {}),
      ...(value.role === 'badge' || value.role === 'body' ? { role: value.role } : {}),
      ...(typeof value.color === 'string' && COLOR.test(value.color) ? { color: value.color } : {}),
      ...(fontSize !== undefined ? { fontSize } : {}),
      ...(fontWeight !== undefined ? { fontWeight } : {}),
    };
  }
  if (value.type === 'avatar') {
    const size = typeof value.size === 'number' && value.size >= 16 && value.size <= 160 ? value.size : undefined;
    const placement = value.placement === 'left' || value.placement === 'right' || value.placement === 'top' || value.placement === 'bottom'
      ? value.placement
      : undefined;
    return { ...base, type: 'avatar', ...(size !== undefined ? { size } : {}), ...(placement ? { placement } : {}) };
  }
  if (value.type === 'art') {
    const source = value.source === 'gift'
      ? 'gift' as const
      : isRecord(value.source) && typeof value.source.assetId === 'string'
        ? { assetId: value.source.assetId.slice(0, 64) }
        : 'gift' as const;
    const size = typeof value.size === 'number' && value.size >= 16 && value.size <= 160 ? value.size : undefined;
    const placement = value.placement === 'left' || value.placement === 'right' || value.placement === 'top' || value.placement === 'bottom'
      ? value.placement
      : undefined;
    return { ...base, type: 'art', source, ...(size !== undefined ? { size } : {}), ...(placement ? { placement } : {}) };
  }
  if (value.type === 'widget') {
    if (depth <= 0) return null;
    const document = readDocument(value.document, depth - 1);
    if (!document) return null;
    return {
      ...base,
      type: 'widget',
      document,
      ...(isRecord(value.design) ? { design: normalizeDesign(value.design) } : {}),
    };
  }
  return null;
}

/**
 * Validates one untrusted value as a v2 overlay document. The kind's preset
 * fills nothing here — documents must be self-contained — but the style is
 * normalized through the portable rules so unknown tokens are dropped
 * rather than rejected (matching the legacy design boundary).
 */
export function readOverlayDocumentV2(value: unknown): OverlayDocumentV2 | null {
  return readDocument(value, MAX_WIDGET_DEPTH);
}

function readDocument(value: unknown, depth: number): OverlayDocumentV2 | null {
  if (!isRecord(value)) return null;
  if (value.version !== OVERLAY_DOCUMENT_VERSION) return null;
  if (!(overlayKinds as readonly string[]).includes(String(value.kind))) return null;
  const kind = value.kind as OverlayKind;
  const behavior = readBehavior(value.behavior);
  if (!behavior) return null;
  const layout = readLayout(value.layout);
  if (!layout) return null;
  if (!Array.isArray(value.elements) || value.elements.length > MAX_ELEMENTS) return null;
  const elements: OverlayElement[] = [];
  const ids = new Set<string>();
  for (const item of value.elements) {
    const element = readElement(item, depth);
    if (!element || ids.has(element.id)) return null;
    ids.add(element.id);
    elements.push(element);
  }
  // Canvas mode requires every element to carry a valid box inside the canvas.
  if (layout.mode === 'canvas') {
    for (const element of elements) {
      if (!element.box) return null;
      if (element.box.x + element.box.width > layout.width || element.box.y + element.box.height > layout.height) return null;
    }
  }
  const style = normalizeDesign(value.style);
  return { version: OVERLAY_DOCUMENT_VERSION, kind, behavior, layout, elements, style };
}

/** Parses a base64url-encoded v2 document from the overlay fragment param. */
export function documentV2FromFragment(hash: string): OverlayDocumentV2 | null {
  const encoded = new URLSearchParams(hash.replace(/^#/, '')).get('overlay');
  if (!encoded) return null;
  if (encoded.length > 24_000) return null;
  if (!/^[A-Za-z0-9_-]+$/.test(encoded)) return null;
  try {
    const base64 = encoded.replace(/-/g, '+').replace(/_/g, '/');
    const binary = atob(base64);
    const bytes = Uint8Array.from(binary, (char) => char.charCodeAt(0));
    const json = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
    return readOverlayDocumentV2(JSON.parse(json));
  } catch {
    return null;
  }
}

/** Encodes a document for transport in the overlay fragment param. */
export function encodeDocumentV2(document: OverlayDocumentV2): string | null {
  const json = JSON.stringify(document);
  const bytes = new TextEncoder().encode(json);
  let binary = '';
  for (const byte of bytes) binary += String.fromCharCode(byte);
  const encoded = btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
  return encoded.length <= 24_000 ? encoded : null;
}

/** Preset-backed construction helper: a document editor starts from the
 * kind preset and overrides behavior/layout/elements explicitly. */
export function documentFromPreset(kind: OverlayKind): OverlayDocumentV2 {
  return presetDocument(kind);
}
