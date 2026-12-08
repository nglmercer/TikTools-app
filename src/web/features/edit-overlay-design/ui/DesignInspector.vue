<script setup lang="ts">
import { computed, markRaw, ref, shallowRef, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import type { WidgetEditorControl, WidgetEditorSection } from '../../../../widgets/sdk/template.ts';
import BaseIconButton from '@/shared/ui/button/BaseIconButton.vue';
import BaseFormGrid from '@/shared/ui/form/BaseFormGrid.vue';
import BaseGroupBox from '@/shared/ui/group-box/BaseGroupBox.vue';
import IconMoreVertical from '@/shared/ui/icon/icons/IconMoreVertical.vue';
import BaseMenu from '@/shared/ui/menu/BaseMenu.vue';
import type { MenuAction, MenuEntry } from '@/shared/ui/menu/menu-types.ts';
import BasePanel from '@/shared/ui/panel/BasePanel.vue';
import BaseTabs from '@/shared/ui/tabs/BaseTabs.vue';
import {
  controlLabels,
  isStructuralControl,
  scalarControls,
  type ScalarControl,
  type ScalarControlId,
} from '../lib/design-controls.ts';
import type { DesignEditor } from '../model/use-design-editor.ts';
import DesignControlRow from './DesignControlRow.vue';
import LayersEditor from './LayersEditor.vue';
import TextLinesEditor from './TextLinesEditor.vue';

type SectionId = WidgetEditorSection['id'];

type Block =
  | { type: 'grid'; key: string; controls: { id: ScalarControlId; control: ScalarControl }[] }
  | { type: 'lines' | 'add' | 'layers'; key: string };

const props = withDefaults(
  defineProps<{
    editor: DesignEditor;
    saving?: boolean;
    status?: string;
    error?: string | null;
    /** The host panel already owns the layers list; hide the internal tab. */
    hideLayersSection?: boolean;
    /** Embedded in a host panel that already labels this tab; skip the title. */
    embedded?: boolean;
  }>(),
  { saving: false, status: '', error: null, hideLayersSection: false, embedded: false },
);

const layerSelection = defineModel<string | null>('layerSelection', { default: null });

const { t } = useI18n();
const section = ref<SectionId>('layers');
const optionsOpen = ref(false);
const optionsAnchor = shallowRef<HTMLElement | null>(null);

const controls = computed(() => scalarControls(controlLabels((id) => t(`overlays.editor.controls.${id}`))));

const sections = computed(() =>
  props.hideLayersSection
    ? props.editor.sections.value.filter((entry) => entry.id !== 'layers')
    : props.editor.sections.value,
);
const tabs = computed(() => sections.value.map((entry) => ({ value: entry.id, label: t(`overlays.editor.sections.${entry.id}`) })));
const current = computed(() => sections.value.find((entry) => entry.id === section.value) ?? sections.value[0]);

function blocksFor(groupControls: readonly WidgetEditorControl[], prefix: string): Block[] {
  const blocks: Block[] = [];
  for (const control of groupControls) {
    if (isStructuralControl(control)) {
      const type = control === 'layers' ? 'layers' : control === 'textFields' ? 'lines' : 'add';
      blocks.push({ type, key: `${prefix}-${control}` });
      continue;
    }
    const last = blocks.at(-1);
    const entry = { id: control, control: controls.value[control] };
    if (last?.type === 'grid') last.controls.push(entry);
    else blocks.push({ type: 'grid', key: `${prefix}-${control}`, controls: [entry] });
  }
  return blocks;
}

const groups = computed(() =>
  (current.value?.groups ?? []).map((group, index) => ({
    key: `${current.value?.id}-${index}`,
    title: group.title ? t(`overlays.editor.groups.${group.title}`) : '',
    blocks: blocksFor(group.controls, `${current.value?.id}-${index}`),
  })),
);

const options = computed<MenuEntry[]>(() => [
  { id: 'section', label: t('overlays.editor.resetSection') },
  { id: 'design', label: t('overlays.editor.resetDesign') },
]);

watch(sections, (next) => {
  if (!next.some((entry) => entry.id === section.value)) section.value = next[0]?.id ?? 'text';
}, { immediate: true });

watch(layerSelection, (id) => {
  if (id && !props.hideLayersSection) section.value = 'layers';
});

function openOptions(event: MouseEvent): void {
  optionsAnchor.value = markRaw(event.currentTarget as HTMLElement);
  optionsOpen.value = true;
}

function onOption(action: MenuAction): void {
  if (action.id === 'section' && current.value) props.editor.resetSection(current.value.id, controls.value);
  else if (action.id === 'design') props.editor.resetDesign();
}

function onKeydown(event: KeyboardEvent): void {
  if (!(event.ctrlKey || event.metaKey) || props.saving) return;
  const key = event.key.toLowerCase();
  const target = event.target as HTMLElement | null;
  if (target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA') && key === 'z') return;
  if (key === 'z') {
    event.preventDefault();
    if (event.shiftKey) props.editor.redo();
    else props.editor.undo();
  } else if (key === 'y') {
    event.preventDefault();
    props.editor.redo();
  }
}
</script>

<template>
  <BasePanel
    class="design-inspector"
    header-layout="inline"
    :title="embedded ? '' : t('overlays.editor.title')"
    flush
    @keydown="onKeydown"
  >
    <template #actions>
      <BaseIconButton
        :label="t('overlays.editor.options')"
        size="sm"
        aria-haspopup="menu"
        :disabled="saving"
        @click="openOptions"
      >
        <IconMoreVertical />
      </BaseIconButton>
    </template>
    <BaseTabs
      v-model="section"
      class="design-inspector__tabs"
      :tabs="tabs"
    >
      <fieldset
        class="design-inspector__body"
        :disabled="saving"
      >
        <template
          v-for="group in groups"
          :key="group.key"
        >
          <component
            :is="group.title ? BaseGroupBox : 'div'"
            v-bind="group.title ? { title: group.title } : {}"
            class="design-inspector__group"
          >
            <template
              v-for="block in group.blocks"
              :key="block.key"
            >
              <BaseFormGrid v-if="block.type === 'grid'">
                <DesignControlRow
                  v-for="entry in block.controls"
                  :key="entry.id"
                  :control="entry.control"
                  :design="editor.draft.value"
                  :defaults="editor.defaults.value"
                  :disabled="saving"
                  @update="editor.setScalar(entry.control, entry.id, $event)"
                />
              </BaseFormGrid>
              <LayersEditor
                v-else-if="block.type === 'layers'"
                v-model:selected="layerSelection"
                :editor="editor"
                :show-list="false"
              />
              <TextLinesEditor
                v-else
                :editor="editor"
                :show-lines="block.type === 'lines'"
                :show-add="block.type === 'add'"
              />
            </template>
          </component>
        </template>
      </fieldset>
    </BaseTabs>
    <template #footer>
      <span
        class="design-inspector__status"
        :class="{ 'design-inspector__status--error': error }"
        role="status"
      >{{ error || status }}</span>
    </template>
    <BaseMenu
      v-model:open="optionsOpen"
      :items="options"
      :anchor="optionsAnchor"
      placement="bottom-end"
      @select="onOption"
    />
  </BasePanel>
</template>
