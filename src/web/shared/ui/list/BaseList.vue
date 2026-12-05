<script setup lang="ts" generic="T, K extends string | number">
import { computed, nextTick, useId, useTemplateRef } from 'vue';

const props = defineProps<{
  items: readonly T[];
  itemKey: (item: T) => K;
}>();

const emit = defineEmits<{ activate: [item: T] }>();
const selected = defineModel<K | null>('selected', { default: null });

const id = useId();
const list = useTemplateRef('list');
const keys = computed(() => props.items.map(props.itemKey));
const selectedIndex = computed(() => (selected.value === null ? -1 : keys.value.indexOf(selected.value)));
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
      @pointerdown="select(index)"
      @contextmenu="select(index)"
      @dblclick="activate(index)"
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
