<script setup lang="ts">
defineProps<{ title: string; note: string }>();
</script>

<template>
  <section class="frame">
    <h2>{{ title }}</h2>
    <p>{{ note }}</p>
    <slot />
  </section>
</template>

<style scoped>
.frame h2 { font-size: 15px; margin: 0 0 4px; color: #f2f3f5; }
.frame p { margin: 0 0 12px; color: #7d8190; font-size: 12px; line-height: 1.45; max-width: 340px; }
</style>
