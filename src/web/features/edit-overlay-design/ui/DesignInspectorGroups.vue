<script setup lang="ts">
import BaseFormGrid from '@/shared/ui/form/BaseFormGrid.vue';
import BaseGroupBox from '@/shared/ui/group-box/BaseGroupBox.vue';
import type { ScalarControl, ScalarControlId } from '../lib/design-controls.ts';
import type { DesignEditor } from '../model/use-design-editor.ts';
import type { InspectorGroup } from './DesignInspector.vue';
import DesignControlRow from './DesignControlRow.vue';
import LayersEditor from './LayersEditor.vue';
import TextLinesEditor from './TextLinesEditor.vue';

const props = defineProps<{
  groups: readonly InspectorGroup[];
  editor: DesignEditor;
  controls: Record<ScalarControlId, ScalarControl>;
  saving?: boolean;
}>();

const layerSelection = defineModel<string | null>('layerSelection', { default: null });
</script>

<template>
  <template
    v-for="group in props.groups"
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
</template>
