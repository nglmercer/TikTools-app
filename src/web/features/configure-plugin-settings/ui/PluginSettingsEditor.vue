<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import type { JsonObject } from '../../../../automation/types.ts';
import type { ActionOptionItem, OpenMediaPicker, PluginSettingValues } from '../../../../shared/messages.ts';
import { toSettingValues } from '../../../../shared/settings-values.ts';
import { localizedText } from '@/shared/i18n/i18n.ts';
import { stableSettingsJson } from '@/entities/plugin/lib/connection-settings.ts';
import { fieldOptionsFor, optionSources } from '@/entities/plugin/lib/plugin-options.ts';
import { pluginIcon } from '@/shared/ui/icon/plugin-icon-registry.ts';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import BaseSchemaForm from '@/shared/ui/schema-form/BaseSchemaForm.vue';
import { withSchemaDefaults } from '@/shared/ui/schema-form/lib/schema-fields.ts';
import type { PluginSettingsState } from '@/types.ts';

const props = withDefaults(
  defineProps<{
    pluginId: string;
    settings?: PluginSettingsState;
    actionOptions: Readonly<Record<string, ActionOptionItem[]>>;
    openMediaPicker?: OpenMediaPicker;
    /** Id of the plugin's `*.test_connection` action; null hides the check button. */
    testActionId?: string | null;
    testing?: boolean;
    testResult?: { ok: boolean; text: string } | null;
  }>(),
  { settings: undefined, openMediaPicker: undefined, testActionId: null, testing: false, testResult: null },
);

const emit = defineEmits<{
  loadSettings: [pluginId: string];
  loadOptions: [source: string];
  save: [pluginId: string, values: PluginSettingValues];
  test: [pluginId: string];
}>();

const { t } = useI18n();
const draft = ref<JsonObject | null>(null);
const savedAt = ref(0);

const stored = computed(() => withSchemaDefaults(props.settings?.values ?? {}, props.settings?.schema));
const values = computed<JsonObject>({
  get: () => draft.value ?? stored.value,
  set: (next) => {
    draft.value = next;
  },
});
const dirty = computed(
  () => draft.value !== null && stableSettingsJson(toSettingValues(draft.value)) !== stableSettingsJson(toSettingValues(stored.value)),
);
const fieldOptions = computed(() => fieldOptionsFor(props.settings?.uiHints, props.actionOptions));

type SettingsPreset = { id: string; label: string; hint: string; tone: string; icon: string; values: JsonObject };

// Plugin manifests may ship settings presets in uiHints: one click applies a
// coherent set of values (the moderation strictness levels are the driving
// case). The host passes uiHints through as opaque data, so no contract
// change is needed — unknown shapes simply render no presets.
const presets = computed<SettingsPreset[]>(() => {
  const hints = props.settings?.uiHints as { presets?: unknown } | undefined;
  const raw = hints?.presets;
  if (!Array.isArray(raw)) return [];
  const parsed: SettingsPreset[] = [];
  for (const entry of raw) {
    if (typeof entry !== 'object' || entry === null) continue;
    const candidate = entry as { id?: unknown; values?: unknown; label?: unknown; hint?: unknown; tone?: unknown; icon?: unknown };
    if (typeof candidate.id !== 'string' || typeof candidate.values !== 'object' || candidate.values === null || Array.isArray(candidate.values)) continue;
    parsed.push({
      id: candidate.id,
      label: localizedText(candidate.label) || candidate.id,
      hint: localizedText(candidate.hint),
      tone: typeof candidate.tone === 'string' ? candidate.tone : '',
      icon: typeof candidate.icon === 'string' ? candidate.icon : '',
      values: candidate.values as JsonObject,
    });
  }
  return parsed;
});

function applyPreset(preset: SettingsPreset): void {
  draft.value = { ...values.value, ...preset.values };
}

// The active preset is the one whose values all match the current form state:
// it doubles as a posture readout, so the user can see their stance at a
// glance instead of comparing every field by hand.
function presetActive(preset: SettingsPreset): boolean {
  return Object.entries(preset.values).every(([key, value]) => String(values.value[key] ?? '') === String(value ?? ''));
}

function requestOptions(): void {
  for (const source of optionSources(props.settings?.uiHints)) emit('loadOptions', source);
}

function save(): void {
  if (!draft.value) return;
  emit('save', props.pluginId, toSettingValues(draft.value));
  savedAt.value = Date.now();
}

watch(
  () => props.settings?.values,
  () => {
    if (draft.value && !dirty.value) draft.value = null;
  },
);
watch(() => props.settings?.uiHints, requestOptions);
watch(
  () => props.pluginId,
  () => {
    draft.value = null;
    if (!props.settings) emit('loadSettings', props.pluginId);
  },
);

onMounted(() => {
  if (!props.settings) emit('loadSettings', props.pluginId);
  requestOptions();
});
</script>

