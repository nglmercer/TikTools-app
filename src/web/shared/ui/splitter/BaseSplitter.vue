<script setup lang="ts">
import { computed, ref, useTemplateRef } from 'vue';

const props = withDefaults(
  defineProps<{
    orientation?: 'horizontal' | 'vertical';
    min?: number;
    max?: number;
    step?: number;
    sized?: 'start' | 'end';
  }>(),
  { orientation: 'horizontal', min: 80, max: Infinity, step: 16, sized: 'start' },
);

const size = defineModel<number>('size', { default: 240 });
const container = useTemplateRef('container');
const dragging = ref(false);

const horizontal = computed(() => props.orientation === 'horizontal');
const direction = computed(() => (props.sized === 'end' ? -1 : 1));

function available(): number {
  const rect = container.value?.getBoundingClientRect();
  const extent = rect ? (horizontal.value ? rect.width : rect.height) : 0;
  return extent > 0 ? Math.min(props.max, extent - props.min) : props.max;
}

function clampSize(value: number): number {
  return Math.round(Math.min(Math.max(value, props.min), Math.max(props.min, available())));
}

function onPointerDown(event: PointerEvent): void {
  if (event.button !== 0) return;
  const handle = event.currentTarget as HTMLElement;
  handle.setPointerCapture(event.pointerId);
  dragging.value = true;
  const origin = horizontal.value ? event.clientX : event.clientY;
  const initial = size.value;
  const onMove = (move: PointerEvent): void => {
    const position = horizontal.value ? move.clientX : move.clientY;
    size.value = clampSize(initial + (position - origin) * direction.value);
  };
  const onUp = (): void => {
    dragging.value = false;
    handle.removeEventListener('pointermove', onMove);
    handle.removeEventListener('pointerup', onUp);
    handle.removeEventListener('pointercancel', onUp);
  };
  handle.addEventListener('pointermove', onMove);
  handle.addEventListener('pointerup', onUp);
  handle.addEventListener('pointercancel', onUp);
}

function onKeydown(event: KeyboardEvent): void {
  const [forward, backward] = horizontal.value ? ['ArrowRight', 'ArrowLeft'] : ['ArrowDown', 'ArrowUp'];
  const [grow, shrink] = direction.value > 0 ? [forward, backward] : [backward, forward];
  const targets: Record<string, () => number> = {
    [grow]: () => size.value + props.step,
    [shrink]: () => size.value - props.step,
    Home: () => props.min,
    End: () => available(),
  };
  const target = targets[event.key];
  if (!target) return;
  event.preventDefault();
  size.value = clampSize(target());
}
</script>

<template>
  <div
    ref="container"
    class="base-splitter"
    :class="[`base-splitter--${orientation}`, { 'base-splitter--dragging': dragging }]"
  >
    <div
      class="base-splitter__pane"
      :class="{ 'base-splitter__pane--fill': sized === 'end' }"
      :style="sized === 'start' ? { flexBasis: `${size}px` } : undefined"
    >
      <slot name="start" />
    </div>
    <div
      class="base-splitter__handle"
      role="separator"
      tabindex="0"
      :aria-orientation="horizontal ? 'vertical' : 'horizontal'"
      :aria-valuenow="size"
      :aria-valuemin="min"
      :aria-valuemax="Number.isFinite(max) ? max : undefined"
      @pointerdown="onPointerDown"
      @keydown="onKeydown"
    />
    <div
      class="base-splitter__pane"
      :class="{ 'base-splitter__pane--fill': sized === 'start' }"
      :style="sized === 'end' ? { flexBasis: `${size}px` } : undefined"
    >
      <slot name="end" />
    </div>
  </div>
</template>
