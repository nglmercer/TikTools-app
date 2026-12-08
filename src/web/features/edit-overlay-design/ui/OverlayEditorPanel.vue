<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import BaseTabs from '@/shared/ui/tabs/BaseTabs.vue';

export type OverlayPanelTab = 'capas' | 'props';

const panel = defineModel<OverlayPanelTab>('panel', { default: 'capas' });
const { t } = useI18n();
const tabs = computed(() => [
  { value: 'capas' as const, label: t('overlays.editor.sections.layers') },
  { value: 'props' as const, label: t('overlays.editor.title') },
]);
</script>

<template>
  <BaseTabs
    v-model="panel"
    class="overlay-editor-panel"
    :tabs="tabs"
    :label="t('overlays.editor.title')"
  >
    <template #bar>
      <slot name="actions" />
    </template>
    <div
      v-show="panel === 'capas'"
      class="overlay-editor-panel__pane"
    >
      <slot name="capas" />
    </div>
    <div
      v-show="panel === 'props'"
      class="overlay-editor-panel__pane"
    >
      <slot name="propiedades" />
    </div>
  </BaseTabs>
</template>
