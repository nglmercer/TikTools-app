<script setup lang="ts">
import { computed, ref, useTemplateRef } from 'vue';
import type { OverlayDocument } from '../../../../shared/cloud-overlay-schema.ts';
import CloudOverlayPreview from '@/entities/overlay/ui/CloudOverlayPreview.vue';

type ResizeHandle = 'nw' | 'n' | 'ne' | 'e' | 'se' | 's' | 'sw' | 'w';
interface Box { x: number; y: number; width: number; height: number }
interface DragState {
  mode: 'move' | 'resize';
  handle?: ResizeHandle;
  id: string;
  startClientX: number;
  startClientY: number;
  scale: number;
  origins: Record<string, Box>;
  current: Record<string, Box>;
  guidesX: number[];
  guidesY: number[];
}

const props = withDefaults(
  defineProps<{
    document: OverlayDocument;
    selectedIds: readonly string[];
    values?: Record<string, string>;
    disabled?: boolean;
    snap?: boolean;
    grid?: boolean;
  }>(),
  { values: () => ({}), disabled: false, snap: true, grid: false },
);

const emit = defineEmits<{
  select: [id: string | null, additive: boolean];
  selectMany: [ids: string[]];
  patch: [updates: Record<string, Box>];
  remove: [ids: string[]];
}>();

const SAMPLING = 6;
const handles: readonly ResizeHandle[] = ['nw', 'n', 'ne', 'e', 'se', 's', 'sw', 'w'];
const stage = useTemplateRef<HTMLElement>('stage');
const drag = ref<DragState | null>(null);
const marquee = ref<{ startX: number; startY: number; x: number; y: number; width: number; height: number } | null>(null);
const primaryId = computed(() => props.selectedIds.at(-1) ?? null);
const previewDocument = computed(() => {
  const state = drag.value;
  if (!state) return props.document;
  return {
    ...props.document,
    elements: props.document.elements.map((entry) => {
      const patch = state.current[entry.id];
      return patch ? { ...entry, ...patch } : entry;
    }),
  };
});
const dragBadge = computed(() => {
  const state = drag.value;
  if (!state) return null;
  const box = state.current[state.id];
  if (!box) return null;
  return state.mode === 'move' ? `X ${box.x} · Y ${box.y}` : `${box.width} × ${box.height}`;
});

function frameElement(): HTMLElement | null {
  return stage.value?.querySelector<HTMLElement>('.cloud-overlay-preview') ?? null;
}

function isHandle(value: string | undefined): value is ResizeHandle {
  switch (value) {
    case 'nw': case 'n': case 'ne': case 'e': case 'se': case 's': case 'sw': case 'w':
      return true;
    default:
      return false;
  }
}

function clamp(value: number, min: number, max: number): number {
  return Math.min(Math.max(value, min), max);
}

function canvasPoint(event: PointerEvent): { x: number; y: number } | null {
  const frame = frameElement();
  if (!frame) return null;
  const rect = frame.getBoundingClientRect();
  const scale = rect.width / props.document.canvas.width;
  if (!(scale > 0)) return null;
  return { x: (event.clientX - rect.left) / scale, y: (event.clientY - rect.top) / scale };
}

function marqueeStyle(): Record<string, string> {
  const rect = marquee.value;
  if (!rect) return {};
  const { canvas } = props.document;
  return {
    left: `${rect.x / canvas.width * 100}%`,
    top: `${rect.y / canvas.height * 100}%`,
    width: `${rect.width / canvas.width * 100}%`,
    height: `${rect.height / canvas.height * 100}%`,
  };
}

function element(id: string) {
  return props.document.elements.find((entry) => entry.id === id) ?? null;
}

function selectionStyle(id: string): Record<string, string> {
  const target = element(id);
  if (!target) return { display: 'none' };
  const { canvas } = props.document;
  return {
    left: `${target.x / canvas.width * 100}%`,
    top: `${target.y / canvas.height * 100}%`,
    width: `${target.width / canvas.width * 100}%`,
    height: `${target.height / canvas.height * 100}%`,
  };
}

