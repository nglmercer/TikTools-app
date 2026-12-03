<script setup lang="ts">
/**
 * Document-driven widget lifecycle owner — the v2 successor of WidgetHost.
 * Owns the behavior machine, the gateway runtime, preview-mode sample
 * injection and the build-time-gated test hook. Rendering is delegated to
 * OverlayRoot; this component never decides what things look like.
 *
 * Reactivity model: the active behavior instance lives in one shallowRef.
 * `state` is a computed reading instance.state.value — it tracks both the
 * instance replacement and the instance's own state ref, so restarts never
 * leak watchers.
 */
import { computed, onBeforeUnmount, shallowRef, watch } from 'vue';
import type { OverlayDocumentV2 } from './document.ts';
import { behaviorResetsOnDisconnect, behaviorTopics } from './document.ts';
import { createBehavior, type BehaviorInstance } from './behavior/factory.ts';
import { samplesForBehavior } from './samples.ts';
import { createWidgetRuntime, type WidgetRuntime } from '../shared/widget-runtime.ts';
import type { GatewayStatus } from '../shared/gateway-client.ts';
import type { WidgetClock } from '../shared/clock.ts';
import { realClock } from '../shared/clock.ts';
import { LastEventCache } from '../shared/last-events.ts';
import { isWidgetTestHookEnabled } from '../sdk/test-hook.ts';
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
import OverlayRoot from './render/OverlayRoot.vue';

const props = withDefaults(defineProps<{
  document: OverlayDocumentV2;
  mode: 'live' | 'preview';
  /** Preview samples override; defaults to the behavior's own samples. */
  samples?: unknown[];
  debug?: boolean;
  /** Restart trigger: changing it recreates controller + runtime. */
  replayKey?: number;
}>(), { debug: false, replayKey: 0 });

const instance = shallowRef<BehaviorInstance | null>(null);
const status = shallowRef<GatewayStatus>('idle');
const generation = shallowRef(0);

const state = computed(() => instance.value?.state.value ?? null);

let runtime: WidgetRuntime | null = null;
const lastEvents = new LastEventCache();
let sampleTimers: number[] = [];

/** Preview clocks never fire hide timers, so the final sample stays on
 * screen for editing — the same semantics the legacy host used. */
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
  const next = createBehavior(props.document.behavior, props.mode === 'preview' ? previewClock() : realClock);
  instance.value = next;

  if (props.mode === 'preview') {
    const samples = props.samples ?? samplesForBehavior(props.document.behavior);
    samples.forEach((sample, index) => {
      sampleTimers.push(window.setTimeout(() => {
        next.controller.handleEnvelope(sample as DomainEventEnvelope);
      }, 100 + index * 150));
    });
    generation.value += 1;
    return;
  }

  runtime = createWidgetRuntime({
    topics: behaviorTopics(props.document.behavior),
    onEnvelope: (envelope) => {
      lastEvents.record(envelope);
      next.controller.handleEnvelope(envelope);
    },
    onGap: () => {
      if (behaviorResetsOnDisconnect(props.document.behavior)) next.controller.clear();
    },
    onStatus: (nextStatus) => {
      status.value = nextStatus;
      if (behaviorResetsOnDisconnect(props.document.behavior)
        && (nextStatus === 'reconnecting' || nextStatus === 'auth-failed')) {
        next.controller.clear();
      }
    },
  });
  runtime.start();
  generation.value += 1;
}

watch(() => [props.document, props.mode, props.replayKey] as const, start, { immediate: true, deep: false });
onBeforeUnmount(stop);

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
  <OverlayRoot
    v-if="state"
    :key="generation"
    :document="document"
    :state="state"
    :status="status"
    :debug="debug"
  />
</template>
