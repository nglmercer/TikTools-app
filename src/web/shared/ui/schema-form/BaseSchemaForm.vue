<script setup lang="ts">
import { computed, ref, useId, type Component } from 'vue';
import { useI18n } from 'vue-i18n';
import type { JsonObject, JsonValue } from '../../../../automation/types.ts';
import type { OpenMediaPicker } from '../../../../shared/messages.ts';
import { localizedText } from '@/shared/i18n/i18n.ts';
import BaseDisclosure from '@/shared/ui/disclosure/BaseDisclosure.vue';
import { acceptsValue, describeForm, type SchemaFieldDescriptor, type SchemaOption } from './lib/schema-fields.ts';
import type { SchemaSuggestion } from './lib/schema-suggestion.ts';
import SchemaFieldRows from './SchemaFieldRows.vue';

const props = withDefaults(
  defineProps<{
    schema: JsonObject;
    uiHints?: JsonObject;
    fieldOptions?: Readonly<Record<string, readonly SchemaOption[]>>;
    fieldErrors?: Readonly<Record<string, string>>;
    suggestionsFor?: (key: string) => readonly SchemaSuggestion[];
    openMediaPicker?: OpenMediaPicker;
    disabled?: boolean;
    switches?: boolean;
    /** Dense layout: no visible labels, one control per row, optional leading icons. */
    compact?: boolean;
    fieldIcons?: Readonly<Record<string, Component>>;
  }>(),
  { uiHints: undefined, fieldOptions: () => ({}), fieldErrors: () => ({}), suggestionsFor: undefined, openMediaPicker: undefined, fieldIcons: () => ({}) },
);

const model = defineModel<JsonObject>({ required: true });
const { t, locale } = useI18n();
const formId = useId();
const advancedOpen = ref(false);

const groups = computed(() => {
  void locale.value;
  return describeForm(props.schema, props.uiHints, model.value, props.fieldOptions, localizedText);
});

function update(field: SchemaFieldDescriptor, value: JsonValue): void {
  if (acceptsValue(field, value)) model.value = { ...model.value, [field.key]: value };
}
</script>

<template>
  <div
    class="base-schema-form"
    :class="{ 'base-schema-form--compact': compact }"
    data-schema-form
  >
    <section
      v-for="section in groups.basicSections"
      :key="section.id ?? 'ungrouped'"
      class="base-schema-form__section"
    >
      <header
        v-if="section.label"
        class="base-schema-form__header"
      >
        <span class="base-schema-form__section-label">{{ section.label }}</span>
        <span
          v-if="section.hint"
          class="base-schema-form__section-hint"
        >{{ section.hint }}</span>
      </header>
      <SchemaFieldRows
        :fields="section.fields"
        :values="model"
        :form-id="formId"
        :field-errors="fieldErrors"
        :suggestions-for="suggestionsFor"
        :open-media-picker="openMediaPicker"
        :disabled="disabled"
        :switches="switches"
        :compact="compact"
        :field-icons="fieldIcons"
        @update="update"
      />
    </section>
    <BaseDisclosure
      v-if="groups.advanced.length"
      v-model:open="advancedOpen"
      :title="t('schemaForm.advanced')"
      :count="groups.advanced.length"
    >
      <section
        v-for="section in groups.advancedSections"
        :key="section.id ?? 'ungrouped'"
        class="base-schema-form__section"
      >
        <header
          v-if="section.label"
          class="base-schema-form__header"
        >
          <span class="base-schema-form__section-label">{{ section.label }}</span>
          <span
            v-if="section.hint"
            class="base-schema-form__section-hint"
          >{{ section.hint }}</span>
        </header>
        <SchemaFieldRows
          :fields="section.fields"
          :values="model"
          :form-id="formId"
          :field-errors="fieldErrors"
          :suggestions-for="suggestionsFor"
          :open-media-picker="openMediaPicker"
          :disabled="disabled"
          :switches="switches"
          :compact="compact"
          :field-icons="fieldIcons"
          @update="update"
        />
      </section>
    </BaseDisclosure>
  </div>
</template>

<style scoped>
.base-schema-form {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
}

.base-schema-form--compact {
  gap: var(--space-3);
}
.base-schema-form__section {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.base-schema-form__header {
  display: flex;
  flex-direction: column;
  gap: 2px;
  margin-block-start: 4px;
}

.base-schema-form__section-label {
  font-size: 0.85rem;
  font-weight: 600;
  color: var(--text-muted, inherit);
  text-transform: uppercase;
  letter-spacing: 0.04em;
}

.base-schema-form__section-hint {
  font-size: 0.8rem;
  color: var(--text-muted, inherit);
  opacity: 0.8;
}
</style>