function snapLines(axis: 'x' | 'y', exclude: ReadonlySet<string>): number[] {
  if (!props.snap) return [];
  const { canvas } = props.document;
  const total = axis === 'x' ? canvas.width : canvas.height;
  const lines = [0, total / 2, total];
  for (const entry of props.document.elements) {
    if (exclude.has(entry.id)) continue;
    const start = axis === 'x' ? entry.x : entry.y;
    const size = axis === 'x' ? entry.width : entry.height;
    lines.push(start, start + size / 2, start + size);
  }
  return lines;
}

function nearest(value: number, lines: readonly number[], threshold: number): number | null {
  let best: number | null = null;
  let bestDistance = threshold;
  for (const line of lines) {
    const distance = Math.abs(line - value);
    if (distance <= bestDistance) {
      bestDistance = distance;
      best = line;
    }
  }
  return best;
}

function beginDrag(event: PointerEvent, mode: DragState['mode'], id: string, handle?: ResizeHandle): void {
  const frame = frameElement();
  const target = element(id);
  if (!frame || !target) return;
  const scale = frame.getBoundingClientRect().width / props.document.canvas.width;
  if (!(scale > 0)) return;
  const ids = mode === 'resize' ? [id] : props.selectedIds.includes(id) ? [...props.selectedIds] : [id];
  const origins: Record<string, Box> = {};
  for (const entry of ids) {
    const source = element(entry);
    if (source) origins[entry] = { x: source.x, y: source.y, width: source.width, height: source.height };
  }
  drag.value = {
    mode,
    ...(handle ? { handle } : {}),
    id,
    startClientX: event.clientX,
    startClientY: event.clientY,
    scale,
    origins,
    current: { ...origins },
    guidesX: [],
    guidesY: [],
  };
  stage.value?.setPointerCapture?.(event.pointerId);
}

function onPointerDown(event: PointerEvent): void {
  if (props.disabled || event.button !== 0) return;
  const target = event.target instanceof HTMLElement ? event.target : null;
  if (!target) return;
  const handleValue = target.closest<HTMLElement>('[data-resize-handle]')?.dataset.resizeHandle;
  const id = target.closest<HTMLElement>('[data-element-id]')?.dataset.elementId;
  if (handleValue !== undefined && isHandle(handleValue) && id) {
    beginDrag(event, 'resize', id, handleValue);
    return;
  }
  if (!id) {
    emit('select', null, false);
    const point = canvasPoint(event);
    if (point) {
      marquee.value = { startX: point.x, startY: point.y, x: point.x, y: point.y, width: 0, height: 0 };
      stage.value?.setPointerCapture?.(event.pointerId);
    }
    return;
  }
  if (event.shiftKey) {
    emit('select', id, true);
    return;
  }
  if (!props.selectedIds.includes(id)) emit('select', id, false);
  beginDrag(event, 'move', id);
}

function onPointerMove(event: PointerEvent): void {
  if (marquee.value) {
    const point = canvasPoint(event);
    if (!point) return;
    const start = marquee.value;
    const x = clamp(Math.min(start.startX, point.x), 0, props.document.canvas.width);
    const y = clamp(Math.min(start.startY, point.y), 0, props.document.canvas.height);
    marquee.value = {
      ...start,
      x,
      y,
      width: clamp(Math.abs(point.x - start.startX), 0, props.document.canvas.width - x),
      height: clamp(Math.abs(point.y - start.startY), 0, props.document.canvas.height - y),
    };
    return;
  }
  const state = drag.value;
  if (!state) return;
  const dx = (event.clientX - state.startClientX) / state.scale;
  const dy = (event.clientY - state.startClientY) / state.scale;
  if (state.mode === 'move') moveBy(state, dx, dy);
  else resizeBy(state, dx, dy);
}

