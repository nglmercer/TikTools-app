<script setup lang="ts">
import { computed, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { OVERLAY_KINDS, type OverlayKind, type WidgetElement } from '../../../../shared/cloud-overlay-schema.ts';
import type { WidgetStyle } from '../../../../widgets/sdk/template.ts';
import { useCloudOverlayStore } from '@/entities/overlay/model/cloud-overlay-store.ts';
import { useDesignEditor } from '@/features/edit-overlay-design/model/use-design-editor.ts';
import DesignInspector from '@/features/edit-overlay-design/ui/DesignInspector.vue';
import BaseComboBox from '@/shared/ui/combo-box/BaseComboBox.vue';

const props = defineProps<{ element: WidgetElement }>();
const { t } = useI18n();
const overlay = useCloudOverlayStore();

function clone(design: WidgetStyle): WidgetStyle {
  return JSON.parse(JSON.stringify(design));
}

let baseline = clone(props.element.widget.design);

const kindOptions = computed(() => OVERLAY_KINDS.map((kind) => ({ value: kind, label: t(`cloudOverlays.kinds.${kind}`) })));

const kind = computed<OverlayKind>({
  get: () => props.element.widget.kind,
  set: (value) => update({ kind: value }),
});

const design = computed<WidgetStyle>({
  get: () => props.element.widget.design,
  set: (value) => update({ design: value }),
});

function update(change: Partial<WidgetElement['widget']>): void {
  overlay.replaceElement(props.element.id, { ...props.element, widget: { ...props.element.widget, ...change } });
}

const editor = useDesignEditor(kind, design, {
  layer: (seed) => seed.field ? t(`overlays.editor.fields.${seed.field}`) : t(`overlays.editor.layerKinds.${seed.kind}`),
  newLayer: (layerKind) => t(`overlays.editor.layerKinds.${layerKind}`),
  newText: () => t('overlays.editor.newText'),
});

// The design editor owns its own draft; mirror every committed change into the
// cloud element so the outer document, preview and OBS URL stay in sync.
watch(editor.draft, (value) => { design.value = value; }, { deep: true });
watch(kind, () => editor.load());

async function save(): Promise<void> {
  if (await overlay.save()) {
    baseline = clone(design.value);
    editor.load();
  }
}

function discard(): void {
  design.value = baseline;
  editor.load();
}
</script>

<template>
  <div class="cloud-overlays__widget-design">
    <BaseComboBox
      class="cloud-overlays__widget-kind"
      :model-value="kind"
      :options="kindOptions"
      :aria-label="t('cloudOverlays.kind')"
      @update:model-value="kind = $event as OverlayKind"
    />
    <DesignInspector
      :editor="editor"
      :saving="overlay.saving"
      :error="overlay.error"
      @save="save"
      @discard="discard"
    />
  </div>
</template>
