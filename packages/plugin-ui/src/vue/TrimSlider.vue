<script setup lang="ts">
import { computed } from 'vue';

/** Dual-thumb range slider for audio trimming: start (min) and end (max)
 * bounds over a fixed 0-30s window (references are capped at 30 seconds).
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

const limit = computed(() => props.max ?? 30);
const end = computed(() => Math.min(limit.value, props.start + props.duration));

function onStart(event: Event): void {
  const value = Number((event.target as HTMLInputElement).value);
  // Moving start keeps the selection inside the 30s cap as well.
  const clamped = Math.min(value, end.value - 1);
  const start = Math.max(0, clamped);
  emit('update:start', start);
  if (end.value - start > 30) emit('update:duration', 30);
}
function onEnd(event: Event): void {
  const value = Number((event.target as HTMLInputElement).value);
  // The reference clip itself must stay inside the backend's 2-30s window,
  // so the end thumb clamps to start+30 even when the source is longer.
  const clamped = Math.max(value, props.start + 1);
  const capped = Math.min(clamped, props.start + 30);
  emit('update:duration', Math.min(limit.value, capped) - props.start);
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
        step="0.5"
        :value="start"
        aria-label="trim start"
        @input="onStart"
      />
      <input
        class="tk-trim__range"
        type="range"
        min="0"
        :max="limit"
        step="0.5"
        :value="end"
        aria-label="trim end"
        @input="onEnd"
      />
    </div>
    <div class="tk-trim__labels">
      <span>{{ start.toFixed(1) }}s</span>
      <span>{{ duration.toFixed(1) }}s</span>
      <span>{{ end.toFixed(1) }}s</span>
    </div>
  </div>
</template>
