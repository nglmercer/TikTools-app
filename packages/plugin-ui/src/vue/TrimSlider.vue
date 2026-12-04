<script setup lang="ts">
import { computed, ref } from 'vue';
import { ensurePluginUiUtilityStyles } from '../styles.ts';

/** Dual-thumb slider for audio trimming: start (min) and end (max) bounds over
 * a timeline. Custom pointer handling avoids the overlapping-native-input hit
 * testing problems seen in embedded WebKit views while keyboard interaction
 * keeps the control accessible. */
const props = defineProps<{
  start: number;
  duration: number;
  max?: number;
}>();
const emit = defineEmits<{
  'update:start': [value: number];
  'update:duration': [value: number];
}>();

ensurePluginUiUtilityStyles();

const MIN_SELECTION_SECONDS = 2;
const MAX_SELECTION_SECONDS = 30;
const STEP_SECONDS = 0.1;
const PAGE_SECONDS = 1;

const limit = computed(() => Math.max(STEP_SECONDS, props.max ?? 30));
const minimumSelection = computed(() => Math.min(MIN_SELECTION_SECONDS, limit.value));
const track = ref<HTMLElement | null>(null);
const end = computed(() => {
  const start = clamp(props.start, 0, limit.value);
  const maxEnd = Math.min(limit.value, start + MAX_SELECTION_SECONDS);
  return Math.min(maxEnd, start + Math.max(0, props.duration));
});
const selectionDuration = computed(() => Math.max(0, end.value - props.start));
const startPercent = computed(() => (clamp(props.start, 0, limit.value) / limit.value) * 100);
const endPercent = computed(() => (end.value / limit.value) * 100);
const selectionPercent = computed(() => Math.max(0, endPercent.value - startPercent.value));

function clamp(value: number, min: number, max: number): number {
  if (!Number.isFinite(value)) return min;
  return Math.min(max, Math.max(min, value));
}

function stepped(value: number): number {
  return Math.round(value / STEP_SECONDS) * STEP_SECONDS;
}

function emitSelection(start: number, endSeconds: number): void {
  const nextStart = stepped(clamp(start, 0, limit.value));
  let nextEnd = stepped(clamp(endSeconds, nextStart, limit.value));
  if (nextEnd - nextStart > MAX_SELECTION_SECONDS) {
    nextEnd = Math.min(limit.value, nextStart + MAX_SELECTION_SECONDS);
  }
  const minimum = Math.min(minimumSelection.value, limit.value - nextStart);
  if (minimum > 0 && nextEnd - nextStart < minimum) {
    nextEnd = Math.min(limit.value, nextStart + minimum);
  }
  emit('update:start', Number(nextStart.toFixed(1)));
  emit('update:duration', Number(Math.max(0, nextEnd - nextStart).toFixed(1)));
}

function updateStart(value: number): void {
  const minStart = Math.max(0, end.value - MAX_SELECTION_SECONDS);
  const maxStart = Math.max(minStart, end.value - minimumSelection.value);
  emitSelection(clamp(value, minStart, maxStart), end.value);
}

function updateEnd(value: number): void {
  const minEnd = Math.min(limit.value, props.start + minimumSelection.value);
  const maxEnd = Math.min(limit.value, props.start + MAX_SELECTION_SECONDS);
  emitSelection(props.start, clamp(value, minEnd, maxEnd));
}

function updateThumb(thumb: 'start' | 'end', value: number): void {
  if (thumb === 'start') updateStart(value);
  else updateEnd(value);
}

function pointerSeconds(event: PointerEvent): number {
  const element = track.value;
  if (!element) return 0;
  const rect = element.getBoundingClientRect();
  if (rect.width <= 0) return 0;
  return clamp(((event.clientX - rect.left) / rect.width) * limit.value, 0, limit.value);
}

let activeThumb: 'start' | 'end' | null = null;

function moveActiveThumb(event: PointerEvent): void {
  if (!activeThumb) return;
  updateThumb(activeThumb, pointerSeconds(event));
}

function endDrag(): void {
  activeThumb = null;
  window.removeEventListener('pointermove', moveActiveThumb);
  window.removeEventListener('pointerup', endDrag);
  window.removeEventListener('pointercancel', endDrag);
}

