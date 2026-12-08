<script setup lang="ts">
/**
 * Widget lifecycle owner: runs the behavior machine for the document and
 * feeds its state to the compiled template component as props. The template
 * decides what things look like; this host only decides what exists.
 *
 * Preview mode injects the behavior's sample events with a clock that never
 * fires hide timers, so the final sample stays on screen for editing.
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

const props = defineProps<{
  component: Component;
  behavior: OverlayBehavior;
  docId: string;
  mode: 'live' | 'preview';
  samples?: unknown[];
  debug?: boolean;
}>();

const instance = shallowRef<BehaviorInstance | null>(null);
const status = shallowRef<GatewayStatus>('idle');
const generation = shallowRef(0);

const state = computed(() => instance.value?.state.value ?? null);

let runtime: WidgetRuntime | null = null;
const lastEvents = new LastEventCache();
let sampleTimers: number[] = [];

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

  if (props.mode === 'preview') {
    const samples = props.samples ?? samplesForBehavior(props.behavior);
    samples.forEach((sample, index) => {
      sampleTimers.push(window.setTimeout(() => {
        next.controller.handleEnvelope(sample as DomainEventEnvelope);
      }, 100 + index * 150));
    });
    generation.value += 1;
    return;
  }

  runtime = createWidgetRuntime({
    topics: behaviorTopics(props.behavior),
    onEnvelope: (envelope) => {
      lastEvents.record(envelope);
      next.controller.handleEnvelope(envelope);
    },
    onGap: () => {
      if (behaviorResetsOnDisconnect(props.behavior)) next.controller.clear();
    },
    onStatus: (nextStatus) => {
      status.value = nextStatus;
      if (behaviorResetsOnDisconnect(props.behavior)
        && (nextStatus === 'reconnecting' || nextStatus === 'auth-failed')) {
        next.controller.clear();
      }
    },
  });
  runtime.start();
  generation.value += 1;
}

watch(() => [props.behavior, props.mode] as const, start, { immediate: true, deep: false });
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
  <div class="widget-host" :data-widget-doc="docId">
    <!-- Single-alert behaviors (follow/share/subscribe queues, gift combos) -->
    <component
      :is="component"
      v-if="alertItem"
      :key="`${generation}:${alertItem.key}`"
      v-bind="itemProps(alertItem)"
    />
    <!-- Chat list: the template renders once per message -->
    <template v-else-if="state?.type === 'list'">
      <component
        :is="component"
        v-for="item in listItems"
        :key="item.key"
        v-bind="itemProps(item)"
      />
    </template>
    <!-- Leaderboard (likes): the template renders the whole board once -->
    <component
      :is="component"
      v-else-if="boardState"
      :key="generation"
      :rows="boardState.items.map(boardRow)"
      :degraded="boardState.degraded"
    />
    <!-- Ranking: rows plus totals from the host snapshot -->
    <component
      :is="component"
      v-else-if="state?.type === 'ranking'"
      :key="generation"
      v-bind="rankingProps(rankingSnapshot)"
    />
    <!-- Competition reveal -->
    <component
      :is="component"
      v-else-if="state?.type === 'reveal'"
      :key="generation"
      :winner="revealResult?.winner ?? ''"
    />
  </div>
</template>
