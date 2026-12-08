<script setup lang="ts" generic="T, K extends string | number">
import { computed, nextTick, ref, useId, useTemplateRef } from 'vue';

const props = defineProps<{
  items: readonly T[];
  itemKey: (item: T) => K;
  reorderable?: boolean;
}>();

const emit = defineEmits<{ activate: [item: T]; reorder: [sourceIndex: number, targetIndex: number] }>();
const selected = defineModel<K | null>('selected', { default: null });

const id = useId();
const list = useTemplateRef('list');
const keys = computed(() => props.items.map(props.itemKey));
const selectedIndex = computed(() => (selected.value === null ? -1 : keys.value.indexOf(selected.value)));
const dragIndex = ref<number | null>(null);
const dropIndex = ref<number | null>(null);

function startReorder(index: number, event: DragEvent): void {
  if (!props.reorderable) return;
  dragIndex.value = index;
  if (event.dataTransfer) {
    event.dataTransfer.effectAllowed = 'move';
    event.dataTransfer.setData('text/plain', String(index));
  }
}

function overReorder(index: number, event: DragEvent): void {
  if (!props.reorderable || dragIndex.value === null || dragIndex.value === index) return;
  event.preventDefault();
  dropIndex.value = index;
  if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
}

function dropReorder(index: number, event: DragEvent): void {
  if (!props.reorderable) return;
  event.preventDefault();
  const sourceIndex = dragIndex.value;
  endReorder();
  if (sourceIndex === null || sourceIndex === index) return;
  const target = event.currentTarget instanceof HTMLElement ? event.currentTarget.getBoundingClientRect() : null;
  const after = target ? event.clientY > target.top + target.height / 2 : true;
  let targetIndex = index + (after ? 1 : 0);
  if (sourceIndex < targetIndex) targetIndex -= 1;
  emit('reorder', sourceIndex, targetIndex);
}

function endReorder(): void {
  dragIndex.value = null;
  dropIndex.value = null;
}
const optionId = (index: number): string => `${id}-item-${index}`;

function select(index: number): void {
  const key = keys.value[index];
  if (key === undefined) return;
  selected.value = key;
  void nextTick(() => list.value?.querySelector(`#${CSS.escape(optionId(index))}`)?.scrollIntoView({ block: 'nearest' }));
}

function activate(index: number): void {
  const item = props.items[index];
  if (item !== undefined) emit('activate', item);
}

function onKeydown(event: KeyboardEvent): void {
  const last = props.items.length - 1;
  const from = selectedIndex.value;
  const targets: Record<string, () => number> = {
    ArrowDown: () => Math.min(from + 1, last),
    ArrowUp: () => (from < 0 ? last : Math.max(from - 1, 0)),
    Home: () => 0,
    End: () => last,
  };
  if (event.key === 'Enter' && from >= 0) {
    event.preventDefault();
    activate(from);
    return;
  }
  const target = targets[event.key];
  if (!target || last < 0) return;
  event.preventDefault();
  select(target());
}
</script>

<template>
  <ul
    ref="list"
    class="base-list"
    role="listbox"
    tabindex="0"
    :aria-activedescendant="selectedIndex >= 0 ? optionId(selectedIndex) : undefined"
    @keydown="onKeydown"
  >
    <li
      v-for="(item, index) in items"
      :id="optionId(index)"
      :key="keys[index]"
      class="base-list__item"
      role="option"
      :aria-selected="index === selectedIndex"
      :class="{ 'base-list__item--drop': dropIndex === index }"
      :draggable="reorderable"
      @pointerdown="select(index)"
      @contextmenu="select(index)"
      @dblclick="activate(index)"
      @dragstart="startReorder(index, $event)"
      @dragover="overReorder(index, $event)"
      @drop="dropReorder(index, $event)"
      @dragend="endReorder"
    >
      <slot
        :item="item"
        :selected="index === selectedIndex"
      />
    </li>
    <li
      v-if="!items.length && $slots.empty"
      class="base-list__empty"
      role="presentation"
    >
      <slot name="empty" />
    </li>
  </ul>
</template>
