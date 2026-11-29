<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import BaseIconButton from '@/shared/ui/button/BaseIconButton.vue';
import BaseComboBox from '@/shared/ui/combo-box/BaseComboBox.vue';
import BaseDisclosure from '@/shared/ui/disclosure/BaseDisclosure.vue';
import BaseFormRow from '@/shared/ui/form/BaseFormRow.vue';
import BaseTextField from '@/shared/ui/text-field/BaseTextField.vue';
import IconTrash from '@/shared/ui/icon/icons/IconTrash.vue';
import type { OptionDraft } from '../lib/competition-draft.ts';
import FieldRow from './FieldRow.vue';

const props = defineProps<{ actions: { id: string; name: string }[]; removable: boolean; withAction: boolean }>();
const option = defineModel<OptionDraft>({ required: true });
const emit = defineEmits<{ remove: [] }>();
const { t } = useI18n();

const actionOptions = computed(() => [
  { value: '', label: t('competitionsPanel.form.noAction') },
  ...props.actions.map((available) => ({ value: available.id, label: available.name || available.id })),
]);
const kindOptions = computed(() => (['string', 'number', 'boolean'] as const).map((kind) => ({ value: kind, label: t(`competitionsPanel.form.types.${kind}`) })));
const booleanOptions = computed(() => [
  { value: 'true', label: t('competitionsPanel.form.true') },
  { value: 'false', label: t('competitionsPanel.form.false') },
]);

function changeAction(actionId: string | undefined): void {
  option.value.actionId = actionId ?? '';
  option.value.inputs = [];
  option.value.originalAction = null;
}
</script>

<template>
  <fieldset class="option-row">
    <FieldRow class="option-row__main">
      <BaseFormRow
        class="option-row__id"
        :label="t('competitionsPanel.form.optionId')"
        required
        stacked
      >
        <BaseTextField
          v-model="option.id"
          required
          maxlength="128"
          placeholder="a"
        />
      </BaseFormRow>
      <BaseFormRow
        :label="t('competitionsPanel.form.label')"
        required
        stacked
      >
        <BaseTextField
          v-model="option.label"
          required
          maxlength="256"
        />
      </BaseFormRow>
      <BaseFormRow
        :label="t('competitionsPanel.form.commands')"
        stacked
      >
        <BaseTextField
          v-model="option.command"
          placeholder="!vote"
          maxlength="128"
        />
      </BaseFormRow>
      <BaseIconButton
        v-if="removable"
        :label="t('competitionsPanel.form.removeOption')"
        size="sm"
        @click="emit('remove')"
      >
        <IconTrash />
      </BaseIconButton>
    </FieldRow>
    <BaseDisclosure :title="t('competitionsPanel.form.more')">
      <FieldRow class="option-row__more">
        <BaseFormRow
          :label="t('competitionsPanel.form.imageUrl')"
          stacked
        >
          <BaseTextField
            v-model="option.imageUrl"
            maxlength="2048"
            type="url"
          />
        </BaseFormRow>
        <BaseFormRow
          :label="t('competitionsPanel.form.giftIds')"
          stacked
        >
          <BaseTextField
            v-model="option.giftIds"
            placeholder="123, 456"
          />
        </BaseFormRow>
        <BaseFormRow
          v-if="withAction"
          :label="t('competitionsPanel.form.winnerAction')"
          stacked
        >
          <BaseComboBox
            :model-value="option.actionId"
            :options="actionOptions"
            @update:model-value="changeAction"
          />
        </BaseFormRow>
      </FieldRow>
      <template v-if="withAction && option.actionId">
        <FieldRow
          v-for="(input, index) in option.inputs"
          :key="index"
          class="option-row__input"
        >
          <BaseFormRow
            :label="t('competitionsPanel.form.inputName')"
            stacked
          >
            <BaseTextField
              v-model="input.key"
              maxlength="128"
            />
          </BaseFormRow>
          <BaseFormRow
            :label="t('competitionsPanel.form.valueType')"
            stacked
          >
            <BaseComboBox
              v-model="input.kind"
              :options="kindOptions"
            />
          </BaseFormRow>
          <BaseFormRow
            :label="t('competitionsPanel.form.value')"
            stacked
          >
            <BaseTextField
              v-if="input.kind !== 'boolean'"
              v-model="input.value"
            />
            <BaseComboBox
              v-else
              v-model="input.value"
              :options="booleanOptions"
            />
          </BaseFormRow>
          <BaseIconButton
            :label="t('competitionsPanel.form.removeInput')"
            size="sm"
            @click="option.inputs.splice(index, 1)"
          >
            <IconTrash />
          </BaseIconButton>
        </FieldRow>
        <BaseButton
          size="sm"
          @click="option.inputs.push({ key: '', value: '', kind: 'string' })"
        >
          {{ t('competitionsPanel.form.addInput') }}
        </BaseButton>
      </template>
    </BaseDisclosure>
  </fieldset>
</template>

<style scoped>
.option-row { display: grid; gap: var(--space-1); margin: 0; padding: var(--space-2) var(--space-3); border: 1px solid var(--color-border); border-radius: var(--radius-sm); }
.option-row__main > .option-row__id { flex: 0 1 90px; min-width: 70px; }
.option-row__more, .option-row__input { margin-bottom: var(--space-2); }
</style>
