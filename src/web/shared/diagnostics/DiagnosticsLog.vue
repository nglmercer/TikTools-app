<script setup lang="ts">
import { computed, inject, ref, watch, useId } from 'vue';
import { useI18n } from 'vue-i18n';
import { diagnosticLog, diagnosticView, formatDiagnostics } from './log.ts';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import BaseTextField from '@/shared/ui/text-field/BaseTextField.vue';
import BaseComboBox from '@/shared/ui/combo-box/BaseComboBox.vue';
import BaseIconButton from '@/shared/ui/button/BaseIconButton.vue';
import IconFilter from '@/shared/ui/icon/icons/IconFilter.vue';
import IconCopy from '@/shared/ui/icon/icons/IconCopy.vue';
import IconTrash from '@/shared/ui/icon/icons/IconTrash.vue';
import IconClose from '@/shared/ui/icon/icons/IconClose.vue';
import IconChevronRight from '@/shared/ui/icon/icons/IconChevronRight.vue';
import IconChevronDown from '@/shared/ui/icon/icons/IconChevronDown.vue';
import IconDownload from '@/shared/ui/icon/icons/IconDownload.vue';
import { controlClientKey } from '@/shared/api/use-control-client.ts';
import { downloadTextFile } from '@/shared/lib/download-file.ts';
const client = inject(controlClientKey, null);
const { t } = useI18n();
const { entries, dropped } = diagnosticLog;
const { source, entityId, selectedId } = diagnosticView;
const level = ref('');
const search = ref('');
const limit = ref(100);
const notice = ref('');
const filtersOpen = ref(false);
const rawOpen = ref<Record<string, boolean>>({});
const filtersButton = ref<InstanceType<typeof BaseButton> | null>(null);
const filterId = useId();
const filterCount = computed(() => [source.value, entityId.value, level.value, search.value.trim()].filter(Boolean).length);
const hasFilters = computed(() => filterCount.value > 0);
function closeFilters(): void { filtersOpen.value = false; (filtersButton.value?.$el as HTMLElement | undefined)?.focus(); }
const fallback = ref('');
const sources = ['live', 'monitor', 'discovery', 'plugins', 'account', 'sync', 'updates', 'transport', 'catalog', 'install', 'relay', 'integrations'] as const;
const filtered = computed(() => entries.value.filter(e => (!source.value || e.source === source.value) && (!entityId.value || e.entityId === entityId.value) && (!level.value || e.level === level.value) && (!search.value.trim() || `${e.message} ${e.details} ${e.code} ${e.entityId} ${e.requestId}`.toLowerCase().includes(search.value.trim().toLowerCase()))));
const selected = computed(() => entries.value.find(e => e.id === selectedId.value));
const sourceOptions = computed(() => [{ value: '', label: t('diagnostics.allSources') }, ...sources.map(value => ({ value, label: t(`diagnostics.sources.${value}`) }))]);
const levelOptions = computed(() => [{ value: '', label: t('diagnostics.allLevels') }, ...(['info', 'warning', 'error'] as const).map(value => ({ value, label: t(`diagnostics.${value}`) }))]);
const levelStats = computed(() => (['error', 'warning', 'info'] as const).map(value => ({
  value, count: filtered.value.filter(entry => entry.level === value).length,
})));
function toggleRaw(id: string): void { rawOpen.value = { ...rawOpen.value, [id]: !rawOpen.value[id] }; }
const visible = computed(() => {
  const recent = filtered.value.slice(-limit.value).toReversed();
  const active = selected.value;
  return active && filtered.value.includes(active) && !recent.some(entry => entry.id === active.id) ? [active, ...recent] : recent;
});
function setSource(value: string | undefined): void { source.value = value ?? ''; entityId.value = ''; selectedId.value = ''; }

