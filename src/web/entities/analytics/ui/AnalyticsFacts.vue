<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import type { AnalyticsTotals } from '../../../../shared/messages.ts';
import { formatCount } from '@/shared/lib/intl.ts';

const props = defineProps<{
  totals: AnalyticsTotals;
  sessions: number;
}>();

const { t, locale } = useI18n();

const rows = computed(() =>
  (
    [
      ['peakViewers', props.totals.peakViewers],
      ['sessions', props.sessions],
      ['giftEvents', props.totals.giftEvents],
      ['likeEvents', props.totals.likeEvents],
      ['follows', props.totals.follows],
      ['shares', props.totals.shares],
      ['joins', props.totals.joins],
    ] as const
  ).map(([key, value]) => ({ key, label: t(`analytics.facts.${key}`), value: formatCount(value, locale.value) })),
);
</script>

<template>
  <dl class="session-list">
    <div
      v-for="row in rows"
      :key="row.key"
      class="session-list__row"
    >
      <dt>{{ row.label }}</dt>
      <dd>{{ row.value }}</dd>
    </div>
  </dl>
</template>
