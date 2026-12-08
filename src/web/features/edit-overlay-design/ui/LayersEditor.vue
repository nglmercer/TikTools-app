<script setup lang="ts">
import { computed, markRaw, nextTick, onMounted, onUnmounted, ref, shallowRef, useId, useTemplateRef, watch, type Component } from 'vue';
import { useI18n } from 'vue-i18n';
import type { WidgetLayer, WidgetTemplateToken } from '../../../../widgets/sdk/template.ts';
import BaseButton from '@/shared/ui/button/BaseButton.vue';
import BaseIconButton from '@/shared/ui/button/BaseIconButton.vue';
import BaseColorField from '@/shared/ui/color-field/BaseColorField.vue';
import BaseFormGrid from '@/shared/ui/form/BaseFormGrid.vue';
import BaseFormRow from '@/shared/ui/form/BaseFormRow.vue';
import IconChevronDown from '@/shared/ui/icon/icons/IconChevronDown.vue';
import IconChevronLeft from '@/shared/ui/icon/icons/IconChevronLeft.vue';
import IconChevronRight from '@/shared/ui/icon/icons/IconChevronRight.vue';
import IconGrip from '@/shared/ui/icon/icons/IconGrip.vue';
import IconChevronUp from '@/shared/ui/icon/icons/IconChevronUp.vue';
import IconCopy from '@/shared/ui/icon/icons/IconCopy.vue';
import IconMoreVertical from '@/shared/ui/icon/icons/IconMoreVertical.vue';
import IconPlus from '@/shared/ui/icon/icons/IconPlus.vue';
import IconTrash from '@/shared/ui/icon/icons/IconTrash.vue';
import BaseList from '@/shared/ui/list/BaseList.vue';
import BaseMenu from '@/shared/ui/menu/BaseMenu.vue';
import type { MenuAction, MenuEntry } from '@/shared/ui/menu/menu-types.ts';
import BaseSegmented from '@/shared/ui/segmented/BaseSegmented.vue';
import BaseSlider from '@/shared/ui/slider/BaseSlider.vue';
import BaseTextArea from '@/shared/ui/text-area/BaseTextArea.vue';
import BaseTextField from '@/shared/ui/text-field/BaseTextField.vue';
import { LAYER_NAME_MAX_LENGTH, TEXT_MAX_LENGTH, type DesignEditor, type Placement } from '../model/use-design-editor.ts';

const props = withDefaults(defineProps<{
  editor: DesignEditor;
  showList?: boolean;
  showDetails?: boolean;
  /** List first; clicking a layer opens its details with an in-component back button. */
  masterDetail?: boolean;
  /** List and detail stacked in one pane, split by a resizable divider (B2 layout). */
  stacked?: boolean;
}>(), { showList: true, showDetails: true, masterDetail: false, stacked: false });

const selected = defineModel<string | null>('selected', { default: null });

type Side = NonNullable<WidgetLayer['placement']>;

const { t } = useI18n();
const id = useId();
const addOpen = ref(false);
/** Hosts hide sibling panels while a layer detail is open (master-detail). */
const detailOpen = defineModel<boolean>('detailOpen', { default: false });
watch(selected, (id) => {
  if (props.masterDetail && id) detailOpen.value = true;
});

/** Re-clicking the already selected layer must reopen its detail too. */
function openDetail(): void {
  if (props.masterDetail && selected.value) detailOpen.value = true;
}
const addAnchor = shallowRef<HTMLElement | null>(null);

const layers = computed(() => props.editor.layers.value);
const index = computed(() => layers.value.findIndex((layer) => layer.id === selected.value));
const layer = computed(() => layers.value[index.value] ?? null);
const tokens = computed(() => props.editor.schema.value.tokens);
const kinds = computed<WidgetLayer['kind'][]>(() =>
  props.editor.kind.value === 'gift' ? ['text', 'avatar', 'art'] : ['text', 'avatar'],
);
const addMenu = computed<MenuEntry[]>(() =>
  kinds.value.map((kind) => ({
    id: kind,
    label: t(`overlays.editor.layerKinds.${kind}`),
    children: [
      { id: `${kind}:top`, label: t('overlays.editor.addAtTop') },
      { id: `${kind}:bottom`, label: t('overlays.editor.addAtBottom') },
    ],
  })),
);
const SIDE_ICONS: Record<string, Component> = {
  left: markRaw(IconChevronLeft),
  right: markRaw(IconChevronRight),
  top: markRaw(IconChevronUp),
  bottom: markRaw(IconChevronDown),
};
const sides = computed(() =>
  (['left', 'right', 'top', 'bottom'] as const).map((side) => ({
    value: side,
    label: t(`overlays.editor.placements.${side}`),
    icon: SIDE_ICONS[side],
  })),
);
const fontSize = computed(() => layer.value?.fontSize ?? (layer.value?.field === 'name' ? 27 : 15));
const fontWeight = computed(() => layer.value?.fontWeight ?? (layer.value?.field === 'name' ? 800 : 400));
const mediaSize = computed(() => layer.value?.size ?? (layer.value?.kind === 'art' ? 88 : props.editor.defaults.value.avatarSize));

