<script setup lang="ts">
import { computed } from 'vue';

const props = defineProps<{
  modelValue: string;
  options: readonly { value: string; label: string; short?: string }[];
  ariaLabel: string;
  title?: string;
  testId?: string;
}>();
const emit = defineEmits<{ 'update:modelValue': [value: string] }>();

const selected = computed(() => props.options.find((option) => option.value === props.modelValue));

function onChange(event: Event): void {
  emit('update:modelValue', (event.target as HTMLSelectElement).value);
}
</script>

<template>
  <label
    class="compact-select"
    :title="title ?? selected?.label"
  >
    <span class="compact-select__value">{{ selected?.short ?? selected?.label ?? modelValue }}</span>
    <svg
      class="compact-select__caret"
      viewBox="0 0 12 12"
      aria-hidden="true"
    ><path
      d="M2.5 4.5 6 8l3.5-3.5"
      fill="none"
      stroke="currentColor"
      stroke-width="1.4"
    /></svg>
    <select
      :data-testid="testId"
      :value="modelValue"
      :aria-label="ariaLabel"
      @change="onChange"
    >
      <option
        v-for="option in options"
        :key="option.value"
        :value="option.value"
      >{{ option.label }}</option>
    </select>
  </label>
</template>
