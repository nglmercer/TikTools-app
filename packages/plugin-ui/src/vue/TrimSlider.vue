<script setup lang="ts">
import { computed } from 'vue';

/** Dual-thumb range slider for audio trimming: start (min) and end (max)
 * bounds over a timeline (references are capped at 30 seconds).
 * Two overlapping native range inputs keep keyboard and assistive semantics. */
const props = defineProps<{
  start: number;
  duration: number;
  max?: number;
}>();
const emit = defineEmits<{
  'update:start': [value: number];
  'update:duration': [value: number];
}>();

const MIN_SELECTION_SECONDS = 2;
const MAX_SELECTION_SECONDS = 30;
const STEP_SECONDS = 0.1;

const limit = computed(() => Math.max(STEP_SECONDS, props.max ?? 30));
const minimumSelection = computed(() => Math.min(MIN_SELECTION_SECONDS, limit.value));
const end = computed(() => {
  const start = clamp(props.start, 0, limit.value);
  const maxEnd = Math.min(limit.value, start + MAX_SELECTION_SECONDS);
  return Math.min(maxEnd, start + Math.max(0, props.duration));
});
const selectionDuration = computed(() => Math.max(0, end.value - props.start));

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

function onStart(event: Event): void {
  const value = Number((event.target as HTMLInputElement).value);
  const minStart = Math.max(0, end.value - MAX_SELECTION_SECONDS);
  const maxStart = Math.max(minStart, end.value - minimumSelection.value);
  emitSelection(clamp(value, minStart, maxStart), end.value);
}
function onEnd(event: Event): void {
  const value = Number((event.target as HTMLInputElement).value);
  const minEnd = Math.min(limit.value, props.start + minimumSelection.value);
  const maxEnd = Math.min(limit.value, props.start + MAX_SELECTION_SECONDS);
  emitSelection(props.start, clamp(value, minEnd, maxEnd));
}
</script>

<template>
  <div class="tk-trim">
    <div class="tk-trim__track">
      <div
        class="tk-trim__selection"
        :style="{ left: `${(start / limit) * 100}%`, width: `${((end - start) / limit) * 100}%` }"
      />
      <input
        class="tk-trim__range"
        type="range"
        min="0"
        :max="limit"
        step="0.1"
        :value="start"
        aria-label="trim start"
        @input="onStart"
      />
      <input
        class="tk-trim__range"
        type="range"
        min="0"
        :max="limit"
        step="0.1"
        :value="end"
        aria-label="trim end"
        @input="onEnd"
      />
    </div>
    <div class="tk-trim__labels">
      <span>{{ start.toFixed(1) }}s</span>
      <span>{{ selectionDuration.toFixed(1) }}s</span>
      <span>{{ end.toFixed(1) }}s</span>
    </div>
  </div>
</template>
