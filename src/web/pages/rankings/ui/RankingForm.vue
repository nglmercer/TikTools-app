<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import type { MetricDescriptor, RankingDefinition, RankingSource } from '@/entities/ranking/types.ts';
import { errorMessage } from '@/shared/api/control-client.ts';
import { useControlClient } from '@/shared/api/use-control-client.ts';
import BaseAlert from '@/shared/ui/alert/BaseAlert.vue';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import BaseCheckbox from '@/shared/ui/checkbox/BaseCheckbox.vue';
import BaseComboBox from '@/shared/ui/combo-box/BaseComboBox.vue';
import BaseDisclosure from '@/shared/ui/disclosure/BaseDisclosure.vue';
import BaseFormRow from '@/shared/ui/form/BaseFormRow.vue';
import BasePanel from '@/shared/ui/panel/BasePanel.vue';
import BaseSegmented from '@/shared/ui/segmented/BaseSegmented.vue';
import BaseSpinBox from '@/shared/ui/spin-box/BaseSpinBox.vue';
import BaseTextField from '@/shared/ui/text-field/BaseTextField.vue';
import { metricLabel, presetMetrics } from '../lib/metric-labels.ts';
import { sourceKey, toRankingDefinition, validateRanking, type RankingDraft } from '../lib/ranking-draft.ts';
import FieldRow from './FieldRow.vue';
import FormSection from './FormSection.vue';
import RankingSourceRow, { type GiftRule } from './RankingSourceRow.vue';

const props = defineProps<{ metrics: MetricDescriptor[]; editing: RankingDefinition | null }>();
const emit = defineEmits<{ saved: [id: string, updated: boolean]; cancel: [] }>();
const { t } = useI18n();
const client = useControlClient();

const initial = props.editing;
const id = ref(initial?.id ?? '');
const creator = ref(initial?.creatorId ?? '');
const room = ref(initial?.roomId ?? '');
const group = ref<RankingDefinition['groupBy']>(initial?.groupBy ?? 'user');
const limit = ref(initial?.limit ?? 10);
const windowType = ref<'session' | 'rolling' | 'daily'>(initial?.window.type ?? 'session');
const duration = ref(initial?.window.type === 'rolling' ? initial.window.durationMs / 1000 : 60);
const maxEvents = ref(initial?.window.type === 'rolling' ? initial.window.maxEvents : 10000);
const utcOffset = ref(initial?.window.type === 'daily' ? initial.window.utcOffsetMinutes : -new Date().getTimezoneOffset());
const sources = ref<RankingSource[]>(initial?.sources.map((source) => ({ ...source })) ?? []);
const giftOverrides = ref<Record<string, GiftRule[]>>(Object.fromEntries((initial?.sources ?? []).filter((source) => source.source === 'tiktok.gift').map((source) => [sourceKey(source), Object.entries(source.giftMultipliers ?? {}).map(([giftId, multiplier]) => ({ giftId, multiplier }))])));
const limitUsers = ref(!!initial?.userLimits);
const maxContributions = ref(initial?.userLimits?.maxContributions ?? 0);
const cooldownMs = ref(initial?.userLimits?.cooldownMs ?? 0);
const maxUsers = ref(initial?.userLimits?.maxUsers ?? 10000);
const advancedOpen = ref(limitUsers.value);
const resetOnUpdate = ref(false);
const selectedMetric = ref('');
watch(() => props.metrics, (metrics) => {
  const preferred = metrics.find((metric) => metric.source === 'tiktok.like' && metric.metric === 'like.count') ?? metrics[0];
  if (!selectedMetric.value && preferred) selectedMetric.value = metricKey(preferred);
}, { immediate: true });
const customSource = ref('');
const customMetric = ref('value');
const busy = ref(false);
const error = ref('');

const groups = ['user', 'gift', 'event_type', 'option', 'team', 'custom_key'] as const;
const windowOptions = computed(() => (['session', 'daily', 'rolling'] as const).map((value) => ({ value, label: t(`rankingsPage.windowNames.${value}`) })));
const groupOptions = computed(() => groups.map((value) => ({ value, label: t(`rankingsPage.groups.${value}`) })));
const metricOptions = computed(() => props.metrics.map((metric) => ({ value: metricKey(metric), label: metricLabel(t, metric.source, metric.metric) })));
const customMetricOptions = [{ value: 'value', label: 'value' }, { value: 'event.count', label: 'event.count' }];
const presets = computed(() => presetMetrics.filter((key) => props.metrics.some((metric) => `${metric.source}|${metric.metric}` === key)));

function metricKey(metric: MetricDescriptor): string { return JSON.stringify([metric.source, metric.metric]); }
function hasSource(key: string): boolean { return sources.value.some((source) => `${source.source}|${source.metric}` === key); }

