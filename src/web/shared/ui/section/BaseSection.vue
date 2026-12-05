<script setup lang="ts">
defineProps<{
  title: string;
  description?: string;
}>();
</script>

<template>
  <section class="base-section">
    <header class="base-section__header">
      <h3 class="base-section__title">
        {{ title }}
      </h3>
      <span
        v-if="$slots.actions"
        class="base-section__actions"
      >
        <slot name="actions" />
      </span>
    </header>
    <div class="base-section__body">
      <p
        v-if="description"
        class="base-section__description"
      >
        {{ description }}
      </p>
      <slot />
    </div>
  </section>
</template>
