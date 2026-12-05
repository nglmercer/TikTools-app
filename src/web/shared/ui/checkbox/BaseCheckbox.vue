<script setup lang="ts">
import IconCheck from '@/shared/ui/icon/icons/IconCheck.vue';
import IconMinus from '@/shared/ui/icon/icons/IconMinus.vue';
import { useSplitAttrs } from '@/shared/lib/use-split-attrs.ts';

defineOptions({ inheritAttrs: false });

defineProps<{
  disabled?: boolean;
  indeterminate?: boolean;
}>();

const model = defineModel<boolean>({ default: false });
const { rootAttrs, controlAttrs } = useSplitAttrs();
</script>

<template>
  <label
    v-bind="rootAttrs"
    class="base-checkbox"
    :class="{ 'base-checkbox--disabled': disabled }"
  >
    <span class="base-checkbox__box">
      <input
        v-bind="controlAttrs"
        v-model="model"
        class="base-checkbox__input"
        type="checkbox"
        :disabled="disabled"
        :indeterminate="indeterminate"
      >
      <IconMinus
        v-if="indeterminate"
        class="base-checkbox__mark"
        :size="12"
      />
      <IconCheck
        v-else-if="model"
        class="base-checkbox__mark"
        :size="12"
      />
    </span>
    <span
      v-if="$slots.default"
      class="base-checkbox__label"
    ><slot /></span>
  </label>
</template>