function pushSource(source: string, metric: string): void {
  if (sources.value.some((item) => item.source === source && item.metric === metric)) return;
  sources.value.push({ source, metric, weight: 1, enabled: true });
  if (source === 'tiktok.gift') giftOverrides.value[JSON.stringify([source, metric])] = [];
}
function addSource(): void {
  const metric = props.metrics.find((item) => metricKey(item) === selectedMetric.value);
  if (metric) pushSource(metric.source, metric.metric);
}
/** Plugin emits arrive as `plugin.<pluginId>.<eventType>`; agents use `custom.*`. */
function addCustomSource(): void {
  const source = customSource.value.trim();
  if (!/^(plugin|custom)\.[\w.-]+$/.test(source) || source.length > 128) { error.value = t('rankingsPage.form.invalidCustom'); return; }
  pushSource(source, customMetric.value); customSource.value = '';
}
function removeSource(index: number): void {
  const [removed] = sources.value.splice(index, 1);
  if (removed) delete giftOverrides.value[sourceKey(removed)];
}
async function useLive(): Promise<void> {
  try {
    const status = await client.call<{ uniqueId?: string | null; roomId?: string | null }>('live.status', {});
    if (status?.uniqueId && status.roomId) { creator.value = status.uniqueId; room.value = status.roomId; }
  } catch { /* Not connected: the fields stay editable. */ }
}

function draft(): RankingDraft {
  return {
    id: id.value, creator: creator.value, room: room.value, group: group.value, limit: limit.value,
    windowType: windowType.value, duration: duration.value, maxEvents: maxEvents.value, utcOffset: utcOffset.value,
    sources: sources.value, giftOverrides: giftOverrides.value, limitUsers: limitUsers.value,
    maxContributions: maxContributions.value, cooldownMs: cooldownMs.value, maxUsers: maxUsers.value,
  };
}

async function submit(): Promise<void> {
  const problem = validateRanking(draft());
  error.value = problem ? t(`rankingsPage.form.${problem}`) : '';
  if (error.value) return;
  const definition = toRankingDefinition(draft(), initial);
  busy.value = true;
  try {
    if (initial) await client.call('rankings.update', { definition, reset: resetOnUpdate.value });
    else await client.call('rankings.create', { ...definition });
    emit('saved', definition.id, !!initial);
  } catch (failure) { error.value = errorMessage(failure); } finally { busy.value = false; }
}

onMounted(() => { if (!initial) void useLive(); });
</script>

