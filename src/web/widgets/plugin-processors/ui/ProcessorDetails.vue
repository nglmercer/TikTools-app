<script setup lang="ts">
import BaseBackButton from '@/shared/ui/button/BaseBackButton.vue';
import { storeToRefs } from 'pinia';
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import type { PluginStatus } from '../../../../automation/behavior/types.ts';
import type { ProcessorStatusEntry } from '../../../../shared/messages.ts';
import { processorMetricRows, processorPreviewEvent, processorStatusTone } from '@/entities/processor/lib/processors.ts';
import { useProcessorsStore } from '@/entities/processor/model/processors-store.ts';
import { localizedText } from '@/shared/i18n/i18n.ts';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import IconFlask from '@/shared/ui/icon/icons/IconFlask.vue';
import BaseJsonView from '@/shared/ui/json/BaseJsonView.vue';
import BasePanel from '@/shared/ui/panel/BasePanel.vue';
import BaseSection from '@/shared/ui/section/BaseSection.vue';
import BaseStatus from '@/shared/ui/status/BaseStatus.vue';
import { processorKey } from '../lib/processor-rows.ts';

const props = defineProps<{
  /** Key of the open processor, as `processorKey` builds it. */
  selected: string;
  plugins: readonly PluginStatus[];
}>();

const emit = defineEmits<{ back: [] }>();

const { t } = useI18n();
const store = useProcessorsStore();
const { processors, test, testing } = storeToRefs(store);

const current = computed(() => processors.value.find((entry) => processorKey(entry) === props.selected) ?? null);
const currentTest = computed(() => {
  const entry = current.value;
  const outcome = test.value;
  return entry && outcome && outcome.pluginId === entry.pluginId && outcome.processorId === entry.processorId ? outcome : null;
});
const facts = computed(() => {
  const entry = current.value;
  if (!entry) return [];
  const metrics = processorMetricRows(entry.metrics).map((metric) => ({
    key: metric.key,
    label: t(`plugins.processors.metrics.${metric.key}`),
    value: metric.value,
    mono: false,
  }));
  return [
    { key: 'plugin', label: t('plugins.processors.columns.plugin'), value: pluginName(entry.pluginId), mono: false },
    { key: 'events', label: t('plugins.processors.columns.events'), value: eventsLabel(entry), mono: true },
    { key: 'timeout', label: t('plugins.processors.timeout'), value: t('plugins.processors.milliseconds', { value: entry.timeoutMs }), mono: false },
    { key: 'priority', label: t('plugins.processors.priority'), value: String(entry.priority), mono: false },
    ...metrics,
  ];
});

function pluginName(pluginId: string): string {
  const plugin = props.plugins.find((entry) => entry.descriptor.id === pluginId);
  return plugin ? localizedText(plugin.descriptor.name) : pluginId;
}

function eventsLabel(entry: ProcessorStatusEntry): string {
  return entry.eventTypes.length ? entry.eventTypes.join(', ') : t('plugins.processors.allEvents');
}

function runTest(entry: ProcessorStatusEntry): void {
  void store.runTest(entry.pluginId, entry.processorId, processorPreviewEvent(entry));
}
</script>

<template>
  <BasePanel
    v-if="current"
    class="processor-details"
    :title="current.processorId"
    flush
  >
    <template #leading>
      <BaseBackButton
        @back="emit('back')"
      />
    </template>
    <template #status>
      <BaseStatus
        :label="t(`plugins.processors.status.${current.status}`)"
        :tone="processorStatusTone(current.status) === 'ok' ? 'success' : processorStatusTone(current.status) === 'error' ? 'error' : 'neutral'"
      />
    </template>
    <template #actions>
      <BaseButton
        variant="primary"
        :disabled="testing !== null"
        @click="runTest(current)"
      >
        <template #icon>
          <IconFlask />
        </template>
        {{ testing === selected ? t('plugins.processors.testing') : t('plugins.processors.test') }}
      </BaseButton>
    </template>

    <div class="processor-details__body">
      <BaseSection :title="t('plugins.processors.columns.processor')">
        <dl class="processor-details__facts">
          <div
            v-for="fact in facts"
            :key="fact.key"
            class="processor-details__fact"
          >
            <dt>{{ fact.label }}</dt>
            <dd :class="{ 'processor-details__mono': fact.mono }">
              {{ fact.value }}
            </dd>
          </div>
        </dl>
      </BaseSection>
      <section
        v-if="current.metrics.lastError"
        class="processor-details__alert processor-details__alert--failed"
      >
        <h3>{{ t('plugins.processors.lastError') }}</h3>
        <p>{{ current.metrics.lastError }}</p>
      </section>
      <section
        v-if="currentTest"
        class="processor-details__alert"
        :class="{ 'processor-details__alert--failed': !currentTest.ok }"
        role="status"
      >
        <h3>
          {{
            currentTest.ok
              ? t('plugins.processors.testOk', { ms: currentTest.durationMs })
              : t('plugins.processors.testFailed', { ms: currentTest.durationMs })
          }}
        </h3>
        <p v-if="currentTest.error">
          {{ currentTest.error }}
        </p>
        <BaseJsonView
          :value="currentTest.result"
          max-height="280px"
        />
      </section>
    </div>
  </BasePanel>
</template>
