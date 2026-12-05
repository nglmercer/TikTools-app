<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import type { HostMessage } from '../../../../shared/messages.ts';
import BaseIconButton from '@/shared/ui/button/BaseIconButton.vue';
import IconClose from '@/shared/ui/icon/icons/IconClose.vue';

type PluginProgress = Extract<HostMessage, { type: 'plugin-progress' }>;

const props = defineProps<{
  progress: PluginProgress;
}>();

const emit = defineEmits<{ dismiss: [] }>();
const { t } = useI18n();

const percent = computed(() =>
  props.progress.progress === undefined ? undefined : Math.round(Math.max(0, Math.min(1, props.progress.progress)) * 100),
);
</script>

<template>
  <aside
    class="plugin-progress"
    :class="`plugin-progress--${progress.state}`"
    role="status"
    aria-live="polite"
  >
    <header class="plugin-progress__head">
      <strong>{{ progress.pluginId }}</strong>
      <span class="plugin-progress__state">{{ t(`plugins.progress.${progress.state}`) }}</span>
      <span
        v-if="percent !== undefined"
        class="plugin-progress__percent"
      >{{ percent }}%</span>
      <BaseIconButton
        :label="t('common.close')"
        size="sm"
        @click="emit('dismiss')"
      >
        <IconClose />
      </BaseIconButton>
    </header>
    <p class="plugin-progress__message">
      {{ progress.message }}
    </p>
    <div
      class="plugin-progress__track"
      :class="{ 'plugin-progress__track--indeterminate': percent === undefined }"
    >
      <div
        class="plugin-progress__bar"
        :style="percent === undefined ? undefined : { width: `${percent}%` }"
      />
    </div>
  </aside>
</template>