<template>
  <div class="plugin-settings">
    <p
      v-if="!settings"
      class="plugin-settings__loading"
    >
      {{ t('plugins.settings.loading') }}
    </p>
    <template v-else>
      <BaseSchemaForm
        v-model="values"
        :schema="settings.schema"
        :ui-hints="settings.uiHints"
        :field-options="fieldOptions"
        :open-media-picker="openMediaPicker"
        switches
      />
      <fieldset
        v-if="presets.length > 0"
        class="plugin-settings__presets"
      >
        <legend class="plugin-settings__presets-label">
          {{ t('plugins.settings.presets') }}
        </legend>
        <button
          v-for="preset in presets"
          :key="preset.id"
          type="button"
          role="radio"
          :aria-checked="presetActive(preset)"
          class="plugin-settings__preset-card"
          :class="{ 'plugin-settings__preset-card--active': presetActive(preset) }"
          @click="applyPreset(preset)"
        >
          <component
            :is="pluginIcon(preset.icon)"
            v-if="preset.icon"
            class="plugin-settings__preset-icon"
            :data-tone="preset.tone"
            aria-hidden="true"
          />
          <span class="plugin-settings__preset-text">
            <span class="plugin-settings__preset-label">{{ preset.label }}</span>
            <span
              v-if="preset.hint"
              class="plugin-settings__preset-hint"
            >{{ preset.hint }}</span>
          </span>
        </button>
      </fieldset>
      <div class="plugin-settings__actions">
        <BaseButton
          v-if="testActionId"
          :disabled="dirty || testing"
          :title="dirty ? t('plugins.settings.saveFirst') : ''"
          @click="emit('test', pluginId)"
        >
          {{ testing ? t('plugins.settings.testing') : t('plugins.settings.test') }}
        </BaseButton>
        <span
          v-if="testResult"
          class="plugin-settings__test-result"
          :class="testResult.ok ? 'plugin-settings__test-result--ok' : 'plugin-settings__test-result--error'"
          role="status"
        >{{ testResult.text }}</span>
        <span
          v-if="savedAt && !dirty"
          class="plugin-settings__saved"
          role="status"
        >{{ t('plugins.settings.saved') }}</span>
        <span class="plugin-settings__spacer" />
        <BaseButton
          :disabled="!dirty"
          @click="draft = null"
        >
          {{ t('plugins.settings.discard') }}
        </BaseButton>
        <BaseButton
          variant="primary"
          :disabled="!dirty"
          @click="save"
        >
          {{ t('plugins.settings.save') }}
        </BaseButton>
      </div>
    </template>
  </div>
</template>

<style scoped>
.plugin-settings {
  display: flex;
  flex-direction: column;
  gap: var(--space-5);
}

.plugin-settings__loading {
  margin: 0;
  color: var(--color-text-subtle);
}

.plugin-settings__actions {
  position: sticky;
  bottom: 0;
  z-index: 1;
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: var(--space-3);
  margin: 0 calc(-1 * var(--space-4));
  margin-block-end: calc(-1 * var(--space-4));
  padding: var(--space-3) var(--space-4);
  border-top: var(--border-width) solid var(--color-border-subtle);
  background: var(--color-bg-panel);
}

.plugin-settings__spacer {
  flex: 1;
}

.plugin-settings__saved {
  color: var(--color-success);
  font-size: var(--font-size-sm);
}

.plugin-settings__test-result {
  overflow: hidden;
  flex: 1;
  min-width: 0;
  font-size: var(--font-size-sm);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.plugin-settings__test-result--ok {
  color: var(--color-success);
}

.plugin-settings__test-result--error {
  color: var(--color-danger);
}
.plugin-settings__presets {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(220px, 100%), 1fr));
  gap: var(--space-3);
  padding: 0;
  border: none;
  margin-inline: 0;
  margin-block-end: 12px;
}

@media (width < 640px) {
  .plugin-settings__presets {
    grid-template-columns: minmax(0, 1fr);
  }
}

.plugin-settings__presets legend {
  flex-basis: 100%;
  margin-block-end: 2px;
}


.plugin-settings__preset-card {
  display: flex;
  align-items: flex-start;
  gap: var(--space-3);
  min-width: 0;
  padding: var(--space-3);
  border: var(--border-width) solid var(--color-border-subtle);
  border-radius: var(--radius-md, 6px);
  background: transparent;
  color: var(--color-text);
  font-family: inherit;
  font-size: var(--font-size-md);
  text-align: left;
  cursor: pointer;
  transition: border-color var(--duration-fast, 120ms) ease-out, background var(--duration-fast, 120ms) ease-out;
}

.plugin-settings__preset-card:hover {
  border-color: var(--color-text-muted);
}

.plugin-settings__preset-card--active {
  border-color: var(--color-accent, #0a84ff);
  background: color-mix(in srgb, var(--color-accent, #0a84ff) 10%, transparent);
}

.plugin-settings__preset-icon {
  flex: none;
  width: 18px;
  height: 18px;
  margin-block-start: 2px;
  color: var(--color-text-muted);
}

.plugin-settings__preset-icon[data-tone='success'] {
  color: var(--color-success, #34c759);
}

.plugin-settings__preset-icon[data-tone='accent'] {
  color: var(--color-accent, #0a84ff);
}

.plugin-settings__preset-icon[data-tone='danger'] {
  color: var(--color-danger, #ff453a);
}

.plugin-settings__preset-text {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.plugin-settings__preset-label {
  font-weight: var(--font-weight-semibold);
}

.plugin-settings__preset-hint {
  color: var(--color-text-muted);
  font-size: var(--font-size-sm);
  font-weight: var(--font-weight-regular);
  line-height: var(--line-height-normal);
}
</style>
