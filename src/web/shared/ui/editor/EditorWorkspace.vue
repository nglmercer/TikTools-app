<script setup lang="ts">
import { computed, onBeforeUnmount, ref, useTemplateRef, watch } from 'vue';

const props = withDefaults(
  defineProps<{
    storageKey: string;
    sidebarResizeLabel: string;
    inspectorResizeLabel: string;
    initialLeftWidth?: number;
    initialRightWidth?: number;
  }>(),
  { initialLeftWidth: 220, initialRightWidth: 340 },
);

const LEFT_MIN = 180;
const LEFT_MAX = 420;
const RIGHT_MIN = 280;
const RIGHT_MAX = 560;
const STEP = 16;

const root = useTemplateRef<HTMLElement>('root');
const leftWidth = ref(props.initialLeftWidth);
const rightWidth = ref(props.initialRightWidth);
const resizing = ref<'left' | 'right' | null>(null);

function storageName(): string {
  return `tiktools.editor-workspace.${props.storageKey}`;
}

function clamp(value: number, min: number, max: number): number {
  return Math.min(Math.max(value, min), max);
}

function readWidths(): void {
  try {
    const raw = localStorage.getItem(storageName());
    if (!raw) return;
    const parsed: unknown = JSON.parse(raw);
    if (!parsed || typeof parsed !== 'object') return;
    const left = Reflect.get(parsed, 'left');
    const right = Reflect.get(parsed, 'right');
    if (typeof left === 'number') leftWidth.value = clamp(Math.round(left), LEFT_MIN, LEFT_MAX);
    if (typeof right === 'number') rightWidth.value = clamp(Math.round(right), RIGHT_MIN, RIGHT_MAX);
  } catch {
    return;
  }
}

function persistWidths(): void {
  try {
    localStorage.setItem(storageName(), JSON.stringify({ left: leftWidth.value, right: rightWidth.value }));
  } catch {
    return;
  }
}

const workspaceStyle = computed(() => ({
  gridTemplateColumns: `${leftWidth.value}px 8px minmax(0, 1fr) 8px ${rightWidth.value}px`,
}));

function resizeTo(clientX: number): void {
  const element = root.value;
  if (!element || !resizing.value) return;
  const rect = element.getBoundingClientRect();
  if (resizing.value === 'left') {
    leftWidth.value = clamp(Math.round(clientX - rect.left), LEFT_MIN, LEFT_MAX);
  } else {
    rightWidth.value = clamp(Math.round(rect.right - clientX), RIGHT_MIN, RIGHT_MAX);
  }
}

function onPointerMove(event: PointerEvent): void {
  resizeTo(event.clientX);
}

function endResize(): void {
  if (!resizing.value) return;
  resizing.value = null;
  persistWidths();
  window.removeEventListener('pointermove', onPointerMove);
  window.removeEventListener('pointerup', endResize);
  window.removeEventListener('pointercancel', endResize);
}

function beginResize(side: 'left' | 'right', event: PointerEvent): void {
  if (event.button !== 0) return;
  event.preventDefault();
  resizing.value = side;
  resizeTo(event.clientX);
  window.addEventListener('pointermove', onPointerMove);
  window.addEventListener('pointerup', endResize);
  window.addEventListener('pointercancel', endResize);
}

function resizeWithKeyboard(side: 'left' | 'right', event: KeyboardEvent): void {
  const direction = event.key === 'ArrowLeft' ? -1 : event.key === 'ArrowRight' ? 1 : 0;
  if (direction === 0) return;
  event.preventDefault();
  if (side === 'left') leftWidth.value = clamp(leftWidth.value + direction * STEP, LEFT_MIN, LEFT_MAX);
  else rightWidth.value = clamp(rightWidth.value - direction * STEP, RIGHT_MIN, RIGHT_MAX);
  persistWidths();
}

watch(() => props.storageKey, readWidths);
readWidths();
onBeforeUnmount(endResize);
</script>

<template>
  <div
    ref="root"
    class="editor-workspace"
    :class="{ 'editor-workspace--resizing': resizing !== null }"
    :style="workspaceStyle"
  >
    <div class="editor-workspace__panel editor-workspace__panel--left">
      <slot name="sidebar" />
    </div>
    <div
      class="editor-workspace__separator"
      role="separator"
      aria-orientation="vertical"
      :aria-label="sidebarResizeLabel"
      tabindex="0"
      @pointerdown="beginResize('left', $event)"
      @keydown="resizeWithKeyboard('left', $event)"
    />
    <div class="editor-workspace__center">
      <div
        v-if="$slots['canvas-toolbar']"
        class="editor-workspace__canvas-toolbar"
      >
        <slot name="canvas-toolbar" />
      </div>
      <div class="editor-workspace__canvas">
        <slot name="canvas" />
      </div>
      <div
        v-if="$slots['canvas-status']"
        class="editor-workspace__status"
      >
        <slot name="canvas-status" />
      </div>
    </div>
    <div
      class="editor-workspace__separator"
      role="separator"
      aria-orientation="vertical"
      :aria-label="inspectorResizeLabel"
      tabindex="0"
      @pointerdown="beginResize('right', $event)"
      @keydown="resizeWithKeyboard('right', $event)"
    />
    <div class="editor-workspace__panel editor-workspace__panel--right">
      <slot name="inspector" />
    </div>
  </div>
</template>
