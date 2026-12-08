<script setup lang="ts">
import { computed, markRaw, useId, type Component } from 'vue';
import { useI18n } from 'vue-i18n';
import type { WidgetAlign, WidgetStyle } from '../../../../widgets/sdk/template.ts';
import IconAlignCenterX from '@/shared/ui/icon/icons/IconAlignCenterX.vue';
import IconAlignLeft from '@/shared/ui/icon/icons/IconAlignLeft.vue';
import IconAlignRight from '@/shared/ui/icon/icons/IconAlignRight.vue';
import IconChevronDown from '@/shared/ui/icon/icons/IconChevronDown.vue';
import IconChevronLeft from '@/shared/ui/icon/icons/IconChevronLeft.vue';
import IconChevronRight from '@/shared/ui/icon/icons/IconChevronRight.vue';
import IconChevronUp from '@/shared/ui/icon/icons/IconChevronUp.vue';
import IconCircleSlash from '@/shared/ui/icon/icons/IconCircleSlash.vue';
import IconFade from '@/shared/ui/icon/icons/IconFade.vue';
import IconMinus from '@/shared/ui/icon/icons/IconMinus.vue';
import IconRows from '@/shared/ui/icon/icons/IconRows.vue';
import IconZap from '@/shared/ui/icon/icons/IconZap.vue';
import BaseSwitch from '@/shared/ui/switch/BaseSwitch.vue';
import BaseColorField from '@/shared/ui/color-field/BaseColorField.vue';
import BaseFormRow from '@/shared/ui/form/BaseFormRow.vue';
import BaseIconSelect from '@/shared/ui/menu/BaseIconSelect.vue';
import BaseSegmented from '@/shared/ui/segmented/BaseSegmented.vue';
import BaseSlider from '@/shared/ui/slider/BaseSlider.vue';
import type { DesignDefaults, ScalarControl } from '../lib/design-controls.ts';

const props = withDefaults(
  defineProps<{
    control: ScalarControl;
    design: WidgetStyle;
    defaults: DesignDefaults;
    disabled?: boolean;
  }>(),
  { disabled: false },
);

const emit = defineEmits<{ update: [value: string | number | boolean] }>();

const { t } = useI18n();
const id = useId();
const value = computed(() => props.control.get(props.design, props.defaults));
const controlDisabled = computed(
  () => props.disabled || (props.control.kind === 'range' && props.control.disabled?.(props.design) === true),
);
const ALIGN_ICONS: Record<string, Component> = {
  left: markRaw(IconAlignLeft),
  center: markRaw(IconAlignCenterX),
  right: markRaw(IconAlignRight),
};
const CHOICE_ICONS: Record<string, Component> = {
  'slide-up': markRaw(IconChevronUp),
  'slide-down': markRaw(IconChevronDown),
  'slide-left': markRaw(IconChevronLeft),
  'slide-right': markRaw(IconChevronRight),
  pop: markRaw(IconZap),
  fade: markRaw(IconFade),
  none: markRaw(IconCircleSlash),
  spring: markRaw(IconZap),
  standard: markRaw(IconMinus),
  linear: markRaw(IconRows),
};
const alignOptions = computed(() =>
  (['left', 'center', 'right'] as const).map((option) => ({
    value: option,
    label: t(`overlays.editor.align.${option}`),
    icon: ALIGN_ICONS[option],
  })),
);
const choiceOptions = computed(() =>
  props.control.kind === 'choice'
    ? props.control.options.map((option) => ({
        value: option,
        label: t(`overlays.editor.${props.control.kind === 'choice' ? props.control.labelKey : ''}.${option}`),
        icon: CHOICE_ICONS[option],
      }))
    : [],
);
const unitLabel = computed(() => (props.control.kind === 'range' ? props.control.unit : ''));
</script>

<template>
  <BaseFormRow
    :for="id"
    :label="control.label"
  >
    <BaseColorField
      v-if="control.kind === 'color'"
      :id="id"
      :model-value="String(value)"
      :disabled="controlDisabled"
      @update:model-value="emit('update', $event)"
    />
    <span
      v-else-if="control.kind === 'range'"
      class="design-control__range"
    >
      <BaseSlider
        :id="id"
        :model-value="Number(value)"
        :min="control.min"
        :max="control.max"
        :step="control.step"
        :disabled="controlDisabled"
        @update:model-value="emit('update', $event)"
      />
      <output
        class="design-control__value"
        :for="id"
      >{{ value }}{{ unitLabel ? ` ${unitLabel}` : '' }}</output>
    </span>
    <BaseSwitch
      v-else-if="control.kind === 'toggle'"
      :id="id"
      :model-value="Boolean(value)"
      :disabled="controlDisabled"
      @update:model-value="emit('update', $event)"
    />
    <BaseIconSelect
      v-else-if="control.kind === 'choice' && choiceOptions.length > 3"
      :id="id"
      class="w-full"
      :model-value="String(value)"
      :options="choiceOptions"
      :label="control.label"
      :disabled="controlDisabled"
      @update:model-value="emit('update', $event)"
    />
    <BaseSegmented
      v-else-if="control.kind === 'choice'"
      :id="id"
      :model-value="String(value)"
      :options="choiceOptions"
      size="sm"
      :disabled="controlDisabled"
      @update:model-value="emit('update', $event)"
    />
    <BaseSegmented
      v-else
      :id="id"
      :model-value="value as WidgetAlign"
      :options="alignOptions"
      size="sm"
      :disabled="controlDisabled"
      @update:model-value="emit('update', $event)"
    />
  </BaseFormRow>
</template>
