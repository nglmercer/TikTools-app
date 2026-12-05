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
