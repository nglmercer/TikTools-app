<script setup lang="ts" generic="T extends string | number">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, useId, watch } from 'vue';
import { enter } from '@/shared/lib/motion.ts';
import { firstEnabledIndex, lastEnabledIndex, stepEnabledIndex } from '@/shared/lib/list-navigation.ts';
import type { TabOption } from './tab-types.ts';

const props = defineProps<{
  tabs: readonly TabOption<T>[];
  /** Accessible name of the tab list, when the surrounding heading does not already name it. */
  label?: string;
  collapseUnselectedLabels?: boolean;
  /**
   * Render the tab list after the #bar slot content instead of before it —
   * for headers that merge navigation and controls into a single row with
   * the tabs closing the line.
   */
  listEnd?: boolean;
}>();

const model = defineModel<T>({ required: true });
const id = useId();
const tabElements = ref<HTMLElement[]>([]);

const selectedIndex = computed(() => props.tabs.findIndex((tab) => tab.value === model.value));
const tabId = (index: number): string => `${id}-tab-${index}`;
const panelId = `${id}-panel`;

// The accent line under the selected tab is one element that slides between tabs, so a change reads as movement.
const listElement = ref<HTMLElement | null>(null);
const panelElement = ref<HTMLElement | null>(null);
const indicator = ref<{ x: number; y: number; width: number } | null>(null);
const indicatorAnimated = ref(false);
let resizeObserver: ResizeObserver | undefined;

function measureIndicator(): void {
  const tab = tabElements.value[selectedIndex.value];
  indicator.value = tab && tab.offsetWidth > 0 ? { x: tab.offsetLeft, y: tab.offsetTop + tab.offsetHeight - 1, width: tab.offsetWidth } : null;
}

onMounted(() => {
  measureIndicator();
  // Turn the slide on only after the first placement, so the line does not travel in from the corner.
  requestAnimationFrame(() => { indicatorAnimated.value = true; });
  if (typeof ResizeObserver === 'function' && listElement.value) {
    resizeObserver = new ResizeObserver(measureIndicator);
    resizeObserver.observe(listElement.value);
  }
});
onBeforeUnmount(() => resizeObserver?.disconnect());
watch(selectedIndex, async () => {
  await nextTick();
  measureIndicator();
  // Fade the new content in without remounting it, so the panel keeps the state it already had.
  if (panelElement.value) enter(panelElement.value, { shift: 4 });
});
watch(() => props.tabs.length, () => nextTick(measureIndicator));

function select(index: number): void {
  const tab = props.tabs[index];
  if (!tab || tab.disabled) return;
  model.value = tab.value;
  void nextTick(() => tabElements.value[index]?.focus());
}

function onKeydown(event: KeyboardEvent): void {
  const from = selectedIndex.value;
  const targets: Record<string, () => number> = {
    ArrowRight: () => stepEnabledIndex(props.tabs, from, 1),
    ArrowLeft: () => stepEnabledIndex(props.tabs, from, -1),
    Home: () => firstEnabledIndex(props.tabs),
    End: () => lastEnabledIndex(props.tabs),
  };
  const target = targets[event.key];
  if (!target) return;
  event.preventDefault();
  select(target());
}
</script>

<template>
  <div class="base-tabs">
    <div
      class="base-tabs__bar"
      :class="{
        'base-tabs__bar--solo': !$slots.bar,
        'base-tabs__bar--list-end': listEnd,
        'base-tabs__bar--collapse-unselected': collapseUnselectedLabels,
      }"
    >
      <div
        ref="listElement"
        class="base-tabs__list"
        :data-indicator="indicator ? (indicatorAnimated ? 'animated' : 'placed') : undefined"
        role="tablist"
        :aria-label="label"
        @keydown="onKeydown"
      >
        <button
          v-for="(tab, index) in tabs"
          :id="tabId(index)"
          :key="String(tab.value)"
          :ref="(element) => (tabElements[index] = element as HTMLElement)"
          class="base-tabs__tab"
          type="button"
          role="tab"
          :aria-selected="index === selectedIndex"
          :aria-controls="panelId"
          :tabindex="index === selectedIndex ? 0 : -1"
          :disabled="tab.disabled"
          :data-guide="tab.guide"
          :title="collapseUnselectedLabels && index !== selectedIndex ? tab.label : undefined"
          @click="select(index)"
        >
          <component
            :is="tab.icon"
            v-if="tab.icon"
            class="base-tabs__icon"
          />
          <span class="base-tabs__label">{{ tab.label }}{{ ' ' }}</span>
          <span
            v-if="tab.badge !== undefined"
            class="base-tabs__badge"
          >{{ tab.badge }}</span>
        </button>
        <span
          v-if="indicator"
          class="base-tabs__indicator"
          aria-hidden="true"
          :style="{ transform: `translate(${indicator.x}px, ${indicator.y}px)`, width: `${indicator.width}px` }"
        />
      </div>
      <slot name="bar" />
    </div>
    <div
      :id="panelId"
      ref="panelElement"
      class="base-tabs__panel"
      role="tabpanel"
      tabindex="0"
      :aria-labelledby="selectedIndex >= 0 ? tabId(selectedIndex) : undefined"
    >
      <slot :value="model" />
    </div>
  </div>
</template>
