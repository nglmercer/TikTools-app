<script setup lang="ts">
import { computed, ref, useTemplateRef } from 'vue';
import { useI18n } from 'vue-i18n';
import IconEye from '@/shared/ui/icon/icons/IconEye.vue';
import IconEyeOff from '@/shared/ui/icon/icons/IconEyeOff.vue';
import { useSplitAttrs } from '@/shared/lib/use-split-attrs.ts';
import type { ControlSize } from '../types.ts';

defineOptions({ inheritAttrs: false });

const props = withDefaults(
  defineProps<{
    type?: 'text' | 'password' | 'search' | 'email' | 'url';
    placeholder?: string;
    size?: ControlSize;
    disabled?: boolean;
    readonly?: boolean;
    invalid?: boolean;
    revealable?: boolean;
  }>(),
  { type: 'text', placeholder: undefined, size: 'md' },
);

const model = defineModel<string>({ default: '' });
const { rootAttrs, controlAttrs } = useSplitAttrs();
const input = useTemplateRef('input');
const { t } = useI18n();
const revealed = ref(false);
const inputType = computed(() => (props.type === 'password' && revealed.value ? 'text' : props.type));

defineExpose({
  focus: () => input.value?.focus(),
  select: () => input.value?.select(),
});
</script>

<template>
  <span
    v-bind="rootAttrs"
    class="base-text-field"
    :class="[`base-text-field--${size}`, { 'base-text-field--invalid': invalid, 'base-text-field--disabled': disabled }]"
  >
    <span
      v-if="$slots.prefix"
      class="base-text-field__adornment"
    ><slot name="prefix" /></span>
    <input
      ref="input"
      v-bind="controlAttrs"
      v-model="model"
      class="base-text-field__input"
      :type="inputType"
      :placeholder="placeholder"
      :disabled="disabled"
      :readonly="readonly"
      :aria-invalid="invalid || undefined"
    >
    <span
      v-if="$slots.suffix"
      class="base-text-field__adornment"
    ><slot name="suffix" /></span>
    <button
      v-if="revealable && type === 'password'"
      class="base-text-field__reveal"
      type="button"
      :aria-label="revealed ? t('common.hideValue') : t('common.showValue')"
      :aria-pressed="revealed"
      :disabled="disabled"
      @click="revealed = !revealed"
    >
      <IconEyeOff v-if="revealed" />
      <IconEye v-else />
    </button>
  </span>
</template>
