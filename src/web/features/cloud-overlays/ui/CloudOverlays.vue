<script setup lang="ts">
import { computed, markRaw, ref, watch, type Component } from 'vue';
import { failureText } from '@/shared/api/cloud-failure.ts';
import { useI18n } from 'vue-i18n';
import { MAX_ELEMENTS, OVERLAY_FIELDS, OVERLAY_KINDS, type OverlayElement, type OverlayKind } from '../../../../shared/cloud-overlay-schema.ts';
import { useCloudOverlayStore } from '@/entities/overlay/model/cloud-overlay-store.ts';
import { useLivePreview } from '../model/use-live-preview.ts';
import { useBundlesStore } from '@/entities/cloud-bundles/model/bundles-store.ts';
import CloudOverlayStage from './CloudOverlayStage.vue';
import CloudWidgetInspector from './CloudWidgetInspector.vue';
import CloudElementStyleEditor from './CloudElementStyleEditor.vue';
import CloudImageUpload from '@/features/cloud-bundles/ui/CloudImageUpload.vue';
import BaseAlert from '@/shared/ui/alert/BaseAlert.vue';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import BaseIconButton from '@/shared/ui/button/BaseIconButton.vue';
import BaseCheckbox from '@/shared/ui/checkbox/BaseCheckbox.vue';
import BaseComboBox from '@/shared/ui/combo-box/BaseComboBox.vue';
import BaseEmptyState from '@/shared/ui/empty-state/BaseEmptyState.vue';
import BaseFormGrid from '@/shared/ui/form/BaseFormGrid.vue';
import BaseFormRow from '@/shared/ui/form/BaseFormRow.vue';
import IconAlignBottom from '@/shared/ui/icon/icons/IconAlignBottom.vue';
import IconAlignCenterX from '@/shared/ui/icon/icons/IconAlignCenterX.vue';
import IconAlignLeft from '@/shared/ui/icon/icons/IconAlignLeft.vue';
import IconAlignMiddleY from '@/shared/ui/icon/icons/IconAlignMiddleY.vue';
import IconAlignRight from '@/shared/ui/icon/icons/IconAlignRight.vue';
import IconAlignTop from '@/shared/ui/icon/icons/IconAlignTop.vue';
import IconBringFront from '@/shared/ui/icon/icons/IconBringFront.vue';
import IconDistributeX from '@/shared/ui/icon/icons/IconDistributeX.vue';
import IconDistributeY from '@/shared/ui/icon/icons/IconDistributeY.vue';
import IconGrip from '@/shared/ui/icon/icons/IconGrip.vue';
import IconExpandAll from '@/shared/ui/icon/icons/IconExpandAll.vue';
import IconImage from '@/shared/ui/icon/icons/IconImage.vue';
import IconMinus from '@/shared/ui/icon/icons/IconMinus.vue';
import IconPlus from '@/shared/ui/icon/icons/IconPlus.vue';
import IconPuzzle from '@/shared/ui/icon/icons/IconPuzzle.vue';
import IconSendBack from '@/shared/ui/icon/icons/IconSendBack.vue';
import IconGrid from '@/shared/ui/icon/icons/IconGrid.vue';
import IconSnap from '@/shared/ui/icon/icons/IconSnap.vue';
import IconUser from '@/shared/ui/icon/icons/IconUser.vue';
import IconWrapText from '@/shared/ui/icon/icons/IconWrapText.vue';
import IconChevronDown from '@/shared/ui/icon/icons/IconChevronDown.vue';
import IconChevronUp from '@/shared/ui/icon/icons/IconChevronUp.vue';
import IconClose from '@/shared/ui/icon/icons/IconClose.vue';
import IconInfo from '@/shared/ui/icon/icons/IconInfo.vue';
import IconPencil from '@/shared/ui/icon/icons/IconPencil.vue';
import IconTrash from '@/shared/ui/icon/icons/IconTrash.vue';
import BasePanel from '@/shared/ui/panel/BasePanel.vue';
import BaseTextField from '@/shared/ui/text-field/BaseTextField.vue';
import OverlayEditorPanel, { type OverlayPanelTab } from '@/features/edit-overlay-design/ui/OverlayEditorPanel.vue';
import EditorDocumentBar from '@/shared/ui/editor/EditorDocumentBar.vue';
import EditorWorkspace from '@/shared/ui/editor/EditorWorkspace.vue';
import { vTooltip } from '@/shared/ui/tooltip/v-tooltip.ts';

