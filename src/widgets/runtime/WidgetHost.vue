<script setup lang="ts">
/**
 * Widget lifecycle owner: runs the behavior machine for the document and
 * feeds its state to the compiled template component as props.
 *
 * Boot order is security-relevant: the behavior machine and the gateway
 * stream start first (credentials are captured from the fragment at
 * runtime construction), the fragment is then stripped, the in-page
 * event bridge (`window.__tiktools`) is installed, and only then is the
 * compiled template module imported. Template code therefore never sees
 * a token in the URL and never needs one: same-origin pages authenticate
 * by Origin at the gateway handshake.
 *
 * Every envelope is also re-dispatched as a `tiktools:event`
 * CustomEvent and to `window.__tiktools.on(filter, handler)` listeners,
 * so future scripted templates can react without any network access.
 */
import { computed, onBeforeUnmount, shallowRef, watch, type Component } from 'vue';
import { behaviorResetsOnDisconnect, behaviorTopics, type OverlayBehavior, type OverlayItemState } from './document.ts';
import { createBehavior, type BehaviorInstance } from './behavior/factory.ts';
import { samplesForBehavior } from './samples.ts';
import { createWidgetRuntime, type WidgetRuntime } from '../shared/widget-runtime.ts';
import type { GatewayStatus } from '../shared/gateway-client.ts';
import type { WidgetClock } from '../shared/clock.ts';
import { realClock } from '../shared/clock.ts';
import { LastEventCache } from '../shared/last-events.ts';
import { createLogger } from '../shared/logger.ts';
import { isWidgetTestHookEnabled } from './test-hook.ts';
import {
  makeTestChatEnvelope,
  makeTestEnvelopeFor,
  makeTestFollowEnvelope,
  makeTestGiftCombo,
  makeTestGiftEnvelope,
  makeTestShareEnvelope,
  makeTestSubscribeEnvelope,
  mountWidgetTestHook,
  type TestChatOverrides,
  type TestFollowOverrides,
  type TestGiftOverrides,
  type TestShareOverrides,
  type TestSubscribeOverrides,
} from '../shared/test-events.ts';
import type { DomainEventEnvelope } from '../shared/event-types.ts';
import type { RankingSnapshot } from '../shared/ranking-controller.ts';

const log = createLogger('widget-host');

export interface TikToolsBridgeDetail {
  topic: string;
  data: unknown;
}

export interface TikToolsBridge {
  on: (filter: string, handler: (detail: TikToolsBridgeDetail) => void) => () => void;
  ready: Promise<void>;
}

declare global {
  interface Window {
    __tiktools?: TikToolsBridge;
  }
}

const props = defineProps<{
  componentUrl: string;
  behavior: OverlayBehavior;
  docId: string;
  mode: 'live' | 'preview';
  samples?: unknown[];
  debug?: boolean;
}>();

const instance = shallowRef<BehaviorInstance | null>(null);
const status = shallowRef<GatewayStatus>('idle');
const generation = shallowRef(0);
const loadedComponent = shallowRef<Component | null>(null);
const loadError = shallowRef('');

const state = computed(() => instance.value?.state.value ?? null);

let runtime: WidgetRuntime | null = null;
const lastEvents = new LastEventCache();
let sampleTimers: number[] = [];

type BridgeListener = { filter: string; handler: (detail: TikToolsBridgeDetail) => void };
const bridgeListeners = new Set<BridgeListener>();
let bridgeReadyResolve: (() => void) | null = null;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function eventTypeOf(detail: TikToolsBridgeDetail): string | undefined {
  if (!isRecord(detail.data)) return undefined;
  if (typeof detail.data.eventType === 'string') return detail.data.eventType;
  const payload = detail.data.event;
  return isRecord(payload) && typeof payload.type === 'string' ? payload.type : undefined;
}

function dispatchBridge(topic: string, data: unknown): void {
  const detail: TikToolsBridgeDetail = { topic, data };
  if (typeof window !== 'undefined') {
    window.dispatchEvent(new CustomEvent('tiktools:event', { detail }));
  }
  const eventType = eventTypeOf(detail);
  for (const listener of bridgeListeners) {
    if (listener.filter === '*' || listener.filter === topic || (eventType !== undefined && listener.filter === eventType)) {
      try {
        listener.handler(detail);
      } catch (error) {
        log.warn('bridge handler threw', error);
      }
    }
  }
}

