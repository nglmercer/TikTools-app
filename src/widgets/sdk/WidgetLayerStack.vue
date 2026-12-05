<script setup lang="ts">
import { computed } from 'vue';
import { interpolateText, type WidgetTextEvent } from './text.ts';
import type { WidgetLayer } from './template.ts';
import WidgetLayerMedia from './WidgetLayerMedia.vue';
import EmoteRichText from '../runtime/render/EmoteRichText.vue';

const props = defineProps<{
  layers: readonly WidgetLayer[];
  event: WidgetTextEvent | null;
  variant: 'follow' | 'share' | 'subscribe' | 'gift' | 'chat';
  avatarUrl?: string;
  artUrl?: string;
}>();

type LayerRow = { id: string; media: WidgetLayer[]; text: WidgetLayer[] };
type MediaPlacement = NonNullable<WidgetLayer['placement']>;

// A media layer starts a new row. Text after it stays beside it, while text
// before it forms its own full-width row. This keeps the original avatar and
// text arrangement as layers are inserted or removed.
const rows = computed<LayerRow[]>(() => {
  const result: LayerRow[] = [];
  let row: LayerRow | undefined;
  for (const layer of props.layers) {
    if (layer.kind === 'text') {
      // Emote-only chat messages interpolate to empty text but still render
      // their emote images, so a message line with emotes is never dropped.
      if (!content(layer) && !(layer.field === 'message' && props.event?.emotes?.length)) continue;
      if (!row) {
        row = { id: layer.id, media: [], text: [] };
        result.push(row);
      }
      row.text.push(layer);
    } else {
      if (!row || row.text.length > 0) {
        row = { id: layer.id, media: [], text: [] };
        result.push(row);
      }
      row.media.push(layer);
    }
  }
  return result;
});

function mediaAt(row: LayerRow, placement: MediaPlacement): WidgetLayer[] {
  return row.media.filter((layer) => (layer.placement ?? 'left') === placement);
}

function content(layer: WidgetLayer): string {
  const event = props.event;
  return interpolateText(layer.text ?? '', {
    name: event?.displayName ?? '',
    username: event?.uniqueId ?? '',
    gift: event?.giftName ?? '',
    count: event?.count?.toLocaleString('en-US') ?? '',
    diamonds: event?.totalDiamonds?.toLocaleString('en-US') ?? '',
    message: event?.text ?? '',
  });
}

</script>

<template>
  <div class="widget-layer-stack" :class="`is-${props.variant}`">
    <div v-for="row in rows" :key="row.id" class="widget-layer-row">
      <div v-if="mediaAt(row, 'top').length" class="widget-layer-vertical-media">
        <WidgetLayerMedia v-for="layer in mediaAt(row, 'top')" :key="layer.id" :layer="layer"
          :variant="props.variant" :event="props.event" :avatar-url="props.avatarUrl" :art-url="props.artUrl" />
      </div>
      <div v-if="mediaAt(row, 'left').length || row.text.length || mediaAt(row, 'right').length" class="widget-layer-main">
        <WidgetLayerMedia v-for="layer in mediaAt(row, 'left')" :key="layer.id" :layer="layer"
          :variant="props.variant" :event="props.event" :avatar-url="props.avatarUrl" :art-url="props.artUrl" />
        <div v-if="row.text.length" class="widget-layer-text-group">
          <div v-for="layer in row.text" :key="layer.id" class="widget-layer-text"
            :class="layer.field ? `is-${layer.field}` : 'is-custom'"
            :style="{
              color: layer.color || undefined,
              fontSize: layer.fontSize ? `${layer.fontSize}px` : undefined,
              fontWeight: layer.fontWeight || undefined,
            }"><EmoteRichText
              v-if="layer.field === 'message' && props.event?.emotes?.length"
              :text="content(layer)"
              :emotes="props.event.emotes"
            /><template v-else>{{ content(layer) }}</template></div>
        </div>
        <WidgetLayerMedia v-for="layer in mediaAt(row, 'right')" :key="layer.id" :layer="layer"
          :variant="props.variant" :event="props.event" :avatar-url="props.avatarUrl" :art-url="props.artUrl" />
      </div>
      <div v-if="mediaAt(row, 'bottom').length" class="widget-layer-vertical-media">
        <WidgetLayerMedia v-for="layer in mediaAt(row, 'bottom')" :key="layer.id" :layer="layer"
          :variant="props.variant" :event="props.event" :avatar-url="props.avatarUrl" :art-url="props.artUrl" />
      </div>
    </div>
  </div>
</template>