function moveBy(state: DragState, dx: number, dy: number): void {
  const origin = state.origins[state.id];
  if (!origin) return;
  const threshold = SAMPLING / state.scale;
  const excluded = new Set(Object.keys(state.origins));
  const xLines = snapLines('x', excluded);
  const yLines = snapLines('y', excluded);
  const guidesX: number[] = [];
  const guidesY: number[] = [];
  let deltaX = dx;
  let deltaY = dy;
  for (const edge of [origin.x + dx, origin.x + dx + origin.width / 2, origin.x + dx + origin.width]) {
    const line = nearest(edge, xLines, threshold);
    if (line !== null) {
      deltaX += line - edge;
      guidesX.push(line);
      break;
    }
  }
  for (const edge of [origin.y + dy, origin.y + dy + origin.height / 2, origin.y + dy + origin.height]) {
    const line = nearest(edge, yLines, threshold);
    if (line !== null) {
      deltaY += line - edge;
      guidesY.push(line);
      break;
    }
  }
  const minDeltaX = -Math.min(...Object.values(state.origins).map((box) => box.x));
  const maxDeltaX = Math.min(...Object.values(state.origins).map((box) => props.document.canvas.width - box.x - box.width));
  const minDeltaY = -Math.min(...Object.values(state.origins).map((box) => box.y));
  const maxDeltaY = Math.min(...Object.values(state.origins).map((box) => props.document.canvas.height - box.y - box.height));
  deltaX = clamp(deltaX, minDeltaX, maxDeltaX);
  deltaY = clamp(deltaY, minDeltaY, maxDeltaY);
  const current: Record<string, Box> = {};
  for (const [id, box] of Object.entries(state.origins)) {
    current[id] = {
      x: Math.round(box.x + deltaX),
      y: Math.round(box.y + deltaY),
      width: box.width,
      height: box.height,
    };
  }
  drag.value = { ...state, current, guidesX, guidesY };
}

function resizeBy(state: DragState, dx: number, dy: number): void {
  const origin = state.origins[state.id];
  const handle = state.handle;
  if (!origin || !handle) return;
  const threshold = SAMPLING / state.scale;
  const xLines = snapLines('x', new Set([state.id]));
  const yLines = snapLines('y', new Set([state.id]));
  const guidesX: number[] = [];
  const guidesY: number[] = [];
  let { x, y, width, height } = origin;
  if (handle.includes('e')) width = origin.width + dx;
  if (handle.includes('w')) {
    x = origin.x + dx;
    width = origin.width - dx;
  }
  if (handle.includes('s')) height = origin.height + dy;
  if (handle.includes('n')) {
    y = origin.y + dy;
    height = origin.height - dy;
  }
  if (handle.includes('w')) {
    const line = nearest(x, xLines, threshold);
    if (line !== null && x + width - line >= 1) {
      width += x - line;
      x = line;
      guidesX.push(line);
    }
  } else if (handle.includes('e')) {
    const line = nearest(x + width, xLines, threshold);
    if (line !== null && line - x >= 1) {
      width = line - x;
      guidesX.push(line);
    }
  }
  if (handle.includes('n')) {
    const line = nearest(y, yLines, threshold);
    if (line !== null && y + height - line >= 1) {
      height += y - line;
      y = line;
      guidesY.push(line);
    }
  } else if (handle.includes('s')) {
    const line = nearest(y + height, yLines, threshold);
    if (line !== null && line - y >= 1) {
      height = line - y;
      guidesY.push(line);
    }
  }
  x = clamp(x, 0, props.document.canvas.width - 1);
  y = clamp(y, 0, props.document.canvas.height - 1);
  width = clamp(width, 1, props.document.canvas.width - x);
  height = clamp(height, 1, props.document.canvas.height - y);
  drag.value = {
    ...state,
    current: { [state.id]: { x: Math.round(x), y: Math.round(y), width: Math.round(width), height: Math.round(height) } },
    guidesX,
    guidesY,
  };
}

