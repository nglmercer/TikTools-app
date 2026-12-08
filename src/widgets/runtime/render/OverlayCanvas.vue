<script setup lang="ts">
/**
 * Canvas-mode renderer: absolutely positioned elements inside a fixed-size
 * canvas, scaled by percentage so OBS matches the editor at any source size.
 * Text templates interpolate from the provided item state (alert lifecycle)
 * or the sticky static values map.
 */
import { computed } from 'vue';
import type { OverlayDocumentV2, OverlayElement, OverlayItemState } from '../document.ts';
import { interpolateText } from '../../sdk/text.ts';
import { styleVariables } from '../../sdk/template.ts';
import OverlayItemCard from './OverlayItemCard.vue';

const props = defineProps<{
  document: OverlayDocumentV2;
  item: OverlayItemState | null;
  /** Sticky latest-event values (dotted legacy keys) for static behavior. */
  stickyValues?: Record<string, string>;
}>();

const canvas = computed(() => props.document.layout.mode === 'canvas' ? props.document.layout : null);

const frameStyle = computed(() => {
  if (!canvas.value) return {};
  return {
    position: 'relative' as const,
    width: '100%',
    aspectRatio: `${canvas.value.width} / ${canvas.value.height}`,
  };
});

function boxStyle(element: OverlayElement): Record<string, string> {
  if (!canvas.value || !element.box) return { display: 'none' };
  return {
    position: 'absolute',
    left: `${element.box.x / canvas.value.width * 100}%`,
    top: `${element.box.y / canvas.value.height * 100}%`,
    width: `${element.box.width / canvas.value.width * 100}%`,
    height: `${element.box.height / canvas.value.height * 100}%`,
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    overflow: 'hidden',
    opacity: String(element.box.opacity ?? 1),
  };
}

/** Card chrome of an embedded widget, from the design it was compiled with. */
function widgetChrome(element: OverlayElement): Record<string, string> {
  if (element.type !== 'widget') return {};
  const design = element.design ?? {};
  const borderWidth = typeof design.borderWidth === 'number' ? design.borderWidth : 0;
  return {
    background: typeof design.background === 'string' ? design.background : 'transparent',
    borderRadius: typeof design.radius === 'number' ? `${design.radius}px` : '0',
    border: borderWidth > 0 ? `${borderWidth}px solid ${design.borderColor ?? 'transparent'}` : 'none',
  };
}

/** Snapshot item for the embedded card: sticky values stand in for a live event. */
function widgetItem(): OverlayItemState {
  const sticky = props.stickyValues ?? {};
  const count = Number(sticky['gift.count']);
  const diamonds = Number(sticky['gift.diamonds']);
  return {
    key: 'widget',
    displayName: sticky['viewer.name'] ?? '',
    uniqueId: sticky['viewer.handle'] ?? '',
    avatarUrl: null,
    ...(sticky['gift.name'] ? { giftName: sticky['gift.name'] } : {}),
    ...(sticky['chat.message'] ? { text: sticky['chat.message'] } : {}),
    ...(Number.isFinite(count) && count > 0 ? { count } : {}),
    ...(Number.isFinite(diamonds) && diamonds > 0 ? { totalDiamonds: diamonds } : {}),
  };
}

function elementStyle(element: OverlayElement): Record<string, string> {
  const box = boxStyle(element);
  return element.type === 'widget'
    ? { ...box, ...widgetChrome(element), ...styleVariables(element.document.style) }
    : box;
}

/** Token values prefer the live item (alert lifecycle); static behavior
 * falls back to the sticky latest-event map with legacy key mapping. */
function tokens(): Record<string, string> {
  const item = props.item;
  const sticky = props.stickyValues ?? {};
  return {
    name: item?.displayName ?? sticky['viewer.name'] ?? '',
    username: item?.uniqueId ?? sticky['viewer.handle'] ?? '',
    gift: item?.giftName ?? sticky['gift.name'] ?? '',
    count: item?.count?.toLocaleString('en-US') ?? sticky['gift.count'] ?? '',
    diamonds: item?.totalDiamonds?.toLocaleString('en-US') ?? sticky['gift.diamonds'] ?? '',
    message: item?.text ?? sticky['chat.message'] ?? '',
    rank: item?.rank?.toLocaleString('en-US') ?? '',
    score: item?.score?.toLocaleString('en-US') ?? '',
    percent: item?.fraction !== undefined ? `${(item.fraction * 100).toFixed(1)}%` : '',
    label: item?.label ?? '',
    points: sticky['points.total'] ?? '',
  };
}

function text(element: OverlayElement): string {
  if (element.type !== 'text') return '';
  return interpolateText(element.text, tokens());
}

function avatarInitial(): string {
  const source = tokens().name ?? '';
  return source.trim().charAt(0).toUpperCase();
}

const avatarUrl = computed(() => props.item?.avatarUrl ?? null);
</script>

<template>
  <div v-if="canvas" class="overlay-canvas" :style="frameStyle">
    <div
      v-for="element in document.elements"
      :key="element.id"
      class="overlay-canvas-box"
      :class="`is-${element.type}`"
      :style="elementStyle(element)"
    >
      <span
        v-if="element.type === 'text'"
        :style="{
          color: element.color || 'var(--widget-textColor, #f5f5f7)',
          fontSize: element.fontSize ? `${element.fontSize}px` : undefined,
          fontWeight: element.fontWeight || undefined,
        }"
      >{{ text(element) }}</span>
      <div v-else-if="element.type === 'avatar'" class="overlay-canvas-avatar">
        <img v-if="avatarUrl" :src="avatarUrl" alt="" referrerpolicy="no-referrer" />
        <span v-else>{{ avatarInitial() }}</span>
      </div>
      <div v-else-if="element.type === 'widget'" class="overlay-canvas-widget">
        <OverlayItemCard
          :document="element.document"
          :item="widgetItem()"
        />
      </div>
    </div>
  </div>
</template>
