<script setup lang="ts">
import type { ControlSize } from '../types.ts';

withDefaults(
  defineProps<{
    type?: 'date' | 'time' | 'datetime-local';
    min?: string;
    max?: string;
    size?: ControlSize;
    disabled?: boolean;
  }>(),
  { type: 'date', min: undefined, max: undefined, size: 'md' },
);

const model = defineModel<string>({ default: '' });
</script>

<template>
  <input
    v-model="model"
    class="base-date-field"
    :class="`base-date-field--${size}`"
    :type="type"
    :min="min"
    :max="max"
    :disabled="disabled"
  >
</template>