<template>
  <BasePanel :title="editing ? t('rankingsPage.form.editTitle') : t('rankingsPage.form.createTitle')">
    <form
      class="ranking-form"
      @submit.prevent="submit"
    >
      <BaseAlert
        v-if="error"
        :title="error"
      />
      <FormSection :title="t('rankingsPage.form.step1')">
        <FieldRow>
          <BaseFormRow
            :label="t('rankingsPage.form.id')"
            required
            stacked
          >
            <BaseTextField
              v-model="id"
              maxlength="128"
              :disabled="!!editing"
              placeholder="top-gifters"
              required
            />
          </BaseFormRow>
          <BaseFormRow
            :label="t('rankingsPage.form.creator')"
            required
            stacked
          >
            <BaseTextField
              v-model="creator"
              maxlength="256"
              required
            />
          </BaseFormRow>
          <BaseFormRow
            :label="t('rankingsPage.form.room')"
            required
            stacked
          >
            <BaseTextField
              v-model="room"
              maxlength="256"
              required
            />
          </BaseFormRow>
          <BaseButton @click="useLive">
            {{ t('rankingsPage.form.useLive') }}
          </BaseButton>
        </FieldRow>
      </FormSection>

      <FormSection :title="t('rankingsPage.form.step2')">
        <div class="ranking-form__presets">
          <BaseButton
            v-for="preset in presets"
            :key="preset"
            size="sm"
            :pressed="hasSource(preset)"
            @click="pushSource(...(preset.split('|') as [string, string]))"
          >
            + {{ metricLabel(t, ...(preset.split('|') as [string, string])) }}
          </BaseButton>
        </div>
        <ul
          v-if="sources.length"
          class="ranking-form__sources"
        >
          <RankingSourceRow
            v-for="(source, index) in sources"
            :key="sourceKey(source)"
            v-model:source="sources[index]!"
            v-model:overrides="giftOverrides[sourceKey(source)]"
            @remove="removeSource(index)"
          />
        </ul>
        <BaseDisclosure :title="t('rankingsPage.form.otherMetric')">
          <FieldRow>
            <BaseFormRow
              :label="t('rankingsPage.form.otherMetric')"
              stacked
            >
              <BaseComboBox
                v-model="selectedMetric"
                :options="metricOptions"
              />
            </BaseFormRow>
            <BaseButton @click="addSource">
              {{ t('rankingsPage.form.addMetric') }}
            </BaseButton>
          </FieldRow>
          <FieldRow>
            <BaseFormRow
              :label="t('rankingsPage.form.customSource')"
              stacked
            >
              <BaseTextField
                v-model="customSource"
                maxlength="128"
                placeholder="plugin.my-plugin.answer"
              />
            </BaseFormRow>
            <BaseFormRow
              :label="t('rankingsPage.form.customMetric')"
              stacked
            >
              <BaseComboBox
                v-model="customMetric"
                :options="customMetricOptions"
              />
            </BaseFormRow>
            <BaseButton @click="addCustomSource">
              {{ t('rankingsPage.form.addCustomSource') }}
            </BaseButton>
          </FieldRow>
        </BaseDisclosure>
      </FormSection>

      <FormSection :title="t('rankingsPage.form.step3')">
        <FieldRow>
          <BaseFormRow
            :label="t('rankingsPage.form.groupBy')"
            stacked
          >
            <BaseComboBox
              v-model="group"
              :options="groupOptions"
            />
          </BaseFormRow>
          <BaseFormRow
            :label="t('rankingsPage.form.window')"
            group
            stacked
          >
            <BaseSegmented
              v-model="windowType"
              :options="windowOptions"
            />
          </BaseFormRow>
        </FieldRow>
        <FieldRow v-if="windowType === 'rolling'">
          <BaseFormRow
            :label="t('rankingsPage.form.duration')"
            stacked
          >
            <BaseSpinBox
              v-model="duration"
              :min="1"
              :max="86400000"
            />
          </BaseFormRow>
          <BaseFormRow
            :label="t('rankingsPage.form.maxEvents')"
            stacked
          >
            <BaseSpinBox
              v-model="maxEvents"
              :min="1"
              :max="100000"
            />
          </BaseFormRow>
        </FieldRow>
        <BaseFormRow
          v-if="windowType === 'daily'"
          :label="t('rankingsPage.form.utcOffset')"
          stacked
        >
          <BaseSpinBox
            v-model="utcOffset"
            :min="-840"
            :max="840"
            :step="15"
          />
        </BaseFormRow>
      </FormSection>

      <BaseDisclosure
        v-model:open="advancedOpen"
        :title="t('rankingsPage.form.advanced')"
      >
        <div class="ranking-form__advanced">
          <BaseFormRow
            :label="t('rankingsPage.form.topEntries')"
            stacked
          >
            <BaseSpinBox
              v-model="limit"
              :min="1"
              :max="100000"
            />
          </BaseFormRow>
          <BaseCheckbox v-model="limitUsers">
            {{ t('rankingsPage.form.limitUsers') }}
          </BaseCheckbox>
          <FieldRow v-if="limitUsers">
            <BaseFormRow
              :label="t('rankingsPage.form.maxContributions')"
              stacked
            >
              <BaseSpinBox
                v-model="maxContributions"
                :min="0"
              />
            </BaseFormRow>
            <BaseFormRow
              :label="t('rankingsPage.form.cooldown')"
              stacked
            >
              <BaseSpinBox
                v-model="cooldownMs"
                :min="0"
              />
            </BaseFormRow>
            <BaseFormRow
              :label="t('rankingsPage.form.maxUsers')"
              stacked
            >
              <BaseSpinBox
                v-model="maxUsers"
                :min="1"
                :max="100000"
              />
            </BaseFormRow>
          </FieldRow>
        </div>
      </BaseDisclosure>

      <BaseCheckbox
        v-if="editing"
        v-model="resetOnUpdate"
      >
        {{ t('rankingsPage.form.resetOnUpdate') }}
      </BaseCheckbox>
      <div class="ranking-form__actions">
        <BaseButton
          type="submit"
          variant="primary"
          :disabled="busy || !sources.length"
        >
          {{ editing ? t('rankingsPage.form.save') : t('rankingsPage.form.create') }}
        </BaseButton>
        <BaseButton @click="emit('cancel')">
          {{ t('rankingsPage.form.cancel') }}
        </BaseButton>
      </div>
    </form>
  </BasePanel>
</template>

<style scoped>
.ranking-form { display: grid; gap: var(--space-4); }
.ranking-form__presets { display: flex; flex-wrap: wrap; gap: var(--space-2); }
.ranking-form__sources { list-style: none; margin: 0; padding: 0; display: grid; gap: var(--space-2); }
.ranking-form__advanced { display: grid; gap: var(--space-3); padding: var(--space-2) 0; }
.ranking-form__actions { display: flex; gap: var(--space-2); }
</style>
