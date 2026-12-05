<script setup lang="ts">
import { useId } from 'vue';
defineProps<{ label: string; description?: string; for?: string; toggle?: boolean }>();
const id = useId();
</script>
<template>
  <div
    class="settings-row"
    :class="{ 'settings-row--toggle': toggle }"
  >
    <div class="settings-row__text">
      <component
        :is="$props.for ? 'label' : 'div'"
        :id="`setting-${id}`"
        :for="$props.for"
        class="settings-row__label"
      >
        {{ label }}
      </component>
      <p
        v-if="description"
        :id="`setting-description-${id}`"
        class="settings-row__description"
      >
        {{ description }}
      </p>
      <slot name="status" />
    </div>
    <div
      class="settings-row__control"
      role="group"
      :aria-labelledby="`setting-${id}`"
      :aria-describedby="description ? `setting-description-${id}` : undefined"
    >
      <slot />
    </div>
    <div
      v-if="$slots.details"
      class="settings-row__details"
    >
      <slot name="details" />
    </div>
  </div>
</template>
