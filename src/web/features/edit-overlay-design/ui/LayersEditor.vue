<script setup lang="ts">
import { computed, markRaw, ref, shallowRef, useId, watch, type Component } from 'vue';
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
}>(), { showList: true, showDetails: true, masterDetail: false });

const selected = defineModel<string | null>('selected', { default: null });

type Side = NonNullable<WidgetLayer['placement']>;

const { t } = useI18n();
const id = useId();
const addOpen = ref(false);
const detailOpen = ref(false);
watch(selected, (id) => {
  if (props.masterDetail && id) detailOpen.value = true;
});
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
  if (selected.value && !next.some((entry) => entry.id === selected.value)) selected.value = null;
});

function edit(key: string, patch: Partial<WidgetLayer>): void {
  if (layer.value) props.editor.editLayer(layer.value.id, key, patch);
}

function appendToken(token: WidgetTemplateToken): void {
  const text = `${layer.value?.text ?? ''}{{${token}}}`;
  if (text.length <= TEXT_MAX_LENGTH) edit('text', { text });
}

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
</script>

<template>
  <div class="layers-editor">
    <div
      v-if="showList && !(masterDetail && detailOpen)"
      class="layers-editor__toolbar"
    >
      <BaseButton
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
      :items="layers"
      :item-key="(entry) => entry.id"
      :aria-label="t('overlays.editor.sections.layers')"
      reorderable
      @reorder="reorderLayers"
    >
      <template #default="{ item }">
        <IconGrip class="layers-editor__grip" />
        <span class="layers-editor__number">{{ layers.indexOf(item) + 1 }}</span>
        <span class="layers-editor__name">{{ item.name }}</span>
        <span class="layers-editor__kind">{{ t(`overlays.editor.layerKinds.${item.kind}`) }}</span>
      </template>
      <template #empty>
        {{ t('overlays.editor.noLayers') }}
      </template>
    </BaseList>
    <div
      v-if="masterDetail && detailOpen && layer"
      class="layers-editor__detail-head"
    >
      <BaseButton
        size="sm"
        variant="ghost"
        @click="detailOpen = false"
      >
        <template #icon>
          <IconChevronLeft />
        </template>{{ layer.name }}
      </BaseButton>
      <span class="layers-editor__spacer" />
      <BaseIconButton
        :label="t('overlays.editor.moveUp')"
        size="sm"
        :disabled="index <= 0"
        @click="editor.moveLayer(layer.id, -1)"
      >
        <IconChevronUp />
      </BaseIconButton>
      <BaseIconButton
        :label="t('overlays.editor.moveDown')"
        size="sm"
        :disabled="index < 0 || index >= layers.length - 1"
        @click="editor.moveLayer(layer.id, 1)"
      >
        <IconChevronDown />
      </BaseIconButton>
      <BaseIconButton
        :label="t('overlays.editor.removeLayer')"
        size="sm"
        @click="editor.removeLayer(layer.id)"
      >
        <IconTrash />
      </BaseIconButton>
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
        <BaseFormRow
          :for="`${id}-text`"
          :label="t('overlays.editor.layerContent')"
        >
          <BaseTextArea
            :id="`${id}-text`"
            :model-value="layer.text ?? ''"
            :rows="3"
            :max-length="TEXT_MAX_LENGTH"
            @update:model-value="edit('text', { text: $event })"
          />
          <span class="layers-editor__tokens">
            <BaseButton
              v-for="token in tokens"
              :key="token"
              size="sm"
              @click="appendToken(token)"
            >
              {{ t(`overlays.editor.tokens.${token}`) }}
            </BaseButton>
          </span>
        </BaseFormRow>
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
  </div>
</template>