watch(layers, (next) => {
  if (selected.value && !next.some((entry) => entry.id === selected.value)) {
    selected.value = null;
    detailOpen.value = false;
  }
});

function edit(key: string, patch: Partial<WidgetLayer>): void {
  if (layer.value) props.editor.editLayer(layer.value.id, key, patch);
}

const textArea = useTemplateRef<InstanceType<typeof BaseTextArea>>('textArea');
const tokenPanelOpen = ref(false);
const tokenQuery = ref('');
const tokenInserter = useTemplateRef<HTMLElement>('tokenInserter');

interface TokenOption { token: WidgetTemplateToken; label: string; preview: string }

const tokenOptions = computed<TokenOption[]>(() =>
  tokens.value.map((token) => ({ token, label: t(`overlays.editor.tokens.${token}`), preview: `{{${token}}}` })),
);
const filteredTokens = computed<TokenOption[]>(() => {
  const needle = tokenQuery.value.trim().toLowerCase();
  if (!needle) return tokenOptions.value;
  return tokenOptions.value.filter((option) => `${option.label} ${option.preview}`.toLowerCase().includes(needle));
});
function isTokenUsed(preview: string): boolean {
  return (layer.value?.text ?? '').includes(preview);
}

/** Tokens already present in the content, detected for the removable chips. */
const usedTokens = computed(() => [...new Set(layer.value?.text?.match(/\{\{\w+\}\}/g) ?? [])]);

function removeToken(preview: string): void {
  edit('text', { text: (layer.value?.text ?? '').replace(preview, '') });
}

function insertToken(preview: string): void {
  const current = layer.value?.text ?? '';
  const selection = textArea.value?.selection() ?? { start: current.length, end: current.length };
  const text = current.slice(0, selection.start) + preview + current.slice(selection.end);
  if (text.length > TEXT_MAX_LENGTH) return;
  edit('text', { text });
  tokenPanelOpen.value = false;
  void nextTick(() => {
    textArea.value?.focus();
    textArea.value?.setSelection(selection.start + preview.length);
  });
}

function onTokenOutside(event: PointerEvent): void {
  if (!(event.target instanceof Node)) return;
  if (tokenPanelOpen.value && tokenInserter.value && !tokenInserter.value.contains(event.target)) {
    tokenPanelOpen.value = false;
  }
}

function onTokenEscape(event: KeyboardEvent): void {
  if (event.key === 'Escape') tokenPanelOpen.value = false;
}

onMounted(() => {
  window.addEventListener('pointerdown', onTokenOutside);
  window.addEventListener('keydown', onTokenEscape);
});
onUnmounted(() => {
  window.removeEventListener('pointerdown', onTokenOutside);
  window.removeEventListener('keydown', onTokenEscape);
  clearLongPress();
});

function reorderLayers(sourceIndex: number, targetIndex: number): void {
  const source = layers.value[sourceIndex];
  if (source) props.editor.moveLayerTo(source.id, targetIndex);
}

function openAdd(event: MouseEvent): void {
  addAnchor.value = markRaw(event.currentTarget as HTMLElement);
  addOpen.value = true;
}

function add(action: MenuAction): void {
  const [kind, placement] = action.id.split(':') as [WidgetLayer['kind'], Placement | undefined];
  if (placement) selected.value = props.editor.addLayer(kind, placement);
}

/** Hosts render the add button (e.g. in the pane header) and open this menu. */
defineExpose({ openAddMenu: openAdd });

// Stacked split: drag the handle, arrow keys nudge it, Home/double-click resets
// to 1fr/1fr — the flex-basis transition animates programmatic changes.
const split = ref(0.5);
const dragging = ref(false);
const stackElement = useTemplateRef<HTMLElement>('stackElement');

