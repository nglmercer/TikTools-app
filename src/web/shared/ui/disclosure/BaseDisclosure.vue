<script setup lang="ts">
import { computed, ref, useId } from 'vue';
import IconChevronDown from '@/shared/ui/icon/icons/IconChevronDown.vue';
import IconChevronRight from '@/shared/ui/icon/icons/IconChevronRight.vue';

/**
 * The single disclosure primitive used in this app. Raw <details>/<summary>
 * are forbidden (see scripts/lint-custom.ts): native summaries cannot be styled or
 * placed inline consistently, and this component keeps one accessible
 * button/region pair everywhere.
 *
 * `open` stays compatible with `v-model:open`; when it is omitted the
 * component owns its state and `initiallyOpen` seeds it (like a native
 * `details open` attribute). `inline` renders inside a sentence / <li>.
 */
const props = withDefaults(defineProps<{
  title?: string;
  count?: number;
  initiallyOpen?: boolean;
  open?: boolean;
  inline?: boolean;
  dense?: boolean;
  toggleClass?: string;
}>(), { title: '', count: undefined, open: undefined, initiallyOpen: false, inline: false, dense: false, toggleClass: '' });

const emit = defineEmits<{ 'update:open': [value: boolean] }>();
const localOpen = ref(props.initiallyOpen);
const expanded = computed({
  get: () => props.open ?? localOpen.value,
  set: (value: boolean) => {
    localOpen.value = value;
    emit('update:open', value);
  },
});
const id = useId();
const toggleId = `${id}-toggle`;
</script>

<template>
  <component
    :is="inline ? 'span' : 'section'"
    class="base-disclosure"
    :class="{ 'base-disclosure--inline': inline, 'base-disclosure--dense': dense }"
  >
    <button
      :id="toggleId"
      class="base-disclosure__toggle"
      :class="toggleClass"
      type="button"
      :aria-expanded="expanded"
      :aria-controls="id"
      @click="expanded = !expanded"
    >
      <IconChevronDown
        v-if="expanded"
        aria-hidden="true"
      />
      <IconChevronRight
        v-else
        aria-hidden="true"
      />
      <span class="base-disclosure__label"><slot name="summary">{{ title }}</slot></span>
      <span
        v-if="count !== undefined"
        class="base-disclosure__count"
      >{{ count }}</span>
    </button>
    <div
      :id="id"
      class="base-disclosure__body"
      :class="{ 'base-disclosure__body--closed': !expanded }"
      role="region"
      :aria-labelledby="toggleId"
      :aria-hidden="!expanded"
    >
      <div class="base-disclosure__inner">
        <slot />
      </div>
    </div>
  </component>
</template>
