<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { overlayBoxStyle, overlayFrameStyle } from '../../../../shared/cloud-overlay-geometry.ts';
import type { OverlayDocument, OverlayElement } from '../../../../shared/cloud-overlay-schema.ts';

const props = defineProps<{ document: OverlayDocument }>();
const { t } = useI18n();

const frame = computed(() => overlayFrameStyle(props.document));

/** Element geometry comes from the shared overlay layout, so the preview matches OBS. */
function box(element: OverlayElement): Record<string, string> {
  return { ...overlayBoxStyle(props.document.canvas, element) };
}

/** Text shows its static value, or a sample for a live field. Art and avatars are placeholders. */
function label(element: OverlayElement): string {
  if (element.type === 'text') {
    return element.source.kind === 'static' ? element.source.text : `{${element.source.field}}`;
  }
  return element.type === 'avatar' ? t('cloudOverlays.preview.avatar') : t('cloudOverlays.preview.art');
}
</script>

<template>
  <div
    class="cloud-overlay-preview"
    :style="frame"
    role="img"
    :aria-label="t('cloudOverlays.preview.label')"
  >
    <div
      v-for="element in props.document.elements"
      :key="element.id"
      class="cloud-overlay-preview__box"
      :class="`cloud-overlay-preview__box--${element.type}`"
      :style="box(element)"
    >
      {{ label(element) }}
    </div>
  </div>
</template>
