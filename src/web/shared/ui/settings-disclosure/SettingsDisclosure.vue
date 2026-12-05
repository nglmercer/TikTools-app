<script setup lang="ts">
import { computed, ref, useId } from 'vue';
import IconChevronRight from '@/shared/ui/icon/icons/IconChevronRight.vue';
const props = withDefaults(defineProps<{ title: string; initiallyOpen?: boolean; open?: boolean }>(), { open: undefined });
const emit = defineEmits<{ 'update:open': [value: boolean] }>();
const localOpen = ref(props.initiallyOpen ?? false);
const expanded = computed({ get: () => props.open ?? localOpen.value, set: (value: boolean) => { localOpen.value = value; emit('update:open', value); } });
const id = useId();
</script>

<template>
  <section class="settings-disclosure">
    <button
      :id="`${id}-toggle`"
      type="button"
      class="settings-disclosure__toggle"
      :aria-expanded="expanded"
      :aria-controls="`${id}-content`"
      @click="expanded = !expanded"
    >
      <IconChevronRight
        :class="{ 'settings-disclosure__arrow--open': expanded }"
        aria-hidden="true"
      />
      <span>{{ title }}</span>
    </button>
    <div
      v-show="expanded"
      :id="`${id}-content`"
      class="settings-disclosure__content"
      role="region"
      :aria-labelledby="`${id}-toggle`"
    >
      <slot />
    </div>
  </section>
</template>
