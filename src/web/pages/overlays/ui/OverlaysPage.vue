<script setup lang="ts">
import { storeToRefs } from 'pinia';
import { computed, markRaw, nextTick, onBeforeUnmount, onMounted, ref, shallowRef, useTemplateRef, watch } from 'vue';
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
import IconChevronRight from '@/shared/ui/icon/icons/IconChevronRight.vue';
import IconEye from '@/shared/ui/icon/icons/IconEye.vue';
import IconFilter from '@/shared/ui/icon/icons/IconFilter.vue';
import IconGlobe from '@/shared/ui/icon/icons/IconGlobe.vue';
import IconGrid from '@/shared/ui/icon/icons/IconGrid.vue';
import IconPencil from '@/shared/ui/icon/icons/IconPencil.vue';
import IconSearch from '@/shared/ui/icon/icons/IconSearch.vue';
import IconLayers from '@/shared/ui/icon/icons/IconLayers.vue';
import IconMoreVertical from '@/shared/ui/icon/icons/IconMoreVertical.vue';
import IconSliders from '@/shared/ui/icon/icons/IconSliders.vue';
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
const editorTab = ref<'capas' | 'props'>('capas');
const layersEditor = useTemplateRef<InstanceType<typeof LayersEditor>>('layersEditor');
const designInspector = useTemplateRef<InstanceType<typeof DesignInspector>>('designInspector');

function openDesignOptions(event: MouseEvent): void {
  designInspector.value?.openOptions(event);
}

/** The add button lives in the pane header: it works from both tabs. */
async function openAddLayer(event: MouseEvent): Promise<void> {
  editorTab.value = 'capas';
  await nextTick();
  layersEditor.value?.openAddMenu(event);
}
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
  editorTab.value = 'capas';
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
  }
  requestKind(next);
}

function closeEditor(): void {
  if (narrow.value) mobilePanelOpen.value = false;
  else inspectorOpen.value = false;
}

