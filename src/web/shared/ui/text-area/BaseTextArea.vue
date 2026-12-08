<script setup lang="ts">
import { useTemplateRef } from 'vue';
import { useSplitAttrs } from '@/shared/lib/use-split-attrs.ts';

defineOptions({ inheritAttrs: false });

withDefaults(
  defineProps<{
    rows?: number;
    placeholder?: string;
    maxLength?: number;
    monospace?: boolean;
    disabled?: boolean;
    readonly?: boolean;
    invalid?: boolean;
  }>(),
  { rows: 4, placeholder: undefined, maxLength: undefined },
);

const model = defineModel<string>({ default: '' });
const { rootAttrs, controlAttrs } = useSplitAttrs();
const area = useTemplateRef('area');

defineExpose({
  focus: () => area.value?.focus(),
  select: () => area.value?.select(),
  selection: () => (area.value ? { start: area.value.selectionStart ?? 0, end: area.value.selectionEnd ?? 0 } : null),
  setSelection: (start: number, end: number = start) => area.value?.setSelectionRange(start, end),
});
</script>

<template>
  <span
    v-bind="rootAttrs"
    class="base-text-area"
    :class="{ 'base-text-area--invalid': invalid, 'base-text-area--disabled': disabled }"
  >
    <textarea
      ref="area"
      v-bind="controlAttrs"
      v-model="model"
      class="base-text-area__input"
      :class="{ 'base-text-area__input--mono': monospace }"
      :rows="rows"
      :placeholder="placeholder"
      :maxlength="maxLength"
      :disabled="disabled"
      :readonly="readonly"
      :aria-invalid="invalid || undefined"
      :spellcheck="!monospace"
    />
    <span
      v-if="maxLength"
      class="base-text-area__count"
    >{{ model.length }} / {{ maxLength }}</span>
  </span>
</template>
