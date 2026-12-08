<script setup lang="ts">
import { computed, onBeforeUnmount, ref, useTemplateRef, watch } from 'vue';

const props = withDefaults(
  defineProps<{
    storageKey: string;
    sidebarResizeLabel: string;
    inspectorResizeLabel: string;
    initialLeftWidth?: number;
    initialRightWidth?: number;
    /** Collapsing a panel removes its track so the canvas takes the space. */
    sidebarOpen?: boolean;
    centerOpen?: boolean;
    inspectorOpen?: boolean;
  }>(),
  { initialLeftWidth: 220, initialRightWidth: 340, sidebarOpen: true, centerOpen: true, inspectorOpen: true },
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

const workspaceStyle = computed(() => {
  const tracks: string[] = [];
  if (props.sidebarOpen) tracks.push(`${leftWidth.value}px`, '8px');
  if (props.centerOpen) tracks.push('minmax(0, 1fr)');
  if (props.inspectorOpen) tracks.push('8px', `${rightWidth.value}px`);
  return { gridTemplateColumns: tracks.join(' ') };
});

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
    <div
      v-if="sidebarOpen"
      class="editor-workspace__panel editor-workspace__panel--left"
    >
      <slot name="sidebar" />
    </div>
    <div
      v-if="sidebarOpen"
      class="editor-workspace__separator"
      role="separator"
      aria-orientation="vertical"
       :aria-label="sidebarResizeLabel"
      :aria-valuemin="LEFT_MIN"
      :aria-valuemax="LEFT_MAX"
      :aria-valuenow="leftWidth"
      tabindex="0"
      @pointerdown="beginResize('left', $event)"
      @dblclick="leftWidth = initialLeftWidth; persistWidths()"
      @keydown="resizeWithKeyboard('left', $event)"
    />
    <div
      v-if="centerOpen"
      class="editor-workspace__center"
    >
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
      v-if="inspectorOpen"
      class="editor-workspace__separator"
      role="separator"
      aria-orientation="vertical"
       :aria-label="inspectorResizeLabel"
      :aria-valuemin="RIGHT_MIN"
      :aria-valuemax="RIGHT_MAX"
      :aria-valuenow="rightWidth"
      tabindex="0"
      @pointerdown="beginResize('right', $event)"
      @dblclick="rightWidth = initialRightWidth; persistWidths()"
      @keydown="resizeWithKeyboard('right', $event)"
    />
    <div
      v-if="inspectorOpen"
      class="editor-workspace__panel editor-workspace__panel--right"
    >
      <slot name="inspector" />
    </div>
    <output
      v-if="resizing"
      class="editor-workspace__resize-badge"
      :style="resizing === 'left' ? { left: `${leftWidth + 14}px` } : { right: `${rightWidth + 14}px` }"
    >{{ resizing === 'left' ? leftWidth : rightWidth }} px</output>
  </div>
</template>
