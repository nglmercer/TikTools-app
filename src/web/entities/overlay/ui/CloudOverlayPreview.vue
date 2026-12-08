<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { overlayBoxStyle, overlayFrameStyle } from '../../../../shared/cloud-overlay-geometry.ts';
import { elementStyleCss } from '../../../../shared/element-style.ts';
import type { OverlayDocument, OverlayElement } from '../../../../shared/cloud-overlay-schema.ts';
import CloudWidgetPreview from './CloudWidgetPreview.vue';

const props = withDefaults(
  defineProps<{ document: OverlayDocument; selectedId?: string | null; values?: Record<string, string> }>(),
  { selectedId: null, values: () => ({}) },
);
const { t } = useI18n();

const frame = computed(() => overlayFrameStyle(props.document));

/** Element geometry comes from the shared overlay layout, so the preview matches OBS. */
function box(element: OverlayElement): Record<string, string> {
  return { ...overlayBoxStyle(props.document.canvas, element), ...elementStyleCss(element.style) };
}

/** Text shows its static value, or a sample for a live field. Widgets show their compiled preview. */
function label(element: OverlayElement): string {
  if (element.type === 'text') {
    return element.source.kind === 'static'
      ? element.source.text
      : props.values[element.source.field] ?? `{${element.source.field}}`;
  }
  if (element.type === 'widget') return t(`cloudOverlays.kinds.${element.widget.kind}`);
  return element.type === 'avatar' ? t('cloudOverlays.preview.avatar') : t('cloudOverlays.preview.art');
}
</script>

<template>
  <div
    class="cloud-overlay-preview"
    :style="frame"
    role="group"
    :aria-label="t('cloudOverlays.preview.label')"
  >
    <div
      v-for="element in props.document.elements"
      :key="element.id"
      class="cloud-overlay-preview__box"
      :class="[`cloud-overlay-preview__box--${element.type}`, { 'cloud-overlay-preview__box--selected': selectedId === element.id }]"
      :style="box(element)"
      :data-element-id="element.id"
      :title="label(element)"
    >
      <CloudWidgetPreview
        v-if="element.type === 'widget'"
        :element="element"
        :values="values"
      />
      <template v-else>{{ label(element) }}</template>
    </div>
  </div>
</template>
