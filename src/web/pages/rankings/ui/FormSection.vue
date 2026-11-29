<script setup lang="ts">
defineProps<{ title: string }>();
</script>

<template>
  <section class="form-section">
    <h3 class="form-section__title">
      {{ title }}
    </h3>
    <slot />
  </section>
</template>

<style scoped>
.form-section { display: grid; gap: var(--space-3); padding-bottom: var(--space-4); border-bottom: var(--border-width) solid var(--color-border-subtle); }
.form-section__title { margin: 0; font-size: var(--font-size-lg); }
</style>
