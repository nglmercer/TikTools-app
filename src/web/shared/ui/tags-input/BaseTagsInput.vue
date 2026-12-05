<script setup lang="ts">
import { ref } from 'vue';
import { useI18n } from 'vue-i18n';
import IconClose from '@/shared/ui/icon/icons/IconClose.vue';

defineProps<{
  placeholder?: string;
  disabled?: boolean;
}>();

const model = defineModel<string[]>({ default: () => [] });
const { t } = useI18n();
const draft = ref('');

function commit(): void {
  const value = draft.value.trim();
  draft.value = '';
  if (value && !model.value.includes(value)) model.value = [...model.value, value];
}

function remove(index: number): void {
  model.value = model.value.filter((_, current) => current !== index);
}

function onKeydown(event: KeyboardEvent): void {
  if (event.key === 'Enter' || event.key === ',') {
    event.preventDefault();
    commit();
  } else if (event.key === 'Backspace' && !draft.value && model.value.length) {
    remove(model.value.length - 1);
  }
}
</script>

<template>
  <span
    class="base-tags-input"
    :class="{ 'base-tags-input--disabled': disabled }"
  >
    <span
      v-for="(tag, index) in model"
      :key="tag"
      class="base-tags-input__tag"
    >
      {{ tag }}
      <button
        class="base-tags-input__remove"
        type="button"
        :aria-label="t('common.removeItem', { item: tag })"
        :disabled="disabled"
        @click="remove(index)"
      >
        <IconClose :size="10" />
      </button>
    </span>
    <input
      v-model="draft"
      class="base-tags-input__input"
      type="text"
      :placeholder="model.length ? undefined : placeholder"
      :disabled="disabled"
      @keydown="onKeydown"
      @blur="commit"
    >
  </span>
</template>
