import { storeToRefs } from 'pinia';
import { onMounted, onUnmounted, ref, watch } from 'vue';
import { mergePluginNavigationPages, parsePluginNavId } from '../../../automation/plugins/declarative.ts';
import { useAutomationStore } from '@/entities/automation/model/automation-store.ts';
import { definitionJournal } from '@/entities/automation/model/definition-journal.ts';
import { useConnectionStore } from '@/entities/connection/model/connection-store.ts';
import { useCapabilityStore } from '@/entities/runtime/model/capabilities-store.ts';
import { filterEvents } from '@/entities/live-event/lib/event-filter.ts';
import { emoteImageFailureCount } from '@/entities/live-event/lib/emote-failures.ts';
import { useLiveFeedStore } from '@/entities/live-event/model/live-feed-store.ts';
import { useDiscoveryStore } from '@/entities/live-room/model/discovery-store.ts';
import { pluginHostDiagnostics } from '@/entities/plugin/api/plugin-webview-host.ts';
import { usePluginsStore } from '@/entities/plugin/model/plugins-store.ts';
import { usePointsStore } from '@/entities/points/model/points-store.ts';
import { useProcessorsStore } from '@/entities/processor/model/processors-store.ts';
import { useRuleProfilesStore } from '@/entities/rule-template/model/rule-profiles-store.ts';
import { libraryJournal } from '@/entities/rule-template/model/library-journal.ts';
import { adoptionJournal } from '@/features/review-automation-proposal/model/adoption-journal.ts';
import { approvalJournal } from '@/features/review-automation-approval/model/approval-journal.ts';
import { useAppUpdaterStore } from '@/features/app-updater/model/updater-store.ts';
import { useGlobalsStore } from '@/entities/runtime-global/model/globals-store.ts';
import { errorMessage, type ControlClient } from '@/shared/api/control-client.ts';
import { useControlClient } from '@/shared/api/use-control-client.ts';
import { recoverOwnerJournalsOnReconnect } from '@/shared/api/owner-journal-reconnect.ts';
import { useNavigationStore } from '@/shared/model/navigation-store.ts';
import type { AppTab } from '@/types.ts';

const FRAME_SAMPLES = 240;
// One desktop host per app session; per-host contexts arrive with remote control.
const LOCAL_HOST_CONTEXT = 'local-host';

type ControlDiagnostics = NonNullable<ReturnType<NonNullable<ControlClient['diagnostics']>>>;
type LiveDiagnostics = ReturnType<ReturnType<typeof useLiveFeedStore>['diagnostics']>;
type PluginHostDiagnostics = ReturnType<typeof pluginHostDiagnostics>;
type MonitorStatus = ReturnType<typeof useConnectionStore>['monitorStatus'];

/** Payload published on `window.__tiktools_frontend_diagnostics__` in dev/diagnostics builds. */
export interface AppDiagnostics {
  matchingFeedEvents: number;
  emoteImageFailures: number;
  liveMonitor: MonitorStatus;
  renderedFeedRows: number;
  frameCallbacks: number;
  frameIntervalSamples: number;
  frameIntervalP95Ms: number | null;
  frameIntervalP99Ms: number | null;
  pageVisibility: DocumentVisibilityState;
  domNodes: number;
  imageCount: number;
  loadedImages: number;
  imagePixelBytesEstimate: number;
  control: ControlDiagnostics;
  live: LiveDiagnostics;
  ownedTimers: number;
  pluginHosts: PluginHostDiagnostics;
  iframeCount: number;
  jsHeapBytes: number | null;
}

/** Benchmark hooks published next to the diagnostics payload; e2e drives tabs and image loading through them. */
export interface AppBenchmarkControls {
  setTab(tab: AppTab): void;
  setImagesEnabled(enabled: boolean): void;
  setRenderLimit(limit: number): void;
}

declare global {
  interface Window {
    /** Published by the app runtime while a root is mounted (dev/diagnostics builds). */
    __tiktools_frontend_diagnostics__(): AppDiagnostics;
    /** Installed together with the diagnostics payload. */
    __tiktools_benchmark_controls__: AppBenchmarkControls;
  }
}

