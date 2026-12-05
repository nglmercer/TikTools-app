<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import type { AnalyticsTopViewer } from '../../../../shared/messages.ts';
import BaseDateText from '@/shared/ui/date-text/BaseDateText.vue';
import BaseTable from '@/shared/ui/table/BaseTable.vue';
import type { TableSort } from '@/shared/ui/table/table-types.ts';
import { formatCount } from '@/shared/lib/intl.ts';
import {
  filterContributors,
  rankContributors,
  sortContributors,
  type ContributorSortKey,
  type RankedContributor,
} from '../lib/contributors.ts';

const props = defineProps<{
  viewers: readonly AnalyticsTopViewer[];
  query: string;
}>();

const sort = defineModel<TableSort | null>('sort', { default: null });
const { t, locale } = useI18n();

const columns = computed(() => [
  { key: 'rank', label: t('analytics.contributors.rank'), width: '56px', sortable: true },
  { key: 'uniqueId', label: t('analytics.contributors.viewer'), sortable: true },
  { key: 'chats', label: t('analytics.metrics.chats'), width: '84px', align: 'end' as const, sortable: true },
  { key: 'gifts', label: t('analytics.metrics.gifts'), width: '84px', align: 'end' as const, sortable: true },
  { key: 'diamonds', label: t('analytics.metrics.diamonds'), width: '96px', align: 'end' as const, sortable: true },
  {
    key: 'interactions',
    label: t('analytics.contributors.interactions'),
    width: '110px',
    align: 'end' as const,
    sortable: true,
  },
  { key: 'share', label: t('analytics.contributorsShare'), width: '90px', align: 'end' as const, sortable: false },
  { key: 'lastSeen', label: t('analytics.contributors.lastActive'), width: '150px', align: 'end' as const, sortable: true },
]);

const rows = computed(() => {
  const filtered = filterContributors(rankContributors(props.viewers), props.query);
  const sorted = sort.value ? sortContributors(filtered, sort.value.key as ContributorSortKey, sort.value.direction) : filtered;
  const totalInteractions = props.viewers.reduce((sum, viewer) => sum + Math.max(0, viewer.interactions ?? 0), 0);
  return sorted.map((row) => ({
    ...row,
    share: totalInteractions > 0 ? Math.max(0, row.interactions) / totalInteractions : 0,
  }));
});

</script>

<template>
  <BaseTable
    v-model:sort="sort"
    class="contributors-table"
    :columns="columns"
    :rows="rows"
    :row-key="(row: RankedContributor) => row.uniqueId"
  >
    <template #cell-rank="{ value }">
      <span class="contributors-table__rank">#{{ value }}</span>
    </template>
    <template #cell-uniqueId="{ row, value }">
      <span class="contributors-table__viewer">
        <img
          v-if="row.avatarUrl"
          class="contributors-table__avatar"
          :src="row.avatarUrl"
          :alt="''"
          loading="lazy"
        >
        <span
          v-else
          class="contributors-table__avatar contributors-table__avatar--fallback"
          aria-hidden="true"
        >{{ String(value).slice(0, 1).toUpperCase() }}</span>
        @{{ value }}
      </span>
    </template>
    <template #cell-chats="{ value }">
      {{ formatCount(Number(value), locale) }}
    </template>
    <template #cell-gifts="{ value }">
      {{ formatCount(Number(value), locale) }}
    </template>
    <template #cell-diamonds="{ value }">
      {{ formatCount(Number(value), locale) }}
    </template>
    <template #cell-interactions="{ value }">
      {{ formatCount(Number(value), locale) }}
    </template>
    <template #cell-share="{ row }">
      <span class="contributors-table__share">
        <span
          class="contributors-table__share-bar"
          :style="{ width: `${Math.round(row.share * 100)}%` }"
        />
        {{ Math.round(row.share * 100) }}%
      </span>
    </template>
    <template #cell-lastSeen="{ value }">
      <BaseDateText
        v-if="Number(value) > 0"
        :value="Number(value)"
        mode="datetime"
      />
      <template v-else>—</template>
    </template>
    <template #empty>
      {{ query ? t('analytics.contributors.noMatches') : t('analytics.contributors.empty') }}
    </template>
  </BaseTable>
</template>
