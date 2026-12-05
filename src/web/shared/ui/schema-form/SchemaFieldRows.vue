<script setup lang="ts">
import type { JsonObject, JsonValue } from '../../../../automation/types.ts';
import type { OpenMediaPicker } from '../../../../shared/messages.ts';
import type { Component } from 'vue';
import type { SchemaFieldDescriptor } from './lib/schema-fields.ts';
import type { SchemaSuggestion } from './lib/schema-suggestion.ts';
import SchemaFieldControl from './SchemaFieldControl.vue';

defineProps<{
  fields: readonly SchemaFieldDescriptor[];
  values: JsonObject;
  formId: string;
  fieldErrors: Readonly<Record<string, string>>;
  suggestionsFor?: (key: string) => readonly SchemaSuggestion[];
  openMediaPicker?: OpenMediaPicker;
  disabled?: boolean;
  switches?: boolean;
  compact?: boolean;
  fieldIcons?: Readonly<Record<string, Component>>;
}>();

const emit = defineEmits<{ update: [field: SchemaFieldDescriptor, value: JsonValue] }>();

function controlId(formId: string, field: SchemaFieldDescriptor): string {
  return `${formId}-${field.key.replace(/[^a-zA-Z0-9_-]/g, '-')}`;
}
</script>

<template>
  <div
    class="schema-field-rows"
    :class="{ 'schema-field-rows--compact': compact }"
  >
    <template
      v-for="field in fields"
      :key="field.key"
    >
      <label
        v-if="!compact && field.kind !== 'boolean'"
        class="schema-field-rows__label"
        :for="controlId(formId, field)"
      >{{ field.label }}</label>
      <span v-else-if="!compact" />
      <div
        class="schema-field-rows__control"
        :class="{ 'schema-field-rows__control--compact': compact, 'schema-field-rows__control--boolean': field.kind === 'boolean' && !compact }"
        :data-guide="`action-field:${field.key}`"
      >
        <label
          v-if="compact && field.kind !== 'boolean'"
          class="schema-field-rows__sr"
          :for="controlId(formId, field)"
        >{{ field.label }}</label>
        <div
          v-if="field.kind === 'boolean' && !compact"
          class="schema-field-rows__boolean-text"
        >
          <label
            class="schema-field-rows__boolean-label"
            :for="controlId(formId, field)"
          >{{ field.label }}</label>
          <p
            v-if="field.hint"
            class="schema-field-rows__hint"
          >{{ field.hint }}</p>
        </div>
        <SchemaFieldControl
          :field="field"
          :value="values[field.key]"
          :control-id="controlId(formId, field)"
          :invalid="Boolean(fieldErrors[field.key])"
          :disabled="disabled"
          :bare="field.kind === 'boolean' && !compact"
          :switches="switches"
          :compact="compact"
          :icon="compact ? fieldIcons?.[field.key] : undefined"
          :suggestions="suggestionsFor?.(field.key)"
          :open-media-picker="openMediaPicker"
          @update="(value) => emit('update', field, value)"
        />
        <p
          v-if="fieldErrors[field.key]"
          class="schema-field-rows__error"
          role="alert"
        >
          {{ fieldErrors[field.key] }}
        </p>
        <p
          v-else-if="field.hint && !compact && field.kind !== 'boolean'"
          class="schema-field-rows__hint"
        >
          {{ field.hint }}
        </p>
      </div>
    </template>
  </div>
</template>