watch(layerSelection, (id) => {
  // Desktop: pressing a layer deploys the editor pane with its details.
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
    class="overlays-page flex min-h-0 min-w-0 flex-1 flex-col gap-[var(--space-4)] p-[var(--space-4)] max-[800px]:overflow-x-hidden max-[800px]:overflow-y-auto max-[800px]:p-[var(--space-3)] [&_.editor-document-bar_.base-button\_\_label]:hidden"
    :class="{
      'overlays-page--mobile-editing': narrow && mobilePanelOpen,
      'max-[900px]:[&_.editor-workspace\_\_center]:flex-none': narrow && mobilePanelOpen,
    }"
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
          class="overlays-page__mobile-nav flex flex-none items-center gap-[var(--space-1)] [&>*]:flex-none"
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
            @click="mobilePanelOpen ? closeEditor() : openEditor()"
          >
            <IconPencil />
          </BaseIconButton>
        </span>
        <component
          :is="KIND_ICONS[kind]"
          class="overlays-page__kind-icon flex-none opacity-75"
        />
        <strong class="overlays-page__doc-name min-w-0 truncate font-semibold max-[900px]:hidden">{{ kindName }}</strong>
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
          class="overlays-page__gateway-btn relative after:absolute after:right-[2px] after:top-[2px] after:h-[7px] after:w-[7px] after:rounded-full after:bg-[var(--color-text-subtle)] after:content-['']"
          :class="{
            'after:bg-[var(--color-success)]': tone === 'ok',
            'after:bg-[var(--color-warning)]': tone === 'busy',
            'after:bg-[var(--color-danger)]': tone === 'error',
          }"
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
      class="overlays-page__error m-0 flex flex-none items-center gap-[var(--space-3)] rounded-[var(--radius-sm)] border-[length:var(--border-width)] border-[var(--color-danger)] px-[var(--space-4)] py-[var(--space-3)] text-[var(--color-danger-hover)]"
      role="alert"
    >
      <span class="flex-1">{{ t('overlays.editor.loadError', { error: designsError }) }}</span>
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
      class="overlays-page__workspace min-h-0 flex-1 max-[800px]:flex-none"
      :class="{
        'overlays-page__workspace--grid': gridOn,
        '[&_.overlay-preview\_\_canvas]:bg-[linear-gradient(var(--color-border-subtle)_1px,transparent_1px),linear-gradient(90deg,var(--color-border-subtle)_1px,transparent_1px)]': gridOn,
        '[&_.overlay-preview\_\_canvas]:[background-size:32px_32px]': gridOn,
      }"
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
          <div class="overlays-page__widget-tools flex items-center gap-[var(--space-2)] p-[var(--space-3)] [&>.base-text-field]:min-w-0 [&>.base-text-field]:flex-1">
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
            class="overlays-page__widget-list m-0 grid list-none gap-[2px] px-[var(--space-2)] pb-[var(--space-2)] pt-0"
            data-guide="overlay-widgets"
          >
            <li
              v-for="item in filteredItems"
              :key="item.kind"
            >
              <button
                type="button"
                class="overlays-page__widget-item flex min-h-[40px] w-full cursor-pointer items-center gap-[var(--space-2)] rounded-[var(--radius-sm)] border-[length:var(--border-width)] border-solid border-transparent bg-transparent px-[var(--space-3)] py-[var(--space-2)] text-left text-[var(--color-text)] [font:inherit] hover:bg-[var(--color-bg-overlay)] aria-[current=true]:border-[var(--color-border-selected)] aria-[current=true]:bg-[var(--color-bg-overlay)]"
                :aria-current="item.kind === kind"
                @click="pickWidget(item.kind)"
              >
                <component
                  :is="KIND_ICONS[item.kind]"
                  class="overlays-page__kind-icon flex-none opacity-75"
                />
                <span class="overlays-page__kind-name min-w-0 flex-1 truncate">{{ item.name }}</span>
                <span
                  v-if="item.kind === kind && editor.dirty.value"
                  class="overlays-page__dirty text-[length:8px] text-[var(--color-warning)]"
                  aria-hidden="true"
                >●</span>
                <IconCheck
                  v-if="item.kind === kind"
                  class="overlays-page__kind-check flex-none text-[var(--color-accent)]"
                />
              </button>
            </li>
          </ul>
          <p
            v-if="filteredItems.length === 0"
            class="overlays-page__description m-0 whitespace-normal p-[var(--space-2)] text-[length:var(--font-size-sm)] text-[var(--color-text-subtle)]"
            role="status"
          >
            {{ t('overlayLibrary.empty') }}
          </p>
        </BasePanel>
      </template>
      <template #canvas-toolbar>
        <div
          class="overlays-page__canvas-tools flex items-center gap-[var(--space-1)]"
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
          <output class="overlays-page__zoom min-w-[44px] text-center text-[length:var(--font-size-sm)] text-[var(--color-text-muted)] [font-variant-numeric:tabular-nums]">{{ Math.round(zoom * 100) }}%</output>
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
          class="overlays-page__preview max-[800px]:min-h-[300px]"
          :class="{ 'max-[900px]:min-h-[280px]': narrow && mobilePanelOpen }"
          :kind="kind"
          :design="editor.draft.value"
          :zoom="zoom"
        />
      </template>
      <template #inspector>
        <div class="overlays-page__inspector overlays-page__editor-pane flex h-full min-h-0 flex-col gap-[var(--space-4)] overflow-hidden pb-[var(--space-4)] max-[800px]:h-auto max-[800px]:min-h-[360px] [&_.base-form-grid]:grid-cols-[minmax(0,1fr)] [&_.base-form-grid]:gap-[var(--space-2)] [&_.base-form-row\_\_label]:justify-self-start [&_.base-form-row\_\_label]:text-left [&_.base-segmented]:h-auto [&_.base-segmented]:w-full [&_.base-segmented]:flex-wrap [&_.base-segmented\_\_option]:flex-[1_1_auto] [&_.base-slider]:min-w-0 [&_.design-inspector]:flex-none [&_.design-inspector]:h-auto [&_.layers-editor]:px-[var(--space-3)] [&_.layers-editor]:pb-[var(--space-3)] [&_.layers-editor]:pt-0">
          <div class="overlays-page__editor-head flex items-center gap-[var(--space-2)] px-[var(--space-3)] pb-0 pt-[var(--space-3)]">
            <BaseButton
              size="sm"
              @click="openAddLayer"
            >
              <template #icon>
                <IconPlus />
              </template>{{ t('overlays.editor.addLayer') }}
            </BaseButton>
            <BaseIconButton
              :label="t('overlays.editor.options')"
              size="sm"
              aria-haspopup="menu"
              :disabled="saving"
              @click="openDesignOptions"
            >
              <IconMoreVertical />
            </BaseIconButton>
            <span
              role="status"
              class="overlays-page__editor-status min-w-0 flex-1 truncate text-left text-[length:var(--font-size-sm)]"
              :class="saveError ? 'text-[var(--color-danger-hover)]' : 'text-[var(--color-success)]'"
            >{{ saveError || (saved ? t('overlays.editor.saved') : '') }}</span>
            <BaseIconButton
              v-if="!narrow"
              :label="t('overlays.editor.title')"
              size="sm"
              @click="closeEditor"
            >
              <IconChevronRight />
            </BaseIconButton>
          </div>
          <!-- Literal class strings on purpose: the utility extractor does not
               discover strings returned from helpers (nglmercer/tailwind-rs#72). -->
          <div
            class="overlays-page__editor-tabs mx-[var(--space-3)] flex gap-[2px] rounded-md border border-[var(--color-border)] bg-[var(--color-bg-control-active)] p-[3px]"
            role="tablist"
            :aria-label="t('overlays.editor.title')"
          >
            <button
              type="button"
              role="tab"
              class="flex min-h-9 flex-1 cursor-pointer items-center justify-center gap-1.5 rounded border-0 px-3 text-[length:var(--font-size-md)]"
              :class="{
                'bg-[var(--color-accent)] text-[var(--color-text-on-accent)]': editorTab === 'capas',
                'bg-transparent text-[var(--color-text-muted)]': editorTab !== 'capas',
              }"
              :aria-selected="editorTab === 'capas'"
              @click="editorTab = 'capas'"
            >
              <IconLayers :size="18" />{{ t('overlays.editor.sections.layers') }}
            </button>
            <button
              type="button"
              role="tab"
              class="flex min-h-9 flex-1 cursor-pointer items-center justify-center gap-1.5 rounded border-0 px-3 text-[length:var(--font-size-md)]"
              :class="{
                'bg-[var(--color-accent)] text-[var(--color-text-on-accent)]': editorTab === 'props',
                'bg-transparent text-[var(--color-text-muted)]': editorTab !== 'props',
              }"
              :aria-selected="editorTab === 'props'"
              @click="editorTab = 'props'"
            >
              <IconSliders :size="18" />{{ t('overlays.editor.title') }}
            </button>
          </div>
          <div
            v-show="editorTab === 'capas'"
            class="flex min-h-0 flex-1 flex-col"
          >
            <LayersEditor
              ref="layersEditor"
              v-model:selected="layerSelection"
              :editor="editor"
              stacked
            />
          </div>
          <div
            v-show="editorTab === 'props'"
            class="min-h-0 flex-1 overflow-y-auto px-[var(--space-3)] pb-[var(--space-3)]"
          >
            <DesignInspector
              ref="designInspector"
              hide-layers-section
              embedded
              hide-embedded-options
              class="design-inspector--embedded"
              data-guide="overlay-design"
              v-model:layer-selection="layerSelection"
              :editor="editor"
              :saving="saving"
            />
          </div>
        </div>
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