function clampSplit(value: number): number {
  return Math.min(0.85, Math.max(0.15, value));
}

function onHandleDown(event: PointerEvent): void {
  const stack = stackElement.value;
  if (!stack) return;
  event.preventDefault();
  dragging.value = true;
  const startY = event.clientY;
  const startSplit = split.value;
  const height = stack.getBoundingClientRect().height;
  function onMove(moveEvent: PointerEvent): void {
    split.value = clampSplit(startSplit + (moveEvent.clientY - startY) / height);
  }
  function onUp(): void {
    dragging.value = false;
    window.removeEventListener('pointermove', onMove);
    window.removeEventListener('pointerup', onUp);
  }
  window.addEventListener('pointermove', onMove);
  window.addEventListener('pointerup', onUp);
}

function onHandleKeydown(event: KeyboardEvent): void {
  if (event.key === 'ArrowDown') split.value = clampSplit(split.value + 0.02);
  else if (event.key === 'ArrowUp') split.value = clampSplit(split.value - 0.02);
  else if (event.key === 'Home') split.value = 0.5;
  else return;
  event.preventDefault();
}

// Per-row menu (stacked): hover ⋮ button, long-press, or right-click.
const rowMenuOpen = ref(false);
const rowMenuAnchor = shallowRef<HTMLElement | null>(null);
const rowMenuLayerId = ref<string | null>(null);
let longPressTimer: ReturnType<typeof setTimeout> | null = null;

function clearLongPress(): void {
  if (longPressTimer !== null) clearTimeout(longPressTimer);
  longPressTimer = null;
}

function openRowMenu(anchor: HTMLElement, layerId: string): void {
  rowMenuAnchor.value = markRaw(anchor);
  rowMenuLayerId.value = layerId;
  rowMenuOpen.value = true;
}

function rowElement(event: PointerEvent | MouseEvent): HTMLElement | null {
  return event.currentTarget instanceof HTMLElement
    ? event.currentTarget.closest<HTMLElement>('.base-list__item')
    : null;
}

function onRowPointerDown(event: PointerEvent, layerId: string): void {
  if (!props.stacked) return;
  clearLongPress();
  const row = rowElement(event);
  longPressTimer = setTimeout(() => {
    if (row) openRowMenu(row, layerId);
  }, 450);
}

function onRowContextMenu(event: MouseEvent, layerId: string): void {
  if (!props.stacked) return;
  event.preventDefault();
  const row = rowElement(event);
  if (row) openRowMenu(row, layerId);
}

function onMoreClick(event: MouseEvent, layerId: string): void {
  if (event.currentTarget instanceof HTMLElement) openRowMenu(event.currentTarget, layerId);
}

const rowMenuItems = computed<MenuEntry[]>(() => [
  { id: 'up', label: t('overlays.editor.moveUp'), icon: markRaw(IconChevronUp) },
  { id: 'down', label: t('overlays.editor.moveDown'), icon: markRaw(IconChevronDown) },
  { id: 'duplicate', label: t('overlays.editor.duplicateLayer'), icon: markRaw(IconCopy) },
  { type: 'separator', id: 'danger' },
  { id: 'remove', label: t('overlays.editor.removeLayer'), icon: markRaw(IconTrash) },
]);

function onRowMenuAction(action: MenuAction): void {
  const target = rowMenuLayerId.value;
  rowMenuOpen.value = false;
  if (!target) return;
  if (action.id === 'up') props.editor.moveLayer(target, -1);
  else if (action.id === 'down') props.editor.moveLayer(target, 1);
  else if (action.id === 'duplicate') selected.value = props.editor.duplicateLayer(target);
  else if (action.id === 'remove') props.editor.removeLayer(target);
}
</script>

