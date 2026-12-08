<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, useTemplateRef, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import OverlayHost from '../../../../widgets/runtime/OverlayHost.vue';
import { compileLegacyDocument } from '../../../../widgets/runtime/compile-legacy.ts';
import type { OverlayKind } from '../../../../widgets/runtime/document.ts';
import type { WidgetStyle } from '../../../../widgets/sdk/template.ts';
import { canCopySourceUrl, GATEWAY_DEFAULT_PORT, redactedSourceUrl } from '@/entities/overlay/lib/overlay-host.ts';
import { useOverlaysStore } from '@/entities/overlay/model/overlays-store.ts';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import BaseIconButton from '@/shared/ui/button/BaseIconButton.vue';
import IconCheck from '@/shared/ui/icon/icons/IconCheck.vue';
import IconCopy from '@/shared/ui/icon/icons/IconCopy.vue';
import IconEye from '@/shared/ui/icon/icons/IconEye.vue';
import IconEyeOff from '@/shared/ui/icon/icons/IconEyeOff.vue';
import IconPlay from '@/shared/ui/icon/icons/IconPlay.vue';
import BasePanel from '@/shared/ui/panel/BasePanel.vue';
import BaseTextField from '@/shared/ui/text-field/BaseTextField.vue';
import RankingSourceOptions, { type RankingSourceSettings } from './RankingSourceOptions.vue';

const COPIED_MS = 2_000;

const props = withDefaults(defineProps<{
  kind: OverlayKind;
  design: WidgetStyle;
  zoom?: number;
}>(), { zoom: 1 });

const { t } = useI18n();
const store = useOverlaysStore();
const replay = ref(0);
const copied = ref(false);
const showUrl = ref(false);
const copyError = ref<string | null>(null);
let copiedTimer: ReturnType<typeof setTimeout> | null = null;
const canvas = useTemplateRef('canvas');
const fitScale = ref(1);
const previewScale = computed(() => fitScale.value * props.zoom);
let resizeObserver: ResizeObserver | null = null;

onMounted(() => {
  resizeObserver = new ResizeObserver(([entry]) => {
    if (entry) fitScale.value = Math.min(entry.contentRect.width / 640, entry.contentRect.height / 360);
  });
  if (canvas.value) resizeObserver.observe(canvas.value);
});

const port = computed(() => store.status?.port ?? GATEWAY_DEFAULT_PORT);
const url = computed(() => redactedSourceUrl(port.value, props.kind));
const rankingSource = ref<RankingSourceSettings>({ rankingId: '', visualization: 'ranking', competitionId: '', showLabels: true, showPercentages: false, showLegend: true });

/** The preview compiles exactly what OBS will compile at boot: kind + the
 * ranking source options + the saved design into one v2 document. */
const document = computed(() => {
  if (props.kind !== 'ranking') return compileLegacyDocument(props.kind, '', props.design);
  const source = rankingSource.value;
  const params = new URLSearchParams();
  params.set('rankingId', 'preview');
  params.set('visualization', source.visualization);
  if (source.competitionId) params.set('competitionId', source.competitionId);
  params.set('showLabels', String(source.showLabels));
  params.set('showPercentages', String(source.showPercentages));
  params.set('showLegend', String(source.showLegend));
  return compileLegacyDocument('ranking', `?${params.toString()}`, props.design);
});
const copyReady = computed(() => canCopySourceUrl(store.status?.state ?? null) && !store.refreshing && (props.kind !== 'ranking' || !!rankingSource.value.rankingId));

function rankingOptions(): Record<string, unknown> {
  const source = rankingSource.value;
  if (source.visualization === 'roulette') return { rankingId: source.rankingId, visualization: 'roulette', ...(source.competitionId ? { competitionId: source.competitionId } : {}) };
  return { rankingId: source.rankingId, visualization: source.visualization, showLabels: source.showLabels, showPercentages: source.showPercentages, showLegend: source.showLegend };
}

function clearCopied(): void {
  if (copiedTimer !== null) clearTimeout(copiedTimer);
  copiedTimer = null;
  copied.value = false;
}

async function copy(): Promise<void> {
  clearCopied();
  copyError.value = null;
  const outcome = await store.copySourceUrl(props.kind, props.kind === 'ranking' ? rankingOptions() : {});
  if (!outcome.ok) {
    copyError.value = outcome.message || null;
    return;
  }
  copied.value = true;
  copiedTimer = setTimeout(clearCopied, COPIED_MS);
}

watch(
  () => props.kind,
  () => {
    clearCopied();
    copyError.value = null;
  },
);

onBeforeUnmount(() => {
  clearCopied();
  resizeObserver?.disconnect();
});
</script>

<template>
  <BasePanel
    class="overlay-preview"
    header-layout="inline"
    :title="t('overlays.preview.title')"
    flush
  >
    <template #actions>
      <BaseIconButton
        :label="t('overlays.preview.replay')"
        size="sm"
        @click="replay += 1"
      >
        <IconPlay />
      </BaseIconButton>
    </template>
    <div class="overlay-preview__workarea">
      <div
        ref="canvas"
        class="overlay-preview__canvas"
      >
        <div
          class="overlay-preview__stage"
          :style="{ transform: `translate(-50%, -50%) scale(${previewScale})` }"
        >
          <OverlayHost
            :key="kind"
            :document="document"
            mode="preview"
            :replay-key="replay"
          />
        </div>
      </div>
    </div>
    <template #footer>
      <div class="overlay-preview__source">
        <RankingSourceOptions
          v-if="kind === 'ranking'"
          data-guide="overlay-ranking-source"
          v-model="rankingSource"
        />
        <div
          class="overlay-preview__url"
          data-guide="overlay-url"
        >
          <BaseTextField
            v-show="showUrl"
            id="overlay-source-url"
            :model-value="url"
            readonly
            size="sm"
            spellcheck="false"
          />
          <span class="overlay-preview__url-spacer" />
          <BaseButton
            size="sm"
            :disabled="!copyReady"
            @click="copy"
          >
            <template #icon>
              <IconCheck v-if="copied" />
              <IconCopy v-else />
            </template>
            {{ copied ? t('overlays.source.copied') : t('overlays.source.copy') }}
          </BaseButton>
          <slot name="footer-actions" />
          <BaseIconButton
            :label="t('overlays.source.title')"
            :hint="t('overlays.source.note')"
            size="sm"
            :pressed="showUrl"
            @click="showUrl = !showUrl"
          >
            <IconEyeOff v-if="showUrl" />
            <IconEye v-else />
          </BaseIconButton>
        </div>
        <p
          v-if="copyError"
          class="overlay-preview__error"
          role="alert"
        >
          {{ copyError }}
        </p>
      </div>
    </template>
  </BasePanel>
</template>
