<script setup lang="ts">
import { ref, watch } from 'vue';
import { useSplitAttrs } from '@/shared/lib/use-split-attrs.ts';

defineOptions({ inheritAttrs: false });

defineProps<{
  disabled?: boolean;
}>();

const model = defineModel<string>({ default: '#000000' });
const { rootAttrs, controlAttrs } = useSplitAttrs();
const text = ref(model.value);

watch(model, (value) => {
  text.value = value;
});

const HEX = /^#(?:[0-9a-f]{3}|[0-9a-f]{6})$/i;

function commitText(): void {
  const value = text.value.trim();
  if (HEX.test(value)) model.value = value.toLowerCase();
  else text.value = model.value;
}
</script>

<template>
  <span
    v-bind="rootAttrs"
    class="base-color-field"
    :class="{ 'base-color-field--disabled': disabled }"
  >
    <input
      v-model="model"
      class="base-color-field__swatch"
      type="color"
      :disabled="disabled"
      tabindex="-1"
      aria-hidden="true"
    >
    <input
      v-bind="controlAttrs"
      v-model="text"
      class="base-color-field__text"
      type="text"
      spellcheck="false"
      :disabled="disabled"
      @blur="commitText"
      @keydown.enter.prevent="commitText"
    >
  </span>
</template>