function onPointerUp(event: PointerEvent): void {
  if (marquee.value) {
    const rect = marquee.value;
    const ids = rect.width > 2 && rect.height > 2
      ? props.document.elements
        .filter((element) =>
          element.x < rect.x + rect.width
          && element.x + element.width > rect.x
          && element.y < rect.y + rect.height
          && element.y + element.height > rect.y)
        .map((element) => element.id)
      : [];
    marquee.value = null;
    stage.value?.releasePointerCapture?.(event.pointerId);
    emit('selectMany', ids);
    return;
  }
  const state = drag.value;
  if (!state) return;
  const updates: Record<string, Box> = {};
  for (const [id, box] of Object.entries(state.current)) {
    const origin = state.origins[id];
    if (origin && (origin.x !== box.x || origin.y !== box.y || origin.width !== box.width || origin.height !== box.height)) {
      updates[id] = box;
    }
  }
  drag.value = null;
  stage.value?.releasePointerCapture?.(event.pointerId);
  if (Object.keys(updates).length > 0) emit('patch', updates);
}

function onKeydown(event: KeyboardEvent): void {
  if (props.disabled) return;
  const step = event.shiftKey ? 10 : 1;
  if (event.key === 'Escape') {
    emit('select', null, false);
    return;
  }
  if ((event.key === 'Delete' || event.key === 'Backspace') && props.selectedIds.length > 0) {
    event.preventDefault();
    emit('remove', [...props.selectedIds]);
    return;
  }
  let dx = 0;
  let dy = 0;
  if (event.key === 'ArrowLeft') dx = -step;
  else if (event.key === 'ArrowRight') dx = step;
  else if (event.key === 'ArrowUp') dy = -step;
  else if (event.key === 'ArrowDown') dy = step;
  else return;
  event.preventDefault();
  const updates: Record<string, Box> = {};
  for (const id of props.selectedIds) {
    const target = element(id);
    if (!target) continue;
    updates[id] = {
      x: clamp(target.x + dx, 0, props.document.canvas.width - target.width),
      y: clamp(target.y + dy, 0, props.document.canvas.height - target.height),
      width: target.width,
      height: target.height,
    };
  }
  if (Object.keys(updates).length > 0) emit('patch', updates);
}
</script>

<template>
  <div
    ref="stage"
    class="cloud-overlay-stage"
    :class="{ 'cloud-overlay-stage--disabled': disabled }"
    tabindex="0"
    @pointerdown="onPointerDown"
    @pointermove="onPointerMove"
    @pointerup="onPointerUp"
    @pointercancel="onPointerUp"
    @keydown="onKeydown"
  >
    <CloudOverlayPreview
      :document="previewDocument"
      :selected-id="primaryId"
      :values="values"
    />
    <div
      v-if="grid"
      class="cloud-overlay-stage__grid"
      aria-hidden="true"
    />
    <div
      class="cloud-overlay-stage__guides"
      aria-hidden="true"
    >
      <span
        v-for="line in drag?.guidesX ?? []"
        :key="`x-${line}`"
        class="cloud-overlay-stage__guide cloud-overlay-stage__guide--x"
        :style="{ left: `${line / document.canvas.width * 100}%` }"
      />
      <span
        v-for="line in drag?.guidesY ?? []"
        :key="`y-${line}`"
        class="cloud-overlay-stage__guide cloud-overlay-stage__guide--y"
        :style="{ top: `${line / document.canvas.height * 100}%` }"
      />
    </div>
    <div
      v-if="marquee"
      class="cloud-overlay-stage__marquee"
      :style="marqueeStyle()"
      aria-hidden="true"
    />
    <div
      v-for="id in selectedIds"
      :key="id"
      class="cloud-overlay-stage__selection"
      :style="selectionStyle(id)"
      aria-hidden="true"
    >
      <span
        v-for="handle in handles"
        :key="handle"
        class="cloud-overlay-stage__handle"
        :class="`cloud-overlay-stage__handle--${handle}`"
        :data-resize-handle="handle"
        :data-element-id="id"
      />
    </div>
    <output
      v-if="dragBadge"
      class="cloud-overlay-stage__badge"
    >{{ dragBadge }}</output>
  </div>
</template>
