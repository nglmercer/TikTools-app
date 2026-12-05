<script setup lang="ts">
defineProps<{
  title: string;
  description?: string;
}>();
</script>

<template>
  <div
    class="base-empty-state"
    role="status"
  >
    <span
      v-if="$slots.icon"
      class="base-empty-state__icon"
    ><slot name="icon" /></span>
    <p class="base-empty-state__title">
      {{ title }}
    </p>
    <p
      v-if="description"
      class="base-empty-state__description"
    >
      {{ description }}
    </p>
    <slot />
  </div>
</template>
