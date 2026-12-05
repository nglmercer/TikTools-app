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
