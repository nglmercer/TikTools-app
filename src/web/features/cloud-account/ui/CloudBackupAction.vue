<script setup lang="ts">
import type { Component } from 'vue';

/** One file action: what it does, in a sentence, and the button that does it. */
defineProps<{ icon: Component; title: string; description: string }>();
</script>

<template>
  <div class="backup-action">
    <span
      class="backup-action__icon"
      aria-hidden="true"
    >
      <component
        :is="icon"
        :size="18"
      />
    </span>
    <div class="backup-action__text">
      <strong class="backup-action__title">{{ title }}</strong>
      <p class="backup-action__description">
        {{ description }}
      </p>
    </div>
    <div class="backup-action__control">
      <slot />
    </div>
  </div>
</template>
