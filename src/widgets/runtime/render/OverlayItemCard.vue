<script setup lang="ts">
/**
 * One item instance rendered as a card: chrome from the document style
 * (CSS variables on the host root) plus the element list through the
 * generic layer stack. Used for alert-queue, gift-combo, chat-list and
 * leaderboard rows alike — the behavior decides how many exist.
 */
import { computed } from 'vue';
import type { OverlayDocumentV2, OverlayItemState } from '../document.ts';
import { elementsToLayers, itemToTextEvent, stackVariant } from './element-adapter.ts';
import WidgetLayerStack from '../../sdk/WidgetLayerStack.vue';

const props = defineProps<{ document: OverlayDocumentV2; item: OverlayItemState }>();

const layers = computed(() => elementsToLayers(props.document.elements));
const textEvent = computed(() => itemToTextEvent(props.item));
const variant = computed(() => stackVariant(props.document.kind));
const artUrl = computed(() => props.item.giftIconUrl ?? undefined);
const avatarUrl = computed(() => props.item.avatarUrl ?? undefined);
</script>

<template>
  <div class="overlay-item-card box-border flex min-w-0" role="alert">
    <WidgetLayerStack
      :layers="layers"
      :event="textEvent"
      :variant="variant"
      :avatar-url="avatarUrl"
      :art-url="artUrl"
    />
  </div>
</template>
