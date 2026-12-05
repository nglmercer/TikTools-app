<script setup lang="ts">
defineProps<{ label: string; count?: string }>();
</script>

<template>
  <div
    class="collection-toolbar"
    role="group"
    :aria-label="label"
  >
    <div
      v-if="$slots.search"
      class="collection-toolbar__search"
    >
      <slot name="search" />
    </div>
    <div
      v-if="$slots.default"
      class="collection-toolbar__filters"
    >
      <slot />
    </div>
    <span
      v-if="count"
      class="collection-toolbar__count"
    >{{ count }}</span>
    <div
      v-if="$slots.actions"
      class="collection-toolbar__actions"
    >
      <slot name="actions" />
    </div>
  </div>
</template>
