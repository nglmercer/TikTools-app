/**
 * Legacy input compiler: (kind, URL query params, WidgetStyle design) → v2 document.
 *
 * This is the backwards-compatibility seam. OBS sources copied before the
 * document-model migration carry per-kind query params and a `design`
 * fragment; compiling them here into the same document model means the
 * runtime has exactly one input shape and existing OBS setups keep rendering
 * identically without any host-side URL migration.
 *
 * Compilation resolves every legacy indirection into concrete data:
 *   - behavior parameters come from the query string (duration, limit, …);
 *   - `text` field overrides are baked into their elements;
 *   - `hiddenText` / display toggles (handle, image, count, diamonds, avatars)
 *     remove elements;
 *   - `textOrder` reorders text elements;
 *   - customized `layers` replace the preset element list entirely;
 *   - legacy `enter`/`exit` params, when present, win over design motion.
 */

import type { OverlayDocumentV2, OverlayElement, OverlayKind, TextField, WidgetLayer, WidgetStyle } from './document.ts';
import { presetDocument } from './presets.ts';
import {
  parseChatSettings,
  parseFollowSettings,
  parseGiftSettings,
  parseLikesSettings,
  parseShareSettings,
  parseSubscribeSettings,
} from '../shared/config.ts';
import { textFields } from '../sdk/text.ts';

function layerToElement(layer: WidgetLayer): OverlayElement | null {
  if (layer.kind === 'text') {
    return {
      id: layer.id,
      type: 'text',
      name: layer.name,
      text: layer.text ?? '',
      ...(layer.field ? { field: layer.field } : {}),
      ...(layer.color ? { color: layer.color } : {}),
      ...(layer.fontSize !== undefined ? { fontSize: layer.fontSize } : {}),
      ...(layer.fontWeight !== undefined ? { fontWeight: layer.fontWeight } : {}),
    };
  }
  if (layer.kind === 'avatar') {
    return {
      id: layer.id,
      type: 'avatar',
      name: layer.name,
      ...(layer.size !== undefined ? { size: layer.size } : {}),
      ...(layer.placement ? { placement: layer.placement } : {}),
    };
  }
  return {
    id: layer.id,
    type: 'art',
    name: layer.name,
    source: 'gift',
    ...(layer.size !== undefined ? { size: layer.size } : {}),
    ...(layer.placement ? { placement: layer.placement } : {}),
  };
}

function removeField(elements: OverlayElement[], field: TextField): OverlayElement[] {
  return elements.filter((element) => !(element.type === 'text' && element.field === field));
}

function reorderText(elements: OverlayElement[], order: readonly TextField[]): OverlayElement[] {
  const rank = (element: OverlayElement): number => {
    if (element.type !== 'text' || !element.field) return -1;
    const index = order.indexOf(element.field);
    return index === -1 ? order.length + textFields.indexOf(element.field) : index;
  };
  // Media elements keep their positions; text elements sort by the field order.
  return [...elements].sort((a, b) => {
    const ra = a.type === 'text' ? rank(a) : -2;
    const rb = b.type === 'text' ? rank(b) : -2;
    return ra - rb;
  });
}

/**
 * Applies a portable WidgetStyle over a preset document. `style` must already
 * be normalized (designFromHash output); invalid tokens never reach here.
 */
