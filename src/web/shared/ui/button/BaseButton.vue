<script setup lang="ts">
import type { ControlSize } from '../types.ts';

withDefaults(
  defineProps<{
    variant?: 'default' | 'primary' | 'danger' | 'ghost';
    size?: ControlSize;
    type?: 'button' | 'submit' | 'reset';
    block?: boolean;
    disabled?: boolean;
    pressed?: boolean;
  }>(),
  { variant: 'default', size: 'md', type: 'button', pressed: undefined },
);
</script>

<template>
  <button
    class="base-button"
    :class="[`base-button--${variant}`, `base-button--${size}`, { 'base-button--block': block }]"
    :type="type"
    :disabled="disabled"
    :aria-pressed="pressed"
  >
    <slot name="icon" />
    <span
      v-if="$slots.default"
      class="base-button__label"
    ><slot /></span>
  </button>
</template>
