<script setup lang="ts">
import { computed } from 'vue';

const props = withDefaults(
  defineProps<{
    min?: number;
    max?: number;
    step?: number;
    disabled?: boolean;
  }>(),
  { min: 0, max: 100, step: 1 },
);

const model = defineModel<number>({ default: 0 });

const fill = computed(() => {
  const span = props.max - props.min;
  if (span <= 0) return '0%';
  const ratio = (Math.min(Math.max(model.value, props.min), props.max) - props.min) / span;
  return `${ratio * 100}%`;
});
</script>

<template>
  <input
    v-model.number="model"
    class="base-slider"
    type="range"
    :min="min"
    :max="max"
    :step="step"
    :disabled="disabled"
    :style="{ '--slider-fill': fill }"
  >
</template>
