<script setup lang="ts">
defineProps<{
  title: string;
  description?: string;
}>();
</script>

<template>
  <fieldset class="base-group-box">
    <legend class="base-group-box__title">
      {{ title }}
    </legend>
    <p
      v-if="description"
      class="base-group-box__description"
    >
      {{ description }}
    </p>
    <slot />
  </fieldset>
</template>
