<script setup lang="ts">
/**
 * Behavior-state switch: renders the running behavior machine's unified
 * state through the document's elements and style. One stage hosts
 * everything; the behavior decides what exists inside.
 *
 * - alerts (alert-queue, gift-combo): zero/one card with out-in transitions
 * - list (chat): bounded TransitionGroup of cards, bottom-anchored
 * - board (likes): one card holding ranked rows, integrity/empty states
 * - ranking/reveal: closed host-snapshot chart/wheel renderers
 * - static: persistent surface with sticky field values
 *
 * Canvas layout positions elements absolutely; card layout flows them.
 * Alert behaviors in canvas mode show/hide the whole canvas as a unit.
 */
import { computed } from 'vue';
import type { OverlayDocumentV2, OverlayItemState } from '../document.ts';
import type { BehaviorState } from '../behavior/factory.ts';
import type { GatewayStatus } from '../../shared/gateway-client.ts';
import { styleVariables } from '../../sdk/template.ts';
import WidgetStage from '../../sdk/WidgetStage.vue';
import OverlayItemCard from './OverlayItemCard.vue';
import OverlayCanvas from './OverlayCanvas.vue';
import RankingChart from './RankingChart.vue';
import RevealWheel from './RevealWheel.vue';
import WidgetLayerStack from '../../sdk/WidgetLayerStack.vue';
import '../../sdk/utility.generated.css';
import { elementsToLayers, itemToTextEvent, stackVariant } from './element-adapter.ts';

const props = defineProps<{
  document: OverlayDocumentV2;
  state: BehaviorState;
  status: GatewayStatus;
  debug: boolean;
}>();

const variables = computed(() => styleVariables(props.document.style));
const isCanvas = computed(() => props.document.layout.mode === 'canvas');
const anchor = computed(() => props.document.layout.mode === 'card' ? (props.document.layout.anchor ?? 'center') : 'center');
const variant = computed(() => stackVariant(props.document.kind));

const motionDurations = computed(() => {
  const motion = props.document.style.motion;
  return {
    enter: motion?.enterMs ?? 400,
    leave: motion?.exitMs ?? 400,
  };
});

const alertItem = computed(() => props.state.type === 'alerts' ? props.state.current : null);
const listItems = computed(() => props.state.type === 'list' ? props.state.items : []);
const boardItems = computed(() => props.state.type === 'board' ? props.state.items : []);
const boardDegraded = computed(() => props.state.type === 'board' ? props.state.degraded : false);
const stickyValues = computed(() => props.state.type === 'static' ? props.state.values : {});

const rankingSnapshot = computed(() => props.state.type === 'ranking' ? props.state.snapshot : null);
const revealResult = computed(() => props.state.type === 'reveal' ? props.state.result : null);
const rankingBehavior = computed(() => props.document.behavior.type === 'ranking' ? props.document.behavior : null);

/** Board title comes from the title-field element; rows use the rest. */
const titleElement = computed(() => props.document.elements.find((element) => element.type === 'text' && element.field === 'title'));
const rowElements = computed(() => props.document.elements.filter((element) => element !== titleElement.value));
const rowLayers = computed(() => elementsToLayers(rowElements.value));

function rowEvent(item: OverlayItemState) {
  return itemToTextEvent(item);
}

/** Static card pseudo-item: identity fields come from the sticky values. */
const staticItem = computed<OverlayItemState>(() => ({
  key: 'static',
  displayName: stickyValues.value['viewer.name'] ?? '',
  uniqueId: stickyValues.value['viewer.handle'] ?? '',
  avatarUrl: null,
}));

/** Canvas visibility: static surfaces are permanent; alert behaviors show
 * the canvas only while an item is live. */
const canvasVisible = computed(() => {
  if (props.state.type === 'static') return true;
  if (props.state.type === 'alerts') return alertItem.value !== null;
  return true;
});

const rankingTitle = computed(() => {
  const element = titleElement.value;
  return element && element.type === 'text' ? element.text : 'Ranking';
});
</script>

