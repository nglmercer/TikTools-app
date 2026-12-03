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
      :style="boxStyle(element)"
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
    </div>
  </div>
</template>

<style scoped>
.overlay-canvas { width: 100%; height: 100%; font-family: system-ui, -apple-system, 'Segoe UI', sans-serif; }
.overlay-canvas-box span { text-shadow: 0 1px 2px rgb(0 0 0 / 60%); white-space: pre-wrap; overflow-wrap: anywhere; }
.overlay-canvas-avatar { width: 100%; height: 100%; border-radius: 50%; display: grid; place-items: center; background: var(--widget-accent, #22c55e); color: #111; font-weight: 800; overflow: hidden; }
.overlay-canvas-avatar img { width: 100%; height: 100%; object-fit: cover; }
</style>
