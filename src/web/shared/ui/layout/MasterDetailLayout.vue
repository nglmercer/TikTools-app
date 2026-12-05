<script setup lang="ts">
import { nextTick, ref, watch } from 'vue';
import IconChevronLeft from '@/shared/ui/icon/icons/IconChevronLeft.vue';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import BaseSplitter from '@/shared/ui/splitter/BaseSplitter.vue';

const props = withDefaults(defineProps<{
  narrow: boolean;
  detailOpen: boolean;
  backLabel: string;
  detailTitle?: string;
  min?: number;
  max?: number;
}>(), { detailTitle: '', min: 240, max: 900 });
const size = defineModel<number>('size', { default: 300 });
defineEmits<{ back: [] }>();
const root = ref<HTMLElement | null>(null);
let returnFocus: HTMLElement | null = null;
watch(() => props.narrow && props.detailOpen, async (open, previous) => {
  if (open) {
    returnFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    await nextTick();
    root.value?.querySelector<HTMLButtonElement>('.master-detail__back button')?.focus();
  } else if (previous && returnFocus?.isConnected) {
    await nextTick();
    returnFocus.focus();
  }
});
</script>

<template>
  <div
    ref="root"
    class="master-detail"
    :class="{ 'master-detail--narrow': narrow, 'master-detail--detail': narrow && detailOpen }"
  >
    <BaseSplitter
      v-model:size="size"
      :min="min"
      :max="max"
      class="master-detail__splitter"
    >
      <template #start>
        <!-- Keep the collection and editor mounted so resizing never discards a draft. -->
        <div
          class="master-detail__master"
          :hidden="narrow && detailOpen"
        >
          <slot name="master" />
        </div>
      </template>
      <template #end>
        <div
          class="master-detail__detail"
          :hidden="narrow && !detailOpen"
        >
          <header
            v-if="narrow && detailOpen"
            class="master-detail__header"
          >
            <span class="master-detail__back"><BaseButton @click="$emit('back')"><template #icon><IconChevronLeft /></template>{{ backLabel }}</BaseButton></span>
            <span
              v-if="detailTitle"
              class="master-detail__title"
            >{{ detailTitle }}</span>
            <slot name="detail-actions" />
          </header>
          <div class="master-detail__body">
            <slot name="detail" />
          </div>
        </div>
      </template>
    </BaseSplitter>
  </div>
</template>
