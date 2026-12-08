<script setup lang="ts">
import { computed, type CSSProperties } from 'vue';
import type { OverlayDocumentV2, OverlayElement, OverlayItemState } from '../document.ts';
import { interpolateText } from '../../sdk/text.ts';
import { styleVariables } from '../../sdk/template.ts';
import OverlayItemCard from './OverlayItemCard.vue';
import { elementStyleCss } from '../../../shared/element-style.ts';

const props = defineProps<{
  document: OverlayDocumentV2;
  item: OverlayItemState | null;
  stickyValues?: Record<string, string>;
}>();

// Canvas configuration
const canvas = computed(() => {
  const layout = props.document.layout;
  return layout.mode === 'canvas' ? layout : null;
});

const frameStyle = computed<CSSProperties>(() => {
  const layout = canvas.value;

  if (!layout) return {};

  return {
    position: 'relative',
    width: '100%',
    aspectRatio: `${layout.width} / ${layout.height}`,
  };
});

// Layout helpers
const toPercent = (value: number, total: number): string =>
  `${(value / total) * 100}%`;

function boxStyle(element: OverlayElement): CSSProperties {
  const layout = canvas.value;
  const box = element.box;

  if (!layout || !box || layout.width <= 0 || layout.height <= 0) {
    return { display: 'none' };
  }

  return {
    position: 'absolute',
    left: toPercent(box.x, layout.width),
    top: toPercent(box.y, layout.height),
    width: toPercent(box.width, layout.width),
    height: toPercent(box.height, layout.height),
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    overflow: 'hidden',
    opacity: box.opacity ?? 1,
  };
}

// Widget appearance
function widgetChrome(element: OverlayElement): CSSProperties {
  if (element.type !== 'widget') return {};

  const design = element.design ?? {};
  const borderWidth = typeof design.borderWidth === 'number'
    ? design.borderWidth
    : 0;

  return {
    background: typeof design.background === 'string'
      ? design.background
      : 'transparent',
    borderRadius: typeof design.radius === 'number'
      ? `${design.radius}px`
      : '0',
    border: borderWidth > 0
      ? `${borderWidth}px solid ${design.borderColor ?? 'transparent'}`
      : 'none',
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

function elementStyle(element: OverlayElement): CSSProperties {
  const layout = boxStyle(element);

  const visual = elementStyleCss(element.style);
  return element.type === 'widget'
    ? { ...layout, ...visual, ...widgetChrome(element), ...styleVariables(element.document.style) }
    : { ...layout, ...visual };
}

// Live and sticky values
const tokenValues = computed<Record<string, string>>(() => {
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
    percent: item?.fraction !== undefined
      ? `${(item.fraction * 100).toFixed(1)}%`
      : '',
    label: item?.label ?? '',
    points: sticky['points.total'] ?? '',
  };
});

// Text rendering
function resolveText(element: OverlayElement): string {
  if (element.type !== 'text') return '';
  return interpolateText(element.text, tokenValues.value);
}

function textStyle(element: OverlayElement): CSSProperties {
  if (element.type !== 'text') return {};

  return {
    color: element.color || 'var(--widget-textColor, #f5f5f7)',
    fontSize: element.fontSize ? `${element.fontSize}px` : undefined,
    fontWeight: element.fontWeight || undefined,
  };
}

// Avatar
const avatarUrl = computed(() => props.item?.avatarUrl ?? null);

const avatarInitial = computed(() =>
  tokenValues.value.name?.trim().charAt(0).toUpperCase() || ''
);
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
        :style="textStyle(element)"
      >{{ resolveText(element) }}</span>

      <div v-else-if="element.type === 'avatar'" class="overlay-canvas-avatar">
        <img
          v-if="avatarUrl"
          :src="avatarUrl"
          alt=""
          referrerpolicy="no-referrer"
        />
        <span v-else>{{ avatarInitial }}</span>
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
