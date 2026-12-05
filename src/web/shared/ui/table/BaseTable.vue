<script setup lang="ts" generic="T extends object, K extends string | number">
import { computed } from 'vue';
import IconChevronDown from '@/shared/ui/icon/icons/IconChevronDown.vue';
import IconChevronUp from '@/shared/ui/icon/icons/IconChevronUp.vue';
import { nextSort, type TableColumn, type TableSort } from './table-types.ts';

const props = withDefaults(
  defineProps<{
    columns: readonly TableColumn[];
    rows: readonly T[];
    rowKey: (row: T) => K;
    selectable?: boolean;
  }>(),
  { selectable: false },
);

const emit = defineEmits<{ activate: [row: T] }>();
const selected = defineModel<K | null>('selected', { default: null });
const sort = defineModel<TableSort | null>('sort', { default: null });

const keys = computed(() => props.rows.map(props.rowKey));
const selectedIndex = computed(() => (selected.value === null ? -1 : keys.value.indexOf(selected.value)));

function cellValue(row: T, key: string): unknown {
  return (row as Record<string, unknown>)[key];
}

function ariaSort(column: TableColumn): 'ascending' | 'descending' | 'none' | undefined {
  if (!column.sortable) return undefined;
  if (sort.value?.key !== column.key) return 'none';
  return sort.value.direction === 'asc' ? 'ascending' : 'descending';
}

function select(index: number): void {
  const key = keys.value[index];
  if (props.selectable && key !== undefined) selected.value = key;
}

function onKeydown(event: KeyboardEvent): void {
  if (!props.selectable || !props.rows.length) return;
  const last = props.rows.length - 1;
  const from = selectedIndex.value;
  const targets: Record<string, () => number> = {
    ArrowDown: () => Math.min(from + 1, last),
    ArrowUp: () => (from < 0 ? last : Math.max(from - 1, 0)),
    Home: () => 0,
    End: () => last,
  };
  if (event.key === 'Enter' && from >= 0) {
    event.preventDefault();
    const row = props.rows[from];
    if (row !== undefined) emit('activate', row);
    return;
  }
  const target = targets[event.key];
  if (!target) return;
  event.preventDefault();
  select(target());
}
</script>

<template>
  <div
    class="base-table"
    :tabindex="selectable ? 0 : undefined"
    @keydown="onKeydown"
  >
    <table
      class="base-table__table"
      :role="selectable ? 'grid' : undefined"
    >
      <colgroup>
        <col
          v-for="column in columns"
          :key="column.key"
          :style="{ width: column.width }"
        >
      </colgroup>
      <thead>
        <tr>
          <th
            v-for="column in columns"
            :key="column.key"
            class="base-table__header"
            :class="`base-table__cell--${column.align ?? 'start'}`"
            scope="col"
            :aria-sort="ariaSort(column)"
          >
            <button
              v-if="column.sortable"
              class="base-table__sort"
              type="button"
              @click="sort = nextSort(sort, column.key)"
            >
              {{ column.label }}
              <IconChevronUp
                v-if="sort?.key === column.key && sort.direction === 'asc'"
                :size="12"
              />
              <IconChevronDown
                v-else-if="sort?.key === column.key"
                :size="12"
              />
            </button>
            <template v-else>
              {{ column.label }}
            </template>
          </th>
        </tr>
      </thead>
      <tbody>
        <tr
          v-for="(row, index) in rows"
          :key="keys[index]"
          class="base-table__row"
          :data-row-id="keys[index]"
          :aria-selected="selectable ? index === selectedIndex : undefined"
          @pointerdown="select(index)"
          @dblclick="emit('activate', row)"
        >
          <td
            v-for="column in columns"
            :key="column.key"
            class="base-table__cell"
            :class="`base-table__cell--${column.align ?? 'start'}`"
            :role="selectable ? 'gridcell' : undefined"
          >
            <slot
              :name="`cell-${column.key}`"
              :row="row"
              :value="cellValue(row, column.key)"
            >
              {{ cellValue(row, column.key) }}
            </slot>
          </td>
        </tr>
      </tbody>
    </table>
    <div
      v-if="!rows.length && $slots.empty"
      class="base-table__empty"
    >
      <slot name="empty" />
    </div>
  </div>
</template>