<template>
  <div class="overlay-root widget-host" :style="variables" :data-widget="document.kind">
    <WidgetStage :align="anchor" :status="status" :debug="debug">
      <!-- Closed host-snapshot renderers -->
      <RankingChart
        v-if="state.type === 'ranking' && rankingBehavior"
        :snapshot="rankingSnapshot"
        :visualization="rankingBehavior.visualization"
        :title="rankingTitle"
        :show-labels="rankingBehavior.showLabels"
        :show-percentages="rankingBehavior.showPercentages"
        :show-legend="rankingBehavior.showLegend"
      />
      <RevealWheel v-else-if="state.type === 'reveal'" :result="revealResult" />

      <!-- Canvas layout: positioned elements, visibility driven by behavior -->
      <Transition v-else-if="isCanvas" name="overlay-alert" :duration="motionDurations">
        <OverlayCanvas
          v-if="canvasVisible"
          :document="document"
          :item="alertItem ?? (state.type === 'static' ? staticItem : null)"
          :sticky-values="stickyValues"
        />
      </Transition>

      <!-- Single-alert behaviors: alert queue and gift combos -->
      <Transition
        v-else-if="state.type === 'alerts'"
        name="overlay-alert"
        mode="out-in"
        :duration="motionDurations"
      >
        <OverlayItemCard
          v-if="alertItem"
          :key="alertItem.key"
          :document="document"
          :item="alertItem"
        />
      </Transition>

      <!-- Chat list: bounded append-only cards -->
      <TransitionGroup v-else-if="state.type === 'list'" name="overlay-list" tag="div" class="overlay-list">
        <OverlayItemCard
          v-for="item in listItems"
          :key="item.key"
          :document="document"
          :item="item"
        />
      </TransitionGroup>

      <!-- Leaderboard: one card with title, notes and ranked rows -->
      <div v-else-if="state.type === 'board'" class="overlay-board overlay-item-card">
        <div v-if="titleElement && titleElement.type === 'text'" class="overlay-board-title">
          {{ titleElement.text }}
        </div>
        <p v-if="boardDegraded" class="overlay-board-note">Ranking incomplete</p>
        <p v-if="!boardItems.length" class="overlay-board-note">No likes yet</p>
        <TransitionGroup v-else name="overlay-list" tag="ol" class="overlay-board-rows">
          <li v-for="item in boardItems" :key="item.key" class="overlay-board-row">
            <span class="overlay-board-rank">{{ item.rank }}</span>
            <WidgetLayerStack
              :layers="rowLayers"
              :event="rowEvent(item)"
              :variant="variant"
              :avatar-url="item.avatarUrl ?? undefined"
            />
          </li>
        </TransitionGroup>
      </div>

      <!-- Static card: persistent surface with sticky values -->
      <OverlayItemCard
        v-else-if="state.type === 'static'"
        :document="document"
        :item="staticItem"
      />
    </WidgetStage>
  </div>
</template>

<style>
.overlay-root { width: 100%; height: 100%; }
.overlay-list { display: flex; flex-direction: column; gap: 8px; width: 100%; align-items: center; }
.overlay-board-rows { list-style: none; margin: 0; padding: 0; display: grid; gap: 6px; width: 100%; }
.overlay-board-row { display: flex; align-items: center; gap: 10px; }
.overlay-board-rank { font-weight: 700; min-width: 24px; color: var(--widget-accent, #fb7185); font-variant-numeric: tabular-nums; }
.overlay-board-note { color: #a1a1aa; margin: 8px 0; }
.overlay-board-title {
  color: var(--widget-badge-color, var(--widget-accent, #fb7185));
  font-size: var(--widget-badge-size, 13px);
  font-weight: var(--widget-badge-weight, 700);
  letter-spacing: var(--widget-badge-spacing, 0.08em);
  text-transform: uppercase;
  margin-bottom: 8px;
}

/* Alert transitions: driven entirely by the motion CSS variables so the
   portable design system controls preset, duration and easing. */
.overlay-alert-enter-active {
  transition: opacity var(--widget-motion-enter-duration, 400ms) var(--widget-motion-enter-easing, cubic-bezier(0.2, 0.9, 0.25, 1.2)),
    transform var(--widget-motion-enter-duration, 400ms) var(--widget-motion-enter-easing, cubic-bezier(0.2, 0.9, 0.25, 1.2));
}
.overlay-alert-leave-active {
  transition: opacity var(--widget-motion-exit-duration, 400ms) var(--widget-motion-exit-easing, ease-in),
    transform var(--widget-motion-exit-duration, 400ms) var(--widget-motion-exit-easing, ease-in);
}
.overlay-alert-enter-from { opacity: 0; transform: var(--widget-motion-enter-transform, translateY(18px) scale(0.98)); }
.overlay-alert-leave-to { opacity: 0; transform: var(--widget-motion-exit-transform, translateY(10px) scale(0.98)); }

.overlay-list-enter-active, .overlay-list-leave-active, .overlay-list-move {
  transition: opacity var(--widget-motion-enter-duration, 260ms) var(--widget-motion-enter-easing, ease-out),
    transform var(--widget-motion-enter-duration, 260ms) var(--widget-motion-enter-easing, ease-out);
}
.overlay-list-enter-from { opacity: 0; transform: var(--widget-motion-enter-transform, translateY(12px)); }
.overlay-list-leave-to { opacity: 0; transform: translateY(6px); }

@media (prefers-reduced-motion: reduce) {
  .overlay-alert-enter-active, .overlay-alert-leave-active,
  .overlay-list-enter-active, .overlay-list-leave-active, .overlay-list-move {
    transition-duration: 120ms !important;
  }
  .overlay-alert-enter-from, .overlay-alert-leave-to,
  .overlay-list-enter-from, .overlay-list-leave-to { transform: none; }
}
</style>