<template>
  <div
    ref="stackElement"
    class="layers-editor"
    :class="{ 'layers-editor--stacked': stacked, 'layers-editor--dragging': dragging }"
  >
    <!-- One actions row for both modes: only its left side swaps
         (add layer vs back), so the layer actions never duplicate and
         the row keeps its size when entering or leaving the detail.
         In stacked mode the row is gone: add lives in the host header
         and move/duplicate/delete live in each row's menu. -->
    <div
      v-if="!stacked && (showList || (masterDetail && detailOpen && layer))"
      class="layers-editor__toolbar"
    >
      <BaseButton
        v-if="masterDetail && detailOpen && layer"
        size="sm"
        variant="ghost"
        @click="detailOpen = false"
      >
        <template #icon>
          <IconChevronLeft />
        </template>{{ t('common.back') }}
      </BaseButton>
      <BaseButton
        v-else-if="showList"
        size="sm"
        aria-haspopup="menu"
        @click="openAdd"
      >
        <template #icon>
          <IconPlus />
        </template>
        {{ t('overlays.editor.addLayer') }}
      </BaseButton>
      <span class="layers-editor__spacer" />
      <BaseIconButton
        :label="t('overlays.editor.moveUp')"
        size="sm"
        :disabled="index <= 0"
        @click="layer && editor.moveLayer(layer.id, -1)"
      >
        <IconChevronUp />
      </BaseIconButton>
      <BaseIconButton
        :label="t('overlays.editor.moveDown')"
        size="sm"
        :disabled="index < 0 || index >= layers.length - 1"
        @click="layer && editor.moveLayer(layer.id, 1)"
      >
        <IconChevronDown />
      </BaseIconButton>
      <BaseIconButton
        class="layers-editor__remove"
        :label="t('overlays.editor.removeLayer')"
        size="sm"
        :disabled="!layer"
        @click="layer && editor.removeLayer(layer.id)"
      >
        <IconTrash />
      </BaseIconButton>
    </div>
    <BaseList
      v-if="showList && !(masterDetail && detailOpen)"
      v-model:selected="selected"
      class="layers-editor__list"
      :style="stacked ? { flexBasis: `${split * 100}%` } : undefined"
      :items="layers"
      :item-key="(entry) => entry.id"
      :aria-label="t('overlays.editor.sections.layers')"
      reorderable
      @reorder="reorderLayers"
      @activate="openDetail"
      @click="openDetail"
    >
      <template #default="{ item }">
        <span
          class="layers-editor__row"
          @pointerdown="onRowPointerDown($event, item.id)"
          @pointerup="clearLongPress"
          @pointerleave="clearLongPress"
          @contextmenu="onRowContextMenu($event, item.id)"
        >
          <IconGrip class="layers-editor__grip" />
          <span
            v-if="!stacked"
            class="layers-editor__number"
          >{{ layers.indexOf(item) + 1 }}</span>
          <span class="layers-editor__name">{{ item.name }}</span>
          <span class="layers-editor__kind">{{ t(`overlays.editor.layerKinds.${item.kind}`) }}</span>
          <BaseIconButton
            v-if="stacked"
            class="layers-editor__more"
            :label="t('overlays.editor.layerMenu')"
            size="sm"
            aria-haspopup="menu"
            @click.stop="onMoreClick($event, item.id)"
            @pointerdown.stop
          >
            <IconMoreVertical />
          </BaseIconButton>
        </span>
      </template>
      <template #empty>
        {{ t('overlays.editor.noLayers') }}
      </template>
    </BaseList>
    <div
      v-if="stacked"
      class="layers-editor__handle"
      role="separator"
      aria-orientation="horizontal"
      :aria-label="t('overlays.editor.resizeLayers')"
      :aria-valuenow="Math.round(split * 100)"
      tabindex="0"
      @pointerdown="onHandleDown"
      @keydown="onHandleKeydown"
      @dblclick="split = 0.5"
    >
      <span
        class="layers-editor__handle-line"
        aria-hidden="true"
      />
    </div>
    <BaseFormGrid
      v-if="layer && showDetails && (!masterDetail || detailOpen)"
      class="layers-editor__details"
    >
      <BaseFormRow
        :for="`${id}-name`"
        :label="t('overlays.editor.layerName')"
      >
        <BaseTextField
          :id="`${id}-name`"
          :model-value="layer.name"
          :maxlength="LAYER_NAME_MAX_LENGTH"
          @update:model-value="edit('name', { name: $event })"
        />
      </BaseFormRow>
      <template v-if="layer.kind === 'text'">
        <div class="layers-editor__content-field">
          <div class="layers-editor__content-head">
            <label :for="`${id}-text`">{{ t('overlays.editor.layerContent') }}</label>
            <span
              ref="tokenInserter"
              class="layers-editor__token-insert"
            >
              <BaseButton
                size="sm"
                variant="ghost"
                aria-haspopup="dialog"
                :aria-expanded="tokenPanelOpen"
                @click="tokenPanelOpen = !tokenPanelOpen"
              >
                <template #icon>
                  <IconPlus />
                </template>{{ t('overlays.editor.insertToken') }}
              </BaseButton>
              <span
                v-if="tokenPanelOpen"
                class="layers-editor__token-panel"
                role="dialog"
                :aria-label="t('overlays.editor.insertToken')"
              >
                <BaseTextField
                  v-model="tokenQuery"
                  type="search"
                  size="sm"
                  :placeholder="t('overlays.editor.searchTokens')"
                  :aria-label="t('overlays.editor.searchTokens')"
                />
                <button
                  v-for="option in filteredTokens"
                  :key="option.token"
                  type="button"
                  class="layers-editor__token-option"
                  @click="insertToken(option.preview)"
                >
                  <span>{{ option.label }}</span>
                  <code>{{ option.preview }}</code>
                  <svg
                    v-if="isTokenUsed(option.preview)"
                    class="layers-editor__token-check"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    aria-hidden="true"
                  ><path d="M20 6 9 17l-5-5" /></svg>
                </button>
              </span>
            </span>
          </div>
          <BaseTextArea
            ref="textArea"
            :id="`${id}-text`"
            :model-value="layer.text ?? ''"
            :rows="3"
            :max-length="TEXT_MAX_LENGTH"
            @update:model-value="edit('text', { text: $event })"
          />
          <span
            v-if="usedTokens.length > 0"
            class="layers-editor__used-tokens"
          >
            <button
              v-for="preview in usedTokens"
              :key="preview"
              type="button"
              class="layers-editor__used-token"
              @click="removeToken(preview)"
            >
              {{ preview }}<span aria-hidden="true">×</span>
            </button>
          </span>
        </div>
        <BaseFormRow
          :for="`${id}-color`"
          :label="t('overlays.editor.color')"
        >
          <BaseColorField
            :id="`${id}-color`"
            :model-value="layer.color ?? editor.defaults.value.textColor"
            @update:model-value="edit('color', { color: $event })"
          />
        </BaseFormRow>
        <BaseFormRow
          :for="`${id}-size`"
          :label="t('overlays.editor.fontSize')"
        >
          <span class="layers-editor__range">
            <BaseSlider
              :id="`${id}-size`"
              :model-value="fontSize"
              :min="8"
              :max="96"
              @update:model-value="edit('fontSize', { fontSize: $event })"
            />
            <output>{{ fontSize }} px</output>
          </span>
        </BaseFormRow>
        <BaseFormRow
          :for="`${id}-weight`"
          :label="t('overlays.editor.weight')"
        >
          <span class="layers-editor__range">
            <BaseSlider
              :id="`${id}-weight`"
              :model-value="fontWeight"
              :min="100"
              :max="900"
              :step="100"
              @update:model-value="edit('fontWeight', { fontWeight: $event })"
            />
            <output>{{ fontWeight }}</output>
          </span>
        </BaseFormRow>
      </template>
      <template v-else>
        <BaseFormRow
          :for="`${id}-side`"
          :label="t('overlays.editor.imageSide')"
        >
          <BaseSegmented
            :id="`${id}-side`"
            :model-value="layer.placement ?? 'left'"
            :options="sides"
            size="sm"
            @update:model-value="(side: Side) => edit('placement', { placement: side === 'left' ? undefined : side })"
          />
        </BaseFormRow>
        <BaseFormRow
          :for="`${id}-media-size`"
          :label="t('overlays.editor.size')"
        >
          <span class="layers-editor__range">
            <BaseSlider
              :id="`${id}-media-size`"
              :model-value="mediaSize"
              :min="16"
              :max="160"
              @update:model-value="edit('size', { size: $event })"
            />
            <output>{{ mediaSize }} px</output>
          </span>
        </BaseFormRow>
      </template>
    </BaseFormGrid>
    <p
      v-if="!layer && showDetails && !showList"
      class="layers-editor__empty-detail"
    >
      {{ t('overlays.editor.layerHint') }}
    </p>
    <BaseMenu
      v-model:open="addOpen"
      :items="addMenu"
      :anchor="addAnchor"
      @select="add"
    />
    <BaseMenu
      v-model:open="rowMenuOpen"
      :items="rowMenuItems"
      :anchor="rowMenuAnchor"
      placement="bottom-end"
      @select="onRowMenuAction"
    />
  </div>
</template>
