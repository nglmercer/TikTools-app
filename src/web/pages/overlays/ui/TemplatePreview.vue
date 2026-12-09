<script setup lang="ts">
/**
 * In-page preview of the saved widget template.
 *
 * The template is rendered with the full Vue browser build (runtime
 * compiler included, loaded lazily) fed with sample props for the behavior,
 * next to the CSS the host compiled on save. This keeps the preview working
 * without a running gateway (dev server, public demo); the OBS source
 * itself still loads the host-compiled artifacts through the gateway.
 *
 * Samples are per-behavior: chat renders several messages, boards render
 * once. Replay remounts the samples so CSS enter animations run again;
 * pause freezes them via animation-play-state.
 *
 * Scripted documents never run in this page (the desktop webview is a
 * privileged origin): they preview through the gateway page in an
 * iframe (`#demo=1` samples), where the strict gateway CSP applies.
 */
import { computed, onActivated, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import IconPause from '@/shared/ui/icon/icons/IconPause.vue';
import IconPlay from '@/shared/ui/icon/icons/IconPlay.vue';
import { avatarDataUri, giftIconDataUri } from './sample-images.ts';

const props = withDefaults(defineProps<{
  docId: string;
  template: string;
  css: string;
  behaviorType: string;
  dirty?: boolean;
  savedTick?: number;
  scripted?: boolean;
  gatewayPreviewUrl?: string;
}>(), { dirty: false, savedTick: 0, scripted: false, gatewayPreviewUrl: '' });

const { t } = useI18n();

interface PreviewApp {
  unmount: () => void;
}

const ALL_PROPS = [
  'name', 'username', 'avatarUrl', 'gift', 'count', 'diamonds', 'giftIconUrl', 'streaking',
  'message', 'emoteOnly', 'emotes', 'rows', 'degraded', 'total', 'paused', 'winner',
];

const SEQUENCE_BEHAVIORS = new Set(['alert', 'gift-combo']);

function giftSample(count: number): Record<string, unknown> {
  return {
    name: 'Viewer Name', username: 'viewer.name', avatarUrl: avatarDataUri('Viewer Name'),
    gift: 'Galaxy', count, diamonds: count * 20, giftIconUrl: giftIconDataUri(), streaking: count < 5,
  };
}

const SAMPLES: Record<string, Array<Record<string, unknown>>> = {
  alert: [
    { name: 'Viewer Name', username: 'viewer.name', avatarUrl: avatarDataUri('Viewer Name') },
    { name: 'Ana', username: 'ana', avatarUrl: avatarDataUri('Ana') },
  ],
  'gift-combo': [1, 2, 3, 5].map((count) => giftSample(count)),
  'chat-list': [
    {
      name: 'Viewer Name', username: 'viewer.name', avatarUrl: avatarDataUri('Viewer Name'),
      message: 'Hello everyone!', emoteOnly: false, emotes: [],
    },
    {
      name: 'Ana', username: 'ana', avatarUrl: avatarDataUri('Ana'),
      message: 'Love this LIVE!', emoteOnly: false, emotes: [],
    },
    {
      name: 'Ben', username: 'ben', avatarUrl: avatarDataUri('Ben'),
      message: 'Let’s go!', emoteOnly: false, emotes: [],
    },
  ],
  leaderboard: [{
    rows: [
      { rank: 1, name: 'Ana', username: 'ana', avatarUrl: avatarDataUri('Ana'), count: 34, score: 34 },
      { rank: 2, name: 'Ben', username: 'ben', avatarUrl: avatarDataUri('Ben'), count: 12, score: 12 },
    ],
    degraded: false,
  }],
  ranking: [{
    rows: [
      { rank: 1, label: 'Ana', score: 125, percent: '50.0%', avatarUrl: avatarDataUri('Ana'), iconUrl: '' },
      { rank: 2, label: 'Ben', score: 80, percent: '32.0%', avatarUrl: avatarDataUri('Ben'), iconUrl: '' },
    ],
    total: 250,
    paused: false,
  }],
  reveal: [{ winner: 'Ana' }],
};

const container = ref<HTMLElement | null>(null);
const error = ref('');
const paused = ref(false);
const replayKey = ref(0);
const seqIndex = ref(0);
let seqTimer: ReturnType<typeof setInterval> | null = null;
let styleElement: HTMLStyleElement | null = null;
let apps: PreviewApp[] = [];
let renderToken = 0;
let fullVue: Promise<typeof import('vue/dist/vue.esm-browser.prod.js')> | null = null;

function loadFullVue(): Promise<typeof import('vue/dist/vue.esm-browser.prod.js')> {
  fullVue ??= import('vue/dist/vue.esm-browser.prod.js');
  return fullVue;
}

function extractTemplate(source: string): string {
  const openEnd = source.indexOf('>');
  const closeStart = source.lastIndexOf('</template>');
  if (openEnd < 0 || closeStart <= openEnd) return '';
  return source.slice(openEnd + 1, closeStart);
}

const STAGE_WIDTHS: Record<string, number> = {
  alert: 440,
  'gift-combo': 500,
  'chat-list': 520,
  leaderboard: 360,
  ranking: 420,
  reveal: 420,
};

const stageStyle = computed(() => ({
  width: `min(100%, ${STAGE_WIDTHS[props.behaviorType] ?? 440}px)`,
}));

/**
 * Fallback frame heights per behavior, used until the gateway page
 * reports its real height (see the resize listener below). Sized from
 * the built-in preview samples so the first paint has no scrollbar.
 */
const STAGE_HEIGHTS: Record<string, number> = {
  alert: 96,
  'gift-combo': 120,
  'chat-list': 224,
  leaderboard: 200,
  ranking: 200,
  reveal: 170,
};

const previewFrame = ref<HTMLIFrameElement | null>(null);
const frameHeight = ref<number | null>(null);
const gatewayOrigin = computed(() => {
  try {
    return props.gatewayPreviewUrl ? new URL(props.gatewayPreviewUrl).origin : '';
  } catch {
    return '';
  }
});
const frameStyle = computed(() => ({
  ...stageStyle.value,
  height: `${frameHeight.value ?? STAGE_HEIGHTS[props.behaviorType] ?? 160}px`,
  border: '0',
  background: 'transparent',
}));

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/**
 * Accepts height reports only from our own preview frame at the
 * gateway origin — other frames on the page must not resize it.
 */
function onPreviewMessage(event: MessageEvent): void {
  if (!gatewayOrigin.value || event.origin !== gatewayOrigin.value) return;
  if (event.source !== previewFrame.value?.contentWindow) return;
  if (!isRecord(event.data) || event.data.type !== 'tiktools:widget-resize') return;
  const height = event.data.height;
  if (typeof height === 'number' && Number.isFinite(height) && height > 0 && height < 10_000) {
    // +8px slack so enter animations (scale/translate overshoot) are
    // not clipped at the frame edge.
    frameHeight.value = Math.ceil(height) + 8;
  }
}

watch(
  () => [props.docId, props.gatewayPreviewUrl, props.savedTick] as const,
  () => {
    frameHeight.value = null;
  },
);

function applyCss(): void {
  if (!styleElement) {
    styleElement = document.createElement('style');
    document.head.append(styleElement);
  }
  styleElement.textContent = props.css;
}

function dispose(): void {
  for (const app of apps) app.unmount();
  apps = [];
  container.value?.replaceChildren();
}

async function renderPreview(): Promise<void> {
  const token = ++renderToken;
  dispose();
  // Scripted widgets run only inside the gateway iframe below.
  if (props.scripted) return;
  error.value = '';
  applyCss();
  const el = container.value;
  const inner = extractTemplate(props.template);
  if (!el || !inner.trim()) return;
  try {
    const vue = await loadFullVue();
    if (token !== renderToken || !container.value) return;
    const all = SAMPLES[props.behaviorType] ?? SAMPLES.alert ?? [];
    const sequencing = SEQUENCE_BEHAVIORS.has(props.behaviorType);
    const samples = sequencing ? [all[seqIndex.value % Math.max(1, all.length)] ?? {}] : all;
    for (const sample of samples) {
      const item = document.createElement('div');
      item.className = 'widget-preview__item';
      el.append(item);
      const fullApp = vue.createApp({ template: inner, props: ALL_PROPS }, sample);
      fullApp.mount(item);
      apps.push(fullApp);
    }
  } catch (failure) {
    if (token === renderToken) error.value = failure instanceof Error ? failure.message : String(failure);
  }
}

function syncSequence(): void {
  if (seqTimer) {
    clearInterval(seqTimer);
    seqTimer = null;
  }
  if (paused.value || !SEQUENCE_BEHAVIORS.has(props.behaviorType)) return;
  seqTimer = setInterval(() => {
    const all = SAMPLES[props.behaviorType] ?? [];
    if (all.length < 2) return;
    seqIndex.value = (seqIndex.value + 1) % all.length;
    void renderPreview();
  }, 1500);
}

function replay(): void {
  replayKey.value += 1;
  seqIndex.value = 0;
  void renderPreview();
  syncSequence();
}

function togglePause(): void {
  paused.value = !paused.value;
  syncSequence();
}

watch(
  () => [props.template, props.behaviorType, props.docId] as const,
  () => {
    seqIndex.value = 0;
    void renderPreview();
    syncSequence();
  },
  { immediate: true },
);

watch(
  () => props.css,
  () => {
    applyCss();
  },
);

onMounted(() => {
  applyCss();
  window.addEventListener('message', onPreviewMessage);
  void renderPreview();
});

onActivated(() => {
  applyCss();
  void renderPreview();
});

watch(
  () => props.savedTick,
  (tick, previous) => {
    if (tick > 0 && tick !== previous) replay();
  },
);

onBeforeUnmount(() => {
  window.removeEventListener('message', onPreviewMessage);
  renderToken += 1;
  if (seqTimer) clearInterval(seqTimer);
  seqTimer = null;
  dispose();
  styleElement?.remove();
  styleElement = null;
});
</script>

<template>
  <div class="widget-preview">
    <div class="widget-preview__toolbar">
      <span
        class="widget-preview__status"
        :class="{ 'widget-preview__status--dirty': dirty }"
        role="status"
      >
        <span class="widget-preview__status-dot" />
        {{ dirty ? t('overlays.documents.previewUnsaved') : t('overlays.documents.previewSaved') }}
      </span>
      <BaseButton
        size="sm"
        variant="ghost"
        @click="replay"
      >
        <template #icon>
          <IconPlay />
        </template>{{ t('overlays.documents.replay') }}
      </BaseButton>
      <BaseButton
        v-if="!scripted"
        size="sm"
        variant="ghost"
        @click="togglePause"
      >
        <template #icon>
          <IconPause v-if="!paused" />
          <IconPlay v-else />
        </template>{{ paused ? t('overlays.documents.resume') : t('overlays.documents.pause') }}
      </BaseButton>
    </div>
    <div
      class="widget-preview__stage"
      :class="{ 'widget-preview__stage--paused': paused }"
      :data-widget-doc="docId"
    >
      <iframe
        v-if="scripted && gatewayPreviewUrl"
        ref="previewFrame"
        :key="`${docId}:${savedTick}:${replayKey}:${gatewayPreviewUrl}`"
        :src="gatewayPreviewUrl"
        :title="t('overlays.documents.template')"
        scrolling="no"
        class="widget-preview__frame"
        :style="frameStyle"
      />
      <p
        v-else-if="scripted"
        class="m-0 px-[var(--space-4)] text-center text-[length:var(--font-size-sm)] text-[var(--color-text-muted)]"
      >
        {{ t('overlays.documents.scriptNeedsGateway') }}
      </p>
      <div
        v-else
        ref="container"
        class="widget-preview__samples"
        :style="stageStyle"
      ></div>
      <p
        v-if="error"
        role="alert"
        class="m-0 px-[var(--space-4)] pb-[var(--space-4)] text-center text-[length:var(--font-size-sm)] text-[var(--color-danger-hover)]"
      >
        {{ error }}
      </p>
    </div>
  </div>
</template>
