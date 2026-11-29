<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import type { RankingSource } from '@/entities/ranking/types.ts';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import BaseIconButton from '@/shared/ui/button/BaseIconButton.vue';
import BaseCheckbox from '@/shared/ui/checkbox/BaseCheckbox.vue';
import BaseDisclosure from '@/shared/ui/disclosure/BaseDisclosure.vue';
import BaseFormRow from '@/shared/ui/form/BaseFormRow.vue';
import BaseSpinBox from '@/shared/ui/spin-box/BaseSpinBox.vue';
import BaseTextField from '@/shared/ui/text-field/BaseTextField.vue';
import IconTrash from '@/shared/ui/icon/icons/IconTrash.vue';
import { metricLabel } from '../lib/metric-labels.ts';
import FieldRow from './FieldRow.vue';

export interface GiftRule { giftId: string; multiplier: number }

const source = defineModel<RankingSource>('source', { required: true });
const overrides = defineModel<GiftRule[]>('overrides', { default: () => [] });
const emit = defineEmits<{ remove: [] }>();
const { t } = useI18n();
</script>

<template>
  <li class="source-row">
    <div class="source-row__main">
      <BaseCheckbox v-model="source.enabled">
        {{ metricLabel(t, source.source, source.metric) }}
      </BaseCheckbox>
      <BaseSpinBox
        v-model="source.weight"
        class="source-row__weight"
        :aria-label="t('rankingsPage.form.weight')"
        size="sm"
        :min="0"
        :max="1000000000"
      >
        <template #prefix>
          ×
        </template>
      </BaseSpinBox>
      <BaseIconButton
        :label="t('rankingsPage.form.remove')"
        size="sm"
        @click="emit('remove')"
      >
        <IconTrash />
      </BaseIconButton>
    </div>
    <BaseDisclosure
      v-if="source.source === 'tiktok.gift'"
      :title="t('rankingsPage.form.giftMultipliers')"
      :count="overrides.length"
    >
      <FieldRow
        v-for="(rule, index) in overrides"
        :key="index"
        class="source-row__rule"
      >
        <BaseFormRow
          :label="t('rankingsPage.form.giftId')"
          stacked
        >
          <BaseTextField
            v-model="rule.giftId"
            maxlength="128"
          />
        </BaseFormRow>
        <BaseFormRow
          :label="t('rankingsPage.form.multiplier')"
          stacked
        >
          <BaseSpinBox
            v-model="rule.multiplier"
            :min="0"
            :max="1000000000"
          />
        </BaseFormRow>
        <BaseIconButton
          :label="t('rankingsPage.form.removeOverride')"
          size="sm"
          @click="overrides.splice(index, 1)"
        >
          <IconTrash />
        </BaseIconButton>
      </FieldRow>
      <BaseButton
        size="sm"
        :disabled="overrides.length >= 512"
        @click="overrides = [...overrides, { giftId: '', multiplier: 1 }]"
      >
        {{ t('rankingsPage.form.addGiftOverride') }}
      </BaseButton>
    </BaseDisclosure>
  </li>
</template>

<style scoped>
.source-row { display: grid; gap: var(--space-1); padding: var(--space-2) var(--space-3); border: 1px solid var(--color-border); border-radius: var(--radius-sm); }
.source-row__main { display: flex; align-items: center; gap: var(--space-3); }
.source-row__main > :first-child { flex: 1; font-weight: 600; }
.source-row__weight { width: 110px; }
.source-row__rule { margin-bottom: var(--space-2); }
</style>