function beginDrag(thumb: 'start' | 'end', event: PointerEvent, moveImmediately: boolean): void {
  if (event.button !== 0) return;
  event.preventDefault();
  activeThumb = thumb;
  if (moveImmediately) moveActiveThumb(event);
  window.addEventListener('pointermove', moveActiveThumb);
  window.addEventListener('pointerup', endDrag);
  window.addEventListener('pointercancel', endDrag);
}

function onTrackPointerDown(event: PointerEvent): void {
  const value = pointerSeconds(event);
  const thumb = Math.abs(value - props.start) <= Math.abs(value - end.value) ? 'start' : 'end';
  beginDrag(thumb, event, true);
}

function onThumbPointerDown(thumb: 'start' | 'end', event: PointerEvent): void {
  beginDrag(thumb, event, false);
}

function keyValue(current: number, event: KeyboardEvent): number | null {
  if (event.key === 'ArrowLeft' || event.key === 'ArrowDown') return current - STEP_SECONDS;
  if (event.key === 'ArrowRight' || event.key === 'ArrowUp') return current + STEP_SECONDS;
  if (event.key === 'PageDown') return current - PAGE_SECONDS;
  if (event.key === 'PageUp') return current + PAGE_SECONDS;
  if (event.key === 'Home') return 0;
  if (event.key === 'End') return limit.value;
  return null;
}

function onThumbKeydown(thumb: 'start' | 'end', event: KeyboardEvent): void {
  const current = thumb === 'start' ? props.start : end.value;
  const value = keyValue(current, event);
  if (value === null) return;
  event.preventDefault();
  updateThumb(thumb, value);
}
</script>

<template>
  <div class="tk-trim flex min-w-[180px] flex-1 flex-col gap-0.5">
    <div ref="track" class="tk-trim__track relative h-6 cursor-pointer touch-none" @pointerdown="onTrackPointerDown">
      <div class="pointer-events-none absolute inset-x-0 top-[10px] h-1 rounded-full border border-solid border-[var(--tk-border)] bg-[var(--tk-field)]" />
      <div
        class="tk-trim__selection pointer-events-none absolute top-[10px] h-1 rounded-full bg-[var(--tk-accent)]"
        :style="{ left: `${startPercent}%`, width: `${selectionPercent}%` }"
      />
      <button
        type="button"
        class="tk-trim__thumb tk-trim__thumb--start absolute top-[12px] z-[2] h-4 w-4 -translate-x-1/2 -translate-y-1/2 cursor-grab rounded-full border-2 border-solid border-[var(--tk-accent)] bg-[var(--tk-text)] p-0 active:cursor-grabbing focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-(color:--tk-accent)"
        :style="{ left: `${startPercent}%` }"
        role="slider"
        aria-label="trim start"
        :aria-valuemin="0"
        :aria-valuemax="limit"
        :aria-valuenow="start"
        :aria-valuetext="`${start.toFixed(1)} seconds`"
        @pointerdown.stop="onThumbPointerDown('start', $event)"
        @keydown="onThumbKeydown('start', $event)"
      />
      <button
        type="button"
        class="tk-trim__thumb tk-trim__thumb--end absolute top-[12px] z-[3] h-4 w-4 -translate-x-1/2 -translate-y-1/2 cursor-grab rounded-full border-2 border-solid border-[var(--tk-accent)] bg-[var(--tk-text)] p-0 active:cursor-grabbing focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-(color:--tk-accent)"
        :style="{ left: `${endPercent}%` }"
        role="slider"
        aria-label="trim end"
        :aria-valuemin="0"
        :aria-valuemax="limit"
        :aria-valuenow="end"
        :aria-valuetext="`${end.toFixed(1)} seconds`"
        @pointerdown.stop="onThumbPointerDown('end', $event)"
        @keydown="onThumbKeydown('end', $event)"
      />
    </div>
    <div class="tk-trim__labels flex justify-between text-[length:11px] text-[var(--tk-muted)]">
      <span>{{ start.toFixed(1) }}s</span>
      <span>{{ selectionDuration.toFixed(1) }}s</span>
      <span>{{ end.toFixed(1) }}s</span>
    </div>
  </div>
</template>