async function copy(text: string): Promise<void> {
  try { await navigator.clipboard.writeText(text); notice.value = t('diagnostics.copied'); fallback.value = ''; }
  catch { fallback.value = text; notice.value = t('diagnostics.copyFailed'); }
}
async function exportText(): Promise<void> {
  const content = formatDiagnostics(filtered.value);
  try {
    if (window.ipc && client) await client.call('system.saveFile', { filename: 'tiktools-diagnostics.txt', content });
    else {
      downloadTextFile('tiktools-diagnostics.txt', content, 'text/plain;charset=utf-8');
    }
    notice.value = t('diagnostics.exported');
  } catch { notice.value = t('diagnostics.exportFailed'); fallback.value = content; }
}
watch(() => diagnosticView.request.value, () => { search.value = ''; level.value = ''; limit.value = 100; });
watch(entries, () => { diagnosticLog.markRead(); fallback.value = ''; });
watch([source, entityId, level, search], () => { limit.value = 100; notice.value = ''; fallback.value = ''; });
function reset(): void { source.value = ''; entityId.value = ''; level.value = ''; search.value = ''; selectedId.value = ''; }
</script>
<template>
  <section
    class="logs"
    :aria-label="t('diagnostics.title')"
  >
    <div class="logs__toolbar">
      <BaseTextField
        v-model="search"
        class="logs__search"
        type="search"
        :placeholder="t('diagnostics.searchShort')"
        :aria-label="t('diagnostics.search')"
      />
      <BaseButton
        ref="filtersButton"
        class="logs__filter-button"
        :aria-expanded="filtersOpen"
        :aria-controls="filterId"
        @click="filtersOpen = !filtersOpen"
      >
        <template #icon>
          <IconFilter />
        </template>
        {{ t('diagnostics.filters') }}<span
          v-if="filterCount"
          class="logs__count"
        >{{ filterCount }}</span>
      </BaseButton>
      <div
        class="logs__tools"
        data-guide="diagnostics-actions"
        role="group"
        :aria-label="t('diagnostics.actions')"
      >
        <slot name="guide" />
        <BaseIconButton
          :label="t(hasFilters ? 'diagnostics.copyFiltered' : 'diagnostics.copyAll')"
          :disabled="!filtered.length"
          @click="copy(formatDiagnostics(filtered))"
        >
          <IconCopy />
        </BaseIconButton>
        <BaseIconButton
          :label="t('diagnostics.export')"
          :disabled="!filtered.length"
          @click="exportText"
        >
          <IconDownload />
        </BaseIconButton>
        <BaseIconButton
          :label="t('diagnostics.clear')"
          :disabled="!entries.length"
          @click="diagnosticLog.clear(); notice = t('diagnostics.cleared')"
        >
          <IconTrash />
        </BaseIconButton>
      </div>
    </div>
    <div
      v-show="filtersOpen"
      :id="filterId"
      class="logs__filters"
      role="group"
      :aria-label="t('diagnostics.filters')"
      @keydown.esc.stop.prevent="closeFilters"
    >
      <label class="logs__filter"><span>{{ t('diagnostics.sourceLabel') }}</span><BaseComboBox
        :model-value="source"
        :options="sourceOptions"
        :aria-label="t('diagnostics.allSources')"
        @update:model-value="setSource"
      /></label>
      <label class="logs__filter"><span>{{ t('diagnostics.levelLabel') }}</span><BaseComboBox
        :model-value="level"
        :options="levelOptions"
        :aria-label="t('diagnostics.allLevels')"
        @update:model-value="level = $event ?? ''"
      /></label>
      <div class="logs__filter-actions">
        <BaseButton
          variant="ghost"
          :disabled="!hasFilters"
          @click="reset"
        >
          {{ t('diagnostics.resetFilters') }}
        </BaseButton>
        <BaseButton
          v-if="hasFilters"
          :disabled="!entries.length"
          @click="copy(formatDiagnostics(entries))"
        >
          <template #icon>
            <IconCopy />
          </template>{{ t('diagnostics.copyAll') }}
        </BaseButton>
      </div>
    </div>
    <div
      v-if="source || level || entityId"
      class="logs__chips"
      :aria-label="t('diagnostics.activeFilters')"
    >
      <button
        v-if="source"
        class="logs__chip"
        type="button"
        :aria-label="t('diagnostics.removeFilter', { value: t(`diagnostics.sources.${source}`) })"
        @click="setSource('')"
      >
        {{ t(`diagnostics.sources.${source}`) }}<IconClose aria-hidden="true" />
      </button>
      <button
        v-if="level"
        class="logs__chip"
        type="button"
        :aria-label="t('diagnostics.removeFilter', { value: t(`diagnostics.${level}`) })"
        @click="level = ''"
      >
        {{ t(`diagnostics.${level}`) }}<IconClose aria-hidden="true" />
      </button>
      <button
        v-if="entityId"
        class="logs__chip"
        type="button"
        :aria-label="t('diagnostics.removeFilter', { value: entityId })"
        @click="entityId = ''; selectedId = ''"
      >
        {{ entityId }}<IconClose aria-hidden="true" />
      </button>
    </div>
    <div class="logs__summary">
      <span>{{ t('diagnostics.results', { count: filtered.length, total: entries.length }) }}</span><span>{{ t('diagnostics.sessionShort') }}</span>
    </div>
    <div
      class="logs__levels"
      role="group"
      :aria-label="t('diagnostics.levelsLabel')"
    >
      <button
        v-for="stat in levelStats"
        :key="stat.value"
        class="logs__level"
        :class="[`logs__level--${stat.value}`, { 'logs__level--active': level === stat.value }]"
        type="button"
        :aria-pressed="level === stat.value"
        @click="level = level === stat.value ? '' : stat.value"
      >
        <span
          class="logs__severity"
          :class="`logs__severity--${stat.value}`"
          aria-hidden="true"
        >{{ stat.value === 'error' ? '×' : stat.value === 'warning' ? '!' : 'i' }}</span>
        {{ t(`diagnostics.${stat.value}`) }}<span class="logs__count">{{ stat.count }}</span>
      </button>
      <span class="logs__levels-hint">{{ t('diagnostics.levelsHint') }}</span>
    </div>
    <p
      v-show="notice"
      class="logs__notice"
      role="status"
    >
      {{ notice }}
    </p>
    <textarea
      v-if="fallback"
      readonly
      :value="fallback"
      :aria-label="t('diagnostics.copyAll')"
      @focus="($event.target as HTMLTextAreaElement).select()"
    />
    <p
      v-if="dropped"
      class="logs__muted"
    >
      {{ t('diagnostics.dropped', { count: dropped }) }}
    </p>
    <p
      v-if="selectedId && !selected"
      class="logs__muted"
    >
      {{ t('diagnostics.missing') }}
    </p>
    <div
      v-if="filtered.length && selected && !filtered.includes(selected)"
      class="logs__hidden-selection"
    >
      <span>{{ t('diagnostics.selectionFiltered') }}</span><BaseButton
        v-if="!filtersOpen"
        variant="ghost"
        @click="reset"
      >
        {{ t('diagnostics.resetFilters') }}
      </BaseButton>
    </div>
    <div
      v-if="!filtered.length"
      class="logs__empty"
    >
      <IconFilter aria-hidden="true" /><p>{{ t(entries.length ? 'diagnostics.empty' : 'diagnostics.emptyHistory') }}</p><BaseButton
        v-if="hasFilters && !filtersOpen"
        variant="ghost"
        @click="reset"
      >
        {{ t('diagnostics.resetFilters') }}
      </BaseButton>
    </div>
    <ol class="logs__list">
      <li
        v-for="entry in visible"
        :key="entry.id"
        :class="{ 'logs__row--selected': selectedId === entry.id }"
      >
        <button
          class="logs__entry"
          type="button"
          :aria-expanded="selectedId === entry.id"
          :aria-controls="`${filterId}-details-${entry.id}`"
          @click="selectedId = selectedId === entry.id ? '' : entry.id"
        >
          <span class="logs__metadata"><span
            class="logs__severity"
            :class="`logs__severity--${entry.level}`"
            role="img"
            :aria-label="t(`diagnostics.${entry.level}`)"
          >{{ entry.level === 'error' ? '×' : entry.level === 'warning' ? '!' : 'i' }}</span><time :datetime="new Date(entry.lastSeenAt).toISOString()">{{ new Date(entry.lastSeenAt).toLocaleTimeString() }}</time><span class="logs__source">{{ source ? entry.entityId : `${t(`diagnostics.sources.${entry.source}`)}${entry.entityId ? ` / ${entry.entityId}` : ''}` }}</span><span
            v-if="entry.repeatCount > 1"
            class="logs__count"
            :aria-label="t('diagnostics.repeated', { count: entry.repeatCount })"
          >×{{ entry.repeatCount }}</span><IconChevronDown
            v-if="selectedId === entry.id"
            aria-hidden="true"
          /><IconChevronRight
            v-else
            aria-hidden="true"
          /></span>
          <span class="logs__message">{{ entry.message }}</span>
        </button>
        <div
          v-show="selectedId === entry.id"
          :id="`${filterId}-details-${entry.id}`"
          class="logs__selected"
        >
          <small>{{ entry.code }} · {{ new Date(entry.firstSeenAt).toLocaleString() }}</small>
          <small v-if="entry.repeatCount > 1">{{ t('diagnostics.last') }}: {{ new Date(entry.lastSeenAt).toLocaleString() }}</small>
          <dl
            v-if="entry.fields?.length"
            class="logs__fields"
            :aria-label="t('diagnostics.properties')"
          >
            <template
              v-for="(field, index) in entry.fields"
              :key="`${field.label}-${index}`"
            >
              <dt>{{ field.label }}</dt>
              <dd>{{ field.value }}</dd>
            </template>
          </dl>
          <pre v-if="entry.details && entry.details.trim() !== entry.message.trim()">{{ entry.details }}</pre>
          <div class="logs__entry-actions">
            <BaseButton
              size="sm"
              @click="copy(formatDiagnostics([entry]))"
            >
              <template #icon>
                <IconCopy />
              </template>{{ t('diagnostics.copyEntry') }}
            </BaseButton>
            <BaseButton
              size="sm"
              variant="ghost"
              @click="toggleRaw(entry.id)"
            >
              {{ t(rawOpen[entry.id] ? 'diagnostics.hideRaw' : 'diagnostics.showRaw') }}
            </BaseButton>
          </div>
          <pre
            v-if="rawOpen[entry.id]"
            class="logs__raw"
          >{{ JSON.stringify(entry, null, 2) }}</pre>
        </div>
      </li>
    </ol>
    <BaseButton
      v-if="filtered.length > limit"
      @click="limit += 100"
    >
      {{ t('diagnostics.loadMore') }}
    </BaseButton>
  </section>
</template>
