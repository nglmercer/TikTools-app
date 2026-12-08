<script setup lang="ts">
import { storeToRefs } from 'pinia';
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import type { WidgetLayer, WidgetLayerSeed } from '../../../../widgets/sdk/template.ts';
import type { OverlayKind } from '../../../../widgets/runtime/document.ts';
import { cloneDesign } from '@/entities/overlay/lib/editor-history.ts';
import { gatewayTone, isOverlayKind, overlayKinds } from '@/entities/overlay/lib/overlay-host.ts';
import { useOverlaysStore } from '@/entities/overlay/model/overlays-store.ts';
import { useCapabilityStore } from '@/entities/runtime/model/capabilities-store.ts';
import { useDesignEditor } from '@/features/edit-overlay-design/model/use-design-editor.ts';
import GuideButton from '@/features/guided-help/ui/GuideButton.vue';
import EditorWorkspace from '@/shared/ui/editor/EditorWorkspace.vue';
import DesignInspector from '@/features/edit-overlay-design/ui/DesignInspector.vue';
import { loadViewState, saveViewState } from '@/shared/lib/view-state.ts';
import { errorMessage } from '@/shared/api/control-client.ts';
import BaseComboBox from '@/shared/ui/combo-box/BaseComboBox.vue';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import BaseIconButton from '@/shared/ui/button/BaseIconButton.vue';
import BaseConfirmDialog from '@/shared/ui/dialog/BaseConfirmDialog.vue';
import IconGlobe from '@/shared/ui/icon/icons/IconGlobe.vue';
import IconLayers from '@/shared/ui/icon/icons/IconLayers.vue';
import IconRefresh from '@/shared/ui/icon/icons/IconRefresh.vue';
import BaseList from '@/shared/ui/list/BaseList.vue';
import BasePanel from '@/shared/ui/panel/BasePanel.vue';
import OverlayCloudPanel from '@/widgets/overlay-cloud/ui/OverlayCloudPanel.vue';
import OverlayPreviewPanel from '@/widgets/overlay-preview/ui/OverlayPreviewPanel.vue';

const { t } = useI18n();
const cloudOpen = ref(false);
const capabilities = useCapabilityStore();
// Cloud overlays and image packages appear only when the host announces them.
const cloudAvailable = computed(
  () => capabilities.supports('bundles.overlays.create') === true || capabilities.supports('bundles.overlays.list') === true || capabilities.supports('bundles.packages.preflight') === true,
);
const store = useOverlaysStore();
const { status, statusError, refreshing, designs, designsError } = storeToRefs(store);

const savedKind = loadViewState().widgets?.selectedKind;
const kind = ref<OverlayKind>(isOverlayKind(savedKind) ? savedKind : 'follow');
const pendingKind = ref<OverlayKind | null>(null);
const confirmOpen = ref(false);
const saving = ref(false);
const saveError = ref<string | null>(null);
const saved = ref(false);

const source = computed(() => designs.value[kind.value] ?? {});
const editor = useDesignEditor(kind, source, {
  layer: (seed: WidgetLayerSeed) =>
    seed.field ? t(`overlays.editor.fields.${seed.field}`) : t(`overlays.editor.layerKinds.${seed.kind}`),
  newLayer: (layerKind: WidgetLayer['kind']) => t(`overlays.editor.layerKinds.${layerKind}`),
  newText: () => t('overlays.editor.newText'),
});

const items = computed(() => overlayKinds.map((value) => ({ kind: value, name: t(`overlays.kinds.${value}.name`) })));
const selected = computed<OverlayKind | null>({
  get: () => kind.value,
  set: (next) => {
    if (next) requestKind(next);
  },
});
const tone = computed(() => gatewayTone(status.value?.state ?? null));
const gatewayText = computed(() => {
  const current = status.value;
  if (!current) return t('overlays.gateway.states.checking');
  return t(`overlays.gateway.states.${current.state}`, { port: current.port });
});
const gatewayHint = computed(() => statusError.value ?? status.value?.error ?? null);
const kindName = computed(() => t(`overlays.kinds.${kind.value}.name`));

function requestKind(next: OverlayKind): void {
  if (next === kind.value) return;
  if (editor.dirty.value) {
    pendingKind.value = next;
    confirmOpen.value = true;
    return;
  }
  kind.value = next;
}

function confirmDiscard(): void {
  confirmOpen.value = false;
  if (pendingKind.value) kind.value = pendingKind.value;
  else editor.load();
  pendingKind.value = null;
}

function onConfirmToggle(open: boolean): void {
  if (!open) pendingKind.value = null;
}

async function save(): Promise<void> {
  saving.value = true;
  saveError.value = null;
  try {
    await store.saveDesign(kind.value, cloneDesign(editor.draft.value));
    editor.load();
    saved.value = true;
  } catch (failure) {
    saveError.value = errorMessage(failure);
  } finally {
    saving.value = false;
  }
}

