<script setup lang="ts">
import { computed } from 'vue';
import OverlayItemCard from '../../../../widgets/runtime/render/OverlayItemCard.vue';
import { compileLegacyDocument } from '../../../../widgets/runtime/compile-legacy.ts';
import { styleVariables } from '../../../../widgets/sdk/template.ts';
import type { OverlayItemState } from '../../../../widgets/runtime/document.ts';
import type { WidgetElement } from '../../../../shared/cloud-overlay-schema.ts';

const props = withDefaults(defineProps<{ element: WidgetElement; values?: Record<string, string> }>(), { values: () => ({}) });

/** The same compilation the OBS runtime performs for the embedded design. */
const document = computed(() => compileLegacyDocument(props.element.widget.kind, '', props.element.widget.design));
const variables = computed(() => styleVariables(document.value.style));
/** Static preview item built from the sticky live values, if any. */
const item = computed<OverlayItemState>(() => {
  const sticky = props.values;
  const count = Number(sticky['gift.count']);
  const diamonds = Number(sticky['gift.diamonds']);
  return {
    key: 'preview',
    displayName: sticky['viewer.name'] ?? 'Ada',
    uniqueId: sticky['viewer.handle'] ?? 'ada',
    avatarUrl: null,
    ...(sticky['gift.name'] ? { giftName: sticky['gift.name'] } : {}),
    ...(sticky['chat.message'] ? { text: sticky['chat.message'] } : {}),
    ...(Number.isFinite(count) && count > 0 ? { count } : {}),
    ...(Number.isFinite(diamonds) && diamonds > 0 ? { totalDiamonds: diamonds } : {}),
  };
});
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
