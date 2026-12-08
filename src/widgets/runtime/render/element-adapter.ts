/**
 * Rendering adapter: v2 overlay elements → the WidgetLayer shape the
 * generic layer-stack renderer consumes. The layer stack was already the
 * schema-driven renderer of the legacy SDK; the v2 document model compiles
 * into it rather than duplicating it.
 */

import type { OverlayElement, OverlayItemState } from '../document.ts';
import type { WidgetLayer } from '../../sdk/template.ts';
import type { WidgetTextEvent } from '../../sdk/text.ts';

export function elementsToLayers(elements: readonly OverlayElement[]): WidgetLayer[] {
  const layers: WidgetLayer[] = [];
  for (const element of elements) {
    if (element.type === 'text') {
      layers.push({
        id: element.id,
        kind: 'text',
        name: element.name ?? element.id,
        text: element.text,
        ...(element.field ? { field: element.field } : {}),
        ...(element.color ? { color: element.color } : {}),
        ...(element.fontSize !== undefined ? { fontSize: element.fontSize } : {}),
        ...(element.fontWeight !== undefined ? { fontWeight: element.fontWeight } : {}),
      });
    } else if (element.type === 'avatar') {
      layers.push({
        id: element.id,
        kind: 'avatar',
        name: element.name ?? element.id,
        ...(element.size !== undefined ? { size: element.size } : {}),
        ...(element.placement ? { placement: element.placement } : {}),
      });
    } else if (element.type === 'art') {
      layers.push({
        id: element.id,
        kind: 'art',
        name: element.name ?? element.id,
        ...(element.size !== undefined ? { size: element.size } : {}),
        ...(element.placement ? { placement: element.placement } : {}),
      });
    }
    // Widget elements render through OverlayCanvas's recursive branch, not
    // through the flat layer stack.
  }
  return layers;
}

/** OverlayItemState → the interpolation event shape the layer stack expects. */
export function itemToTextEvent(item: OverlayItemState | null): WidgetTextEvent | null {
  if (!item) return null;
  return {
    displayName: item.displayName,
    uniqueId: item.uniqueId,
    ...(item.giftName !== undefined ? { giftName: item.giftName } : {}),
    ...(item.count !== undefined ? { count: item.count } : {}),
    ...(item.totalDiamonds !== undefined ? { totalDiamonds: item.totalDiamonds } : {}),
    ...(item.text !== undefined ? { text: item.text } : {}),
    ...(item.emotes !== undefined ? { emotes: item.emotes as import('../../../shared/emotes/types.ts').LiveEmote[] } : {}),
  };
}

/** The layer stack variants carry per-kind canned typography; the v2 kind
 * maps onto them one-to-one except ranking/likes, which reuse alert text. */
export function stackVariant(kind: string): 'follow' | 'share' | 'subscribe' | 'gift' | 'chat' {
  if (kind === 'gift' || kind === 'chat' || kind === 'share' || kind === 'subscribe') return kind;
  return 'follow';
}
