<script setup lang="ts">
import { computed } from 'vue';
import OverlayItemCard from '../../../../widgets/runtime/render/OverlayItemCard.vue';
import { compileLegacyDocument } from '../../../../widgets/runtime/compile-legacy.ts';
import { styleVariables } from '../../../../widgets/sdk/template.ts';
import type { OverlayItemState } from '../../../../widgets/runtime/document.ts';
import type { WidgetElement } from '../../../../shared/cloud-overlay-schema.ts';

const props = defineProps<{ element: WidgetElement }>();

/** The same compilation the OBS runtime performs for the embedded design. */
const document = computed(() => compileLegacyDocument(props.element.widget.kind, '', props.element.widget.design));
const variables = computed(() => styleVariables(document.value.style));
/** Static preview item: the widget card renders with sample identity text. */
const item: OverlayItemState = { key: 'preview', displayName: 'Ada', uniqueId: 'ada', avatarUrl: null };
</script>

<template>
  <div
    class="cloud-widget-preview"
    :style="variables"
  >
    <OverlayItemCard
      :document="document"
      :item="item"
    />
  </div>
</template>