watch(kind, (value) => {
  saveViewState('widgets', { selectedKind: value });
  saved.value = false;
  saveError.value = null;
  editor.load();
});

watch(source, () => {
  if (!editor.dirty.value) editor.load();
});

watch(editor.dirty, (dirty) => {
  if (dirty) saved.value = false;
});

onMounted(() => {
  void store.refresh();
  void store.loadDesigns();
});

onBeforeUnmount(() => store.dispose());
</script>

<template>
  <div
    class="overlays-page"
    data-guide-scope="overlays"
  >
    <header class="overlays-page__toolbar">
      <div class="overlays-page__heading">
        <IconLayers /><h1>{{ t('navigation.overlays') }}</h1>
      </div>
      <div class="overlays-page__actions">
        <GuideButton
          tour="overlay"
          :capabilities="capabilities"
          :task-state="() => ({ 'overlay.previewed': saved })"
        />
        <BaseButton
          v-if="cloudAvailable"
          data-guide="overlay-cloud-open"
          :aria-label="t('overlays.cloud')"
          aria-haspopup="dialog"
          variant="primary"
          @click="cloudOpen = true"
        >
          <template #icon>
            <IconGlobe />
          </template>{{ t('overlayLibrary.browse') }}
        </BaseButton>
      </div>
      <span
        class="overlays-page__gateway"
        data-guide="overlay-gateway"
        :class="`overlays-page__gateway--${tone}`"
        role="status"
        :title="gatewayHint || undefined"
        :aria-description="gatewayHint || undefined"
      >
        <span
          class="overlays-page__dot"
          aria-hidden="true"
        />
        <span class="overlays-page__gateway-text">{{ gatewayText }}</span>
      </span>
      <BaseIconButton
        :label="t('overlays.gateway.refresh')"
        size="sm"
        :disabled="refreshing"
        @click="store.refresh()"
      >
        <IconRefresh />
      </BaseIconButton>
    </header>

    <p
      v-if="designsError"
      class="overlays-page__error"
      role="alert"
    >
      <span>{{ t('overlays.editor.loadError', { error: designsError }) }}</span>
      <BaseButton
        size="sm"
        @click="store.loadDesigns()"
      >
        {{ t('overlays.editor.retry') }}
      </BaseButton>
    </p>

    <OverlayCloudPanel
      v-if="cloudAvailable"
      v-model:open="cloudOpen"
      @select="requestKind($event); cloudOpen = false"
    />
    <BaseComboBox
      :model-value="kind"
      class="overlays-page__mobile-kind"
      :options="items.map(item => ({ value: item.kind, label: item.name }))"
      :aria-label="t('overlays.widgets')"
      @update:model-value="requestKind($event as OverlayKind)"
    />
    <EditorWorkspace
      class="overlays-page__workspace"
      storage-key="local-overlays"
      :sidebar-resize-label="t('overlays.editor.resizeSidebar')"
      :inspector-resize-label="t('overlays.editor.resizeInspector')"
    >
      <template #sidebar>
        <BasePanel
          class="overlays-page__list"
          :title="t('overlays.widgets')"
          flush
        >
          <BaseList
            v-model:selected="selected"
            data-guide="overlay-widgets"
            class="overlays-page__kinds"
            :items="items"
            :item-key="(item) => item.kind"
            :aria-label="t('overlays.widgets')"
          >
            <template #default="{ item }">
              <IconLayers class="overlays-page__kind-icon" />
              <span class="overlays-page__kind-name">{{ item.name }}</span>
              <span
                v-if="item.kind === kind && editor.dirty.value"
                class="overlays-page__dirty"
                aria-hidden="true"
              >●</span>
            </template>
          </BaseList>
        </BasePanel>
      </template>
      <template #canvas>
        <OverlayPreviewPanel
          data-guide="overlay-preview"
          class="overlays-page__preview"
          :kind="kind"
          :design="editor.draft.value"
        />
      </template>
      <template #canvas-status>
        <span>{{ t('overlays.preview.canvas') }}</span>
        <span>{{ kindName }}</span>
        <span v-if="editor.dirty.value">●</span>
        <span class="overlays-page__status-space" />
        <span>{{ gatewayText }}</span>
      </template>
      <template #inspector>
        <DesignInspector
          data-guide="overlay-design"
          class="overlays-page__inspector"
          :editor="editor"
          :saving="saving"
          :error="saveError"
          :status="saved ? t('overlays.editor.saved') : ''"
          @save="save"
          @discard="confirmOpen = true"
        />
      </template>
    </EditorWorkspace>

    <BaseConfirmDialog
      v-model:open="confirmOpen"
      :title="t('overlays.editor.discardTitle')"
      :message="t('overlays.editor.discardMessage', { name: kindName })"
      :confirm-label="t('overlays.editor.discardConfirm')"
      danger
      @confirm="confirmDiscard"
      @update:open="onConfirmToggle"
    />
  </div>
</template>
