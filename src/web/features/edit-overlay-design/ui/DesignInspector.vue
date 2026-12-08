<script setup lang="ts">
import { computed, markRaw, ref, shallowRef, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import type { WidgetEditorControl, WidgetEditorSection } from '../../../../widgets/sdk/template.ts';
import BaseIconButton from '@/shared/ui/button/BaseIconButton.vue';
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
import DesignInspectorGroups from './DesignInspectorGroups.vue';

type SectionId = WidgetEditorSection['id'];

type Block =
  | { type: 'grid'; key: string; controls: { id: ScalarControlId; control: ScalarControl }[] }
  | { type: 'lines' | 'add' | 'layers'; key: string };

export type InspectorBlock = Block;

export interface InspectorGroup {
  key: string;
  title: string;
  blocks: Block[];
}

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
    /** The host renders the options trigger (e.g. in its header); hide the inline one. */
    hideEmbeddedOptions?: boolean;
  }>(),
  { saving: false, status: '', error: null, hideLayersSection: false, embedded: false, hideEmbeddedOptions: false },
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

function groupsFor(entry: WidgetEditorSection | undefined): InspectorGroup[] {
  return (entry?.groups ?? []).map((group, index) => ({
    key: `${entry?.id}-${index}`,
    title: group.title ? t(`overlays.editor.groups.${group.title}`) : '',
    blocks: blocksFor(group.controls, `${entry?.id}-${index}`),
  }));
}

const groups = computed(() => groupsFor(current.value));

/** Embedded in the host panel the sections stack in one scroll instead of
 * nesting a second tab row (a lone "Tarjeta" tab) under the host tabs. */
const stackedSections = computed(() =>
  sections.value.map((entry) => ({
    id: entry.id,
    label: t(`overlays.editor.sections.${entry.id}`),
    groups: groupsFor(entry),
  })),
);

const options = computed<MenuEntry[]>(() =>
  props.embedded
    ? [{ id: 'design', label: t('overlays.editor.resetDesign') }]
    : [
        { id: 'section', label: t('overlays.editor.resetSection') },
        { id: 'design', label: t('overlays.editor.resetDesign') },
      ],
);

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

/** Hosts rendering the trigger themselves (pane header) call this. */
defineExpose({ openOptions });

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
    <BaseTabs
      v-if="!embedded"
      v-model="section"
      class="design-inspector__tabs"
      :tabs="tabs"
    >
      <template #bar>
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
      <fieldset
        class="design-inspector__body"
        :disabled="saving"
      >
        <DesignInspectorGroups
          v-model:layer-selection="layerSelection"
          :groups="groups"
          :editor="editor"
          :controls="controls"
          :saving="saving"
        />
      </fieldset>
    </BaseTabs>
    <fieldset
      v-else
      class="design-inspector__body"
      :disabled="saving"
    >
      <div
        v-if="!hideEmbeddedOptions"
        class="design-inspector__head"
      >
        <BaseIconButton
          :label="t('overlays.editor.options')"
          size="sm"
          aria-haspopup="menu"
          :disabled="saving"
          @click="openOptions"
        >
          <IconMoreVertical />
        </BaseIconButton>
      </div>
      <section
        v-for="entry in stackedSections"
        :key="entry.id"
        class="design-inspector__section"
      >
        <h3
          v-if="stackedSections.length > 1"
          class="design-inspector__section-title"
        >
          {{ entry.label }}
        </h3>
        <DesignInspectorGroups
          v-model:layer-selection="layerSelection"
          :groups="entry.groups"
          :editor="editor"
          :controls="controls"
          :saving="saving"
        />
      </section>
    </fieldset>
    <template
      v-if="error || status"
      #footer
    >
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
