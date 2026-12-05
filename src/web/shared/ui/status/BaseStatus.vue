<script setup lang="ts">
import type { StatusTone } from './status-types.ts';
withDefaults(defineProps<{ label: string; tone?: StatusTone }>(), { tone: 'neutral' });
</script>
<template>
  <span
    class="base-status"
    :class="`base-status--${tone}`"
  >
    <span
      class="base-status__mark"
      aria-hidden="true"
    ></span>
    <span class="base-status__label">{{ label }}</span>
  </span>
</template>