export function useAppRuntime() {
  const control = useControlClient();
  const navigation = useNavigationStore();
  const { activeTab } = storeToRefs(navigation);
  const live = useLiveFeedStore();
  const points = usePointsStore();
  const automation = useAutomationStore();
  const connection = useConnectionStore();
  const capabilities = useCapabilityStore();
  const plugins = usePluginsStore();
  const processors = useProcessorsStore();
  const globals = useGlobalsStore();
  const profiles = useRuleProfilesStore();
  const discovery = useDiscoveryStore();
  const appUpdater = useAppUpdaterStore();
  const stopJournalRecovery = recoverOwnerJournalsOnReconnect(control, [
    definitionJournal(control), libraryJournal(control), adoptionJournal(control), approvalJournal(control),
  ]);
  const { events, autoScroll, filter, searchQuery } = storeToRefs(live);

  let disposed = false;
  let presentationMounted = false;
  let resyncInFlight = false;
  let resyncAgain = false;

  function resync(): void {
    if (disposed) return;
    if (resyncInFlight) {
      resyncAgain = true;
      return;
    }
    resyncInFlight = true;
    resyncAgain = false;
    void Promise.allSettled([
      capabilities.refresh(LOCAL_HOST_CONTEXT),
      processors.refresh(),
      connection.refreshStatus(),
      connection.refreshMonitor(),
      points.refresh(),
      connection.refreshCreators(),
      automation.refresh(),
      live.refresh(),
      globals.load(),
      profiles.loadProfiles(),
    ]).finally(() => {
      resyncInFlight = false;
      if (resyncAgain) resync();
    });
  }
  const offGap = control.onGap(resync);

  watch([events, autoScroll, activeTab, filter, searchQuery], () => {
    if (activeTab.value === 'feed' && autoScroll.value) live.scrollToBottom();
  });

  watch(
    () => [automation.pluginPages, automation.pluginUis, activeTab.value] as const,
    ([pages, uis, tab]) => {
      const parsed = parsePluginNavId(tab);
      if (
        parsed &&
        !mergePluginNavigationPages(pages, uis).some(
          (page) => page.pluginId === parsed.pluginId && page.id === parsed.pageId,
        )
      ) {
        navigation.open('plugins');
      }
    },
  );

  const pageVisible = ref(document.visibilityState !== 'hidden');
  const hostVisible = ref(true);
  const offHostVisibility = control.onTopic<{ visible: boolean }>('ui.host.visibility', (data) => {
    if (typeof data.visible === 'boolean') hostVisible.value = data.visible;
  });

  // Visibility/tab gating retired: rendering is cheap on the native shell,
  // so streams stay active always. Pausing them skipped live events purely
  // to save CPU, which users experience as missing chat history.
  function applyPresentation(_visible: boolean, _tab: AppTab): void {
    live.setPresentationActive(true);
    points.setPresentationActive(true);
    automation.setPresentationActive(true);
  }

  function updatePresentation(): void {
    const visible = pageVisible.value && hostVisible.value;
    const tab = activeTab.value;
    applyPresentation(visible, tab);
    if (!presentationMounted || disposed) return;
    const feed = tab === 'feed';
    void control
      .setPresentation?.({ visible: true, feed: true, points: true, behavior: true })
      .catch((failure: unknown) => {
        if (disposed || (failure instanceof Error && 'code' in failure && failure.code === 'stale')) return;
        console.warn(`presentation handshake failed: ${errorMessage(failure)}`);
      });
    if (visible && (feed || tab === 'points')) void points.refresh();
    if (visible && tab === 'behavior') void automation.refresh();
  }

  function onVisibilityChange(): void {
    pageVisible.value = document.visibilityState !== 'hidden';
  }

  watch([activeTab, pageVisible, hostVisible], updatePresentation, { flush: 'sync' });
  applyPresentation(pageVisible.value, activeTab.value);

  const diagnosticsEnabled = import.meta.env?.DEV || import.meta.env?.VITE_TIKTOOLS_DIAGNOSTICS === '1';
  const frameIntervals: number[] = [];
  let diagnosticFrame = 0;
  let lastFrame: number | null = null;
  let measuredFrames = 0;

  function measureFrame(at: number): void {
    if (disposed) return;
    if (lastFrame !== null) {
      frameIntervals.push(at - lastFrame);
      if (frameIntervals.length > FRAME_SAMPLES) frameIntervals.shift();
    }
    lastFrame = at;
    measuredFrames += 1;
    diagnosticFrame = requestAnimationFrame(measureFrame);
  }

  watch(
    [pageVisible, hostVisible],
    () => {
      if (!diagnosticsEnabled || typeof requestAnimationFrame !== 'function') return;
      cancelAnimationFrame(diagnosticFrame);
      diagnosticFrame = 0;
      lastFrame = null;
      if (pageVisible.value && hostVisible.value) diagnosticFrame = requestAnimationFrame(measureFrame);
    },
    { immediate: true },
  );

  function diagnostics(): AppDiagnostics {
    const memory = (performance as Performance & { memory?: { usedJSHeapSize?: number } }).memory;
    const images = Array.from(document.images);
    const intervals = [...frameIntervals].sort((left, right) => left - right);
    const percentile = (quantile: number): number | null =>
      intervals.length > 0 ? (intervals[Math.min(intervals.length - 1, Math.floor(intervals.length * quantile))] ?? null) : null;
    return {
      matchingFeedEvents: filterEvents(events.value, filter.value, searchQuery.value).length,
      emoteImageFailures: emoteImageFailureCount(),
      liveMonitor: connection.monitorStatus,
      renderedFeedRows: document.querySelectorAll('.event-row').length,
      frameCallbacks: measuredFrames,
      frameIntervalSamples: intervals.length,
      frameIntervalP95Ms: percentile(0.95),
      frameIntervalP99Ms: percentile(0.99),
      pageVisibility: document.visibilityState,
      domNodes: document.querySelectorAll('*').length,
      imageCount: images.length,
      loadedImages: images.filter((image) => image.complete && image.naturalWidth > 0).length,
      imagePixelBytesEstimate: images.reduce((sum, image) => sum + image.naturalWidth * image.naturalHeight * 4, 0),
      control: control.diagnostics?.() ?? { pending: 0, capacity: 0, overloaded: 0 },
      live: live.diagnostics(),
      ownedTimers: plugins.diagnostics().timers + automation.diagnostics().timers + live.diagnostics().timers,
      pluginHosts: pluginHostDiagnostics(),
      iframeCount: document.querySelectorAll('iframe').length,
      jsHeapBytes: memory?.usedJSHeapSize ?? null,
    };
  }

  const benchmarkControls: AppBenchmarkControls = {
    setTab: (tab: AppTab) => navigation.open(tab),
    setImagesEnabled: (enabled: boolean) => {
      live.imagesEnabled = enabled;
    },
    setRenderLimit: (limit: number) => {
      live.renderLimit = Math.max(50, Math.min(300, Math.floor(limit)));
    },
  };
  if (diagnosticsEnabled) {
    window.__tiktools_frontend_diagnostics__ = diagnostics;
    window.__tiktools_benchmark_controls__ = benchmarkControls;
  }

  onMounted(() => {
    control.attach();
    void appUpdater.initialize();
    void capabilities.refresh(LOCAL_HOST_CONTEXT).catch(() => false);
    presentationMounted = true;
    document.addEventListener('visibilitychange', onVisibilityChange);
    updatePresentation();
    void connection.refreshStatus();
    void connection.refreshMonitor();
    if (activeTab.value !== 'feed' && activeTab.value !== 'points') void points.refresh();
    void connection.refreshCreators();
    if (activeTab.value !== 'behavior') void automation.refresh();
    void live.refresh();
    void processors.refresh();
    void globals.load();
    void profiles.loadProfiles();
  });

  onUnmounted(() => {
    presentationMounted = false;
    disposed = true;
    stopJournalRecovery();
    offGap();
    offHostVisibility();
    document.removeEventListener('visibilitychange', onVisibilityChange);
    void control.setPresentation?.({ visible: false, feed: false, points: false, behavior: false }).catch(() => {});
    if (diagnosticFrame !== 0) cancelAnimationFrame(diagnosticFrame);
    frameIntervals.length = 0;
    if (window.__tiktools_frontend_diagnostics__ === diagnostics) Reflect.deleteProperty(window, '__tiktools_frontend_diagnostics__');
    if (window.__tiktools_benchmark_controls__ === benchmarkControls) Reflect.deleteProperty(window, '__tiktools_benchmark_controls__');
    plugins.dispose();
    automation.dispose();
    connection.dispose();
    discovery.dispose();
    live.dispose();
    points.dispose();
    control.detach();
  });
}
