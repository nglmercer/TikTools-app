<script setup lang="ts" generic="T extends string | number">
import { computed, nextTick, onScopeDispose, ref, shallowRef, useId, useTemplateRef } from 'vue';
import IconChevronDown from '@/shared/ui/icon/icons/IconChevronDown.vue';
import { useAnchoredPosition } from '@/shared/lib/use-anchored-position.ts';
import { useOutsidePointer } from '@/shared/lib/use-outside-pointer.ts';
import { useSplitAttrs } from '@/shared/lib/use-split-attrs.ts';
import type { ControlSize, SelectOption } from '../types.ts';
import { firstEnabledIndex, lastEnabledIndex, stepEnabledIndex, typeaheadIndex } from '@/shared/lib/list-navigation.ts';

defineOptions({ inheritAttrs: false });

const props = withDefaults(
  defineProps<{
    options: readonly SelectOption<T>[];
    placeholder?: string;
    size?: ControlSize;
    disabled?: boolean;
  }>(),
  { placeholder: '', size: 'md' },
);

const model = defineModel<T>();

const { rootAttrs, controlAttrs } = useSplitAttrs();
const id = useId();
const trigger = useTemplateRef('trigger');
const listbox = useTemplateRef('listbox');
const open = ref(false);
const teleportTarget = shallowRef<HTMLElement | string>('body');
const activeIndex = ref(-1);

const { style } = useAnchoredPosition(trigger, listbox, open, { offset: 1, matchAnchorWidth: true });
useOutsidePointer([trigger, listbox], open, () => close());

const selectedIndex = computed(() => props.options.findIndex((option) => option.value === model.value));
const selectedLabel = computed(() => props.options[selectedIndex.value]?.label);
const optionId = (index: number): string => `${id}-option-${index}`;

function scrollActiveIntoView(): void {
  void nextTick(() => {
    listbox.value?.querySelector<HTMLElement>(`#${CSS.escape(optionId(activeIndex.value))}`)?.scrollIntoView({
      block: 'nearest',
    });
  });
}

function setActive(index: number): void {
  activeIndex.value = index;
  scrollActiveIntoView();
}

function show(): void {
  if (props.disabled || open.value) return;
  teleportTarget.value = trigger.value?.closest('dialog[open]') ?? 'body';
  open.value = true;
  setActive(selectedIndex.value >= 0 ? selectedIndex.value : firstEnabledIndex(props.options));
}

function close(): void {
  open.value = false;
}

function select(index: number): void {
  const option = props.options[index];
  if (!option || option.disabled) return;
  model.value = option.value;
  close();
  trigger.value?.focus();
}

let typeahead = '';
let typeaheadTimer: ReturnType<typeof setTimeout> | undefined;
onScopeDispose(() => clearTimeout(typeaheadTimer));

function onTypeahead(key: string): void {
  clearTimeout(typeaheadTimer);
  typeahead += key;
  typeaheadTimer = setTimeout(() => {
    typeahead = '';
  }, 500);
  const from = open.value ? activeIndex.value : selectedIndex.value;
  const index = typeaheadIndex(props.options, typeahead, from);
  if (index < 0) return;
  if (open.value) setActive(index);
  else {
    const option = props.options[index];
    if (option !== undefined) model.value = option.value;
  }
}

function onKeydown(event: KeyboardEvent): void {
  if (props.disabled) return;
  const { key } = event;
  if (!open.value) {
    if (['ArrowDown', 'ArrowUp', 'Enter', ' '].includes(key)) {
      event.preventDefault();
      show();
    } else if (key.length === 1 && !event.ctrlKey && !event.metaKey && !event.altKey) {
      onTypeahead(key);
    }
    return;
  }
  const actions: Record<string, () => void> = {
    ArrowDown: () => setActive(stepEnabledIndex(props.options, activeIndex.value, 1)),
    ArrowUp: () => setActive(stepEnabledIndex(props.options, activeIndex.value, -1)),
    Home: () => setActive(firstEnabledIndex(props.options)),
    End: () => setActive(lastEnabledIndex(props.options)),
    Enter: () => select(activeIndex.value),
    ' ': () => select(activeIndex.value),
    Escape: close,
  };
  const action = actions[key];
  if (action) {
    event.preventDefault();
    action();
  } else if (key === 'Tab') {
    close();
  } else if (key.length === 1 && !event.ctrlKey && !event.metaKey && !event.altKey) {
    onTypeahead(key);
  }
}

function toggle(): void {
  if (open.value) close();
  else show();
}

defineExpose({ focus: () => trigger.value?.focus() });
</script>

<template>
  <span
    v-bind="rootAttrs"
    class="base-combo-box"
  >
    <button
      ref="trigger"
      v-bind="controlAttrs"
      class="base-combo-box__trigger"
      :class="[`base-combo-box__trigger--${size}`, { 'base-combo-box__trigger--open': open }]"
      type="button"
      role="combobox"
      aria-haspopup="listbox"
      :aria-expanded="open"
      :aria-controls="`${id}-listbox`"
      :aria-activedescendant="open && activeIndex >= 0 ? optionId(activeIndex) : undefined"
      :disabled="disabled"
      @click="toggle"
      @keydown="onKeydown"
    >
      <span
        v-if="$slots.prefix"
        class="base-combo-box__prefix"
      ><slot name="prefix" /></span>
      <component
        :is="options[selectedIndex]?.icon"
        v-if="options[selectedIndex]?.icon"
        :size="14"
        class="base-combo-box__selected-icon"
        aria-hidden="true"
      />
      <span
        class="base-combo-box__value"
        :class="{ 'base-combo-box__value--placeholder': !selectedLabel }"
      >{{ selectedLabel ?? placeholder }}</span>
      <span class="base-combo-box__arrow">
        <IconChevronDown :size="12" />
      </span>
    </button>
    <Teleport :to="teleportTarget">
      <ul
        v-if="open"
        :id="`${id}-listbox`"
        ref="listbox"
        class="base-combo-box__listbox popup-list"
        role="listbox"
        tabindex="-1"
        :style="style"
      >
        <li
          v-for="(option, index) in options"
          :id="optionId(index)"
          :key="String(option.value)"
          class="base-combo-box__option"
          :class="{ 'base-combo-box__option--active': index === activeIndex }"
          role="option"
          :aria-selected="index === selectedIndex"
          :aria-disabled="option.disabled || undefined"
          @pointerenter="!option.disabled && (activeIndex = index)"
          @pointerdown.prevent
          @click="select(index)"
        >
          <component
            :is="option.icon"
            v-if="option.icon"
            :size="14"
            aria-hidden="true"
          />
          {{ option.label }}
        </li>
      </ul>
    </Teleport>
  </span>
</template>