const { t, te } = useI18n();
const overlay = useCloudOverlayStore();
const bundles = useBundlesStore();
const live = useLivePreview();
const zoomIndex = ref(2);
const snapEnabled = ref(true);
const gridEnabled = ref(false);
const ZOOM_LEVELS = [0.5, 0.75, 1, 1.25, 1.5, 2] as const;
const zoom = computed(() => ZOOM_LEVELS[zoomIndex.value] ?? 1);

const kindOptions = computed(() => OVERLAY_KINDS.map((kind) => ({ value: kind, label: t(`cloudOverlays.kinds.${kind}`) })));
const fieldOptions = computed(() => OVERLAY_FIELDS.map((field) => ({ value: field, label: field })));
const modeOptions = computed(() => [
  { value: 'static', label: t('cloudOverlays.static') },
  { value: 'field', label: t('cloudOverlays.liveField') },
]);
const elements = computed(() => overlay.draft.elements);
const selectionIndex = computed(() => elements.value.findIndex((element) => element.id === overlay.selectionId));
// Same deployed-panel pattern as the local editor: pressing an element on the
// stage (or in the layers list) opens the panel on its Propiedades tab.
const inspectorOpen = ref(false);
const panelTab = ref<OverlayPanelTab>('capas');
watch(
  () => overlay.selectionId,
  (id) => {
    if (id) {
      inspectorOpen.value = true;
      panelTab.value = 'props';
    }
  },
);

const layerIcons: Record<OverlayElement['type'], Component> = {
  text: markRaw(IconWrapText),
  avatar: markRaw(IconUser),
  art: markRaw(IconImage),
  widget: markRaw(IconPuzzle),
};
const dragLayerId = ref<string | null>(null);
const dropLayerId = ref<string | null>(null);

function startLayerDrag(event: DragEvent, id: string): void {
  dragLayerId.value = id;
  if (event.dataTransfer) {
    event.dataTransfer.effectAllowed = 'move';
    event.dataTransfer.setData('text/plain', id);
  }
}

function overLayer(event: DragEvent, id: string): void {
  if (!dragLayerId.value || dragLayerId.value === id) return;
  event.preventDefault();
  dropLayerId.value = id;
  if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
}

function dropLayer(event: DragEvent, targetId: string): void {
  event.preventDefault();
  const sourceId = dragLayerId.value;
  dragLayerId.value = null;
  dropLayerId.value = null;
  if (!sourceId || sourceId === targetId) return;
  const sourceIndex = elements.value.findIndex((element) => element.id === sourceId);
  const targetIndex = elements.value.findIndex((element) => element.id === targetId);
  if (sourceIndex < 0 || targetIndex < 0) return;
  const target = event.currentTarget instanceof HTMLElement ? event.currentTarget.getBoundingClientRect() : null;
  const after = target ? event.clientY > target.top + target.height / 2 : true;
  let index = targetIndex + (after ? 1 : 0);
  if (sourceIndex < index) index -= 1;
  overlay.moveTo(sourceId, index);
}

function endLayerDrag(): void {
  dragLayerId.value = null;
  dropLayerId.value = null;
}

function zoomBy(direction: -1 | 1): void {
  zoomIndex.value = Math.min(Math.max(zoomIndex.value + direction, 0), ZOOM_LEVELS.length - 1);
}

function fitCanvas(): void {
  zoomIndex.value = 2;
}

function problemLabel(code: string): string {
  const key = `cloudOverlays.problem.${code}`;
  return te(key) ? t(key) : code;
}

function num(value: string): number {
  const parsed = Number(value);
  return Number.isFinite(parsed) ? parsed : 0;
}

function setSource(element: OverlayElement, mode: string): void {
  if (element.type !== 'text') return;
  overlay.replaceElement(element.id, {
    ...element,
    source: mode === 'field' ? { kind: 'field', field: 'viewer.name' } : { kind: 'static', text: 'Text' },
  });
}