function installBridge(): void {
  if (typeof window === 'undefined' || window.__tiktools) return;
  const ready = new Promise<void>((resolve) => {
    bridgeReadyResolve = resolve;
  });
  window.__tiktools = {
    ready,
    on: (filter, handler) => {
      const entry: BridgeListener = { filter, handler };
      bridgeListeners.add(entry);
      return () => {
        bridgeListeners.delete(entry);
      };
    },
  };
}

function stripFragment(): void {
  if (typeof window === 'undefined') return;
  window.history.replaceState(null, '', `${window.location.pathname}${window.location.search}`);
}

async function loadComponent(): Promise<void> {
  try {
    const loaded = await import(/* @vite-ignore */ props.componentUrl) as { default?: Component };
    if (loaded.default) loadedComponent.value = loaded.default;
    else loadError.value = 'compiled template did not export a component';
  } catch (failure) {
    loadError.value = failure instanceof Error ? failure.message : String(failure);
  }
}

function previewClock(): WidgetClock {
  return {
    setTimeout: () => 0,
    clearTimeout: () => {},
    now: () => Date.now(),
  };
}

function clearSampleTimers(): void {
  for (const timer of sampleTimers) window.clearTimeout(timer);
  sampleTimers = [];
}

function stop(): void {
  clearSampleTimers();
  instance.value?.controller.dispose();
  instance.value = null;
  runtime?.stop();
  runtime = null;
}

function start(): void {
  stop();
  const next = createBehavior(props.behavior, props.mode === 'preview' ? previewClock() : realClock);
  instance.value = next;
  installBridge();

  runtime = createWidgetRuntime({
    docId: props.docId,
    topics: behaviorTopics(props.behavior),
    onEnvelope: (envelope) => {
      lastEvents.record(envelope);
      dispatchBridge(envelope.topic, envelope.data);
      next.controller.handleEnvelope(envelope);
    },
    onGap: (gap) => {
      dispatchBridge('event.gap', gap);
      if (behaviorResetsOnDisconnect(props.behavior)) next.controller.clear();
    },
    onStatus: (nextStatus) => {
      status.value = nextStatus;
      if (nextStatus === 'connected') {
        bridgeReadyResolve?.();
        bridgeReadyResolve = null;
      }
      if (behaviorResetsOnDisconnect(props.behavior)
        && (nextStatus === 'reconnecting' || nextStatus === 'auth-failed')) {
        next.controller.clear();
      }
    },
  });

  if (props.mode === 'preview') {
    const samples = props.samples ?? samplesForBehavior(props.behavior);
    samples.forEach((sample, index) => {
      sampleTimers.push(window.setTimeout(() => {
        next.controller.handleEnvelope(sample as DomainEventEnvelope);
      }, 100 + index * 150));
    });
    generation.value += 1;
    stripFragment();
    void loadComponent();
    return;
  }

  runtime.start();
  stripFragment();
  void loadComponent();
  generation.value += 1;
}

watch(() => [props.behavior, props.mode, props.componentUrl] as const, start, { immediate: true, deep: false });
onBeforeUnmount(stop);

/** Props for one alert/chat item — the template contract for those behaviors. */
function itemProps(item: OverlayItemState): Record<string, unknown> {
  return {
    name: item.displayName,
    username: item.uniqueId,
    avatarUrl: item.avatarUrl ?? '',
    message: item.text ?? '',
    gift: item.giftName ?? '',
    count: item.count ?? 0,
    diamonds: item.totalDiamonds ?? 0,
    giftIconUrl: item.giftIconUrl ?? '',
    streaking: item.streaking ?? false,
    emoteOnly: item.emoteOnly ?? false,
    emotes: item.emotes ?? [],
  };
}

function boardRow(item: OverlayItemState): Record<string, unknown> {
  return {
    rank: item.rank ?? 0,
    name: item.displayName,
    username: item.uniqueId,
    avatarUrl: item.avatarUrl ?? '',
    count: item.count ?? 0,
    score: item.score ?? 0,
  };
}

