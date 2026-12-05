<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { avatarColor, avatarInitials } from '../lib/avatar-color.ts';

const props = withDefaults(
  defineProps<{
    handle: string;
    src?: string | null;
    size?: number;
  }>(),
  { src: undefined, size: 24 },
);

const failed = ref(false);
watch(
  () => props.src,
  () => {
    failed.value = false;
  },
);

const showImage = computed(() => Boolean(props.src) && !failed.value);
</script>

<template>
  <span
    class="viewer-avatar"
    :style="{ width: `${size}px`, height: `${size}px`, fontSize: `${Math.round(size * 0.4)}px` }"
    aria-hidden="true"
  >
    <img
      v-if="showImage"
      class="viewer-avatar__image"
      :src="src!"
      alt=""
      decoding="async"
      referrerpolicy="no-referrer"
      @error="failed = true"
    >
    <span
      v-else
      class="viewer-avatar__initials"
      :style="{ background: avatarColor(handle) }"
    >{{ avatarInitials(handle) }}</span>
  </span>
</template>
