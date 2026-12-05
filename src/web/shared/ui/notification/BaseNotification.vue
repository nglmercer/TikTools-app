<script setup lang="ts">
import { useI18n } from 'vue-i18n';

withDefaults(defineProps<{
  message: string;
  tone?: 'error' | 'warning' | 'info' | 'ok';
  actionLabel?: string;
  actions?: { id: string; label: string }[];
}>(), { tone: 'info', actionLabel: undefined, actions: undefined });

defineEmits<{ action: [id: string]; dismiss: [] }>();
const { t } = useI18n();
</script>

<template>
  <div
    class="base-notification"
    :class="`base-notification--${tone}`"
  >
    <div
      :role="tone === 'error' ? 'alert' : 'status'"
      class="base-notification__content"
    >
      <button
        v-if="actionLabel && !actions?.length"
        type="button"
        class="base-notification__action"
        @click="$emit('action', 'default')"
      >
        <span>{{ message }}</span>
        <span class="base-notification__hint">{{ actionLabel }} →</span>
      </button>
      <template v-else>
        <span>{{ message }}</span>
        <span
          v-if="actions?.length"
          class="base-notification__actions"
        >
          <button
            v-for="entry in actions"
            :key="entry.id"
            type="button"
            class="base-notification__hint"
            @click="$emit('action', entry.id)"
          >
            {{ entry.label }}
          </button>
        </span>
      </template>
    </div>
    <button
      type="button"
      class="base-notification__dismiss"
      :aria-label="t('common.close')"
      @click="$emit('dismiss')"
    >
      ×
    </button>
  </div>
</template>
