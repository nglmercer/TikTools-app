<script setup lang="ts">
/**
 * In-page preview of the saved widget template.
 *
 * The template is rendered with the full Vue browser build (runtime
 * compiler included, loaded lazily) fed with sample props for the behavior,
 * next to the CSS the host compiled on save. This keeps the preview working
 * without a running gateway (dev server, public demo); the OBS source
 * itself still loads the host-compiled artifacts through the gateway.
 */
import { onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { avatarDataUri, giftIconDataUri } from './sample-images.ts';

const props = defineProps<{
  docId: string;
  template: string;
  css: string;
  behaviorType: string;
}>();

interface PreviewApp {
  unmount: () => void;
}

const ALL_PROPS = [
  'name', 'username', 'avatarUrl', 'gift', 'count', 'diamonds', 'giftIconUrl', 'streaking',
  'message', 'emoteOnly', 'emotes', 'rows', 'degraded', 'total', 'paused', 'winner',
];

const SAMPLE_PROPS: Record<string, Record<string, unknown>> = {
  alert: { name: 'Viewer Name', username: 'viewer.name', avatarUrl: avatarDataUri('Viewer Name') },
  'gift-combo': {
    name: 'Viewer Name', username: 'viewer.name', avatarUrl: avatarDataUri('Viewer Name'),
    gift: 'Galaxy', count: 5, diamonds: 100, giftIconUrl: giftIconDataUri(), streaking: false,
  },
  'chat-list': {
    name: 'Viewer Name', username: 'viewer.name', avatarUrl: avatarDataUri('Viewer Name'),
    message: 'Hello everyone!', emoteOnly: false, emotes: [],
  },
  leaderboard: {
    rows: [
      { rank: 1, name: 'Ana', username: 'ana', avatarUrl: avatarDataUri('Ana'), count: 34, score: 34 },
      { rank: 2, name: 'Ben', username: 'ben', avatarUrl: avatarDataUri('Ben'), count: 12, score: 12 },
    ],
    degraded: false,
  },
  ranking: {
    rows: [
      { rank: 1, label: 'Ana', score: 125, percent: '50.0%', avatarUrl: avatarDataUri('Ana'), iconUrl: '' },
      { rank: 2, label: 'Ben', score: 80, percent: '32.0%', avatarUrl: avatarDataUri('Ben'), iconUrl: '' },
    ],
    total: 250,
    paused: false,
  },
  reveal: { winner: 'Ana' },
};

const container = ref<HTMLElement | null>(null);
let styleElement: HTMLStyleElement | null = null;
const error = ref('');
let app: PreviewApp | null = null;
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

function dispose(): void {
  app?.unmount();
  app = null;
  container.value?.replaceChildren();
}

async function renderPreview(): Promise<void> {
  const token = ++renderToken;
  dispose();
  error.value = '';
  const el = container.value;
  const inner = extractTemplate(props.template);
  if (!el || !inner.trim()) return;
  try {
    const vue = await loadFullVue();
    if (token !== renderToken || !container.value) return;
    const samples = SAMPLE_PROPS[props.behaviorType] ?? SAMPLE_PROPS.alert;
    const fullApp = vue.createApp({ template: inner, props: ALL_PROPS }, samples);
    fullApp.mount(el);
    app = fullApp;
  } catch (failure) {
    if (token === renderToken) error.value = failure instanceof Error ? failure.message : String(failure);
  }
}

watch(
  () => [props.template, props.behaviorType, props.docId] as const,
  () => {
    void renderPreview();
  },
  { immediate: true },
);

onMounted(() => {
  void renderPreview();
});

watch(
  () => props.css,
  (css) => {
    if (!styleElement && container.value) {
      styleElement = document.createElement('style');
      container.value.ownerDocument.head.append(styleElement);
    }
    if (styleElement) styleElement.textContent = css;
  },
  { immediate: true },
);

onBeforeUnmount(() => {
  renderToken += 1;
  dispose();
  styleElement?.remove();
  styleElement = null;
});
</script>

<template>
  <div
    class="min-h-0 flex-1 overflow-auto"
    :data-widget-doc="docId"
  >
    <div
      ref="container"
      class="flex min-h-[280px] items-center justify-center p-[var(--space-4)]"
    ></div>
    <p
      v-if="error"
      role="alert"
      class="m-0 px-[var(--space-4)] pb-[var(--space-4)] text-center text-[length:var(--font-size-sm)] text-[var(--color-danger-hover)]"
    >
      {{ error }}
    </p>
  </div>
</template>