export function applyDesign(document: OverlayDocumentV2, design: WidgetStyle): OverlayDocumentV2 {
  const result: OverlayDocumentV2 = JSON.parse(JSON.stringify(document)) as OverlayDocumentV2;

  // 1. Style token merge (nested groups merge key-wise, mirroring resolveWidgetDesign).
  const base = result.style;
  result.style = {
    ...base,
    ...design,
    text: undefined,
    hiddenText: undefined,
    textOrder: undefined,
    layers: undefined,
    avatar: base.avatar || design.avatar ? { ...(base.avatar ?? {}), ...(design.avatar ?? {}) } : undefined,
    badge: base.badge || design.badge ? { ...(base.badge ?? {}), ...(design.badge ?? {}) } : undefined,
    motion: base.motion || design.motion ? { ...(base.motion ?? {}), ...(design.motion ?? {}) } : undefined,
  };

  // 2. Element list: customized layers replace the preset entirely.
  if (design.layers !== undefined) {
    const converted = design.layers.map(layerToElement).filter((element): element is OverlayElement => element !== null);
    if (converted.length > 0) result.elements = converted;
  }

  // 3. Per-field text template overrides bake into matching elements.
  if (design.text) {
    for (const element of result.elements) {
      if (element.type === 'text' && element.field) {
        const override = design.text[element.field];
        if (typeof override === 'string') element.text = override;
      }
    }
  }

  // 4. hiddenText removes field elements. When custom layers exist, a field
  // absent from the layer list is already gone; hiddenText applies on top.
  for (const field of design.hiddenText ?? []) {
    result.elements = removeField(result.elements, field);
  }

  // 5. textOrder reorders text lines.
  if (design.textOrder && design.textOrder.length > 0) {
    result.elements = reorderText(result.elements, design.textOrder);
  }

  return result;
}

/**
 * Compiles one legacy widget invocation into a v2 document.
 * `search` is `window.location.search`, `design` the normalized fragment design.
 */
export function compileLegacyDocument(kind: OverlayKind, search: string, design: WidgetStyle): OverlayDocumentV2 {
  const document = presetDocument(kind);

  switch (kind) {
    case 'follow':
    case 'share':
    case 'subscribe': {
      const parse = kind === 'follow' ? parseFollowSettings : kind === 'share' ? parseShareSettings : parseSubscribeSettings;
      const settings = parse(search);
      if (document.behavior.type === 'alert') document.behavior.visibleMs = settings.visibleMs;
      // Legacy timing precedence: explicit enter/exit params beat design motion.
      if (settings.enterMsCustom) {
        document.style.motion = { ...(document.style.motion ?? {}), enterMs: settings.enterMs };
      }
      if (settings.exitMsCustom) {
        document.style.motion = { ...(document.style.motion ?? {}), exitMs: settings.exitMs };
      }
      if (!settings.showUniqueId) document.elements = removeField(document.elements, 'handle');
      break;
    }
    case 'gift': {
      const settings = parseGiftSettings(search);
      if (document.behavior.type === 'gift-combo') {
        document.behavior.visibleMs = settings.visibleMs;
        document.behavior.comboTimeoutMs = settings.comboTimeoutMs;
        document.behavior.minDiamonds = settings.minimumDiamonds;
      }
      if (!settings.showImage) document.elements = document.elements.filter((element) => element.type !== 'art');
      if (!settings.showCount) document.elements = removeField(document.elements, 'count');
      if (!settings.showDiamonds) document.elements = removeField(document.elements, 'diamonds');
      break;
    }
    case 'chat': {
      const settings = parseChatSettings(search);
      if (document.behavior.type === 'chat-list') document.behavior.limit = settings.limit;
      if (!settings.showAvatars) document.elements = document.elements.filter((element) => element.type !== 'avatar');
      break;
    }
    case 'likes': {
      const settings = parseLikesSettings(search);
      if (document.behavior.type === 'leaderboard') document.behavior.limit = settings.maxEntries;
      if (!settings.showUniqueId) document.elements = removeField(document.elements, 'handle');
      break;
    }
    case 'ranking': {
      const params = new URLSearchParams(search.startsWith('?') ? search.slice(1) : search);
      const rankingId = params.get('rankingId') || 'preview';
      const requested = params.get('visualization');
      if (requested === 'roulette') {
        const competitionId = params.get('competitionId');
        document.behavior = {
          type: 'reveal',
          rankingId,
          ...(competitionId ? { competitionId } : {}),
        };
      } else {
        const visualization = requested === 'bar' || requested === 'pie' || requested === 'donut' || requested === 'poll'
          ? requested
          : 'ranking';
        document.behavior = {
          type: 'ranking',
          rankingId,
          visualization,
          showLabels: params.get('showLabels') !== 'false',
          showPercentages: params.get('showPercentages') === 'true',
          showLegend: params.get('showLegend') !== 'false',
        };
      }
      break;
    }
  }

  return applyDesign(document, design);
}