function sourceKind(element: OverlayElement): string {
  return element.type === 'text' ? element.source.kind : 'static';
}

function sourceText(element: OverlayElement): string {
  return element.type === 'text' && element.source.kind === 'static' ? element.source.text : '';
}

function sourceField(element: OverlayElement): string {
  return element.type === 'text' && element.source.kind === 'field' ? element.source.field : 'viewer.name';
}

function artAsset(element: OverlayElement): string {
  return element.type === 'art' ? element.assetId : '';
}

function patchSelected(update: Partial<Pick<OverlayElement, 'x' | 'y' | 'width' | 'height' | 'opacity'>>): void {
  if (overlay.selected) overlay.patch(overlay.selected.id, update);
}

function moveSelected(direction: -1 | 1): void {
  if (overlay.selectionId) overlay.move(overlay.selectionId, direction);
}

function removeSelected(): void {
  if (overlay.selectionId) overlay.remove(overlay.selectionId);
}

function onSelect(id: string | null, additive: boolean): void {
  overlay.select(id, additive);
}

function onPatch(updates: Parameters<typeof overlay.patchMany>[0]): void {
  overlay.patchMany(updates);
}

function onRemove(ids: string[]): void {
  for (const id of ids) overlay.remove(id);
}

function setStaticText(element: OverlayElement, text: string): void {
  if (element.type !== 'text') return;
  overlay.replaceElement(element.id, { ...element, source: { kind: 'static', text } });
}

function setField(element: OverlayElement, field: string): void {
  if (element.type !== 'text') return;
  overlay.replaceElement(element.id, { ...element, source: { kind: 'field', field: field as (typeof OVERLAY_FIELDS)[number] } });
}

function setArt(element: OverlayElement, assetId: string): void {
  if (element.type !== 'art') return;
  overlay.replaceElement(element.id, { ...element, assetId });
}

function useLastImage(element: OverlayElement): void {
  if (bundles.asset) setArt(element, bundles.asset.id);
}

function setKind(value: string): void {
  overlay.setKind(value as OverlayKind);
}
</script>

