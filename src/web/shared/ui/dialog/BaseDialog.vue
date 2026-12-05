<script setup lang="ts">
import { onMounted, useId, useTemplateRef, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import BaseIconButton from '@/shared/ui/button/BaseIconButton.vue';
import IconClose from '@/shared/ui/icon/icons/IconClose.vue';

const props = withDefaults(
  defineProps<{
    title: string;
    width?: number;
    closable?: boolean;
    /** Take over the viewport on phones; keep the normal width on desktop. */
    mobileFullscreen?: boolean;
  }>(),
  { width: 480, closable: true, mobileFullscreen: false },
);

const open = defineModel<boolean>('open', { default: false });
const { t } = useI18n();
const titleId = useId();
const dialog = useTemplateRef('dialog');

function sync(isOpen: boolean): void {
  const element = dialog.value;
  if (!element) return;
  if (isOpen && !element.open) element.showModal();
  else if (!isOpen && element.open) element.close();
}

function onCancel(event: Event, closable: boolean): void {
  if (!closable) event.preventDefault();
}

watch(open, sync, { flush: 'post' });
onMounted(() => sync(open.value));
</script>

<template>
  <dialog
    ref="dialog"
    class="base-dialog"
    :class="{ 'base-dialog--fullscreen': props.mobileFullscreen }"
    :aria-labelledby="titleId"
    :style="{ width: `${width}px` }"
    @cancel="onCancel($event, closable)"
    @close="open = false"
  >
    <template v-if="open">
      <header class="base-dialog__header">
        <h2
          :id="titleId"
          class="base-dialog__title"
        >
          {{ title }}
        </h2>
        <slot name="header-actions" />
        <BaseIconButton
          v-if="closable"
          :label="t('common.close')"
          size="sm"
          @click="open = false"
        >
          <IconClose />
        </BaseIconButton>
      </header>
      <div class="base-dialog__body">
        <slot />
      </div>
      <footer
        v-if="$slots.footer || $slots['footer-start']"
        class="base-dialog__footer"
      >
        <slot name="footer-start" />
        <span class="base-dialog__spacer" />
        <slot name="footer" />
      </footer>
    </template>
  </dialog>
</template>
