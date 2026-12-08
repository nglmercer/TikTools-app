<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import type { OverlayElement } from '../../../../shared/cloud-overlay-schema.ts';
import type { ElementStyle } from '../../../../shared/element-style.ts';
import { useCloudOverlayStore } from '@/entities/overlay/model/cloud-overlay-store.ts';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import BaseCheckbox from '@/shared/ui/checkbox/BaseCheckbox.vue';
import BaseColorField from '@/shared/ui/color-field/BaseColorField.vue';
import BaseComboBox from '@/shared/ui/combo-box/BaseComboBox.vue';
import BaseFormGrid from '@/shared/ui/form/BaseFormGrid.vue';
import BaseFormRow from '@/shared/ui/form/BaseFormRow.vue';
import BaseSegmented from '@/shared/ui/segmented/BaseSegmented.vue';
import BaseTextField from '@/shared/ui/text-field/BaseTextField.vue';

const props = defineProps<{ element: OverlayElement }>();
const { t } = useI18n();
const overlay = useCloudOverlayStore();
const style = computed<ElementStyle>(() => props.element.style ?? {});
const weights = ['400', '500', '600', '700', '800', '900'].map((value) => ({ value, label: value }));
const aligns = computed(() =>
  (['left', 'center', 'right'] as const).map((value) => ({ value, label: t(`cloudOverlays.textAlign.${value}`) })),
);

function set<K extends keyof ElementStyle>(key: K, value: ElementStyle[K] | undefined): void {
  const update: Partial<ElementStyle> = {};
  update[key] = value;
  overlay.patchStyle(props.element.id, update);
}

function setNumber(key: 'fontSize' | 'radius' | 'borderWidth' | 'padding', value: string): void {
  const parsed = Number(value);
  set(key, Number.isFinite(parsed) ? parsed : undefined);
}

function setAlign(value: string | undefined): void {
  if (value === 'left' || value === 'center' || value === 'right') set('textAlign', value);
}

function setWeight(value: string | undefined): void {
  if (!value) return;
  const parsed = Number(value);
  if (Number.isFinite(parsed)) set('fontWeight', parsed);
}

function reset(): void {
  overlay.patchStyle(props.element.id, {
    color: undefined,
    background: undefined,
    borderColor: undefined,
    borderWidth: undefined,
    radius: undefined,
    fontSize: undefined,
    fontWeight: undefined,
    textAlign: undefined,
    padding: undefined,
    shadow: undefined,
  });
}
</script>

<template>
  <div class="cloud-overlays__style-editor">
    <BaseFormGrid>
      <BaseFormRow
        :label="t('cloudOverlays.style.textColor')"
        group
      >
        <BaseColorField
          :model-value="style.color ?? '#ffffff'"
          @update:model-value="set('color', $event)"
        />
      </BaseFormRow>
      <BaseFormRow
        :label="t('cloudOverlays.style.background')"
        group
      >
        <BaseColorField
          :model-value="style.background ?? '#000000'"
          @update:model-value="set('background', $event)"
        />
      </BaseFormRow>
      <BaseFormRow
        :label="t('cloudOverlays.style.fontSize')"
        group
      >
        <BaseTextField
          inputmode="numeric"
          :model-value="String(style.fontSize ?? 16)"
          @update:model-value="setNumber('fontSize', $event)"
        />
      </BaseFormRow>
      <BaseFormRow
        :label="t('cloudOverlays.style.fontWeight')"
        group
      >
        <BaseComboBox
          :model-value="String(style.fontWeight ?? 400)"
          :options="weights"
          @update:model-value="setWeight($event)"
        />
      </BaseFormRow>
      <BaseFormRow
        :label="t('cloudOverlays.style.textAlign')"
        group
      >
        <BaseSegmented
          :model-value="style.textAlign ?? 'left'"
          :options="aligns"
          size="sm"
          @update:model-value="setAlign($event)"
        />
      </BaseFormRow>
      <BaseFormRow
        :label="t('cloudOverlays.style.radius')"
        group
      >
        <BaseTextField
          inputmode="numeric"
          :model-value="String(style.radius ?? 0)"
          @update:model-value="setNumber('radius', $event)"
        />
      </BaseFormRow>
      <BaseFormRow
        :label="t('cloudOverlays.style.borderWidth')"
        group
      >
        <BaseTextField
          inputmode="numeric"
          :model-value="String(style.borderWidth ?? 0)"
          @update:model-value="setNumber('borderWidth', $event)"
        />
      </BaseFormRow>
      <BaseFormRow
        :label="t('cloudOverlays.style.borderColor')"
        group
      >
        <BaseColorField
          :model-value="style.borderColor ?? '#ffffff'"
          @update:model-value="set('borderColor', $event)"
        />
      </BaseFormRow>
      <BaseFormRow
        :label="t('cloudOverlays.style.padding')"
        group
      >
        <BaseTextField
          inputmode="numeric"
          :model-value="String(style.padding ?? 0)"
          @update:model-value="setNumber('padding', $event)"
        />
      </BaseFormRow>
      <BaseFormRow
        :label="t('cloudOverlays.style.shadow')"
        group
      >
        <BaseCheckbox
          :model-value="style.shadow === true"
          @update:model-value="set('shadow', $event)"
        />
      </BaseFormRow>
    </BaseFormGrid>
    <BaseButton
      size="sm"
      @click="reset"
    >
      {{ t('cloudOverlays.style.reset') }}
    </BaseButton>
  </div>
</template>
