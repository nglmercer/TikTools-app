<script setup lang="ts">
import { storeToRefs } from 'pinia';
import { computed, markRaw, onBeforeUnmount, onMounted, ref, shallowRef, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import type { WidgetLayer, WidgetLayerSeed } from '../../../../widgets/sdk/template.ts';
import type { OverlayKind } from '../../../../widgets/runtime/document.ts';
import { cloneDesign } from '@/entities/overlay/lib/editor-history.ts';
import { gatewayTone, isOverlayKind, overlayKinds } from '@/entities/overlay/lib/overlay-host.ts';
import { useOverlaysStore } from '@/entities/overlay/model/overlays-store.ts';
import { useCapabilityStore } from '@/entities/runtime/model/capabilities-store.ts';
import { useDesignEditor } from '@/features/edit-overlay-design/model/use-design-editor.ts';
import GuideButton from '@/features/guided-help/ui/GuideButton.vue';
import EditorDocumentBar from '@/shared/ui/editor/EditorDocumentBar.vue';
import EditorWorkspace from '@/shared/ui/editor/EditorWorkspace.vue';
import DesignInspector from '@/features/edit-overlay-design/ui/DesignInspector.vue';
import LayersEditor from '@/features/edit-overlay-design/ui/LayersEditor.vue';
import OverlayEditorPanel, { type OverlayPanelTab } from '@/features/edit-overlay-design/ui/OverlayEditorPanel.vue';
import { loadViewState, saveViewState } from '@/shared/lib/view-state.ts';
import { errorMessage } from '@/shared/api/control-client.ts';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import BaseIconButton from '@/shared/ui/button/BaseIconButton.vue';
import BaseTextField from '@/shared/ui/text-field/BaseTextField.vue';
import BaseMenu from '@/shared/ui/menu/BaseMenu.vue';
import type { MenuAction, MenuEntry } from '@/shared/ui/menu/menu-types.ts';
import BaseConfirmDialog from '@/shared/ui/dialog/BaseConfirmDialog.vue';
import type { Component } from 'vue';
import IconChat from '@/shared/ui/icon/icons/IconChat.vue';
import IconCheck from '@/shared/ui/icon/icons/IconCheck.vue';
import IconDiamond from '@/shared/ui/icon/icons/IconDiamond.vue';
import IconGift from '@/shared/ui/icon/icons/IconGift.vue';
import IconHeart from '@/shared/ui/icon/icons/IconHeart.vue';
import IconLink from '@/shared/ui/icon/icons/IconLink.vue';
import IconTrophy from '@/shared/ui/icon/icons/IconTrophy.vue';
import IconUsers from '@/shared/ui/icon/icons/IconUsers.vue';
import IconClose from '@/shared/ui/icon/icons/IconClose.vue';
import IconEye from '@/shared/ui/icon/icons/IconEye.vue';
import IconFilter from '@/shared/ui/icon/icons/IconFilter.vue';
import IconGlobe from '@/shared/ui/icon/icons/IconGlobe.vue';
import IconGrid from '@/shared/ui/icon/icons/IconGrid.vue';
import IconPencil from '@/shared/ui/icon/icons/IconPencil.vue';
import IconSearch from '@/shared/ui/icon/icons/IconSearch.vue';
import IconLayers from '@/shared/ui/icon/icons/IconLayers.vue';
import IconExpandAll from '@/shared/ui/icon/icons/IconExpandAll.vue';
import IconMinus from '@/shared/ui/icon/icons/IconMinus.vue';
import IconPlus from '@/shared/ui/icon/icons/IconPlus.vue';
import IconRefresh from '@/shared/ui/icon/icons/IconRefresh.vue';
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
const layerSelection = ref<string | null>(null);
// Proposal 1 layout: the widget list owns the sidebar; the editor panel
// (Capas/Propiedades tabs) deploys over the workspace on desktop and becomes
// a separate screen below the preview on narrow viewports (<900px, the
// EditorWorkspace stacking breakpoint).
const query = ref('');
const kindFilter = ref<'all' | OverlayKind>('all');
const filterOpen = ref(false);
const filterAnchor = shallowRef<HTMLElement | null>(null);
const inspectorOpen = ref(false);
const mobileScreen = ref<'widgets' | 'preview'>('widgets');
const mobilePanelOpen = ref(false);
const panelTab = ref<OverlayPanelTab>('capas');
const gridOn = ref(false);
const narrowQuery = window.matchMedia('(max-width: 899px)');
const narrow = ref(narrowQuery.matches);
const inspectorVisible = computed(() => (narrow.value ? mobileScreen.value === 'preview' && mobilePanelOpen.value : inspectorOpen.value));
const zoomIndex = ref(2);
const ZOOM_LEVELS = [0.5, 0.75, 1, 1.25, 1.5, 2] as const;
const zoom = computed(() => ZOOM_LEVELS[zoomIndex.value] ?? 1);

const source = computed(() => designs.value[kind.value] ?? {});
const editor = useDesignEditor(kind, source, {
  layer: (seed: WidgetLayerSeed) =>
    seed.field ? t(`overlays.editor.fields.${seed.field}`) : t(`overlays.editor.layerKinds.${seed.kind}`),
  newLayer: (layerKind: WidgetLayer['kind']) => t(`overlays.editor.layerKinds.${layerKind}`),
  newText: () => t('overlays.editor.newText'),
});

const items = computed(() => overlayKinds.map((value) => ({ kind: value, name: t(`overlays.kinds.${value}.name`) })));

const KIND_ICONS: Record<OverlayKind, Component> = {
  follow: markRaw(IconUsers),
  gift: markRaw(IconGift),
  chat: markRaw(IconChat),
  share: markRaw(IconLink),
  subscribe: markRaw(IconDiamond),
  likes: markRaw(IconHeart),
  ranking: markRaw(IconTrophy),
};
const tone = computed(() => gatewayTone(status.value?.state ?? null));
const gatewayText = computed(() => {
  const current = status.value;
  if (!current) return t('overlays.gateway.states.checking');
  return t(`overlays.gateway.states.${current.state}`, { port: current.port });
});
const gatewayHint = computed(() => statusError.value ?? status.value?.error ?? null);
const kindName = computed(() => t(`overlays.kinds.${kind.value}.name`));

function zoomBy(direction: -1 | 1): void {
  zoomIndex.value = Math.min(Math.max(zoomIndex.value + direction, 0), ZOOM_LEVELS.length - 1);
}

function fitCanvas(): void {
  zoomIndex.value = 2;
}

const filteredItems = computed(() => {
  const needle = query.value.trim().toLocaleLowerCase();
  return items.value.filter((item) =>
    (kindFilter.value === 'all' || item.kind === kindFilter.value)
    && (!needle || item.name.toLocaleLowerCase().includes(needle) || item.kind.includes(needle)),
  );
});

const filterItems = computed<MenuEntry[]>(() => [
  { id: 'all', label: t('overlayLibrary.all'), checked: kindFilter.value === 'all' },
  { type: 'separator', id: 'kinds' },
  ...items.value.map((item) => ({ id: item.kind, label: item.name, checked: kindFilter.value === item.kind })),
]);

function openFilter(event: MouseEvent): void {
  if (event.currentTarget instanceof HTMLElement) filterAnchor.value = markRaw(event.currentTarget);
  filterOpen.value = true;
}

function onFilterSelect(action: MenuAction): void {
  kindFilter.value = action.id === 'all' || !isOverlayKind(action.id) ? 'all' : action.id;
}

function openEditor(): void {
  panelTab.value = 'capas';
  if (narrow.value) {
    mobileScreen.value = 'preview';
    mobilePanelOpen.value = true;
  } else inspectorOpen.value = true;
}

function pickWidget(next: OverlayKind): void {
  // Desktop: pressing a widget deploys the editor panel. Mobile: it only
  // moves forward to the preview; the editor is the next screen after that.
  if (narrow.value) {
    mobileScreen.value = 'preview';
    mobilePanelOpen.value = false;
  } else {
    inspectorOpen.value = true;
    panelTab.value = 'capas';
  }
  requestKind(next);
}

function closeEditor(): void {
  if (narrow.value) mobilePanelOpen.value = false;
  else inspectorOpen.value = false;
}

watch(layerSelection, (id) => {
  // Desktop: pressing a layer deploys its details in the Capas tab itself.
  if (id && !narrow.value) inspectorOpen.value = true;
});

function onNarrowChange(event: MediaQueryListEvent): void {
  narrow.value = event.matches;
  if (!event.matches) mobileScreen.value = 'widgets';
}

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
  narrowQuery.addEventListener('change', onNarrowChange);
  void store.refresh();
  void store.loadDesigns();
});

