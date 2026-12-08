<script setup lang="ts" generic="T extends string | number">
import { computed, toRef } from 'vue';
import { useRovingSelection } from '@/shared/lib/use-roving-selection.ts';
import type { ControlSize, SelectOption } from '../types.ts';

const props = withDefaults(
  defineProps<{
    options: readonly SelectOption<T>[];
    size?: ControlSize;
    disabled?: boolean;
  }>(),
  { size: 'md' },
);

const model = defineModel<T>({ required: true });
const selectedIndex = computed(() => props.options.findIndex((option) => option.value === model.value));
const { focusIndex, select, onKeydown, setElement } = useRovingSelection(toRef(props, 'options'), selectedIndex, (index) => {
  const option = props.options[index];
  if (!props.disabled && option !== undefined) model.value = option.value;
});
</script>

<template>
  <div
    class="base-segmented"
    :class="`base-segmented--${size}`"
    role="radiogroup"
    :aria-disabled="disabled || undefined"
    @keydown="onKeydown"
  >
    <button
      v-for="(option, index) in options"
      :key="String(option.value)"
      :ref="(element) => setElement(index, element)"
      class="base-segmented__option"
      type="button"
      role="radio"
      :aria-checked="index === selectedIndex"
      :tabindex="index === focusIndex ? 0 : -1"
      :disabled="disabled || option.disabled"
      :title="option.label"
      :aria-label="option.label"
      @click="select(index)"
    >
      <component
        :is="option.icon"
        v-if="option.icon"
        :size="14"
        class="base-segmented__icon"
        :style="option.color ? { color: option.color } : undefined"
        aria-hidden="true"
      />
      <span class="base-segmented__label">{{ option.label }}</span>
    </button>
  </div>
</template>
