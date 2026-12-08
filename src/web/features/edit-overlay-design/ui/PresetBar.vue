<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import type { WidgetStyle } from '../../../../widgets/sdk/template.ts';
import type { OverlayKind } from '../../../../widgets/runtime/document.ts';
import { useOverlayPresetsStore } from '@/entities/overlay/model/presets-store.ts';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import BaseComboBox from '@/shared/ui/combo-box/BaseComboBox.vue';
import BaseTextField from '@/shared/ui/text-field/BaseTextField.vue';

const props = defineProps<{ kind: OverlayKind; design: WidgetStyle }>();
const emit = defineEmits<{ apply: [design: WidgetStyle] }>();
const { t } = useI18n();
const presets = useOverlayPresetsStore();
const selected = ref('');
const name = ref('');

const options = computed(() =>
  presets.items.filter((item) => item.kind === props.kind).map((item) => ({ value: item.id, label: item.name })),
);

onMounted(() => {
  void presets.refresh();
});

function apply(): void {
  const preset = presets.get(selected.value);
  if (preset) emit('apply', preset.design);
}

async function save(): Promise<void> {
  await presets.save(name.value, props.kind, props.design);
  name.value = '';
}

async function remove(): Promise<void> {
  if (!selected.value) return;
  await presets.remove(selected.value);
  selected.value = '';
}
</script>

<template>
  <div class="preset-bar">
    <label class="preset-bar__field">
      <span>{{ t('overlays.presets.label') }}</span>
      <BaseComboBox
        v-model="selected"
        class="preset-bar__select"
        :options="options"
        :aria-label="t('overlays.presets.label')"
        :disabled="options.length === 0"
      />
    </label>
    <BaseButton
      size="sm"
      :disabled="!selected"
      @click="apply"
    >
      {{ t('overlays.presets.apply') }}
    </BaseButton>
    <BaseButton
      size="sm"
      :disabled="!selected"
      @click="remove"
    >
      {{ t('overlays.presets.remove') }}
    </BaseButton>
    <label class="preset-bar__field preset-bar__field--new">
      <span>{{ t('overlays.presets.name') }}</span>
      <BaseTextField
        v-model="name"
        class="preset-bar__name"
        :aria-label="t('overlays.presets.name')"
        maxlength="80"
      />
    </label>
    <BaseButton
      size="sm"
      :disabled="name.trim().length === 0"
      @click="save"
    >
      {{ t('overlays.presets.save') }}
    </BaseButton>
  </div>
</template>