onBeforeUnmount(() => {
  narrowQuery.removeEventListener('change', onNarrowChange);
  store.dispose();
});
</script>

<template>
  <div
    class="overlays-page"
    :class="{ 'overlays-page--mobile-editing': narrow && mobilePanelOpen }"
    data-guide-scope="overlays"
  >
    <EditorDocumentBar
      :dirty="editor.dirty.value"
      :can-undo="editor.canUndo.value"
      :can-redo="editor.canRedo.value"
      :dirty-label="t('overlays.editor.unsaved')"
      :undo-label="t('overlays.editor.undo')"
      :redo-label="t('overlays.editor.redo')"
      :discard-label="t('overlays.editor.discard')"
      :save-label="saving ? t('overlays.editor.saving') : t('overlays.editor.save')"
      :disabled="saving"
      @undo="editor.undo()"
      @redo="editor.redo()"
      @discard="confirmOpen = true"
      @save="save"
    >
      <template #document>
        <span
          v-if="narrow"
          class="overlays-page__mobile-nav"
          role="group"
          :aria-label="t('navigation.overlays')"
        >
          <BaseIconButton
            :label="t('overlays.widgets')"
            size="sm"
            :pressed="mobileScreen === 'widgets'"
            @click="mobileScreen = 'widgets'"
          >
            <IconLayers />
          </BaseIconButton>
          <BaseIconButton
            :label="t('overlays.preview.title')"
            size="sm"
            :pressed="mobileScreen === 'preview'"
            @click="mobileScreen = 'preview'"
          >
            <IconEye />
          </BaseIconButton>
          <BaseIconButton
            :label="t('overlays.editor.title')"
            size="sm"
            :pressed="mobilePanelOpen"
            @click="openEditor"
          >
            <IconPencil />
          </BaseIconButton>
        </span>
        <component
          :is="KIND_ICONS[kind]"
          class="overlays-page__kind-icon"
        />
        <strong class="overlays-page__doc-name">{{ kindName }}</strong>
      </template>
      <template #actions>
        <GuideButton
          tour="overlay"
          :capabilities="capabilities"
          :task-state="() => ({ 'overlay.previewed': saved })"
        />
        <BaseButton
          v-if="cloudAvailable"
          data-guide="overlay-cloud-open"
          :aria-label="t('overlays.cloud')"
          :title="t('overlayLibrary.browse')"
          aria-haspopup="dialog"
          @click="cloudOpen = true"
        >
          <template #icon>
            <IconGlobe />
          </template>{{ t('overlayLibrary.browse') }}
        </BaseButton>
        <BaseIconButton
          class="overlays-page__gateway-btn"
          :class="`overlays-page__gateway--${tone}`"
          data-guide="overlay-gateway"
          :label="gatewayText"
          :hint="gatewayHint || gatewayText"
          size="sm"
          :disabled="refreshing"
          @click="store.refresh()"
        >
          <IconRefresh />
        </BaseIconButton>
        <BaseButton
          v-if="!narrow"
          size="sm"
          :pressed="inspectorOpen"
          :aria-label="t('overlays.editor.title')"
          :title="t('overlays.editor.title')"
          @click="inspectorOpen = !inspectorOpen"
        >
          <template #icon>
            <IconPencil />
          </template>{{ t('overlays.editor.title') }}
        </BaseButton>
      </template>
    </EditorDocumentBar>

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
    <EditorWorkspace
      class="overlays-page__workspace"
      :class="{ 'overlays-page__workspace--grid': gridOn }"
      storage-key="local-overlays"
      :sidebar-open="!(narrow && mobileScreen !== 'widgets')"
      :center-open="!(narrow && mobileScreen === 'widgets')"
      :inspector-open="inspectorVisible"
      :sidebar-resize-label="t('overlays.editor.resizeSidebar')"
      :inspector-resize-label="t('overlays.editor.resizeInspector')"
    >
      <template #sidebar>
        <BasePanel
          class="overlays-page__list"
          :title="t('overlays.widgets')"
          flush
        >
          <div class="overlays-page__widget-tools">
            <BaseTextField
              v-model="query"
              type="search"
              :placeholder="t('overlayLibrary.search')"
              :aria-label="t('overlayLibrary.search')"
            >
              <template #prefix>
                <IconSearch />
              </template>
            </BaseTextField>
            <BaseIconButton
              :label="t('overlayLibrary.kind')"
              aria-haspopup="menu"
              :pressed="kindFilter !== 'all'"
              @click="openFilter"
            >
              <IconFilter />
            </BaseIconButton>
          </div>
          <BaseMenu
            v-model:open="filterOpen"
            :items="filterItems"
            :anchor="filterAnchor"
            placement="bottom-end"
            @select="onFilterSelect"
          />
          <ul
            class="overlays-page__widget-list"
            data-guide="overlay-widgets"
          >
            <li
              v-for="item in filteredItems"
              :key="item.kind"
            >
              <button
                type="button"
                class="overlays-page__widget-item"
                :aria-current="item.kind === kind"
                @click="pickWidget(item.kind)"
              >
                <component
                  :is="KIND_ICONS[item.kind]"
                  class="overlays-page__kind-icon"
                />
                <span class="overlays-page__kind-name">{{ item.name }}</span>
                <span
                  v-if="item.kind === kind && editor.dirty.value"
                  class="overlays-page__dirty"
                  aria-hidden="true"
                >●</span>
                <IconCheck
                  v-if="item.kind === kind"
                  class="overlays-page__kind-check"
                />
              </button>
            </li>
          </ul>
          <p
            v-if="filteredItems.length === 0"
            class="overlays-page__description"
            role="status"
          >
            {{ t('overlayLibrary.empty') }}
          </p>
        </BasePanel>
      </template>
      <template #canvas-toolbar>
        <div
          class="overlays-page__canvas-tools"
          role="group"
          :aria-label="t('cloudOverlays.canvasZoom')"
        >
          <BaseIconButton
            :label="t('cloudOverlays.zoomOut')"
            size="sm"
            :disabled="zoomIndex === 0"
            @click="zoomBy(-1)"
          >
            <IconMinus />
          </BaseIconButton>
          <output class="overlays-page__zoom">{{ Math.round(zoom * 100) }}%</output>
          <BaseIconButton
            :label="t('cloudOverlays.zoomIn')"
            size="sm"
            :disabled="zoomIndex === ZOOM_LEVELS.length - 1"
            @click="zoomBy(1)"
          >
            <IconPlus />
          </BaseIconButton>
          <BaseIconButton
            :label="t('cloudOverlays.fitCanvas')"
            size="sm"
            :disabled="zoom === 1"
            @click="fitCanvas"
          >
            <IconExpandAll />
          </BaseIconButton>
          <BaseIconButton
            :label="t('cloudOverlays.toggleGrid')"
            size="sm"
            :pressed="gridOn"
            @click="gridOn = !gridOn"
          >
            <IconGrid />
          </BaseIconButton>
          <BaseButton
            v-if="narrow && mobileScreen === 'preview' && !mobilePanelOpen"
            size="sm"
            variant="primary"
            @click="openEditor"
          >
            <template #icon>
              <IconPencil />
            </template>{{ t('overlays.editor.title') }}
          </BaseButton>
        </div>
      </template>
      <template #canvas>
        <OverlayPreviewPanel
          data-guide="overlay-preview"
          class="overlays-page__preview"
          :kind="kind"
          :design="editor.draft.value"
          :zoom="zoom"
        />
      </template>
      <template #inspector>
        <OverlayEditorPanel
          v-model:panel="panelTab"
          class="overlays-page__inspector"
        >
          <template #actions>
            <BaseButton
              v-if="narrow"
              size="sm"
              @click="closeEditor"
            >
              ← {{ t('overlays.preview.title') }}
            </BaseButton>
            <BaseIconButton
              v-else
              :label="t('common.close')"
              size="sm"
              @click="closeEditor"
            >
              <IconClose />
            </BaseIconButton>
          </template>
          <template #capas>
            <LayersEditor
              v-model:selected="layerSelection"
              :editor="editor"
            />
          </template>
          <template #propiedades>
            <DesignInspector
              hide-layers-section
              data-guide="overlay-design"
              v-model:layer-selection="layerSelection"
              :editor="editor"
              :saving="saving"
              :error="saveError"
              :status="saved ? t('overlays.editor.saved') : ''"
            />
          </template>
        </OverlayEditorPanel>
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
