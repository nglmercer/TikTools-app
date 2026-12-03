<script setup lang="ts">
import { computed, onMounted, onBeforeUnmount, ref, useTemplateRef } from 'vue';
import OverlayHost from '../../../../widgets/runtime/OverlayHost.vue';
import { compileLegacyDocument } from '../../../../widgets/runtime/compile-legacy.ts';
import type { OverlayKind } from '../../../../widgets/runtime/document.ts';
import type { WidgetStyle } from '../../../../widgets/sdk/template.ts';

const props = defineProps<{ kind: OverlayKind; design?: WidgetStyle; label: string }>();
const document = computed(() => compileLegacyDocument(props.kind, '', props.design ?? {}));
const frame = useTemplateRef('frame');
const scale = ref(0.5);
let observer: ResizeObserver | undefined;
onMounted(() => {
  observer = new ResizeObserver(([entry]) => { if (entry) scale.value = entry.contentRect.width / 640; });
  if (frame.value) observer.observe(frame.value);
});
onBeforeUnmount(() => observer?.disconnect());
</script>

<template>
  <div
    ref="frame"
    class="library-preview"
    role="img"
    :aria-label="label"
  >
    <div
      class="library-preview__stage"
      :style="{ transform: `scale(${scale})` }"
      aria-hidden="true"
      inert
    >
      <OverlayHost
        :document="document"
        mode="preview"
      />
    </div>
  </div>
</template>

<style scoped>
.library-preview { position:relative; width:100%; aspect-ratio:16 / 9; overflow:hidden; background-color:var(--color-bg-app); background-image:conic-gradient(var(--color-bg-panel) 25%, transparent 0 50%, var(--color-bg-panel) 0 75%, transparent 0); background-size:20px 20px; }
.library-preview__stage { width:640px; height:360px; transform-origin:top left; pointer-events:none; }
</style>
