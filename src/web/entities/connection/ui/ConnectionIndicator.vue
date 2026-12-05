<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import type { ConnectionStatus } from '@/types.ts';
import { connectionStatusLabel, connectionTone } from '../lib/connection-status.ts';

const props = defineProps<{
  status: ConnectionStatus;
  reconnectAttempt?: number | null;
  reconnectDelayMs?: number | null;
  maxReconnectAttempts?: number;
}>();

const { t } = useI18n();
const tone = computed(() => connectionTone(props.status));
const label = computed(() => {
  const { key, params } = connectionStatusLabel(props.status, props.reconnectAttempt, props.maxReconnectAttempts, props.reconnectDelayMs);
  return t(key, params ?? {});
});
</script>

<template>
  <span
    class="connection-indicator"
    :class="`connection-indicator--${tone}`"
    role="status"
  >
    <span
      class="connection-indicator__dot"
      :class="{ 'motion-pulse': tone === 'busy' }"
    />
    {{ label }}
  </span>
</template>
