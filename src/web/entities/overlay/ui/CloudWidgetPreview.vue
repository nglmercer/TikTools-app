<script setup lang="ts">
import { computed } from 'vue';
import OverlayCanvas from '../../../../widgets/runtime/render/OverlayCanvas.vue';
import { compileLegacyDocument } from '../../../../widgets/runtime/compile-legacy.ts';
import type { WidgetElement } from '../../../../shared/cloud-overlay-schema.ts';

const props = defineProps<{ element: WidgetElement }>();

/** The same compilation the OBS runtime performs for the embedded design. */
const document = computed(() => compileLegacyDocument(props.element.widget.kind, '', props.element.widget.design));
</script>

<template>
  <OverlayCanvas
    class="cloud-widget-preview"
    :document="document"
    :item="null"
    :sticky-values="{}"
  />
</template>