<template>
  <section class="cloud-overlays">
    <EditorDocumentBar
      :dirty="overlay.dirty"
      :can-undo="overlay.canUndo"
      :can-redo="overlay.canRedo"
      :dirty-label="t('overlays.editor.unsaved')"
      :undo-label="t('cloudOverlays.undo')"
      :redo-label="t('cloudOverlays.redo')"
      :discard-label="t('cloudOverlays.discard')"
      :save-label="overlay.overlayId ? t('cloudOverlays.saveRevision') : t('cloudOverlays.create')"
      :disabled="overlay.saving"
      :save-disabled="overlay.problems.length > 0"
      @undo="overlay.undo()"
      @redo="overlay.redo()"
      @discard="overlay.discard()"
      @save="overlay.save()"
    >
      <template #document>
        <span
          v-tooltip="t('cloudOverlays.hint')"
          class="cloud-overlays__info"
          role="img"
          tabindex="0"
          :aria-label="t('cloudOverlays.hint')"
        >
          <IconInfo :size="14" />
        </span>
        <label class="cloud-overlays__field">
          <span>{{ t('cloudOverlays.kind') }}</span>
          <BaseComboBox
            :model-value="overlay.draft.kind"
            :options="kindOptions"
            :aria-label="t('cloudOverlays.kind')"
            @update:model-value="setKind($event as string)"
          />
        </label>
        <label class="cloud-overlays__field cloud-overlays__grow">
          <span>{{ t('cloudOverlays.name') }}</span>
          <BaseTextField
            :model-value="overlay.draft.title"
            :aria-label="t('cloudOverlays.name')"
            maxlength="120"
            @update:model-value="overlay.setTitle($event)"
          />
        </label>
      </template>
    </EditorDocumentBar>

    <EditorWorkspace
      class="cloud-overlays__workspace"
      storage-key="cloud-overlays"
      :sidebar-open="false"
      :inspector-open="inspectorOpen"
      :sidebar-resize-label="t('overlays.editor.resizeSidebar')"
      :inspector-resize-label="t('overlays.editor.resizeInspector')"
      :initial-left-width="240"
      :initial-right-width="360"
    >
      <template #canvas-toolbar>
        <BaseIconButton
          :label="t('cloudOverlays.properties')"
          size="sm"
          :pressed="inspectorOpen"
          @click="inspectorOpen = !inspectorOpen"
        >
          <IconPencil />
        </BaseIconButton>
        <span class="cloud-overlays__toolbar-divider" />
        <div
          class="cloud-overlays__toolbar-group"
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
          <output class="cloud-overlays__zoom">{{ Math.round(zoom * 100) }}%</output>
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
        </div>
        <span class="cloud-overlays__toolbar-divider" />
        <div
          class="cloud-overlays__toolbar-group"
          role="group"
          :aria-label="t('cloudOverlays.canvasAids')"
        >
          <BaseIconButton
            :label="t('cloudOverlays.toggleSnap')"
            size="sm"
            :pressed="snapEnabled"
            @click="snapEnabled = !snapEnabled"
          >
            <IconSnap />
          </BaseIconButton>
          <BaseIconButton
            :label="t('cloudOverlays.toggleGrid')"
            size="sm"
            :pressed="gridEnabled"
            @click="gridEnabled = !gridEnabled"
          >
            <IconGrid />
          </BaseIconButton>
        </div>
        <span class="cloud-overlays__toolbar-divider" />
        <div
          class="cloud-overlays__toolbar-group"
          role="group"
          :aria-label="t('cloudOverlays.addElement')"
        >
          <BaseIconButton
            :label="t('cloudOverlays.addText')"
            size="sm"
            @click="overlay.add('text')"
          >
            <IconWrapText />
          </BaseIconButton>
          <BaseIconButton
            :label="t('cloudOverlays.addAvatar')"
            size="sm"
            @click="overlay.add('avatar')"
          >
            <IconUser />
          </BaseIconButton>
          <BaseIconButton
            :label="t('cloudOverlays.addArt')"
            size="sm"
            @click="overlay.add('art')"
          >
            <IconImage />
          </BaseIconButton>
          <BaseIconButton
            :label="t('cloudOverlays.addWidget')"
            size="sm"
            @click="overlay.add('widget')"
          >
            <IconPuzzle />
          </BaseIconButton>
        </div>
        <template v-if="overlay.selectionIds.length > 0">
        <span class="cloud-overlays__toolbar-divider" />
        <div
          class="cloud-overlays__toolbar-group"
          role="group"
          :aria-label="t('cloudOverlays.alignElements')"
        >
          <BaseIconButton size="sm" :label="t('cloudOverlays.alignLeft')" :disabled="overlay.selectionIds.length === 0" @click="overlay.align('left')"><IconAlignLeft /></BaseIconButton>
          <BaseIconButton size="sm" :label="t('cloudOverlays.alignCenterX')" :disabled="overlay.selectionIds.length === 0" @click="overlay.align('center-x')"><IconAlignCenterX /></BaseIconButton>
          <BaseIconButton size="sm" :label="t('cloudOverlays.alignRight')" :disabled="overlay.selectionIds.length === 0" @click="overlay.align('right')"><IconAlignRight /></BaseIconButton>
          <BaseIconButton size="sm" :label="t('cloudOverlays.alignTop')" :disabled="overlay.selectionIds.length === 0" @click="overlay.align('top')"><IconAlignTop /></BaseIconButton>
          <BaseIconButton size="sm" :label="t('cloudOverlays.alignMiddle')" :disabled="overlay.selectionIds.length === 0" @click="overlay.align('middle')"><IconAlignMiddleY /></BaseIconButton>
          <BaseIconButton size="sm" :label="t('cloudOverlays.alignBottom')" :disabled="overlay.selectionIds.length === 0" @click="overlay.align('bottom')"><IconAlignBottom /></BaseIconButton>
        </div>
        <span class="cloud-overlays__toolbar-divider" />
        <div
          class="cloud-overlays__toolbar-group"
          role="group"
          :aria-label="t('cloudOverlays.arrangeElements')"
        >
          <BaseIconButton size="sm" :label="t('cloudOverlays.distributeX')" :disabled="overlay.selectionIds.length < 3" @click="overlay.distribute('x')"><IconDistributeX /></BaseIconButton>
          <BaseIconButton size="sm" :label="t('cloudOverlays.distributeY')" :disabled="overlay.selectionIds.length < 3" @click="overlay.distribute('y')"><IconDistributeY /></BaseIconButton>
          <BaseIconButton size="sm" :label="t('cloudOverlays.bringToFront')" :disabled="!overlay.selectionId" @click="overlay.selectionId && overlay.reorder(overlay.selectionId, 'front')"><IconBringFront /></BaseIconButton>
          <BaseIconButton size="sm" :label="t('cloudOverlays.sendToBack')" :disabled="!overlay.selectionId" @click="overlay.selectionId && overlay.reorder(overlay.selectionId, 'back')"><IconSendBack /></BaseIconButton>
        </div>
        </template>
      </template>
      <template #canvas>
      <BasePanel
        class="cloud-overlays__stage"
        :title="t('cloudOverlays.previewTitle')"
        flush
      >
        <template #actions>
          <label class="cloud-overlays__live">
            <BaseCheckbox
              :model-value="live.enabled.value"
              @update:model-value="live.set($event)"
            />
            {{ t('cloudOverlays.livePreview') }}
            <span
              v-if="live.status.value !== 'idle'"
              class="cloud-overlays__note"
            >{{ t(`cloudOverlays.liveStatus.${live.status.value}`) }}</span>
          </label>
        </template>
        <div class="cloud-overlays__preview">
          <div
            class="cloud-overlays__zoomer"
            :style="{ width: `${zoom * 100}%` }"
          >
          <CloudOverlayStage
            :document="overlay.draft"
            :selected-ids="overlay.selectionIds"
            :values="live.latest.value?.sticky ?? {}"
            :disabled="overlay.saving"
            :snap="snapEnabled"
            :grid="gridEnabled"
            @select="onSelect"
            @select-many="overlay.selectMany"
            @patch="onPatch"
            @remove="onRemove"
          />
          </div>
        </div>
      </BasePanel>
      </template>
      <template #canvas-status>
        <span>{{ overlay.draft.canvas.width }} × {{ overlay.draft.canvas.height }}</span>
        <span>{{ overlay.draft.elements.length }} / {{ MAX_ELEMENTS }}</span>
        <span v-if="overlay.selectionIds.length > 0">{{ overlay.selectionIds.length }} ✓</span>
        <span v-if="overlay.dirty">●</span>
      </template>
      <template #inspector>
        <OverlayEditorPanel v-model:panel="panelTab">
          <template #actions>
            <BaseIconButton
              :label="t('common.close')"
              size="sm"
              @click="inspectorOpen = false"
            >
              <IconClose />
            </BaseIconButton>
          </template>
          <template #capas>
      <BasePanel
        class="cloud-overlays__layers"
        :title="t('cloudOverlays.layers')"
        flush
      >
        <template #actions>
          <BaseIconButton
            :label="t('cloudOverlays.moveUp')"
            size="sm"
            :disabled="selectionIndex <= 0"
            @click="moveSelected(-1)"
          >
            <IconChevronUp />
          </BaseIconButton>
          <BaseIconButton
            :label="t('cloudOverlays.moveDown')"
            size="sm"
            :disabled="selectionIndex < 0 || selectionIndex >= elements.length - 1"
            @click="moveSelected(1)"
          >
            <IconChevronDown />
          </BaseIconButton>
          <BaseIconButton
            :label="t('cloudOverlays.removeElement')"
            size="sm"
            :disabled="!overlay.selectionId"
            @click="removeSelected"
          >
            <IconTrash />
          </BaseIconButton>
        </template>
        <BaseEmptyState
          v-if="elements.length === 0"
          :title="t('cloudOverlays.noElements')"
        />
        <ul
          v-else
          class="cloud-overlays__list cloud-overlays__layers-list"
        >
          <li
            v-for="element in elements"
            :key="element.id"
          >
            <button
              type="button"
              class="cloud-overlays__layer"
              :class="{ 'cloud-overlays__layer--drop': dropLayerId === element.id }"
              :aria-pressed="overlay.selectionIds.includes(element.id)"
              @click="overlay.select(element.id, $event.shiftKey)"
              @dragover="overLayer($event, element.id)"
              @dragleave="dropLayerId === element.id && (dropLayerId = null)"
              @drop="dropLayer($event, element.id)"
            >
              <span
                class="cloud-overlays__layer-grip"
                draggable="true"
                aria-hidden="true"
                @dragstart.stop="startLayerDrag($event, element.id)"
                @dragend="endLayerDrag"
              >
                <IconGrip />
              </span>
              <component
                :is="layerIcons[element.type]"
                class="cloud-overlays__layer-icon"
              />
              <span class="cloud-overlays__layer-type">{{ t(`cloudOverlays.elementTypes.${element.type}`) }}</span>
              <span class="cloud-overlays__layer-id">{{ element.id }}</span>
            </button>
          </li>
        </ul>
      </BasePanel>
          </template>
          <template #propiedades>
            <div class="cloud-overlays__inspector">
        <BasePanel
          :title="t('cloudOverlays.properties')"
          flush
        >
        <fieldset
          class="cloud-overlays__fields"
          :disabled="overlay.saving"
        >
          <template v-if="overlay.selected">
            <BaseFormGrid>
              <BaseFormRow
                :label="t('cloudOverlays.x')"
                group
              >
                <BaseTextField
                  inputmode="numeric"
                  :model-value="String(overlay.selected.x)"
                  :aria-label="t('cloudOverlays.x')"
                  @update:model-value="patchSelected({ x: num($event) })"
                />
              </BaseFormRow>
              <BaseFormRow
                :label="t('cloudOverlays.y')"
                group
              >
                <BaseTextField
                  inputmode="numeric"
                  :model-value="String(overlay.selected.y)"
                  :aria-label="t('cloudOverlays.y')"
                  @update:model-value="patchSelected({ y: num($event) })"
                />
              </BaseFormRow>
              <BaseFormRow
                :label="t('cloudOverlays.width')"
                group
              >
                <BaseTextField
                  inputmode="numeric"
                  :model-value="String(overlay.selected.width)"
                  :aria-label="t('cloudOverlays.width')"
                  @update:model-value="patchSelected({ width: num($event) })"
                />
              </BaseFormRow>
              <BaseFormRow
                :label="t('cloudOverlays.height')"
                group
              >
                <BaseTextField
                  inputmode="numeric"
                  :model-value="String(overlay.selected.height)"
                  :aria-label="t('cloudOverlays.height')"
                  @update:model-value="patchSelected({ height: num($event) })"
                />
              </BaseFormRow>
              <BaseFormRow
                :label="t('cloudOverlays.opacity')"
                group
              >
                <BaseTextField
                  inputmode="decimal"
                  :model-value="String(overlay.selected.opacity ?? 1)"
                  :aria-label="t('cloudOverlays.opacity')"
                  @update:model-value="patchSelected({ opacity: num($event) })"
                />
              </BaseFormRow>
            </BaseFormGrid>

            <BaseFormGrid v-if="overlay.selected.type === 'text'">
              <BaseFormRow
                :label="t('cloudOverlays.textSource')"
                group
              >
                <BaseComboBox
                  :model-value="sourceKind(overlay.selected)"
                  :options="modeOptions"
                  :aria-label="t('cloudOverlays.textSource')"
                  @update:model-value="setSource(overlay.selected, $event as string)"
                />
              </BaseFormRow>
              <BaseFormRow
                v-if="sourceKind(overlay.selected) === 'static'"
                :label="t('cloudOverlays.text')"
                group
              >
                <BaseTextField
                  :model-value="sourceText(overlay.selected)"
                  :aria-label="t('cloudOverlays.text')"
                  maxlength="200"
                  @update:model-value="setStaticText(overlay.selected, $event)"
                />
              </BaseFormRow>
              <BaseFormRow
                v-else
                :label="t('cloudOverlays.field')"
                group
              >
                <BaseComboBox
                  :model-value="sourceField(overlay.selected)"
                  :options="fieldOptions"
                  :aria-label="t('cloudOverlays.field')"
                  @update:model-value="setField(overlay.selected, $event as string)"
                />
              </BaseFormRow>
            </BaseFormGrid>

            <BaseFormGrid v-if="overlay.selected.type === 'art'">
              <BaseFormRow
                :label="t('cloudOverlays.assetId')"
                group
              >
                <BaseTextField
                  :model-value="artAsset(overlay.selected)"
                  :placeholder="t('cloudOverlays.assetId')"
                  :aria-label="t('cloudOverlays.assetId')"
                  @update:model-value="setArt(overlay.selected, $event)"
                />
              </BaseFormRow>
              <BaseFormRow
                :label="t('cloudOverlays.useLastImage')"
                group
              >
                <BaseButton
                  size="sm"
                  :disabled="!bundles.asset"
                  @click="useLastImage(overlay.selected)"
                >
                  {{ t('cloudOverlays.useLastImage') }}
                </BaseButton>
              </BaseFormRow>
            </BaseFormGrid>
          </template>
          <template v-else>
            <BaseFormGrid>
              <BaseFormRow
                :label="t('cloudOverlays.canvasWidth')"
                group
              >
                <BaseTextField
                  inputmode="numeric"
                  :model-value="String(overlay.draft.canvas.width)"
                  :aria-label="t('cloudOverlays.canvasWidth')"
                  @update:model-value="overlay.setCanvas(num($event), overlay.draft.canvas.height)"
                />
              </BaseFormRow>
              <BaseFormRow
                :label="t('cloudOverlays.canvasHeight')"
                group
              >
                <BaseTextField
                  inputmode="numeric"
                  :model-value="String(overlay.draft.canvas.height)"
                  :aria-label="t('cloudOverlays.canvasHeight')"
                  @update:model-value="overlay.setCanvas(overlay.draft.canvas.width, num($event))"
                />
              </BaseFormRow>
            </BaseFormGrid>
            <p class="cloud-overlays__hint">
              {{ t('cloudOverlays.selectHint') }}
            </p>
          </template>
        </fieldset>
        </BasePanel>
        <BasePanel
          v-if="overlay.selected"
          :title="t('cloudOverlays.style.title')"
          flush
        >
          <CloudElementStyleEditor :element="overlay.selected" />
        </BasePanel>
        <CloudWidgetInspector
          v-if="overlay.selected && overlay.selected.type === 'widget'"
          :key="overlay.selected.id"
          :element="overlay.selected"
        />
            </div>
          </template>
        </OverlayEditorPanel>
      </template>
    </EditorWorkspace>


    <section
      v-if="overlay.draft.elements.some(element => element.type === 'art')"
      class="cloud-overlays__assets"
    >
      <h4>{{ t('cloudBundles.assets') }}</h4>
      <CloudImageUpload />
      <BaseAlert
        v-if="bundles.error"
        tone="error"
        :title="bundles.error === 'size' ? t('cloudBundles.tooLarge') : failureText(t, bundles.errorDetail, bundles.error)"
        compact
      />
    </section>

    <ul
      v-if="overlay.problems.length"
      class="cloud-overlays__problems"
    >
      <li
        v-for="code in overlay.problems"
        :key="code"
      >
        {{ problemLabel(code) }}
      </li>
    </ul>

    <BaseAlert
      v-if="overlay.error"
      tone="error"
      :title="overlay.error === 'too-large' ? t('cloudOverlays.tooLarge') : overlay.error"
      compact
    />

    <div class="cloud-overlays__row cloud-overlays__footer">
      <strong class="cloud-overlays__publish-title">{{ t('cloudOverlays.publish') }}</strong>
      <BaseButton
        :disabled="overlay.problems.length > 0"
        @click="overlay.copyObsUrl()"
      >
        {{ t('cloudOverlays.copyObsUrl') }}
      </BaseButton>
      <span
        v-if="overlay.copied"
        class="cloud-overlays__note"
      >
        {{ t('cloudOverlays.obsCopied') }}
      </span>
      <span
        v-if="overlay.overlayId"
        class="cloud-overlays__note"
      >
        {{ t('cloudOverlays.savedAs', { id: overlay.overlayId, revision: overlay.revision ?? 0 }) }}
      </span>
    </div>
  </section>
</template>