function rankingProps(snapshot: RankingSnapshot | null): Record<string, unknown> {
  const entries = snapshot?.entries ?? [];
  const total = snapshot?.totalScore ?? 0;
  return {
    total,
    paused: snapshot?.paused ?? false,
    rows: entries.map((entry) => ({
      rank: entry.rank,
      label: entry.label,
      score: entry.score,
      percent: total > 0 ? `${(entry.score / total * 100).toFixed(1)}%` : '0.0%',
      avatarUrl: entry.avatarUrl ?? entry.iconUrl ?? '',
      iconUrl: entry.iconUrl ?? '',
    })),
  };
}

const alertItem = computed(() => state.value?.type === 'alerts' ? state.value.current : null);
const listItems = computed(() => state.value?.type === 'list' ? state.value.items : []);
const boardState = computed(() => state.value?.type === 'board' ? state.value : null);
const rankingSnapshot = computed(() => state.value?.type === 'ranking' ? state.value.snapshot : null);
const revealResult = computed(() => state.value?.type === 'reveal' ? state.value.result : null);

/** Build-time-gated synthetic event hook — never enabled by runtime input. */
if (isWidgetTestHookEnabled()) {
  const inject = (envelope: DomainEventEnvelope) => {
    dispatchBridge(envelope.topic, envelope.data);
    instance.value?.controller.handleEnvelope(envelope);
  };
  mountWidgetTestHook({
    emitEnvelope: inject,
    emitTestFollow: (overrides?: TestFollowOverrides) => inject(makeTestFollowEnvelope(overrides)),
    emitTestGift: (overrides?: TestGiftOverrides) => inject(makeTestGiftEnvelope(overrides)),
    emitTestGiftCombo: (count: number, overrides?: TestGiftOverrides) => {
      for (const envelope of makeTestGiftCombo(count, overrides)) inject(envelope);
    },
    emitTestChat: (overrides?: TestChatOverrides) => inject(makeTestChatEnvelope(overrides)),
    emitTestShare: (overrides?: TestShareOverrides) => inject(makeTestShareEnvelope(overrides)),
    emitTestSubscribe: (overrides?: TestSubscribeOverrides) => inject(makeTestSubscribeEnvelope(overrides)),
    emitSample: (type: string, overrides) => inject(makeTestEnvelopeFor(type, overrides)),
    emitLast: (type: string) => {
      const replay = lastEvents.replay(type);
      if (!replay) return false;
      inject(replay);
      return true;
    },
    lastEventTypes: () => lastEvents.types,
    connectionStatus: () => status.value,
  });
}
</script>

<template>
  <div
    class="widget-host"
    :data-widget-doc="docId"
  >
    <p
      v-if="loadError && !loadedComponent"
      role="alert"
    >
      {{ loadError }}
    </p>
    <!-- Single-alert behaviors (follow/share/subscribe queues, gift combos) -->
    <component
      :is="loadedComponent"
      v-if="loadedComponent && alertItem"
      :key="`${generation}:${alertItem.key}`"
      v-bind="itemProps(alertItem)"
    />
    <!-- Chat list: the template renders once per message -->
    <template v-else-if="loadedComponent && state?.type === 'list'">
      <component
        :is="loadedComponent"
        v-for="item in listItems"
        :key="item.key"
        v-bind="itemProps(item)"
      />
    </template>
    <!-- Leaderboard (likes): the template renders the whole board once -->
    <component
      :is="loadedComponent"
      v-else-if="loadedComponent && boardState"
      :key="generation"
      :rows="boardState.items.map(boardRow)"
      :degraded="boardState.degraded"
    />
    <!-- Ranking: rows plus totals from the host snapshot -->
    <component
      :is="loadedComponent"
      v-else-if="loadedComponent && state?.type === 'ranking'"
      :key="generation"
      v-bind="rankingProps(rankingSnapshot)"
    />
    <!-- Competition reveal -->
    <component
      :is="loadedComponent"
      v-else-if="loadedComponent && state?.type === 'reveal'"
      :key="generation"
      :winner="revealResult?.winner ?? ''"
    />
  </div>
</template>
