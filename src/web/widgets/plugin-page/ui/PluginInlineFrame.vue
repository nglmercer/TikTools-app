<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, useTemplateRef, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import {
  PluginWebviewHost,
  type BrokerBackend,
  type BrokerEvent,
  type BrokerResponse,
} from '@/entities/plugin/api/plugin-webview-host.ts';
import { useLocaleStore } from '@/shared/i18n/locale-store.ts';
import BaseEmptyState from '@/shared/ui/empty-state/BaseEmptyState.vue';

const localeStore = useLocaleStore();
const { t } = useI18n();

/**
 * Watches host-emitted topics for plugin frames. `host.locale` follows the
 * frontend locale store; `host.theme` observes the document theme attribute
 * so frames track the host even though the desktop app is dark-only today.
 */
function watchHost(topic: string, listener: (data: unknown) => void): () => void {
  if (topic === 'host.locale') {
    return watch(
      () => localeStore.locale,
      (next) => listener(next),
    );
  }
  if (topic === 'host.theme') {
    const observer = new MutationObserver(() => {
      listener(document.documentElement.dataset.theme ?? 'dark');
    });
    observer.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });
    return () => observer.disconnect();
  }
  // Other host topics (tour starts) are pushed, never watched: the
  // subscription only registers the topic so pushEvent delivers it.
  return () => undefined;
}

const props = defineProps<{
  pluginId: string;
  src: string;
  backend: BrokerBackend;
  subscribeTopic?: (topic: string, listener: (data: unknown) => void) => () => void;
}>();

const frame = useTemplateRef('frame');
const loading = ref(true);
let host: PluginWebviewHost | null = null;

function disposeHost(): void {
  host?.dispose();
  host = null;
}

function mountHost(): void {
  disposeHost();
  const element = frame.value;
  if (!element) return;
  host = new PluginWebviewHost(element.contentWindow, {
    pluginId: props.pluginId,
    backend: props.backend,
    postToFrame: (envelope: BrokerResponse | BrokerEvent) => element.contentWindow?.postMessage(envelope, '*'),
    subscribeTopic: props.subscribeTopic,
    watchHost,
  });
}

function onMessage(event: MessageEvent): void {
  if (!host || event.source !== (frame.value?.contentWindow ?? null)) return;
  void host.handleFrameMessage(event.data, event.source);
}

function onFrameLoad(): void {
  loading.value = false;
}

watch([() => props.src, () => props.pluginId, () => props.backend], () => {
  loading.value = true;
  mountHost();
});

onMounted(() => {
  window.addEventListener('message', onMessage);
  mountHost();
});

onBeforeUnmount(() => {
  window.removeEventListener('message', onMessage);
  disposeHost();
});
</script>

<template>
  <BaseEmptyState
    v-if="loading"
    :title="t('plugins.page.loading')"
  />
  <iframe
    v-show="!loading"
    ref="frame"
    class="plugin-frame"
    :title="pluginId"
    :src="src"
    sandbox="allow-scripts allow-forms allow-popups allow-top-navigation-to-custom-protocols"
    referrerpolicy="no-referrer"
    @load="onFrameLoad"
  />
</template>
