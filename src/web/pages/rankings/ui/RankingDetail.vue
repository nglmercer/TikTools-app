<script setup lang="ts">
import { computed, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import type { RankingDefinition } from '@/entities/ranking/types.ts';
import { errorMessage } from '@/shared/api/control-client.ts';
import { useControlClient } from '@/shared/api/use-control-client.ts';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import BaseCheckbox from '@/shared/ui/checkbox/BaseCheckbox.vue';
import BaseComboBox from '@/shared/ui/combo-box/BaseComboBox.vue';
import BaseFormRow from '@/shared/ui/form/BaseFormRow.vue';
import BasePanel from '@/shared/ui/panel/BasePanel.vue';
import type { RankingSnapshot } from '../../../../widgets/shared/ranking-controller.ts';
import { rankingSummary } from '../lib/metric-labels.ts';
import StatusBadge from './StatusBadge.vue';

type Visualization = 'ranking' | 'bar' | 'pie' | 'donut' | 'poll' | 'roulette';

const props = defineProps<{ ranking: RankingDefinition; snapshot: RankingSnapshot | null; busy: boolean }>();
const emit = defineEmits<{ edit: []; operation: [method: 'pause' | 'resume' | 'reset']; refresh: []; notify: [message: string, failed: boolean] }>();
const { t } = useI18n();
const client = useControlClient();
const visualizations: Visualization[] = ['ranking', 'bar', 'pie', 'donut', 'poll', 'roulette'];
const visualization = ref<Visualization>('ranking');
const visualizationOptions = computed(() => visualizations.map((value) => ({ value, label: t(`rankingsPage.detail.visualizations.${value}`) })));
const showLabels = ref(true);
const showPercentages = ref(false);
const showLegend = ref(true);
const maximum = computed(() => Math.max(1, ...(props.snapshot?.entries.map((entry) => entry.score) ?? [])));
const degraded = computed(() => props.snapshot?.integrityStatus === 'degraded');
const status = computed(() => {
  if (!props.snapshot) return null;
  if (props.snapshot.paused) return { label: t('rankingsPage.status.paused'), tone: 'muted' as const };
  return degraded.value ? { label: t('rankingsPage.status.degraded'), tone: 'warn' as const } : { label: t('rankingsPage.status.running'), tone: 'ok' as const };
});

async function copyUrl(): Promise<void> {
  try {
    const result = await client.call<{ ok: boolean }>('widgets.copyObsUrl', { widget: 'ranking', rankingId: props.ranking.id, visualization: visualization.value, showLabels: showLabels.value, showPercentages: showPercentages.value, showLegend: showLegend.value });
    if (!result.ok) throw new Error(t('rankingsPage.detail.copyFailed'));
    emit('notify', t('rankingsPage.detail.copied'), false);
  } catch (failure) { emit('notify', errorMessage(failure), true); }
}
</script>

<template>
  <BasePanel
    :title="ranking.id"
    :subtitle="rankingSummary(t, ranking)"
  >
    <template #actions>
      <StatusBadge
        v-if="status"
        :label="status.label"
        :tone="status.tone"
      />
    </template>
    <div class="ranking-detail">
      <template v-if="snapshot">
        <dl class="ranking-detail__stats">
          <div><dt>{{ t('rankingsPage.detail.participants') }}</dt><dd>{{ snapshot.totalParticipants.toLocaleString() }}</dd></div>
          <div><dt>{{ t('rankingsPage.detail.total') }}</dt><dd>{{ snapshot.totalScore.toLocaleString() }}</dd></div>
        </dl>
        <p
          v-if="degraded"
          class="ranking-detail__muted"
        >
          {{ t('rankingsPage.detail.issues', { rejected: snapshot.rejected, dropped: snapshot.dropped, limited: snapshot.limited, cooldown: snapshot.cooldownRejected }) }}
        </p>
        <ol
          v-if="snapshot.entries.length"
          class="ranking-detail__leaderboard"
        >
          <li
            v-for="entry in snapshot.entries"
            :key="entry.key"
          >
            <span class="ranking-detail__leaderboard-rank">{{ entry.rank }}</span>
            <span class="ranking-detail__leaderboard-name">{{ entry.label }} — {{ entry.score }}</span>
            <span
              class="ranking-detail__leaderboard-bar"
              :style="{ width: `${(entry.score / maximum) * 100}%` }"
            />
          </li>
        </ol>
        <p
          v-else
          class="ranking-detail__muted"
        >
          {{ t('rankingsPage.detail.noEntries') }}
        </p>
      </template>
      <div class="ranking-detail__actions">
        <BaseButton
          :disabled="busy"
          @click="emit('operation', snapshot?.paused ? 'resume' : 'pause')"
        >
          {{ snapshot?.paused ? t('rankingsPage.detail.resume') : t('rankingsPage.detail.pause') }}
        </BaseButton>
        <BaseButton
          :disabled="busy || !snapshot?.paused"
          :title="snapshot?.paused ? undefined : t('rankingsPage.detail.editHint')"
          @click="emit('edit')"
        >
          {{ t('rankingsPage.detail.edit') }}
        </BaseButton>
        <BaseButton
          :disabled="busy"
          @click="emit('operation', 'reset')"
        >
          {{ t('rankingsPage.detail.reset') }}
        </BaseButton>
        <BaseButton
          :disabled="busy"
          @click="emit('refresh')"
        >
          {{ t('rankingsPage.detail.refresh') }}
        </BaseButton>
      </div>
      <section class="ranking-detail__obs">
        <h3>{{ t('rankingsPage.detail.obsTitle') }}</h3>
        <div class="ranking-detail__obs-row">
          <BaseFormRow
            class="ranking-detail__visualization"
            :label="t('rankingsPage.detail.visualization')"
            stacked
          >
            <BaseComboBox
              v-model="visualization"
              :options="visualizationOptions"
            />
          </BaseFormRow>
          <template v-if="visualization !== 'roulette'">
            <BaseCheckbox v-model="showLabels">
              {{ t('rankingsPage.detail.showLabels') }}
            </BaseCheckbox>
            <BaseCheckbox v-model="showPercentages">
              {{ t('rankingsPage.detail.showPercentages') }}
            </BaseCheckbox>
            <BaseCheckbox
              v-if="visualization === 'pie' || visualization === 'donut'"
              v-model="showLegend"
            >
              {{ t('rankingsPage.detail.showLegend') }}
            </BaseCheckbox>
          </template>
          <BaseButton
            variant="primary"
            :disabled="busy"
            @click="copyUrl"
          >
            {{ t('rankingsPage.detail.copyUrl') }}
          </BaseButton>
        </div>
      </section>
    </div>
  </BasePanel>
</template>
